pub type CommonHeader = (String, String);
pub type CommonHeaderList = Vec<CommonHeader>;

#[derive(Debug, Clone, Default)]
pub struct CommonDownloadProgress {
    pub url: String,
    pub downloaded: usize,
    pub total: usize,
    pub cached: bool,
}

pub trait DownloadCallback: Send {
    fn on_start(&mut self, _progress: &CommonDownloadProgress) {}
    fn on_update(&mut self, _progress: &CommonDownloadProgress) {}
    fn on_done(&mut self, _progress: &CommonDownloadProgress, _ok: bool) {}
    fn is_cancelled(&self) -> bool { false }
}

#[derive(Debug, Clone, Default)]
pub struct CommonRemoteParams {
    pub headers: CommonHeaderList,
    pub timeout: i64,
    pub max_size: i64,
}

pub fn remote_get_content(_url: &str, _params: &CommonRemoteParams) -> (i64, Vec<u8>) {
    (0, Vec::new())
}

pub fn split_repo_tag(hf_repo_with_tag: &str) -> (String, String) {
    if let Some(pos) = hf_repo_with_tag.find(':') {
        let repo = hf_repo_with_tag[..pos].to_string();
        let tag = hf_repo_with_tag[pos+1..].to_string();
        (repo, tag)
    } else {
        (hf_repo_with_tag.to_string(), String::new())
    }
}

#[derive(Debug, Clone)]
pub struct CommonCachedModelInfo {
    pub repo: String,
    pub tag: String,
}

impl CommonCachedModelInfo {
    pub fn new(repo: String, tag: String) -> Self {
        Self { repo, tag }
    }

    pub fn to_string(&self) -> String {
        format!("{}:{}", self.repo, self.tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_repo_tag_with_tag() {
        let (repo, tag) = split_repo_tag("ggml-org/models:F16");
        assert_eq!(repo, "ggml-org/models");
        assert_eq!(tag, "F16");
    }

    #[test]
    fn test_split_repo_tag_without_tag() {
        let (repo, tag) = split_repo_tag("ggml-org/models");
        assert_eq!(repo, "ggml-org/models");
        assert!(tag.is_empty());
    }

    #[test]
    fn test_cached_model_info_to_string() {
        let info = CommonCachedModelInfo::new("repo".to_string(), "tag".to_string());
        assert_eq!(info.to_string(), "repo:tag");
    }
}