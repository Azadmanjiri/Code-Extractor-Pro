#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod projects;
mod scanner;
mod stats;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

use config::{py_os_error, AppSettings};
use projects::ProjectEntry;
use scanner::{ScanControl, ScanHandle, ScanParams};

#[derive(Default)]
pub struct ScanManager {
    inner: Mutex<Option<ScanHandle>>,
}

impl ScanManager {
    fn take(&self) -> Option<ScanHandle> {
        self.inner.lock().unwrap().take()
    }

    fn replace(&self, handle: ScanHandle) -> Option<ScanHandle> {
        self.inner.lock().unwrap().replace(handle)
    }

    fn with_control<T>(&self, f: impl FnOnce(&ScanControl) -> T, fallback: T) -> T {
        let guard = self.inner.lock().unwrap();
        match guard.as_ref() {
            Some(h) if !h.join.is_finished() => f(&h.control),
            _ => fallback,
        }
    }

    fn cancel_and_wait(&self, timeout_ms: u64) {
        if let Some(handle) = self.take() {
            handle.control.cancel();
            let start = Instant::now();
            while !handle.join.is_finished()
                && start.elapsed() < Duration::from_millis(timeout_ms)
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            if handle.join.is_finished() {
                let _ = handle.join.join();
            }
        }
    }
}

pub fn set_tray_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_tooltip(Some(text));
    }
}

pub fn notify(app: &AppHandle, title: &str, body: &str) {
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

// ---------------------------------------------------------------------------
// Settings & projects commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn get_settings() -> AppSettings {
    config::load_settings()
}

#[tauri::command]
fn save_settings(settings: AppSettings) {
    config::save_settings(&settings);
}

#[tauri::command]
fn default_extensions() -> Vec<String> {
    config::DEFAULT_EXTENSIONS
        .iter()
        .map(|s| s.to_string())
        .collect()
}

#[tauri::command]
fn extension_choices() -> Vec<String> {
    let mut set: BTreeSet<&str> = BTreeSet::new();
    for ext in config::DEFAULT_EXTENSIONS
        .iter()
        .chain(config::DOC_EXTENSIONS)
        .chain(config::SHELL_EXTENSIONS)
    {
        set.insert(*ext);
    }
    set.into_iter().map(String::from).collect()
}

#[tauri::command]
fn get_projects() -> Vec<ProjectEntry> {
    projects::load_projects()
}

#[tauri::command]
fn save_projects(projects: Vec<ProjectEntry>) {
    crate::projects::save_projects(&projects);
}

#[tauri::command]
fn save_project(entry: ProjectEntry) {
    projects::save_project(&entry);
}

#[tauri::command]
fn delete_project(name: String) {
    projects::delete_project(&name);
}

// ---------------------------------------------------------------------------
// Filesystem helpers
// ---------------------------------------------------------------------------

#[tauri::command]
fn path_kind(path: String) -> String {
    let p = Path::new(&path);
    if p.is_file() {
        "file".to_string()
    } else if p.is_dir() {
        "dir".to_string()
    } else {
        "other".to_string()
    }
}

#[tauri::command]
fn path_exists(path: String) -> bool {
    Path::new(&path).exists()
}

#[tauri::command]
fn dir_exists(path: String) -> bool {
    Path::new(&path).is_dir()
}

#[tauri::command]
fn create_dir(path: String) -> Result<(), String> {
    fs::create_dir_all(&path).map_err(|e| py_os_error(&e, &path))
}

#[tauri::command]
fn write_text_file(path: String, content: String) -> Result<(), String> {
    let text = config::normalize_newlines(content);
    #[cfg(windows)]
    let text = text.replace('\n', "\r\n");
    fs::write(&path, text.as_bytes()).map_err(|e| py_os_error(&e, &path))
}

#[derive(Serialize)]
struct PreviewInfo {
    kind: String,
    count: u64,
}

fn count_files_recursive(dir: &Path) -> u64 {
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let is_symlink = entry
                .file_type()
                .map(|t| t.is_symlink())
                .unwrap_or(false);
            if p.is_dir() {
                if !is_symlink {
                    count += count_files_recursive(&p);
                }
            } else {
                count += 1;
            }
        }
    }
    count
}

