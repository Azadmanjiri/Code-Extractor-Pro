//! Project management: save/load/delete project configurations.

use serde::{Deserialize, Serialize};
use std::fs;

use crate::config::settings_dir;

fn default_output_format() -> String {
    "txt".to_string()
}

fn default_timestamp() -> String {
    chrono::Local::now()
        .format("%Y-%m-%dT%H:%M:%S%.6f")
        .to_string()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ProjectEntry {
    pub name: String,
    pub input_path: String,
    pub is_single_file_mode: bool,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub exclude_dirs: Vec<String>,
    #[serde(default)]
    pub include_hidden_files: bool,
    #[serde(default = "default_output_format")]
    pub output_format: String,
    #[serde(default = "default_timestamp")]
    pub timestamp: String,
}

fn projects_file() -> Option<std::path::PathBuf> {
    settings_dir().map(|d| d.join("projects.json"))
}

/// Load all saved projects from disk. Returns empty list if missing or invalid.
pub fn load_projects() -> Vec<ProjectEntry> {
    let Some(file) = projects_file() else {
        return Vec::new();
    };
    if !file.exists() {
        return Vec::new();
    }
    match fs::read_to_string(&file) {
        Ok(content) => match serde_json::from_str::<Vec<ProjectEntry>>(&content) {
            Ok(list) => list,
            Err(e) => {
                eprintln!("Failed to load projects: {e}");
                Vec::new()
            }
        },
        Err(e) => {
            eprintln!("Failed to load projects: {e}");
            Vec::new()
        }
    }
}

/// Save all projects to disk.
pub fn save_projects(projects: &[ProjectEntry]) {
    let Some(dir) = settings_dir() else {
        return;
    };
    if let Err(e) = fs::create_dir_all(&dir) {
        eprintln!("Failed to save projects: {e}");
        return;
    }
    let file = dir.join("projects.json");
    match serde_json::to_string_pretty(projects) {
        Ok(json) => {
            if let Err(e) = fs::write(&file, json) {
                eprintln!("Failed to save projects: {e}");
            }
        }
        Err(e) => eprintln!("Failed to save projects: {e}"),
    }
}

/// Save or update a single project (replaces same-name entry and appends).
pub fn save_project(entry: &ProjectEntry) {
    let mut projects = load_projects();
    projects.retain(|p| p.name != entry.name);
    projects.push(entry.clone());
    save_projects(&projects);
}

/// Delete a project by name.
pub fn delete_project(name: &str) {
    let mut projects = load_projects();
    projects.retain(|p| p.name != name);
    save_projects(&projects);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_entry_roundtrip_and_defaults() {
        let entry: ProjectEntry = serde_json::from_str(
            r#"{"name":"demo","input_path":"C:/proj","is_single_file_mode":false}"#,
        )
        .unwrap();
        assert!(entry.extensions.is_empty());
        assert!(entry.exclude_dirs.is_empty());
        assert!(!entry.include_hidden_files);
        assert_eq!(entry.output_format, "txt");
        assert!(entry.timestamp.contains('T'));

        let json = serde_json::to_string(&entry).unwrap();
        let back: ProjectEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "demo");
        assert_eq!(back.input_path, "C:/proj");
        assert_eq!(back.timestamp, entry.timestamp);
    }

    #[test]
    fn unknown_fields_are_rejected_like_python() {
        let parsed = serde_json::from_str::<ProjectEntry>(
            r#"{"name":"x","input_path":"p","is_single_file_mode":true,"extra":1}"#,
        );
        assert!(parsed.is_err());
    }
}
