//! File scanning and extraction thread with pause/resume, streaming output, and multi-format export.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use tauri::{AppHandle, Emitter};

use crate::config::{
    format_size, normalize_newlines, py_ext, py_os_error, MAX_FILE_SIZE, SPECIAL_FILES,
};
use crate::stats::{now_secs, ScanStats, StatsPayload};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScanParams {
    pub input_path: String,
    pub output_path: String,
    pub extensions: Vec<String>,
    pub exclude_dirs: Vec<String>,
    pub is_single_file: bool,
    pub include_hidden: bool,
    pub output_format: String,
}

struct FileInfo {
    path: PathBuf,
    relative: String,
    size: u64,
}

pub struct ScanControl {
    cancelled: AtomicBool,
    paused: AtomicBool,
    mutex: Mutex<()>,
    cv: Condvar,
}

impl ScanControl {
    fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            mutex: Mutex::new(()),
            cv: Condvar::new(),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        self.paused.store(false, Ordering::SeqCst);
        let _guard = self.mutex.lock().unwrap();
        self.cv.notify_all();
    }

    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
    }

    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        let _guard = self.mutex.lock().unwrap();
        self.cv.notify_all();
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    fn check_pause(&self) {
        if !self.paused.load(Ordering::SeqCst) {
            return;
        }
        let mut guard = self.mutex.lock().unwrap();
        while self.paused.load(Ordering::SeqCst) && !self.cancelled.load(Ordering::SeqCst) {
            guard = self.cv.wait(guard).unwrap();
        }
    }
}

pub struct ScanHandle {
    pub control: Arc<ScanControl>,
    pub join: JoinHandle<()>,
}

/// Spawn the scanner thread. Returns the handle used for pause/resume/cancel.
pub fn spawn(app: AppHandle, params: ScanParams) -> ScanHandle {
    let control = Arc::new(ScanControl::new());
    let thread_control = control.clone();
    let join = std::thread::Builder::new()
        .name("scanner".to_string())
        .spawn(move || {
            if let Err(msg) = scan(&app, &params, &thread_control) {
                let _ = app.emit("scan-error", &msg);
                crate::notify(&app, "Code Extractor Pro", &msg);
            }
        })
        .expect("failed to spawn scanner thread");
    ScanHandle { control, join }
}

fn emit_stats(app: Option<&AppHandle>, stats: &ScanStats) {
    if let Some(app) = app {
        let payload = StatsPayload::from_stats(stats);
        let _ = app.emit("scan-stats", payload);
    }
}

fn emit_progress(app: Option<&AppHandle>, value: i32) {
    if let Some(app) = app {
        crate::set_tray_tooltip(app, &format!("Code Extractor Pro - {value}%"));
        let _ = app.emit("scan-progress", value);
    }
}

fn emit_file_events(app: Option<&AppHandle>, stats: &ScanStats, relative: &str) {
    emit_progress(app, stats.progress_percent());
    if let Some(app) = app {
        let short: String = relative.chars().take(60).collect();
        let _ = app.emit("scan-status", format!("Processing: {short}..."));
        let _ = app.emit("scan-file", relative);
    }
    emit_stats(app, stats);
}

fn should_include_file(filename: &str, include_hidden: bool, extensions: &HashSet<String>) -> bool {
    if SPECIAL_FILES.contains(&filename) {
        return true;
    }
    if !include_hidden && filename.starts_with('.') {
        return false;
    }
    let ext = py_ext(filename);
    extensions.contains(&ext)
}

fn should_exclude_dir(dirname: &str, include_hidden: bool, exclude_dirs: &HashSet<String>) -> bool {
    if !include_hidden && dirname.starts_with('.') {
        return true;
    }
    exclude_dirs.contains(dirname)
}

