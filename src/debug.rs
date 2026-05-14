pub type GgmlType = u32;

pub const GGML_TYPE_F32: GgmlType = 0;
pub const GGML_TYPE_F16: GgmlType = 1;
pub const GGML_TYPE_Q4_0: GgmlType = 2;
pub const GGML_TYPE_Q4_1: GgmlType = 3;

pub fn debug_print_tensor(_data: &[u8], _type: GgmlType, _ne: &[i64], _nb: &[usize], _n: i64) {
}

#[derive(Debug, Default)]
pub struct BaseCallbackData {
    pub data: Vec<u8>,
    pub tensor_filters: Vec<regex::Regex>,
}

impl BaseCallbackData {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_filters(filter_patterns: &[String]) -> Result<Self, regex::Error> {
        let mut tensor_filters = Vec::new();
        for pattern in filter_patterns {
            let anchored = format!("^{}", pattern);
            tensor_filters.push(regex::Regex::new(&anchored)?);
        }
        Ok(Self { data: Vec::new(), tensor_filters })
    }
}

pub fn debug_cb_eval(_tensor: &str, _ask: bool, _user_data: &mut Option<String>) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_callback_data_new() {
        let data = BaseCallbackData::new();
        assert!(data.tensor_filters.is_empty());
    }

    #[test]
    fn test_base_callback_data_with_filters() {
        let data = BaseCallbackData::with_filters(&["test".to_string()]).unwrap();
        assert_eq!(data.tensor_filters.len(), 1);
    }

    #[test]
    fn test_ggml_type_constants() {
        assert_eq!(GGML_TYPE_F32, 0);
        assert_eq!(GGML_TYPE_F16, 1);
    }
}