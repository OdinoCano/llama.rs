pub fn trim_whitespace(s: &str) -> String {
    s.trim().to_string()
}

pub fn trim_leading_whitespace(s: &str) -> String {
    s.trim_start().to_string()
}

pub fn trim_trailing_whitespace(s: &str) -> String {
    s.trim_end().to_string()
}

pub fn trim_trailing_newlines(s: &str) -> String {
    s.trim_end_matches(|c| c == '\n' || c == '\r').to_string()
}

#[derive(Debug, Clone)]
pub struct DiffSplit {
    pub prefix: String,
    pub suffix: String,
    pub left: String,
    pub right: String,
}

pub fn calculate_diff_split(left: &str, right: &str) -> DiffSplit {
    let common_prefix = common_prefix(left, right);
    let common_suffix = common_suffix(left, right);
    
    let prefix_end = common_prefix.len();
    let suffix_start = left.len() - common_suffix.len();
    
    let prefix = left[..prefix_end].to_string();
    let suffix = common_suffix.to_string();
    let left_part = left[prefix_end..suffix_start].to_string();
    let right_offset = right.len() - common_suffix.len();
    let right_part = right[common_prefix.len()..right_offset].to_string();
    
    DiffSplit {
        prefix,
        suffix,
        left: left_part,
        right: right_part,
    }
}

fn common_prefix(s1: &str, s2: &str) -> String {
    s1.chars()
        .zip(s2.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c)
        .collect()
}

fn common_suffix(s1: &str, s2: &str) -> String {
    s1.chars()
        .rev()
        .zip(s2.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c)
        .collect::<String>()
        .chars()
        .rev()
        .collect()
}

pub fn until_common_prefix(full: &str, left: &str, right: &str) -> String {
    let common = common_prefix(left, right);
    if common.is_empty() {
        return String::new();
    }
    if let Some(pos) = full.find(&common) {
        full[..pos].to_string()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trim_whitespace() {
        assert_eq!(trim_whitespace("  hello  "), "hello");
    }

    #[test]
    fn test_trim_leading() {
        assert_eq!(trim_leading_whitespace("  hello"), "hello");
    }

    #[test]
    fn test_trim_trailing() {
        assert_eq!(trim_trailing_whitespace("hello  "), "hello");
    }

    #[test]
    fn test_trim_trailing_newlines() {
        assert_eq!(trim_trailing_newlines("hello\n\n"), "hello");
    }

    #[test]
    fn test_diff_split() {
        let result = calculate_diff_split("hello world", "hello rust");
        assert_eq!(result.prefix, "hello ");
        assert_eq!(result.left, "world");
        assert_eq!(result.right, "rust");
    }

    #[test]
    fn test_until_common_prefix() {
        let result = until_common_prefix("really want a FUNCTION call", "FUNCTION alpha", "FUNCTION beta");
        assert_eq!(result, "really want a ");
    }
}