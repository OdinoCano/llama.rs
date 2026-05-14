#[derive(Debug, Clone, Default)]
pub struct HfFile {
    pub path: String,
    pub url: String,
    pub local_path: String,
    pub final_path: String,
    pub oid: String,
    pub repo_id: String,
    pub size: usize,
}

impl HfFile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_path(mut self, path: String) -> Self {
        self.path = path;
        self
    }

    pub fn with_url(mut self, url: String) -> Self {
        self.url = url;
        self
    }

    pub fn with_repo(mut self, repo_id: String) -> Self {
        self.repo_id = repo_id;
        self
    }
}

pub type HfFiles = Vec<HfFile>;

pub fn get_repo_files(_repo_id: &str, _token: &str) -> HfFiles {
    Vec::new()
}

pub fn get_cached_files(_repo_id: &str) -> HfFiles {
    Vec::new()
}

pub fn finalize_file(_file: &HfFile) -> String {
    String::new()
}

pub fn migrate_old_cache_to_hf_cache(_token: &str, _offline: bool) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hf_file_new() {
        let file = HfFile::new();
        assert!(file.path.is_empty());
        assert!(file.repo_id.is_empty());
    }

    #[test]
    fn test_hf_file_builder() {
        let file = HfFile::new()
            .with_path("/path/to/file".to_string())
            .with_repo("model/repo".to_string());
        
        assert_eq!(file.path, "/path/to/file");
        assert_eq!(file.repo_id, "model/repo");
    }
}