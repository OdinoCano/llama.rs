pub const LOG_CLR_TO_EOL: &str = "\u{1b}[K\r";
pub const LOG_COL_DEFAULT: &str = "\u{1b}[0m";
pub const LOG_COL_BOLD: &str = "\u{1b}[1m";
pub const LOG_COL_RED: &str = "\u{1b}[31m";
pub const LOG_COL_GREEN: &str = "\u{1b}[32m";
pub const LOG_COL_YELLOW: &str = "\u{1b}[33m";
pub const LOG_COL_BLUE: &str = "\u{1b}[34m";
pub const LOG_COL_MAGENTA: &str = "\u{1b}[35m";
pub const LOG_COL_CYAN: &str = "\u{1b}[36m";
pub const LOG_COL_WHITE: &str = "\u{1b}[37m";

pub const LOG_LEVEL_DEBUG: i32 = 4;
pub const LOG_LEVEL_INFO: i32 = 3;
pub const LOG_LEVEL_WARN: i32 = 2;
pub const LOG_LEVEL_ERROR: i32 = 1;
pub const LOG_LEVEL_OUTPUT: i32 = 0;

pub const LOG_DEFAULT_DEBUG: i32 = LOG_LEVEL_DEBUG;
pub const LOG_DEFAULT_LLAMA: i32 = LOG_LEVEL_INFO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogColors {
    Auto = -1,
    Disabled = 0,
    Enabled = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Debug = 4,
    Info = 3,
    Warn = 2,
    Error = 1,
    Output = 0,
}

static VERBOSITY_THRESHOLD: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(LOG_DEFAULT_LLAMA);

pub fn common_log_get_verbosity_thold() -> i32 {
    VERBOSITY_THRESHOLD.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn common_log_set_verbosity_thold(verbosity: i32) {
    VERBOSITY_THRESHOLD.store(verbosity, std::sync::atomic::Ordering::Relaxed);
}

pub fn should_log(verbosity: i32) -> bool {
    verbosity <= common_log_get_verbosity_thold()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_constants() {
        assert_eq!(LOG_LEVEL_DEBUG, 4);
        assert_eq!(LOG_LEVEL_INFO, 3);
        assert_eq!(LOG_LEVEL_WARN, 2);
        assert_eq!(LOG_LEVEL_ERROR, 1);
        assert_eq!(LOG_LEVEL_OUTPUT, 0);
    }

    #[test]
    fn test_default_verbosity() {
        common_log_set_verbosity_thold(LOG_DEFAULT_LLAMA);
        assert_eq!(common_log_get_verbosity_thold(), LOG_DEFAULT_LLAMA);
    }

    #[test]
    fn test_should_log() {
        common_log_set_verbosity_thold(LOG_LEVEL_INFO);
        assert!(!should_log(LOG_LEVEL_DEBUG));
        assert!(should_log(LOG_LEVEL_INFO));
        assert!(should_log(LOG_LEVEL_WARN));
        assert!(should_log(LOG_LEVEL_ERROR));
    }

    #[test]
    fn test_log_colors() {
        assert_eq!(LogColors::Auto as i32, -1);
        assert_eq!(LogColors::Disabled as i32, 0);
        assert_eq!(LogColors::Enabled as i32, 1);
    }
}