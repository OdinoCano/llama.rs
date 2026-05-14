#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonRegexMatchType {
    None,
    Partial,
    Full,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonStringRange {
    pub begin: usize,
    pub end: usize,
}

impl CommonStringRange {
    pub fn new(begin: usize, end: usize) -> Result<Self, String> {
        if begin > end {
            return Err("Invalid range".to_string());
        }
        Ok(Self { begin, end })
    }

    pub fn empty(&self) -> bool {
        self.begin == self.end
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommonRegexMatch {
    pub match_type: CommonRegexMatchType,
    pub groups: Vec<CommonStringRange>,
}

impl Default for CommonRegexMatch {
    fn default() -> Self {
        Self {
            match_type: CommonRegexMatchType::None,
            groups: Vec::new(),
        }
    }
}

#[allow(dead_code)]
pub struct CommonRegex {
    pattern: String,
    regex: regex::Regex,
}

impl CommonRegex {
    pub fn new(pattern: &str) -> Result<Self, regex::Error> {
        Ok(Self {
            pattern: pattern.to_string(),
            regex: regex::Regex::new(pattern)?,
        })
    }

    pub fn search(&self, input: &str, pos: usize, _as_match: bool) -> CommonRegexMatch {
        if pos >= input.len() {
            return CommonRegexMatch::default();
        }

        let remaining = &input[pos..];
        
        if let Some(m) = self.regex.find(remaining) {
            let full_match = m.range();
            
            if full_match.start == 0 && full_match.end == remaining.len() {
                let groups: Vec<CommonStringRange> = self.regex
                    .captures(remaining)
                    .map(|caps| {
                        caps.iter()
                            .filter_map(|m| m.map(|m| CommonStringRange {
                                begin: m.start(),
                                end: m.end(),
                            }))
                            .collect()
                    })
                    .unwrap_or_default();

                CommonRegexMatch {
                    match_type: CommonRegexMatchType::Full,
                    groups,
                }
            } else {
                CommonRegexMatch {
                    match_type: CommonRegexMatchType::Partial,
                    groups: vec![CommonStringRange {
                        begin: full_match.start,
                        end: full_match.end,
                    }],
                }
            }
        } else {
            CommonRegexMatch::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_range() {
        let range = CommonStringRange::new(0, 5).unwrap();
        assert!(!range.empty());
    }

    #[test]
    fn test_string_range_invalid() {
        assert!(CommonStringRange::new(5, 0).is_err());
    }

    #[test]
    fn test_regex_search_full() {
        let re = CommonRegex::new("hello").unwrap();
        let result = re.search("hello", 0, false);
        assert_eq!(result.match_type, CommonRegexMatchType::Full);
    }

    #[test]
    fn test_regex_search_partial() {
        let re = CommonRegex::new("world").unwrap();
        let result = re.search("hello world", 3, false);
        assert_eq!(result.match_type, CommonRegexMatchType::Partial);
    }

    #[test]
    fn test_regex_search_none() {
        let re = CommonRegex::new("hello").unwrap();
        let result = re.search("world", 0, false);
        assert_eq!(result.match_type, CommonRegexMatchType::None);
    }
}