#[derive(Debug, Clone, Default)]
pub struct CommonHealingMarker {
    pub marker: String,
    pub json_dump_marker: String,
}

impl CommonHealingMarker {
    pub fn new(marker: String) -> Self {
        Self {
            marker: marker.clone(),
            json_dump_marker: format!("\"{}\"", marker),
        }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.marker.is_empty()
    }
}

#[derive(Debug, Clone, Default)]
pub struct CommonJson {
    pub healing_marker: CommonHealingMarker,
}

impl CommonJson {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_healing_marker(mut self, marker: String) -> Self {
        self.healing_marker = CommonHealingMarker::new(marker);
        self
    }

    pub fn parse(input: &str, healing_marker: &str) -> Result<Self, String> {
        if input.trim().is_empty() {
            return Err("Empty input".to_string());
        }

        let mut json = CommonJson::new();
        
        if !healing_marker.is_empty() {
            json = json.with_healing_marker(healing_marker.to_string());
        }
        
        Ok(json)
    }

    pub fn parse_iter(input: &str, healing_marker: &str) -> Result<Self, String> {
        Self::parse(input, healing_marker)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_healing_marker_empty() {
        let marker = CommonHealingMarker::empty();
        assert!(marker.is_empty());
    }

    #[test]
    fn test_healing_marker_new() {
        let marker = CommonHealingMarker::new("foo".to_string());
        assert_eq!(marker.marker, "foo");
        assert_eq!(marker.json_dump_marker, "\"foo\"");
    }

    #[test]
    fn test_json_parse() {
        let json = CommonJson::parse("{\"key\": \"value\"}", "");
        assert!(json.is_ok());
    }

    #[test]
    fn test_json_parse_with_healing() {
        let json = CommonJson::parse("{", "foo");
        assert!(json.is_ok());
        assert!(!json.unwrap().healing_marker.is_empty());
    }
}