#[tauri::command]
fn preview_count(path: String) -> PreviewInfo {
    let p = Path::new(&path);
    if p.is_file() {
        PreviewInfo {
            kind: "file".to_string(),
            count: 1,
        }
    } else {
        PreviewInfo {
            kind: "dir".to_string(),
            count: count_files_recursive(p),
        }
    }
}

// ---------------------------------------------------------------------------
// Native dialogs
// ---------------------------------------------------------------------------

type PickSender = std::sync::mpsc::Sender<Option<PathBuf>>;

#[tauri::command]
async fn browse_input(app: AppHandle, single: bool, extensions: Vec<String>) -> Option<String> {
    let (tx, rx): (PickSender, _) = std::sync::mpsc::channel();
    if single {
        let patterns: Vec<String> = extensions
            .iter()
            .take(20)
            .map(|e| format!("*{e}"))
            .collect();
        let mut dialog = app.dialog().file().set_title("Select File");
        if !patterns.is_empty() {
            let refs: Vec<&str> = patterns.iter().map(|s| s.as_str()).collect();
            dialog = dialog.add_filter("Code Files", &refs);
        }
        dialog.add_filter("All Files", &["*"]).pick_file(move |p| {
            let _ = tx.send(p.and_then(|fp| fp.into_path().ok()));
        });
    } else {
        app.dialog()
            .file()
            .set_title("Select Project Folder")
            .pick_folder(move |p| {
                let _ = tx.send(p.and_then(|fp| fp.into_path().ok()));
            });
    }
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten())
        .await
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
async fn browse_output(
    app: AppHandle,
    base_dir: String,
    file_name: String,
    filter_label: String,
    filter_ext: String,
) -> Option<String> {
    let (tx, rx): (PickSender, _) = std::sync::mpsc::channel();
    let mut dialog = app.dialog().file().set_title("Save Output");
    if !base_dir.is_empty() {
        dialog = dialog.set_directory(PathBuf::from(&base_dir));
    }
    if !file_name.is_empty() {
        dialog = dialog.set_file_name(&file_name);
    }
    dialog
        .add_filter(&filter_label, &[filter_ext.as_str()])
        .add_filter("All Files", &["*"])
        .save_file(move |p| {
            let _ = tx.send(p.and_then(|fp| fp.into_path().ok()));
        });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten())
        .await
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
async fn browse_logs(app: AppHandle) -> Option<String> {
    let (tx, rx): (PickSender, _) = std::sync::mpsc::channel();
    app.dialog()
        .file()
        .set_title("Export Logs")
        .set_file_name("logs.txt")
        .add_filter("Text Files", &["txt"])
        .add_filter("All Files", &["*"])
        .save_file(move |p| {
            let _ = tx.send(p.and_then(|fp| fp.into_path().ok()));
        });
    tauri::async_runtime::spawn_blocking(move || rx.recv().ok().flatten())
        .await
        .ok()
        .flatten()
        .map(|p| p.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// Clipboard / shell / app lifecycle
// ---------------------------------------------------------------------------

#[tauri::command]
fn copy_text(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard()
        .write_text(text.as_str())
        .map_err(|e| e.to_string())
}

fn format_copy_size(size_bytes: u64) -> String {
    let n = size_bytes as f64;
    if n < 1024.0 {
        format!("{size_bytes} B")
    } else if n < 1024.0 * 1024.0 {
        format!("{:.1} KB", n / 1024.0)
    } else if n < 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} MB", n / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", n / (1024.0 * 1024.0 * 1024.0))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CopyInfo {
    size: u64,
    truncated: bool,
}

#[tauri::command]
fn copy_output(app: AppHandle, path: String) -> Result<CopyInfo, String> {
    const COPY_LIMIT: usize = 1024 * 1024;
    let p = Path::new(&path);
    let size = fs::metadata(p).map_err(|e| py_os_error(&e, &path))?.len();
    let bytes = fs::read(p).map_err(|e| py_os_error(&e, &path))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("'utf-8' codec can't decode bytes: {e}"))?;
    let text = config::normalize_newlines(text);
    let truncated = size > COPY_LIMIT as u64;
    let content = if truncated {
        let mut preview: String = text.chars().take(COPY_LIMIT).collect();
        preview.push_str(&format!(
            "\n\n[Truncated: only first {} KB copied. File is {}.]",
            COPY_LIMIT / 1024,
            format_copy_size(size)
        ));
        preview
    } else {
        text
    };
    app.clipboard()
        .write_text(content.as_str())
        .map_err(|e| e.to_string())?;
    Ok(CopyInfo { size, truncated })
}

