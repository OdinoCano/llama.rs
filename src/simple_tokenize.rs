pub fn simple_tokenize(text: &str) -> Vec<String> {
    text.split_whitespace().map(|s| s.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokenize() {
        let result = simple_tokenize("hello world");
        assert_eq!(result, vec!["hello", "world"]);
    }

    #[test]
    fn test_simple_tokenize_empty() {
        let result = simple_tokenize("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_simple_tokenize_multiple_spaces() {
        let result = simple_tokenize("hello   world");
        assert_eq!(result, vec!["hello", "world"]);
    }
}