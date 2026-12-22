//! Application configuration: settings I/O, constants and formatting helpers.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

pub const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10MB

pub const DEFAULT_EXTENSIONS: &[&str] = &[
    ".py", ".ipynb", ".html", ".css", ".js", ".txt", ".md", ".json", ".xml", ".yml", ".yaml", ".sql",
    ".cpp", ".c", ".h", ".hpp", ".java", ".kt", ".swift", ".go", ".rs", ".rb", ".php", ".ts", ".jsx",
    ".tsx", ".vue", ".rst", ".adoc", ".tex", ".sh", ".bash", ".zsh", ".fish",
];

pub const DOC_EXTENSIONS: &[&str] = &[".rst", ".adoc", ".tex", ".md"];

pub const SHELL_EXTENSIONS: &[&str] = &[".sh", ".bash", ".zsh", ".fish"];

pub const SPECIAL_FILES: &[&str] = &[
    "Dockerfile",
    ".gitignore",
    ".env.example",
    ".dockerignore",
    "Makefile",
    "CMakeLists.txt",
];

pub const DEFAULT_EXCLUDE_DIRS: &[&str] = &[
    "__pycache__",
    "migrations",
    "venv",
    "env",
    "node_modules",
    "media",
    "staticfiles",
    "pycache",
    ".venv",
    ".env",
    "dist",
    "build",
    "target",
    ".git",
    ".idea",
    ".vscode",
    "coverage",
];

pub fn settings_dir() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)?;
    Some(home.join(".code_extractor_pro"))
}

pub fn settings_file() -> Option<PathBuf> {
    settings_dir().map(|d| d.join("settings.json"))
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AppSettings {
    pub extensions: Vec<String>,
    pub exclude_dirs: Vec<String>,
    pub last_output_dir: String,
    pub recent_outputs: Vec<String>,
    pub include_hidden_files: bool,
    pub output_format: String,
    pub open_folder_after: bool,
    pub remember_output_dir: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            extensions: DEFAULT_EXTENSIONS.iter().map(|s| s.to_string()).collect(),
            exclude_dirs: DEFAULT_EXCLUDE_DIRS.iter().map(|s| s.to_string()).collect(),
            last_output_dir: String::new(),
            recent_outputs: Vec::new(),
            include_hidden_files: false,
            output_format: "txt".to_string(),
            open_folder_after: false,
            remember_output_dir: true,
        }
    }
}

const KNOWN_FIELDS: &[&str] = &[
    "extensions",
    "exclude_dirs",
    "last_output_dir",
    "recent_outputs",
    "include_hidden_files",
    "output_format",
    "open_folder_after",
    "remember_output_dir",
];

/// Load settings from disk, returning defaults if file doesn't exist or is invalid.
pub fn load_settings() -> AppSettings {
    if let Some(file) = settings_file() {
        if file.exists() {
            if let Ok(content) = fs::read_to_string(&file) {
                if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&content) {
                    let filtered: serde_json::Map<String, Value> = map
                        .into_iter()
                        .filter(|(k, _)| KNOWN_FIELDS.contains(&k.as_str()))
                        .collect();
                    if let Ok(settings) =
                        serde_json::from_value::<AppSettings>(Value::Object(filtered))
                    {
                        return settings;
                    }
                }
            }
        }
    }
    AppSettings::default()
}

/// Save settings to disk, creating directory if needed.
pub fn save_settings(settings: &AppSettings) {
    if let Some(dir) = settings_dir() {
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("Failed to save settings: {e}");
            return;
        }
        let file = dir.join("settings.json");
        match serde_json::to_string_pretty(settings) {
            Ok(json) => {
                if let Err(e) = fs::write(&file, json) {
                    eprintln!("Failed to save settings: {e}");
                }
            }
            Err(e) => eprintln!("Failed to save settings: {e}"),
        }
    }
}

/// Format bytes as human-readable string (matches the Python `_format_size`).
pub fn format_size(size_bytes: u64) -> String {
    if size_bytes < 1024 {
        format!("{size_bytes} B")
    } else if size_bytes < 1024 * 1024 {
        format!("{:.1} KB", size_bytes as f64 / 1024.0)
    } else if size_bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", size_bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", size_bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

/// Translate `\r\n` and lone `\r` to `\n` (Python's universal newlines in text mode).
pub fn normalize_newlines(s: String) -> String {
    if !s.contains('\r') {
        return s;
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// Best-effort Python-like OSError message for common cases.
pub fn py_os_error(e: &std::io::Error, path: &str) -> String {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => {
            format!("[Errno 13] Permission denied: '{path}'")
        }
        std::io::ErrorKind::NotFound => {
            format!("[Errno 2] No such file or directory: '{path}'")
        }
        _ => e.to_string(),
    }
}

/// Extension of a file name/path, lowercased, with leading dot (`""` if none).
/// Mirrors `os.path.splitext(name)[1].lower()`.
pub fn py_ext(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let trimmed = name.trim_start_matches('.');
    let leading = name.len() - trimmed.len();
    match trimmed.rfind('.') {
        Some(i) if i > 0 => name[leading + i..].to_lowercase(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn py_ext_matches_os_path_splitext() {
        assert_eq!(py_ext("main.py"), ".py");
        assert_eq!(py_ext("dir/sub/MAIN.PY"), ".py");
        assert_eq!(py_ext("archive.tar.gz"), ".gz");
        assert_eq!(py_ext(".gitignore"), "");
        assert_eq!(py_ext("dir/.env"), "");
        assert_eq!(py_ext("Makefile"), "");
        assert_eq!(py_ext("a."), ".");
        assert_eq!(py_ext("..a.b"), ".b");
        assert_eq!(py_ext("dir.x/file"), "");
        assert_eq!(py_ext("dir\\.env"), "");
    }

    #[test]
    fn normalize_newlines_matches_python_text_mode() {
        assert_eq!(normalize_newlines("a\r\nb\rc\nd".to_string()), "a\nb\nc\nd");
        assert_eq!(normalize_newlines("plain\ntext".to_string()), "plain\ntext");
        assert_eq!(normalize_newlines("a\r".to_string()), "a\n");
        assert_eq!(normalize_newlines("a\r\r\n".to_string()), "a\n\n");
    }

    #[test]
    fn format_size_matches_python_scanner() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1024 * 1024), "1.0 MB");
        assert_eq!(format_size(1024 * 1024 * 1024), "1.00 GB");
    }

    #[test]
    fn default_settings_match_python_values() {
        let settings = AppSettings::default();
        assert_eq!(settings.extensions.len(), 34);
        assert!(settings.extensions.contains(&".py".to_string()));
        assert!(settings.extensions.contains(&".rs".to_string()));
        assert_eq!(settings.exclude_dirs.len(), 17);
        assert!(settings.exclude_dirs.contains(&"target".to_string()));
        assert!(!settings.include_hidden_files);
        assert_eq!(settings.output_format, "txt");
        assert!(!settings.open_folder_after);
        assert!(settings.remember_output_dir);
    }
}
