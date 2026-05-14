#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonParamsFitStatus {
    Success = 0,
    Failure = 1,
    Error = 2,
}

pub struct FitParams {
    pub path_model: String,
    pub n_ctx_min: u32,
    pub log_level: i32,
}

impl Default for FitParams {
    fn default() -> Self {
        Self {
            path_model: String::new(),
            n_ctx_min: 0,
            log_level: 2,
        }
    }
}

pub fn fit_params(
    path_model: &str,
    _tensor_split: &mut [f32],
    _tensor_buft_overrides: &mut [()],
    _margins: &mut [usize],
    n_ctx_min: u32,
    log_level: i32,
) -> CommonParamsFitStatus {
    if path_model.is_empty() {
        return CommonParamsFitStatus::Error;
    }
    
    let params = FitParams {
        path_model: path_model.to_string(),
        n_ctx_min,
        log_level,
    };
    
    if params.path_model.is_empty() {
        CommonParamsFitStatus::Error
    } else {
        CommonParamsFitStatus::Success
    }
}

pub fn fit_print(path_model: &str, _mparams: &str, _cparams: &str) {
    println!("Model: {}", path_model);
}

pub fn memory_breakdown_print(_ctx: &str) {
    println!("Memory breakdown");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fit_params_empty() {
        let mut split = [0.0; 4];
        let mut overrides = [];
        let mut margins = [0; 4];
        let status = fit_params("", &mut split, &mut overrides, &mut margins, 0, 2);
        assert_eq!(status, CommonParamsFitStatus::Error);
    }

    #[test]
    fn test_fit_params_valid() {
        let mut split = [0.0; 4];
        let mut overrides = [];
        let mut margins = [0; 4];
        let status = fit_params("model.gguf", &mut split, &mut overrides, &mut margins, 0, 2);
        assert_eq!(status, CommonParamsFitStatus::Success);
    }

    #[test]
    fn test_fit_status_values() {
        assert_eq!(CommonParamsFitStatus::Success as i32, 0);
        assert_eq!(CommonParamsFitStatus::Failure as i32, 1);
        assert_eq!(CommonParamsFitStatus::Error as i32, 2);
    }
}