fn collect_files(
    app: Option<&AppHandle>,
    params: &ScanParams,
    input_path: &Path,
    extensions: &HashSet<String>,
    exclude_dirs: &HashSet<String>,
    control: &ScanControl,
) -> io::Result<Vec<FileInfo>> {
    let mut files = Vec::new();
    if params.is_single_file {
        if input_path.is_file() {
            let size = fs::metadata(input_path)?.len();
            let name = input_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if size <= MAX_FILE_SIZE || SPECIAL_FILES.contains(&name.as_str()) {
                files.push(FileInfo {
                    path: input_path.to_path_buf(),
                    relative: name,
                    size,
                });
            }
        }
        return Ok(files);
    }

    walk_dir(
        app,
        input_path,
        input_path,
        params,
        extensions,
        exclude_dirs,
        control,
        &mut files,
    );
    Ok(files)
}

#[allow(clippy::too_many_arguments)]
fn walk_dir(
    app: Option<&AppHandle>,
    dir: &Path,
    input_root: &Path,
    params: &ScanParams,
    extensions: &HashSet<String>,
    exclude_dirs: &HashSet<String>,
    control: &ScanControl,
    out: &mut Vec<FileInfo>,
) {
    if control.is_cancelled() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut subdirs: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        if control.is_cancelled() {
            return;
        }
        let path = entry.path();
        let is_link = entry
            .file_type()
            .map(|t| t.is_symlink())
            .unwrap_or(false);
        if path.is_dir() {
            if !is_link {
                subdirs.push(path);
            }
            continue;
        }
        let filename = entry.file_name().to_string_lossy().into_owned();
        if !should_include_file(&filename, params.include_hidden, extensions) {
            continue;
        }
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        if size > MAX_FILE_SIZE {
            if let Some(app) = app {
                let _ = app.emit(
                    "scan-status",
                    format!("Skipping oversized file: {filename}"),
                );
            }
            continue;
        }
        let relative = path
            .strip_prefix(input_root)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| filename.clone());
        out.push(FileInfo {
            path,
            relative,
            size,
        });
    }
    for subdir in subdirs {
        if control.is_cancelled() {
            return;
        }
        let dirname = subdir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if should_exclude_dir(&dirname, params.include_hidden, exclude_dirs) {
            continue;
        }
        walk_dir(
            app,
            &subdir,
            input_root,
            params,
            extensions,
            exclude_dirs,
            control,
            out,
        );
    }
}

fn read_content(file_info: &FileInfo, stats: &mut ScanStats) -> String {
    if file_info.size > MAX_FILE_SIZE {
        stats.errors += 1;
        return format!(
            "[File too large ({}), skipping]",
            format_size(file_info.size)
        );
    }
    match fs::read(&file_info.path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(text) => normalize_newlines(text),
            Err(_) => {
                stats.errors += 1;
                "[Binary file or encoding error]".to_string()
            }
        },
        Err(e) => {
            stats.errors += 1;
            format!(
                "[Error reading file: {}]",
                py_os_error(&e, &file_info.path.to_string_lossy())
            )
        }
    }
}

fn record_file(stats: &mut ScanStats, file_info: &FileInfo, idx: usize) {
    let ext = py_ext(&file_info.relative);
    *stats.file_types.entry(ext).or_insert(0) += 1;
    stats.processed_files = idx + 1;
    stats.processed_size += file_info.size;
}

fn scan(app: &AppHandle, params: &ScanParams, control: &ScanControl) -> Result<(), String> {
    scan_with(Some(app), params, control)
}

