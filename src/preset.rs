pub const COMMON_PRESET_DEFAULT_NAME: &str = "default";

#[derive(Debug, Clone, Default)]
pub struct CommonPresetContext;

#[derive(Debug, Clone, Default)]
pub struct CommonPreset {
    pub name: String,
    pub options: std::collections::HashMap<String, String>,
}

impl CommonPreset {
    pub fn new(name: String) -> Self {
        Self {
            name,
            options: std::collections::HashMap::new(),
        }
    }

    pub fn to_args(&self, _bin_path: &str) -> Vec<String> {
        let mut args = Vec::new();
        for (key, value) in &self.options {
            args.push(key.clone());
            args.push(value.clone());
        }
        args
    }

    pub fn to_ini(&self) -> String {
        let mut ini = format!("[preset]\nname = {}\n\n", self.name);
        for (key, value) in &self.options {
            ini.push_str(&format!("{} = {}\n", key, value));
        }
        ini
    }

    pub fn set_option(&mut self, _ctx: &CommonPresetContext, env: &str, value: String) {
        self.options.insert(env.to_string(), value);
    }

    pub fn unset_option(&mut self, env: &str) {
        self.options.remove(env);
    }

    pub fn get_option(&self, env: &str) -> Option<&String> {
        self.options.get(env)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preset_new() {
        let preset = CommonPreset::new("test".to_string());
        assert_eq!(preset.name, "test");
    }

    #[test]
    fn test_preset_to_args() {
        let mut preset = CommonPreset::new("test".to_string());
        preset.set_option(&CommonPresetContext, "model", "llama".to_string());
        let args = preset.to_args("");
        assert!(args.contains(&"model".to_string()));
        assert!(args.contains(&"llama".to_string()));
    }

    #[test]
    fn test_preset_to_ini() {
        let preset = CommonPreset::new("test".to_string());
        let ini = preset.to_ini();
        assert!(ini.contains("[preset]"));
        assert!(ini.contains("name = test"));
    }

    #[test]
    fn test_preset_get_option() {
        let mut preset = CommonPreset::new("test".to_string());
        preset.set_option(&CommonPresetContext, "model", "llama".to_string());
        assert_eq!(preset.get_option("model"), Some(&"llama".to_string()));
        assert_eq!(preset.get_option("nonexistent"), None);
    }
}