#[tauri::command]
fn open_folder(path: String) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(&path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(&path).spawn();
    }
}

#[tauri::command]
fn close_window(app: AppHandle) {
    app.exit(0);
}

// ---------------------------------------------------------------------------
// Scanner commands
// ---------------------------------------------------------------------------

#[tauri::command]
fn start_scan(app: AppHandle, manager: State<ScanManager>, params: ScanParams) {
    set_tray_tooltip(&app, "Code Extractor Pro - Processing...");
    let handle = scanner::spawn(app, params);
    if let Some(old) = manager.replace(handle) {
        drop(old);
    }
}

#[tauri::command]
fn is_paused(manager: State<ScanManager>) -> bool {
    manager.with_control(|c| c.is_paused(), false)
}

#[tauri::command]
fn pause_scan(manager: State<ScanManager>) {
    manager.with_control(|c| c.pause(), ());
}

#[tauri::command]
fn resume_scan(manager: State<ScanManager>) {
    manager.with_control(|c| c.resume(), ());
}

#[tauri::command]
fn cancel_scan(manager: State<ScanManager>) {
    manager.with_control(|c| c.cancel(), ());
}

#[tauri::command]
fn cancel_scan_wait(manager: State<ScanManager>, timeout_ms: u64) {
    manager.cancel_and_wait(timeout_ms);
}

// ---------------------------------------------------------------------------
// Application entry
// ---------------------------------------------------------------------------

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(ScanManager::default())
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            default_extensions,
            extension_choices,
            get_projects,
            save_projects,
            save_project,
            delete_project,
            path_kind,
            path_exists,
            dir_exists,
            create_dir,
            write_text_file,
            preview_count,
            browse_input,
            browse_output,
            browse_logs,
            copy_text,
            copy_output,
            open_folder,
            close_window,
            start_scan,
            is_paused,
            pause_scan,
            resume_scan,
            cancel_scan,
            cancel_scan_wait,
        ])
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let tray_icon = app.default_window_icon().cloned().unwrap_or_else(|| {
                tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))
                    .expect("bundled tray icon is valid")
            });

            TrayIconBuilder::with_id("main-tray")
                .icon(tray_icon)
                .tooltip("Code Extractor Pro")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => show_main_window(app),
                    "quit" => {
                        if let Some(state) = app.try_state::<ScanManager>() {
                            state.cancel_and_wait(2000);
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.emit("close-requested", ());
            }
            tauri::WindowEvent::DragDrop(drag_event) => {
                let payload = match drag_event {
                    tauri::DragDropEvent::Enter { paths, position } => Some(serde_json::json!({
                        "type": "enter",
                        "paths": paths_to_strings(paths),
                        "position": [position.x, position.y],
                    })),
                    tauri::DragDropEvent::Over { position } => Some(serde_json::json!({
                        "type": "over",
                        "paths": Vec::<String>::new(),
                        "position": [position.x, position.y],
                    })),
                    tauri::DragDropEvent::Drop { paths, position } => Some(serde_json::json!({
                        "type": "drop",
                        "paths": paths_to_strings(paths),
                        "position": [position.x, position.y],
                    })),
                    tauri::DragDropEvent::Leave => Some(serde_json::json!({
                        "type": "leave",
                        "paths": Vec::<String>::new(),
                    })),
                    _ => None,
                };
                if let Some(payload) = payload {
                    let _ = window.emit("drag-drop", payload);
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn paths_to_strings(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}