fn scan_with(
    app: Option<&AppHandle>,
    params: &ScanParams,
    control: &ScanControl,
) -> Result<(), String> {
    if let Some(app) = app {
        let _ = app.emit("scan-status", "Scanning files...");
    }

    let extensions: HashSet<String> = params.extensions.iter().cloned().collect();
    let exclude_dirs: HashSet<String> = params.exclude_dirs.iter().cloned().collect();
    let input_path = PathBuf::from(&params.input_path);
    let output_path = PathBuf::from(&params.output_path);

    let files = collect_files(
        app,
        params,
        &input_path,
        &extensions,
        &exclude_dirs,
        control,
    )
    .map_err(|e| format!("Scan error: {e}"))?;

    if files.is_empty() {
        return Err("No matching files found with the selected extensions.".to_string());
    }

    let total_size: u64 = files.iter().map(|f| f.size).sum();
    let mut stats = ScanStats {
        total_files: files.len(),
        total_size,
        start_time: now_secs(),
        ..Default::default()
    };

    emit_stats(app, &stats);
    if let Some(app) = app {
        let _ = app.emit(
            "scan-status",
            format!(
                "Found {} files ({}). Writing...",
                files.len(),
                format_size(total_size)
            ),
        );
    }

    let write_result = match params.output_format.as_str() {
        "json" => write_json(app, control, &files, &mut stats, &output_path),
        "md" => write_markdown(app, params, control, &files, &mut stats, &output_path),
        _ => write_txt(app, params, control, &files, &mut stats, &output_path),
    };
    write_result.map_err(|e| format!("Scan error: {}", py_os_error(&e, &params.output_path)))?;

    if !control.is_cancelled() {
        stats.processed_files = stats.total_files;
        stats.processed_size = total_size;
        emit_stats(app, &stats);
        emit_progress(app, 100);
        if let Some(app) = app {
            crate::set_tray_tooltip(app, "Code Extractor Pro - Complete");
            crate::notify(
                app,
                "Code Extractor Pro",
                &format!("Extraction complete!\n{}", params.output_path),
            );
            let payload = serde_json::json!({
                "outputPath": params.output_path,
                "stats": StatsPayload::from_stats(&stats),
            });
            let _ = app.emit("scan-finished", payload);
        }
        Ok(())
    } else {
        Err("Operation cancelled by user.".to_string())
    }
}

fn now_timestamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

/// Writer that translates `\n` to `\r\n` on Windows, mirroring Python's text mode.
struct TextWriter<W: Write> {
    inner: W,
}

impl<W: Write> TextWriter<W> {
    fn new(inner: W) -> Self {
        Self { inner }
    }
}

impl<W: Write> Write for TextWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        #[cfg(windows)]
        if buf.contains(&b'\n') {
            let mut out = Vec::with_capacity(buf.len() + 16);
            for &b in buf {
                if b == b'\n' {
                    out.push(b'\r');
                }
                out.push(b);
            }
            self.inner.write_all(&out)?;
            return Ok(buf.len());
        }
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn write_txt_header<W: Write>(
    w: &mut W,
    params: &ScanParams,
    file_count: usize,
    total_size: u64,
) -> io::Result<()> {
    let sep = "=".repeat(80);
    writeln!(w, "{sep}")?;
    let mode = if params.is_single_file { "File" } else { "Project" };
    writeln!(w, "{mode}: {}", params.input_path)?;
    writeln!(w, "Generated: {}", now_timestamp())?;
    writeln!(w, "Total files: {file_count}")?;
    writeln!(w, "Total size: {}", format_size(total_size))?;
    writeln!(w, "{sep}\n")?;
    Ok(())
}

fn write_txt_entry<W: Write>(w: &mut W, relative: &str, content: &str) -> io::Result<()> {
    writeln!(w, "File: {relative}")?;
    writeln!(w, "{}", "-".repeat(60))?;
    w.write_all(content.as_bytes())?;
    write!(w, "\n\n{}\n\n", "=".repeat(80))?;
    Ok(())
}

fn write_txt(
    app: Option<&AppHandle>,
    params: &ScanParams,
    control: &ScanControl,
    files: &[FileInfo],
    stats: &mut ScanStats,
    output: &Path,
) -> io::Result<()> {
    let mut w = TextWriter::new(BufWriter::new(File::create(output)?));
    write_txt_header(&mut w, params, files.len(), stats.total_size)?;
    for (idx, file_info) in files.iter().enumerate() {
        if control.is_cancelled() {
            w.write_all("\n\nOperation cancelled by user.\n".as_bytes())?;
            break;
        }
        control.check_pause();
        let content = read_content(file_info, stats);
        record_file(stats, file_info, idx);
        write_txt_entry(&mut w, &file_info.relative, &content)?;
        emit_file_events(app, stats, &file_info.relative);
    }
    w.flush()
}

