pub fn string_replace_all(s: &mut String, search: &str, replace: &str) {
    if search.is_empty() {
        return;
    }

    let mut result = String::new();
    let mut last_pos = 0;

    while let Some(pos) = s[last_pos..].find(search) {
        let absolute_pos = last_pos + pos;
        result.push_str(&s[last_pos..absolute_pos]);
        result.push_str(replace);
        last_pos = absolute_pos + search.len();
    }

    result.push_str(&s[last_pos..]);
    *s = result;
}

pub fn replace_in_string(s: String, search: &str, replace: &str) -> String {
    if search.is_empty() {
        return s;
    }
    s.replace(search, replace)
}

pub fn peak_source(source: &str, pos: usize, max_peak_chars: usize) -> String {
    if source.is_empty() {
        return "(no source available)".to_string();
    }

    let start = if pos >= max_peak_chars { pos - max_peak_chars } else { 0 };
    let end = std::cmp::min(pos + max_peak_chars, source.len());
    let substr = &source[start..end];
    let substr = substr.replace('\n', "↵");
    
    let output = format!("...{}...\n{}", substr, " ".repeat(pos - start + 3) + "^");
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_replace_all() {
        let mut s = "hello world world".to_string();
        string_replace_all(&mut s, "world", "rust");
        assert_eq!(s, "hello rust rust");
    }

    #[test]
    fn test_string_replace_all_empty_search() {
        let mut s = "hello".to_string();
        string_replace_all(&mut s, "", "x");
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_replace_in_string() {
        let result = replace_in_string("hello world".to_string(), "world", "rust");
        assert_eq!(result, "hello rust");
    }

    #[test]
    fn test_peak_source() {
        let result = peak_source("hello world", 5, 3);
        assert!(result.contains('^'));
    }

    #[test]
    fn test_peak_source_empty() {
        let result = peak_source("", 0, 10);
        assert_eq!(result, "(no source available)");
    }
}