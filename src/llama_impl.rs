#[repr(i32)]
#[derive(Debug, Clone, Copy)]
pub enum LogLevel {
    None = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
    Debug = 4,
    Cont = 5,
}

pub fn llama_log_callback_default(_level: LogLevel, text: &str, _user_data: usize) {
    eprint!("{}", text);
}

pub fn replace_all(s: &mut String, search: &str, replace: &str) {
    *s = s.replace(search, replace).to_string();
}

pub fn format_tensor_shape(ne: &[i64]) -> String {
    if ne.is_empty() {
        return "[]".to_string();
    }
    let dims: Vec<String> = ne.iter().map(|x| x.to_string()).collect();
    format!("[{}]", dims.join(", "))
}

#[derive(Debug, Clone)]
pub struct BufferView<T> {
    pub data: *mut T,
    pub size: usize,
}

impl<T> BufferView<T> {
    pub fn has_data(&self) -> bool {
        !self.data.is_null() && self.size > 0
    }
}

pub struct TimeMeas {
    t_start_us: i64,
    t_acc: *mut i64,
}

impl TimeMeas {
    pub fn new(t_acc: &mut i64, disable: bool) -> Self {
        let t_start_us = if disable { 0 } else { current_time_us() };
        Self {
            t_start_us,
            t_acc: t_acc as *mut i64,
        }
    }
}

impl Drop for TimeMeas {
    fn drop(&mut self) {
        if self.t_start_us != 0 && !self.t_acc.is_null() {
            unsafe {
                let elapsed = current_time_us() - self.t_start_us;
                *self.t_acc += elapsed;
            }
        }
    }
}

fn current_time_us() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_micros() as i64
}

#[derive(Default)]
pub struct NoInit<T: Default> {
    pub value: T,
}

pub const TENSOR_NAME_FATTN: &str = "__fattn__";
pub const TENSOR_NAME_FGDN_AR: &str = "__fgdn_ar__";
pub const TENSOR_NAME_FGDN_CH: &str = "__fgdn_ch__";

pub fn format_message(fmt_str: &str) -> String {
    fmt_str.to_string()
}

pub fn gguf_kv_to_str(_ctx_gguf: usize, _i: i32) -> String {
    String::new()
}

pub fn llama_format_tensor_shape_str(ne: &[i64]) -> String {
    format_tensor_shape(ne)
}