#[derive(Serialize)]
struct JsonEntry<'a> {
    file: &'a str,
    extension: String,
    size: u64,
    content: &'a str,
}

fn write_json(
    app: Option<&AppHandle>,
    control: &ScanControl,
    files: &[FileInfo],
    stats: &mut ScanStats,
    output: &Path,
) -> io::Result<()> {
    let mut w = TextWriter::new(BufWriter::new(File::create(output)?));
    w.write_all(b"[")?;
    let mut first = true;
    for (idx, file_info) in files.iter().enumerate() {
        if control.is_cancelled() {
            break;
        }
        control.check_pause();
        let content = read_content(file_info, stats);
        record_file(stats, file_info, idx);
        let entry = JsonEntry {
            file: &file_info.relative,
            extension: py_ext(&file_info.relative),
            size: file_info.size,
            content: &content,
        };
        if !first {
            w.write_all(b",")?;
        }
        let pretty = serde_json::to_string_pretty(&entry)
            .map_err(io::Error::other)?;
        w.write_all(pretty.as_bytes())?;
        first = false;
        emit_file_events(app, stats, &file_info.relative);
    }
    w.write_all(b"]")?;
    w.flush()
}

fn write_md_entry<W: Write>(w: &mut W, relative: &str, content: &str) -> io::Result<()> {
    writeln!(w, "## `{relative}`\n")?;
    w.write_all(b"```\n")?;
    w.write_all(content.as_bytes())?;
    w.write_all(b"\n```\n\n---\n\n")?;
    Ok(())
}

