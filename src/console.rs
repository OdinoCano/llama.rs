#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayType {
    Reset = 0,
    Info,
    Prompt,
    Reasoning,
    UserInput,
    Error,
}

pub struct Console;

impl Console {
    pub fn init(_use_simple_io: bool, _use_advanced_display: bool) {
    }

    pub fn cleanup() {
    }

    pub fn set_display(_display: DisplayType) {
    }

    pub fn readline(_line: &mut String, _multiline_input: bool) -> bool {
        false
    }

    pub fn log(_fmt: &str, _args: std::fmt::Arguments<'_>) {
    }

    pub fn error(_fmt: &str, _args: std::fmt::Arguments<'_>) {
    }

    pub fn flush() {
    }
}

pub mod spinner {
    pub fn start() {}
    pub fn stop() {}
}