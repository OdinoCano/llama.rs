use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Caps {
    pub supports_tools: bool,
    pub supports_tool_calls: bool,
    pub supports_system_role: bool,
    pub supports_parallel_tool_calls: bool,
    pub supports_preserve_reasoning: bool,
    pub supports_string_content: bool,
    pub supports_typed_content: bool,
    pub supports_object_arguments: bool,
}

impl Caps {
    pub fn new() -> Self {
        Self {
            supports_tools: true,
            supports_tool_calls: true,
            supports_system_role: true,
            supports_parallel_tool_calls: true,
            supports_preserve_reasoning: false,
            supports_string_content: true,
            supports_typed_content: false,
            supports_object_arguments: false,
        }
    }
    
    pub fn to_map(&self) -> HashMap<String, bool> {
        let mut map = HashMap::new();
        map.insert("supports_tools".to_string(), self.supports_tools);
        map.insert("supports_tool_calls".to_string(), self.supports_tool_calls);
        map.insert("supports_system_role".to_string(), self.supports_system_role);
        map.insert("supports_parallel_tool_calls".to_string(), self.supports_parallel_tool_calls);
        map.insert("supports_preserve_reasoning".to_string(), self.supports_preserve_reasoning);
        map.insert("supports_string_content".to_string(), self.supports_string_content);
        map.insert("supports_typed_content".to_string(), self.supports_typed_content);
        map.insert("supports_object_arguments".to_string(), self.supports_object_arguments);
        map
    }
    
    pub fn to_string(&self) -> String {
        format!("Caps(tools={}, tool_calls={}, system_role={})", 
            self.supports_tools, 
            self.supports_tool_calls,
            self.supports_system_role)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_caps_new() {
        let caps = Caps::new();
        assert!(caps.supports_tools);
        assert!(caps.supports_tool_calls);
        assert!(!caps.supports_preserve_reasoning);
    }

    #[test]
    fn test_caps_to_map() {
        let caps = Caps::new();
        let map = caps.to_map();
        assert_eq!(map.get("supports_tools"), Some(&true));
    }

    #[test]
    fn test_caps_to_string() {
        let caps = Caps::new();
        let s = caps.to_string();
        assert!(s.contains("Caps"));
    }
}