fn write_markdown(
    app: Option<&AppHandle>,
    params: &ScanParams,
    control: &ScanControl,
    files: &[FileInfo],
    stats: &mut ScanStats,
    output: &Path,
) -> io::Result<()> {
    let mut w = TextWriter::new(BufWriter::new(File::create(output)?));
    let mode = if params.is_single_file { "File" } else { "Project" };
    let root_name = Path::new(&params.input_path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    writeln!(w, "# Code Extract: {root_name}\n")?;
    writeln!(w, "- **{mode}**: `{}`", params.input_path)?;
    writeln!(w, "- **Generated**: {}", now_timestamp())?;
    writeln!(w, "- **Total files**: {}", files.len())?;
    writeln!(w, "- **Total size**: {}\n", format_size(stats.total_size))?;
    w.write_all(b"---\n\n")?;

    for (idx, file_info) in files.iter().enumerate() {
        if control.is_cancelled() {
            w.write_all(b"\n\n*Operation cancelled by user.*\n")?;
            break;
        }
        control.check_pause();
        let content = read_content(file_info, stats);
        record_file(stats, file_info, idx);
        write_md_entry(&mut w, &file_info.relative, &content)?;
        emit_file_events(app, stats, &file_info.relative);
    }
    w.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, AtomicOrdering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "code_extractor_test_{}_{}_{}",
            tag,
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn ext_set(list: &[&str]) -> HashSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn file_info(path: PathBuf, relative: &str, size: u64) -> FileInfo {
        FileInfo {
            path,
            relative: relative.to_string(),
            size,
        }
    }

    #[test]
    fn include_and_exclude_rules_match_python() {
        let exts = ext_set(&[".py", ".md"]);
        assert!(should_include_file("main.py", false, &exts));
        assert!(should_include_file("MAIN.PY", false, &exts));
        assert!(should_include_file("Dockerfile", false, &exts));
        assert!(should_include_file(".env.example", false, &exts));
        assert!(!should_include_file(".hidden.py", false, &exts));
        assert!(should_include_file(".hidden.py", true, &exts));
        assert!(!should_include_file("notes.txt", false, &exts));
        assert!(should_include_file("Makefile", false, &exts));
        assert!(should_include_file("Makefile", false, &ext_set(&[".txt"])));

        let excluded = ext_set(&["node_modules", "target"]);
        assert!(should_exclude_dir("node_modules", false, &excluded));
        assert!(should_exclude_dir("target", false, &excluded));
        assert!(!should_exclude_dir("src", false, &excluded));
        assert!(should_exclude_dir(".git", false, &excluded));
        assert!(!should_exclude_dir(".git", true, &excluded));
    }

    #[test]
    fn read_content_normalizes_and_handles_errors() {
        let dir = unique_temp_dir("read_content");

        let text_path = dir.join("text.py");
        fs::write(&text_path, b"a\r\nb\rc\n").unwrap();
        let mut stats = ScanStats::default();
        let fi = file_info(text_path.clone(), "text.py", 8);
        assert_eq!(read_content(&fi, &mut stats), "a\nb\nc\n");
        assert_eq!(stats.errors, 0);

        let bin_path = dir.join("bin.png");
        fs::write(&bin_path, [0x89u8, 0x50, 0x4e, 0xff, 0xfe]).unwrap();
        let mut stats = ScanStats::default();
        let fi = file_info(bin_path, "bin.png", 5);
        assert_eq!(read_content(&fi, &mut stats), "[Binary file or encoding error]");
        assert_eq!(stats.errors, 1);

        let mut stats = ScanStats::default();
        let fi = file_info(text_path, "text.py", MAX_FILE_SIZE + 1);
        let out = read_content(&fi, &mut stats);
        assert!(out.starts_with("[File too large ("));
        assert_eq!(stats.errors, 1);

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn entry_writers_match_expected_layout() {
        let mut buf: Vec<u8> = Vec::new();
        write_txt_entry(&mut buf, "a.py", "print(1)").unwrap();
        let txt = String::from_utf8(buf).unwrap();
        assert!(txt.starts_with("File: a.py\n"));
        assert!(txt.contains("print(1)\n\n"));
        assert!(txt.ends_with(&format!("{}\n\n", "=".repeat(80))));

        let mut buf: Vec<u8> = Vec::new();
        write_md_entry(&mut buf, "a.py", "print(1)").unwrap();
        let md = String::from_utf8(buf).unwrap();
        assert_eq!(md, "## `a.py`\n\n```\nprint(1)\n```\n\n---\n\n");

        let entry = JsonEntry {
            file: "a.py",
            extension: ".py".to_string(),
            size: 8,
            content: "print(1)",
        };
        let json = serde_json::to_string_pretty(&entry).unwrap();
        assert!(json.contains("\"file\": \"a.py\""));
        assert!(json.contains("\"extension\": \".py\""));
        assert!(json.contains("\"size\": 8"));
    }

    #[test]
    fn text_writer_uses_windows_newlines_only_on_windows() {
        let mut buf: Vec<u8> = Vec::new();
        {
            let mut w = TextWriter::new(&mut buf);
            w.write_all(b"a\nb\n").unwrap();
            w.flush().unwrap();
        }
        let out = String::from_utf8(buf).unwrap();
        #[cfg(windows)]
        assert_eq!(out, "a\r\nb\r\n");
        #[cfg(not(windows))]
        assert_eq!(out, "a\nb\n");
    }

    fn create_parity_fixture(root: &Path) {
        let _ = fs::remove_dir_all(root);
        fs::create_dir_all(root.join("pkg/nested")).unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::create_dir_all(root.join(".hidden_dir")).unwrap();
        fs::write(root.join("main.py"), b"print('hello')\r\nprint('world')\r").unwrap();
        fs::write(root.join("README.md"), b"# Title\n\nSome text\n").unwrap();
        fs::write(root.join("Dockerfile"), b"FROM scratch\n").unwrap();
        fs::write(root.join(".env.example"), b"KEY=value\n").unwrap();
        fs::write(root.join(".hidden.py"), b"secret\n").unwrap();
        fs::write(root.join("pkg/utils.py"), b"def f():\n\treturn 1\n").unwrap();
        fs::write(root.join("pkg/nested/data.json"), b"{\"a\": 1}\n").unwrap();
        fs::write(root.join("node_modules/dep.py"), b"ignored\n").unwrap();
        fs::write(root.join(".hidden_dir/x.py"), b"ignored\n").unwrap();
        fs::write(root.join("skip.tmp"), b"ignored\n").unwrap();
        fs::write(
            root.join("image.png"),
            [0x89u8, 0x50, 0x4e, 0x47, 0x00, 0x01, 0xff],
        )
        .unwrap();
    }

    #[test]
    fn parity_fixture_outputs_for_python_comparison() {
        let fixture = std::env::temp_dir().join("ce_rust_parity");
        let out_root = std::env::temp_dir().join("ce_rust_parity_out");
        create_parity_fixture(&fixture);
        let _ = fs::remove_dir_all(&out_root);
        fs::create_dir_all(&out_root).unwrap();

        for fmt in ["txt", "json", "md"] {
            let params = ScanParams {
                input_path: fixture.to_string_lossy().into_owned(),
                output_path: out_root
                    .join(format!("out.{fmt}"))
                    .to_string_lossy()
                    .into_owned(),
                extensions: vec![
                    ".py".to_string(),
                    ".md".to_string(),
                    ".json".to_string(),
                    ".png".to_string(),
                ],
                exclude_dirs: vec!["node_modules".to_string()],
                is_single_file: false,
                include_hidden: false,
                output_format: fmt.to_string(),
            };
            let control = ScanControl::new();
            scan_with(None, &params, &control).unwrap();
        }

        let txt = normalize_newlines(fs::read_to_string(out_root.join("out.txt")).unwrap());
        assert!(txt.contains("Total files: 7\n"));
        assert!(txt.contains("File: main.py\n"));
        assert!(txt.contains("File: README.md\n"));
        assert!(txt.contains("File: Dockerfile\n"));
        assert!(txt.contains("File: .env.example\n"));
        assert!(txt.contains("File: image.png\n"));
        assert!(txt.contains("[Binary file or encoding error]"));
        assert!(!txt.contains("secret\n"));
        assert!(!txt.contains("ignored\n"));
        assert!(!txt.contains("skip.tmp"));

        let json = normalize_newlines(fs::read_to_string(out_root.join("out.json")).unwrap());
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.as_array().unwrap().len(), 7);

        let md = normalize_newlines(fs::read_to_string(out_root.join("out.md")).unwrap());
        assert!(md.starts_with("# Code Extract: ce_rust_parity\n"));
        assert!(md.contains("## `main.py`"));
    }

    #[test]
    fn single_file_mode_extracts_only_given_file() {
        let fixture = std::env::temp_dir().join("ce_rust_parity_single");
        create_parity_fixture(&fixture);
        let out_root = std::env::temp_dir().join("ce_rust_parity_single_out");
        let _ = fs::remove_dir_all(&out_root);
        fs::create_dir_all(&out_root).unwrap();

        let params = ScanParams {
            input_path: fixture.join("main.py").to_string_lossy().into_owned(),
            output_path: out_root.join("out.txt").to_string_lossy().into_owned(),
            extensions: vec![],
            exclude_dirs: vec![],
            is_single_file: true,
            include_hidden: false,
            output_format: "txt".to_string(),
        };
        let control = ScanControl::new();
        scan_with(None, &params, &control).unwrap();

        let txt = normalize_newlines(fs::read_to_string(out_root.join("out.txt")).unwrap());
        assert!(txt.contains("File: main.py\n"));
        assert!(txt.contains("Total files: 1\n"));
        assert!(!txt.contains("README.md"));

        let _ = fs::remove_dir_all(out_root);
    }
}
