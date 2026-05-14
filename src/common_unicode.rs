#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Utf8Status {
    Success,
    Incomplete,
    Invalid,
}

#[derive(Debug, Clone, Copy)]
pub struct Utf8ParseResult {
    pub codepoint: u32,
    pub bytes_consumed: usize,
    pub status: Utf8Status,
}

impl Utf8ParseResult {
    pub fn success(codepoint: u32, bytes: usize) -> Self {
        Self {
            codepoint,
            bytes_consumed: bytes,
            status: Utf8Status::Success,
        }
    }
    
    pub fn incomplete() -> Self {
        Self {
            codepoint: 0,
            bytes_consumed: 0,
            status: Utf8Status::Incomplete,
        }
    }
    
    pub fn invalid() -> Self {
        Self {
            codepoint: 0,
            bytes_consumed: 0,
            status: Utf8Status::Invalid,
        }
    }
}

pub fn utf8_sequence_length(first_byte: u8) -> usize {
    if first_byte & 0x80 == 0 {
        1
    } else if first_byte & 0xE0 == 0xC0 {
        2
    } else if first_byte & 0xF0 == 0xE0 {
        3
    } else if first_byte & 0xF8 == 0xF0 {
        4
    } else {
        0
    }
}

pub fn utf8_is_complete(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    
    let bytes = s.as_bytes();
    let last_byte = bytes[bytes.len() - 1];
    
    let expected_len = utf8_sequence_length(last_byte);
    if expected_len == 0 {
        return false;
    }
    
    bytes.len() >= expected_len
}

pub fn parse_utf8_codepoint(input: &str, offset: usize) -> Utf8ParseResult {
    let bytes = input.as_bytes();
    
    if offset >= bytes.len() {
        return Utf8ParseResult::incomplete();
    }
    
    let first = bytes[offset];
    let len = utf8_sequence_length(first);
    
    if len == 0 {
        return Utf8ParseResult::invalid();
    }
    
    if offset + len > bytes.len() {
        return Utf8ParseResult::incomplete();
    }
    
    let codepoint = match len {
        1 => first as u32,
        2 => (((first & 0x1F) as u32) << 6) | ((bytes[offset + 1] & 0x3F) as u32),
        3 => (((first & 0x0F) as u32) << 12) 
            | (((bytes[offset + 1] & 0x3F) as u32) << 6) 
            | ((bytes[offset + 2] & 0x3F) as u32),
        4 => (((first & 0x07) as u32) << 18) 
            | (((bytes[offset + 1] & 0x3F) as u32) << 12)
            | (((bytes[offset + 2] & 0x3F) as u32) << 6)
            | ((bytes[offset + 3] & 0x3F) as u32),
        _ => return Utf8ParseResult::invalid(),
    };
    
    Utf8ParseResult::success(codepoint, len)
}

pub fn unicode_cpts_to_utf8(cps: &[u32]) -> String {
    cps.iter().map(|&c| unicode_cpt_to_utf8(c)).collect()
}

pub fn unicode_cpt_to_utf8(cpt: u32) -> String {
    let mut result = Vec::new();
    
    if cpt <= 0x7F {
        result.push(cpt as u8);
    } else if cpt <= 0x7FF {
        result.push(((cpt >> 6) & 0x1F) as u8 | 0xC0);
        result.push((cpt & 0x3F) as u8 | 0x80);
    } else if cpt <= 0xFFFF {
        result.push(((cpt >> 12) & 0x0F) as u8 | 0xE0);
        result.push(((cpt >> 6) & 0x3F) as u8 | 0x80);
        result.push((cpt & 0x3F) as u8 | 0x80);
    } else if cpt <= 0x10FFFF {
        result.push(((cpt >> 18) & 0x07) as u8 | 0xF0);
        result.push(((cpt >> 12) & 0x3F) as u8 | 0x80);
        result.push(((cpt >> 6) & 0x3F) as u8 | 0x80);
        result.push((cpt & 0x3F) as u8 | 0x80);
    }
    
    String::from_utf8(result).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_utf8_sequence_length() {
        assert_eq!(utf8_sequence_length(b'a'), 1);
        assert_eq!(utf8_sequence_length(0xC0), 2);
        assert_eq!(utf8_sequence_length(0xE0), 3);
        assert_eq!(utf8_sequence_length(0xF0), 4);
        assert_eq!(utf8_sequence_length(0xFF), 0);
    }

    #[test]
    fn test_utf8_is_complete() {
        assert!(utf8_is_complete(""));
        assert!(utf8_is_complete("hello"));
        assert!(utf8_is_complete("abc"));
    }

    #[test]
    fn test_parse_utf8_codepoint() {
        let result = parse_utf8_codepoint("a", 0);
        assert_eq!(result.status, Utf8Status::Success);
        assert_eq!(result.codepoint, 97);
    }

    #[test]
    fn test_parse_utf8_codepoint_invalid() {
        let result = parse_utf8_codepoint("a", 100);
        assert_eq!(result.status, Utf8Status::Incomplete);
    }

    #[test]
    fn test_unicode_cpt_to_utf8() {
        assert_eq!(unicode_cpt_to_utf8(97), "a");
        assert_eq!(unicode_cpt_to_utf8(0x20AC), "€");
    }
}