use std::collections::HashMap;
use std::string::String;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn get_system_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn string_repeat(s: &str, count: usize) -> String {
    s.repeat(count)
}

pub fn string_join<T: ToString>(items: &[T], sep: &str) -> String {
    items.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(sep)
}

pub fn string_split(s: &str, sep: &str) -> Vec<String> {
    s.split(sep).map(|s| s.to_string()).collect()
}

pub fn split_lines(s: &str) -> Vec<String> {
    s.lines().map(|l| l.to_string()).collect()
}

pub fn trim(s: &str) -> String {
    s.trim().to_string()
}

pub fn replace_char(s: &str, from: char, to: char) -> String {
    s.replace(from, &to.to_string())
}

pub struct CommonLog {
    pub level: LogLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

impl CommonLog {
    pub fn new() -> Self {
        CommonLog {
            level: LogLevel::Info,
        }
    }

    pub fn log(&self, level: LogLevel, msg: &str) {
        if level as u8 >= self.level as u8 {
            let prefix = match level {
                LogLevel::Debug => "DEBUG",
                LogLevel::Info => "INFO",
                LogLevel::Warning => "WARN",
                LogLevel::Error => "ERROR",
            };
            eprintln!("[{}] {}", prefix, msg);
        }
    }

    pub fn debug(&self, msg: &str) {
        self.log(LogLevel::Debug, msg);
    }

    pub fn info(&self, msg: &str) {
        self.log(LogLevel::Info, msg);
    }

    pub fn warn(&self, msg: &str) {
        self.log(LogLevel::Warning, msg);
    }

    pub fn error(&self, msg: &str) {
        self.log(LogLevel::Error, msg);
    }
}

impl Default for CommonLog {
    fn default() -> Self {
        Self::new()
    }
}

pub fn get_env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

pub fn set_env(key: &str, value: &str) -> Result<(), std::env::VarError> {
    std::env::set_var(key, value);
    Ok(())
}

pub fn has_env(key: &str) -> bool {
    std::env::var(key).is_ok()
}

pub struct CommonParams {
    pub seed: i64,
    pub n_threads: usize,
    pub n_threads_batch: usize,
    pub cpu_threads: usize,
}

impl Default for CommonParams {
    fn default() -> Self {
        CommonParams {
            seed: -1,
            n_threads: 0,
            n_threads_batch: 0,
            cpu_threads: 0,
        }
    }
}

pub fn parse_sampling_params(params: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();
    for pair in params.split(',') {
        if let Some((k, v)) = pair.split_once('=') {
            result.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    result
}

pub fn common_timestamp() -> u64 {
    get_system_timestamp()
}

pub fn format_time(ms: u64) -> String {
    let secs = ms / 1000;
    let mins = secs / 60;
    let hours = mins / 60;
    if hours > 0 {
        format!("{}h {}m {}s", hours, mins % 60, secs % 60)
    } else if mins > 0 {
        format!("{}m {}s", mins, secs % 60)
    } else {
        format!("{}.{:03}s", secs, ms % 1000)
    }
}

pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

pub struct CommonProgress {
    pub current: u64,
    pub total: u64,
}

impl CommonProgress {
    pub fn new(total: u64) -> Self {
        CommonProgress { current: 0, total }
    }

    pub fn update(&mut self, current: u64) {
        self.current = current;
    }

    pub fn percent(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            (self.current as f64 / self.total as f64) * 100.0
        }
    }
}