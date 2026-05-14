#[derive(Debug, Clone)]
pub struct StringPart {
    pub is_input: bool,
    pub val: String,
}

impl StringPart {
    pub fn new(val: String, is_input: bool) -> Self {
        Self { is_input, val }
    }

    pub fn is_uppercase(&self) -> bool {
        self.val.chars().all(|c| !c.is_lowercase())
    }

    pub fn is_lowercase(&self) -> bool {
        self.val.chars().all(|c| !c.is_uppercase())
    }
}

#[derive(Debug, Clone, Default)]
pub struct JinjaString {
    parts: Vec<StringPart>,
}

impl JinjaString {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_str(s: &str) -> Self {
        Self {
            parts: vec![StringPart::new(s.to_string(), false)],
        }
    }

    pub fn from_user_input(s: &str) -> Self {
        Self {
            parts: vec![StringPart::new(s.to_string(), true)],
        }
    }

    pub fn from_int(v: i32) -> Self {
        Self {
            parts: vec![StringPart::new(v.to_string(), false)],
        }
    }

    pub fn from_float(v: f64) -> Self {
        Self {
            parts: vec![StringPart::new(v.to_string(), false)],
        }
    }

    pub fn mark_input(&mut self) {
        for part in &mut self.parts {
            part.is_input = true;
        }
    }

    pub fn str(&self) -> String {
        self.parts.iter().map(|p| p.val.clone()).collect()
    }

    pub fn is_input(&self) -> bool {
        self.parts.iter().all(|p| p.is_input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_part_uppercase() {
        let part = StringPart::new("HELLO".to_string(), false);
        assert!(part.is_uppercase());
    }

    #[test]
    fn test_string_part_lowercase() {
        let part = StringPart::new("hello".to_string(), false);
        assert!(part.is_lowercase());
    }

    #[test]
    fn test_jinja_string_from_str() {
        let s = JinjaString::from_str("hello");
        assert_eq!(s.str(), "hello");
    }

    #[test]
    fn test_jinja_string_from_user_input() {
        let s = JinjaString::from_user_input("hello");
        assert!(s.is_input());
    }

    #[test]
    fn test_jinja_string_mark_input() {
        let mut s = JinjaString::from_str("hello");
        s.mark_input();
        assert!(s.is_input());
    }

    #[test]
    fn test_jinja_string_from_int() {
        let s = JinjaString::from_int(42);
        assert_eq!(s.str(), "42");
    }
}