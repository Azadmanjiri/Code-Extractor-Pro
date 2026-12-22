//! Scan statistics payloads and process memory reporting.

use serde::Serialize;
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[derive(Clone, Debug, Default)]
pub struct ScanStats {
    pub total_files: usize,
    pub processed_files: usize,
    pub total_size: u64,
    pub processed_size: u64,
    pub file_types: BTreeMap<String, usize>,
    pub start_time: f64,
    pub errors: usize,
}

impl ScanStats {
    pub fn elapsed(&self) -> f64 {
        if self.start_time > 0.0 {
            now_secs() - self.start_time
        } else {
            0.0
        }
    }

    pub fn progress_percent(&self) -> i32 {
        if self.total_files == 0 {
            0
        } else {
            ((self.processed_files as f64 / self.total_files as f64) * 100.0) as i32
        }
    }

    pub fn estimated_remaining(&self) -> String {
        let elapsed = self.elapsed();
        if self.processed_files == 0 || elapsed == 0.0 {
            return "Calculating...".to_string();
        }
        let avg = elapsed / self.processed_files as f64;
        let remaining = avg * (self.total_files - self.processed_files) as f64;
        if remaining < 60.0 {
            format!("{}s remaining", remaining as i64)
        } else if remaining < 3600.0 {
            format!(
                "{}m {}s remaining",
                (remaining / 60.0) as i64,
                (remaining % 60.0) as i64
            )
        } else {
            format!(
                "{}h {}m remaining",
                (remaining / 3600.0) as i64,
                ((remaining % 3600.0) / 60.0) as i64
            )
        }
    }
}

/// Snapshot sent to the frontend on every stats update.
#[derive(Serialize, Clone, Debug)]
pub struct StatsPayload {
    pub total_files: usize,
    pub processed_files: usize,
    pub total_size: u64,
    pub processed_size: u64,
    pub file_types: BTreeMap<String, usize>,
    pub start_time: f64,
    pub errors: usize,
    pub elapsed: f64,
    pub progress_percent: i32,
    pub estimated_remaining: String,
    pub memory_usage: String,
}

impl StatsPayload {
    pub fn from_stats(stats: &ScanStats) -> Self {
        Self {
            total_files: stats.total_files,
            processed_files: stats.processed_files,
            total_size: stats.total_size,
            processed_size: stats.processed_size,
            file_types: stats.file_types.clone(),
            start_time: stats.start_time,
            errors: stats.errors,
            elapsed: stats.elapsed(),
            progress_percent: stats.progress_percent(),
            estimated_remaining: stats.estimated_remaining(),
            memory_usage: memory_usage_string(),
        }
    }
}

fn memory_usage_string() -> String {
    match current_rss() {
        Some(rss) => {
            let rss = rss as f64;
            if rss < 1024.0 * 1024.0 {
                format!("{:.1} KB", rss / 1024.0)
            } else if rss < 1024.0 * 1024.0 * 1024.0 {
                format!("{:.1} MB", rss / (1024.0 * 1024.0))
            } else {
                format!("{:.2} GB", rss / (1024.0 * 1024.0 * 1024.0))
            }
        }
        None => "N/A".to_string(),
    }
}

#[cfg(windows)]
fn current_rss() -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    unsafe {
        let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) != 0 {
            Some(pmc.WorkingSetSize as u64)
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
fn current_rss() -> Option<u64> {
    let content = std::fs::read_to_string("/proc/self/statm").ok()?;
    let pages: u64 = content.split_whitespace().nth(1)?.parse().ok()?;
    Some(pages * 4096)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_and_estimates_match_python() {
        let mut stats = ScanStats::default();
        assert_eq!(stats.progress_percent(), 0);
        assert_eq!(stats.estimated_remaining(), "Calculating...");

        stats.total_files = 4;
        stats.processed_files = 2;
        stats.start_time = now_secs() - 10.0;
        assert_eq!(stats.progress_percent(), 50);
        assert!(stats.estimated_remaining().ends_with("s remaining"));

        stats.total_files = 1000;
        stats.processed_files = 1000;
        assert_eq!(stats.progress_percent(), 100);
        assert_eq!(stats.estimated_remaining(), "0s remaining");
    }

    #[test]
    fn payload_exposes_expected_fields() {
        let mut stats = ScanStats::default();
        stats.total_files = 2;
        stats.processed_files = 1;
        stats.total_size = 2048;
        stats.processed_size = 1024;
        stats.file_types.insert(".py".to_string(), 1);
        let payload = StatsPayload::from_stats(&stats);
        let value = serde_json::to_value(&payload).unwrap();
        assert_eq!(value["total_files"], 2);
        assert_eq!(value["processed_files"], 1);
        assert_eq!(value["progress_percent"], 50);
        assert_eq!(value["file_types"][".py"], 1);
        assert!(value["memory_usage"].is_string());
        assert!(value["memory_usage"].as_str().unwrap() != "N/A");
    }
}
