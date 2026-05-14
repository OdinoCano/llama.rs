use std::collections::HashMap;
use crate::unicode_data::{
    UNICODE_RANGES_FLAGS, UNICODE_SET_WHITESPACE,
    UNICODE_MAP_LOWERCASE, UNICODE_MAP_UPPERCASE,
    UNICODE_RANGES_NFD,
};

// ── flag constants ────────────────────────────────────────────────────────────

pub const UNDEFINED: u16    = 0x0001;
pub const NUMBER: u16       = 0x0002;
pub const LETTER: u16       = 0x0004;
pub const SEPARATOR: u16    = 0x0008;
pub const ACCENT_MARK: u16  = 0x0010;
pub const PUNCTUATION: u16  = 0x0020;
pub const SYMBOL: u16       = 0x0040;
pub const CONTROL: u16      = 0x0080;
pub const MASK_CATEGORIES: u16 = 0x00FF;
pub const WHITESPACE: u16   = 0x0100;
pub const LOWERCASE: u16    = 0x0200;
pub const UPPERCASE: u16    = 0x0400;
pub const NFD: u16          = 0x0800;

pub const MAX_CODEPOINTS: usize = 0x110000;

// ── RangeNfd ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy)]
pub struct RangeNfd {
    pub first: u32,
    pub last:  u32,
    pub nfd:   u32,
}

// ── UnicodeCptFlags ───────────────────────────────────────────────────────────

#[derive(Clone, Copy, Default)]
pub struct UnicodeCptFlags {
    pub is_undefined:   bool,
    pub is_number:      bool,
    pub is_letter:      bool,
    pub is_separator:   bool,
    pub is_accent_mark: bool,
    pub is_punctuation: bool,
    pub is_symbol:      bool,
    pub is_control:     bool,
    pub is_whitespace:  bool,
    pub is_lowercase:   bool,
    pub is_uppercase:   bool,
    pub is_nfd:         bool,
}

impl UnicodeCptFlags {
    pub const UNDEFINED_FLAG: UnicodeCptFlags = UnicodeCptFlags {
        is_undefined:   true,
        is_number:      false,
        is_letter:      false,
        is_separator:   false,
        is_accent_mark: false,
        is_punctuation: false,
        is_symbol:      false,
        is_control:     false,
        is_whitespace:  false,
        is_lowercase:   false,
        is_uppercase:   false,
        is_nfd:         false,
    };

    pub fn new(flags: u16) -> Self {
        Self {
            is_undefined:   (flags & UNDEFINED)    != 0,
            is_number:      (flags & NUMBER)        != 0,
            is_letter:      (flags & LETTER)        != 0,
            is_separator:   (flags & SEPARATOR)     != 0,
            is_accent_mark: (flags & ACCENT_MARK)   != 0,
            is_punctuation: (flags & PUNCTUATION)   != 0,
            is_symbol:      (flags & SYMBOL)        != 0,
            is_control:     (flags & CONTROL)       != 0,
            is_whitespace:  (flags & WHITESPACE)    != 0,
            is_lowercase:   (flags & LOWERCASE)     != 0,
            is_uppercase:   (flags & UPPERCASE)     != 0,
            is_nfd:         (flags & NFD)           != 0,
        }
    }

    pub fn as_u16(&self) -> u16 {
        let mut f = 0u16;
        if self.is_undefined   { f |= UNDEFINED;    }
        if self.is_number      { f |= NUMBER;        }
        if self.is_letter      { f |= LETTER;        }
        if self.is_separator   { f |= SEPARATOR;     }
        if self.is_accent_mark { f |= ACCENT_MARK;   }
        if self.is_punctuation { f |= PUNCTUATION;   }
        if self.is_symbol      { f |= SYMBOL;        }
        if self.is_control     { f |= CONTROL;       }
        if self.is_whitespace  { f |= WHITESPACE;    }
        if self.is_lowercase   { f |= LOWERCASE;     }
        if self.is_uppercase   { f |= UPPERCASE;     }
        if self.is_nfd         { f |= NFD;           }
        f
    }

    pub fn as_uint(&self) -> u16 { self.as_u16() }

    pub fn category_flag(&self) -> u16 {
        self.as_u16() & MASK_CATEGORIES
    }
}

// ── UTF-8 primitives ──────────────────────────────────────────────────────────

pub fn unicode_len_utf8(src: u8) -> usize {
    let lookup = [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 4];
    lookup[(src >> 4) as usize]
}

#[derive(Debug)]
pub struct UnicodeError;

pub fn unicode_cpt_to_utf8(cpt: u32) -> String {
    let mut v = Vec::new();
    if cpt <= 0x7f {
        v.push(cpt as u8);
    } else if cpt <= 0x7ff {
        v.push(((cpt >> 6) & 0x1f) as u8 | 0xc0);
        v.push((cpt & 0x3f) as u8 | 0x80);
    } else if cpt <= 0xffff {
        v.push(((cpt >> 12) & 0x0f) as u8 | 0xe0);
        v.push(((cpt >> 6)  & 0x3f) as u8 | 0x80);
        v.push((cpt & 0x3f) as u8 | 0x80);
    } else if cpt <= 0x10ffff {
        v.push(((cpt >> 18) & 0x07) as u8 | 0xf0);
        v.push(((cpt >> 12) & 0x3f) as u8 | 0x80);
        v.push(((cpt >> 6)  & 0x3f) as u8 | 0x80);
        v.push((cpt & 0x3f) as u8 | 0x80);
    }
    String::from_utf8(v).unwrap_or_default()
}

pub fn unicode_cpt_from_utf8(utf8: &str, offset: &mut usize) -> Result<u32, UnicodeError> {
    let b = utf8.as_bytes();
    if *offset >= b.len() { return Err(UnicodeError); }
    if b[*offset] & 0x80 == 0 {
        let r = b[*offset] as u32; *offset += 1; return Ok(r);
    }
    if b[*offset] & 0x40 == 0 { return Err(UnicodeError); }
    if b[*offset] & 0x20 == 0 {
        if *offset + 1 >= b.len() || (b[*offset+1] & 0xc0) != 0x80 { return Err(UnicodeError); }
        let r = (((b[*offset] & 0x1f) as u32) << 6) | ((b[*offset+1] & 0x3f) as u32);
        *offset += 2; return Ok(r);
    }
    if b[*offset] & 0x10 == 0 {
        if *offset + 2 >= b.len() || (b[*offset+1] & 0xc0) != 0x80 || (b[*offset+2] & 0xc0) != 0x80 {
            return Err(UnicodeError);
        }
        let r = (((b[*offset] & 0x0f) as u32) << 12)
              | (((b[*offset+1] & 0x3f) as u32) << 6)
              | ((b[*offset+2] & 0x3f) as u32);
        *offset += 3; return Ok(r);
    }
    if b[*offset] & 0x08 == 0 {
        if *offset + 3 >= b.len()
            || (b[*offset+1] & 0xc0) != 0x80
            || (b[*offset+2] & 0xc0) != 0x80
            || (b[*offset+3] & 0xc0) != 0x80
        {
            return Err(UnicodeError);
        }
        let r = (((b[*offset] & 0x07) as u32) << 18)
              | (((b[*offset+1] & 0x3f) as u32) << 12)
              | (((b[*offset+2] & 0x3f) as u32) << 6)
              | ((b[*offset+3] & 0x3f) as u32);
        *offset += 4; return Ok(r);
    }
    Err(UnicodeError)
}

pub fn unicode_cpts_from_utf8(utf8: &str) -> Vec<u32> {
    let mut result = Vec::with_capacity(utf8.len());
    let mut offset = 0;
    while offset < utf8.len() {
        match unicode_cpt_from_utf8(utf8, &mut offset) {
            Ok(c)  => result.push(c),
            Err(_) => { offset += 1; result.push(0xFFFD); }
        }
    }
    result
}

pub fn unicode_cpts_to_utf8(cpts: &[u32]) -> String {
    cpts.iter().map(|&c| unicode_cpt_to_utf8(c)).collect()
}

// ── codepoint flags array (built once, lazily) ────────────────────────────────

fn unicode_cpt_flags_array() -> Vec<UnicodeCptFlags> {
    let mut arr = vec![UnicodeCptFlags::new(UNDEFINED); MAX_CODEPOINTS];

    // fill ranges
    let ranges = UNICODE_RANGES_FLAGS;
    debug_assert!(ranges[0].0 == 0);
    debug_assert!(ranges[ranges.len()-1].0 == MAX_CODEPOINTS as u32);
    for i in 1..ranges.len() {
        let (start, flags) = ranges[i-1];
        let (end,   _)     = ranges[i];
        for cpt in start..end {
            arr[cpt as usize] = UnicodeCptFlags::new(flags);
        }
    }

    for &cpt in UNICODE_SET_WHITESPACE {
        arr[cpt as usize].is_whitespace = true;
    }
    for &(_, lower) in UNICODE_MAP_LOWERCASE {
        arr[lower as usize].is_lowercase = true;
    }
    for &(_, upper) in UNICODE_MAP_UPPERCASE {
        arr[upper as usize].is_uppercase = true;
    }
    for r in UNICODE_RANGES_NFD {
        arr[r.nfd as usize].is_nfd = true;
    }

    arr
}

// Use std::sync::OnceLock for lazy static (stable since Rust 1.70)
use std::sync::OnceLock;
static CPT_FLAGS: OnceLock<Vec<UnicodeCptFlags>> = OnceLock::new();

fn cpt_flags_table() -> &'static Vec<UnicodeCptFlags> {
    CPT_FLAGS.get_or_init(unicode_cpt_flags_array)
}

pub fn unicode_cpt_flags_from_cpt(cpt: u32) -> UnicodeCptFlags {
    let table = cpt_flags_table();
    if (cpt as usize) < table.len() {
        table[cpt as usize]
    } else {
        UnicodeCptFlags::new(UNDEFINED)
    }
}

pub fn unicode_cpt_flags_from_utf8(utf8: &str) -> UnicodeCptFlags {
    if utf8.is_empty() {
        return UnicodeCptFlags::new(UNDEFINED);
    }
    let mut offset = 0;
    match unicode_cpt_from_utf8(utf8, &mut offset) {
        Ok(cpt) => unicode_cpt_flags_from_cpt(cpt),
        Err(_)  => UnicodeCptFlags::new(UNDEFINED),
    }
}

// ── NFD normalization ─────────────────────────────────────────────────────────

pub fn unicode_cpts_normalize_nfd(cpts: &[u32]) -> Vec<u32> {
    cpts.iter().map(|&cpt| {
        // binary search: find last range whose first <= cpt
        let idx = UNICODE_RANGES_NFD.partition_point(|r| r.first <= cpt);
        if idx == 0 { return cpt; }
        let r = &UNICODE_RANGES_NFD[idx - 1];
        if r.first <= cpt && cpt <= r.last { r.nfd } else { cpt }
    }).collect()
}

// ── byte ↔ UTF-8 maps ─────────────────────────────────────────────────────────

fn unicode_byte_to_utf8_map() -> HashMap<u8, String> {
    let mut map = HashMap::new();
    for ch in 0x21u32..=0x7E { map.insert(ch as u8, unicode_cpt_to_utf8(ch)); }
    for ch in 0xA1u32..=0xAC { map.insert(ch as u8, unicode_cpt_to_utf8(ch)); }
    for ch in 0xAEu32..=0xFF { map.insert(ch as u8, unicode_cpt_to_utf8(ch)); }
    let mut n = 0u32;
    for ch in 0u8..=255 {
        if !map.contains_key(&ch) {
            map.insert(ch, unicode_cpt_to_utf8(256 + n));
            n += 1;
        }
    }
    map
}

fn unicode_utf8_to_byte_map() -> HashMap<String, u8> {
    let mut map = HashMap::new();
    for ch in 0x21u32..=0x7E { map.insert(unicode_cpt_to_utf8(ch), ch as u8); }
    for ch in 0xA1u32..=0xAC { map.insert(unicode_cpt_to_utf8(ch), ch as u8); }
    for ch in 0xAEu32..=0xFF { map.insert(unicode_cpt_to_utf8(ch), ch as u8); }
    let mut n = 0u32;
    for ch in 0u8..=255 {
        let s = unicode_cpt_to_utf8(ch as u32);
        if !map.contains_key(&s) {
            map.insert(unicode_cpt_to_utf8(256 + n), ch);
            n += 1;
        }
    }
    map
}

static BYTE_TO_UTF8: OnceLock<HashMap<u8, String>>   = OnceLock::new();
static UTF8_TO_BYTE: OnceLock<HashMap<String, u8>>   = OnceLock::new();

pub fn unicode_byte_to_utf8(byte: u8) -> &'static str {
    BYTE_TO_UTF8
        .get_or_init(unicode_byte_to_utf8_map)
        .get(&byte)
        .map(|s| s.as_str())
        .unwrap_or_default()
}

pub fn unicode_utf8_to_byte(utf8: &str) -> Option<u8> {
    UTF8_TO_BYTE
        .get_or_init(unicode_utf8_to_byte_map)
        .get(utf8)
        .copied()
}

// ── case conversion ───────────────────────────────────────────────────────────

pub fn unicode_tolower(cpt: u32) -> u32 {
    match UNICODE_MAP_LOWERCASE.binary_search_by_key(&cpt, |&(k, _)| k) {
        Ok(idx) => UNICODE_MAP_LOWERCASE[idx].1,
        Err(_)  => cpt,
    }
}

pub fn unicode_toupper(cpt: u32) -> u32 {
    match UNICODE_MAP_UPPERCASE.binary_search_by_key(&cpt, |&(k, _)| k) {
        Ok(idx) => UNICODE_MAP_UPPERCASE[idx].1,
        Err(_)  => cpt,
    }
}

// ── Han detection ─────────────────────────────────────────────────────────────

pub fn unicode_cpt_is_han(cpt: u32) -> bool {
    matches!(cpt,
        0x4E00..=0x9FFF  |
        0x3400..=0x4DBF  |
        0x20000..=0x2A6DF |
        0x2A700..=0x2B73F |
        0x2B740..=0x2B81F |
        0x2B820..=0x2CEAF |
        0x2CEB0..=0x2EBEF |
        0xF900..=0xFAFF  |
        0x2F800..=0x2FA1F
    )
}

// ── byte-encoding ─────────────────────────────────────────────────────────────

fn unicode_byte_encoding_process(words: &[String]) -> Vec<String> {
    words.iter().map(|word| {
        let cpts = unicode_cpts_from_utf8(word);
        let text_utf: String = cpts.iter().map(|&c| unicode_cpt_to_utf8(c)).collect();
        text_utf.bytes().map(|b| unicode_byte_to_utf8(b).to_owned()).collect()
    }).collect()
}

// ── custom regex split implementations ───────────────────────────────────────

// GPT2: 's|'t|'re|'ve|'m|'ll|'d| ?\p{L}+| ?\p{N}+| ?[^\s\p{L}\p{N}]+|\s+(?!\S)|\s+
fn unicode_regex_split_custom_gpt2(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());
    let out_of_range: u32 = 0xFFFFFFFF;

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let get_cpt = |pos: usize| -> u32 {
            if pos >= offset_ini && pos < offset_end { cpts[pos] } else { out_of_range }
        };
        let get_flags = |pos: usize| -> UnicodeCptFlags {
            if pos >= offset_ini && pos < offset_end {
                unicode_cpt_flags_from_cpt(cpts[pos])
            } else {
                UnicodeCptFlags::default()
            }
        };

        let mut prev_end = offset_ini;
        let add_token = |end: usize, bpe: &mut Vec<usize>, prev: &mut usize| {
            let len = end - *prev;
            if len > 0 { bpe.push(len); }
            *prev = end;
        };

        let mut pos = offset_ini;
        while pos < offset_end {
            let cpt = get_cpt(pos);
            let flags = get_flags(pos);

            // 's|'t|'re|'ve|'m|'ll|'d
            if cpt == b'\'' as u32 && pos + 1 < offset_end {
                let next = get_cpt(pos + 1);
                if next == b's' as u32 || next == b't' as u32
                    || next == b'm' as u32 || next == b'd' as u32
                {
                    add_token(pos + 2, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                }
                if pos + 2 < offset_end {
                    let nn = get_cpt(pos + 2);
                    if (next == b'r' as u32 && nn == b'e' as u32)
                        || (next == b'v' as u32 && nn == b'e' as u32)
                        || (next == b'l' as u32 && nn == b'l' as u32)
                    {
                        add_token(pos + 3, &mut bpe_offsets, &mut prev_end);
                        pos = prev_end; continue;
                    }
                }
            }

            let flags2 = if cpt == b' ' as u32 { get_flags(pos + 1) } else { flags };

            if flags2.is_letter {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while f2.is_letter { f2 = get_flags({ pos += 1; pos }); }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if flags2.is_number {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while f2.is_number { f2 = get_flags({ pos += 1; pos }); }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if !(flags2.is_whitespace | flags2.is_letter | flags2.is_number) && flags2.as_uint() != 0 {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while !(f2.is_whitespace | f2.is_letter | f2.is_number) && f2.as_uint() != 0 {
                    f2 = get_flags({ pos += 1; pos });
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let mut num_ws = 0usize;
            while get_flags(pos + num_ws).is_whitespace { num_ws += 1; }

            if num_ws > 1 && get_cpt(pos + num_ws) != out_of_range {
                pos += num_ws - 1;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 0 {
                pos += num_ws;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            pos += 1;
            add_token(pos, &mut bpe_offsets, &mut prev_end);
            pos = prev_end;
        }
    }
    bpe_offsets
}

// LLAMA3: (?i:'s|...) | [^\r\n\p{L}\p{N}]?\p{L}+ | \p{N}{1,3} | ...
fn unicode_regex_split_custom_llama3(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());
    let out_of_range: u32 = 0xFFFFFFFF;

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let get_cpt = |pos: usize| -> u32 {
            if pos >= offset_ini && pos < offset_end { cpts[pos] } else { out_of_range }
        };
        let get_flags = |pos: usize| -> UnicodeCptFlags {
            if pos >= offset_ini && pos < offset_end {
                unicode_cpt_flags_from_cpt(cpts[pos])
            } else {
                UnicodeCptFlags::default()
            }
        };

        let mut prev_end = offset_ini;
        let add_token = |end: usize, bpe: &mut Vec<usize>, prev: &mut usize| {
            let len = end - *prev;
            if len > 0 { bpe.push(len); }
            *prev = end;
        };

        let mut pos = offset_ini;
        while pos < offset_end {
            let cpt = get_cpt(pos);
            let flags = get_flags(pos);

            // (?i:'s|'t|'re|'ve|'m|'ll|'d)
            if cpt == b'\'' as u32 && pos + 1 < offset_end {
                let next = unicode_tolower(get_cpt(pos + 1));
                if next == b's' as u32 || next == b't' as u32
                    || next == b'm' as u32 || next == b'd' as u32
                {
                    add_token(pos + 2, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                }
                if pos + 2 < offset_end {
                    let nn = unicode_tolower(get_cpt(pos + 2));
                    if (next == b'r' as u32 && nn == b'e' as u32)
                        || (next == b'v' as u32 && nn == b'e' as u32)
                        || (next == b'l' as u32 && nn == b'l' as u32)
                    {
                        add_token(pos + 3, &mut bpe_offsets, &mut prev_end);
                        pos = prev_end; continue;
                    }
                }
            }

            // [^\r\n\p{L}\p{N}]?\p{L}+
            if !(cpt == b'\r' as u32 || cpt == b'\n' as u32 || flags.is_number) {
                if flags.is_letter || get_flags(pos + 1).is_letter {
                    pos += 1;
                    while get_flags(pos).is_letter { pos += 1; }
                    add_token(pos, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                }
            }

            // \p{N}{1,3}
            if flags.is_number {
                let ini = pos;
                while get_flags(pos).is_number {
                    pos += 1;
                    if pos - ini >= 3 {
                        add_token(pos, &mut bpe_offsets, &mut prev_end);
                        let ini2 = pos;
                        // continue counting in groups
                        while get_flags(pos).is_number {
                            pos += 1;
                            if pos - ini2 >= 3 {
                                add_token(pos, &mut bpe_offsets, &mut prev_end);
                                break;
                            }
                        }
                        break;
                    }
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let flags2 = if cpt == b' ' as u32 { get_flags(pos + 1) } else { flags };
            if !(flags2.is_whitespace | flags2.is_letter | flags2.is_number) && flags.as_uint() != 0 {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while !(f2.is_whitespace | f2.is_letter | f2.is_number) && f2.as_uint() != 0 {
                    f2 = get_flags({ pos += 1; pos });
                }
                let mut cpt2 = get_cpt(pos);
                while cpt2 == b'\r' as u32 || cpt2 == b'\n' as u32 {
                    pos += 1; cpt2 = get_cpt(pos);
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let mut num_ws = 0usize;
            let mut last_rn = 0usize;
            loop {
                let f = get_flags(pos + num_ws);
                if !f.is_whitespace { break; }
                let c2 = get_cpt(pos + num_ws);
                if c2 == b'\r' as u32 || c2 == b'\n' as u32 {
                    last_rn = pos + num_ws + 1;
                }
                num_ws += 1;
            }

            if last_rn > 0 {
                pos = last_rn;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 1 && get_cpt(pos + num_ws) != out_of_range {
                pos += num_ws - 1;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 0 {
                pos += num_ws;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            pos += 1;
            add_token(pos, &mut bpe_offsets, &mut prev_end);
            pos = prev_end;
        }
    }
    bpe_offsets
}

// Qwen2: same as llama3 but \p{N} (single digit) instead of \p{N}{1,3}
fn unicode_regex_split_custom_qwen2(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());
    let out_of_range: u32 = 0xFFFFFFFF;

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let get_cpt = |pos: usize| -> u32 {
            if pos >= offset_ini && pos < offset_end { cpts[pos] } else { out_of_range }
        };
        let get_flags = |pos: usize| -> UnicodeCptFlags {
            if pos >= offset_ini && pos < offset_end {
                unicode_cpt_flags_from_cpt(cpts[pos])
            } else {
                UnicodeCptFlags::default()
            }
        };

        let mut prev_end = offset_ini;
        let add_token = |end: usize, bpe: &mut Vec<usize>, prev: &mut usize| {
            let len = end - *prev;
            if len > 0 { bpe.push(len); }
            *prev = end;
        };

        let mut pos = offset_ini;
        while pos < offset_end {
            let cpt = get_cpt(pos);
            let flags = get_flags(pos);

            if cpt == b'\'' as u32 && pos + 1 < offset_end {
                let next = unicode_tolower(get_cpt(pos + 1));
                if next == b's' as u32 || next == b't' as u32
                    || next == b'm' as u32 || next == b'd' as u32
                {
                    add_token(pos + 2, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                }
                if pos + 2 < offset_end {
                    let nn = unicode_tolower(get_cpt(pos + 2));
                    if (next == b'r' as u32 && nn == b'e' as u32)
                        || (next == b'v' as u32 && nn == b'e' as u32)
                        || (next == b'l' as u32 && nn == b'l' as u32)
                    {
                        add_token(pos + 3, &mut bpe_offsets, &mut prev_end);
                        pos = prev_end; continue;
                    }
                }
            }

            if !(cpt == b'\r' as u32 || cpt == b'\n' as u32 || flags.is_number) {
                if flags.is_letter || get_flags(pos + 1).is_letter {
                    pos += 1;
                    while get_flags(pos).is_letter { pos += 1; }
                    add_token(pos, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                }
            }

            // single digit
            if flags.is_number {
                pos += 1;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let flags2 = if cpt == b' ' as u32 { get_flags(pos + 1) } else { flags };
            if !(flags2.is_whitespace | flags2.is_letter | flags2.is_number) && flags.as_uint() != 0 {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while !(f2.is_whitespace | f2.is_letter | f2.is_number) && f2.as_uint() != 0 {
                    f2 = get_flags({ pos += 1; pos });
                }
                let mut cpt2 = get_cpt(pos);
                while cpt2 == b'\r' as u32 || cpt2 == b'\n' as u32 {
                    pos += 1; cpt2 = get_cpt(pos);
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let mut num_ws = 0usize;
            let mut last_rn = 0usize;
            loop {
                let f = get_flags(pos + num_ws);
                if !f.is_whitespace { break; }
                let c2 = get_cpt(pos + num_ws);
                if c2 == b'\r' as u32 || c2 == b'\n' as u32 { last_rn = pos + num_ws + 1; }
                num_ws += 1;
            }
            if last_rn > 0 {
                pos = last_rn;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 1 && get_cpt(pos + num_ws) != out_of_range {
                pos += num_ws - 1;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 0 {
                pos += num_ws;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            pos += 1;
            add_token(pos, &mut bpe_offsets, &mut prev_end);
            pos = prev_end;
        }
    }
    bpe_offsets
}

// Kimi-K2: [\p{Han}]+ | letter words (excl. Han) | \p{N}{1,3} | ...
fn unicode_regex_split_custom_kimi_k2(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());
    let out_of_range: u32 = 0xFFFFFFFF;

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let get_cpt = |pos: usize| -> u32 {
            if pos >= offset_ini && pos < offset_end { cpts[pos] } else { out_of_range }
        };
        let get_flags = |pos: usize| -> UnicodeCptFlags {
            if pos >= offset_ini && pos < offset_end {
                unicode_cpt_flags_from_cpt(cpts[pos])
            } else {
                UnicodeCptFlags::default()
            }
        };

        let mut prev_end = offset_ini;
        let add_token = |end: usize, bpe: &mut Vec<usize>, prev: &mut usize| {
            let len = end - *prev;
            if len > 0 { bpe.push(len); }
            *prev = end;
        };

        let mut pos = offset_ini;
        while pos < offset_end {
            let cpt = get_cpt(pos);
            let flags = get_flags(pos);

            // Han block
            if unicode_cpt_is_han(cpt) {
                while unicode_cpt_is_han(get_cpt(pos)) { pos += 1; }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            // letter word (excl. Han)
            let is_letter_pat = (flags.is_letter && !unicode_cpt_is_han(cpt))
                || (!(cpt == b'\r' as u32 || cpt == b'\n' as u32 || flags.is_letter || flags.is_number)
                    && get_flags(pos + 1).is_letter && !unicode_cpt_is_han(get_cpt(pos + 1)));

            if is_letter_pat {
                let has_leading = !(cpt == b'\r' as u32 || cpt == b'\n' as u32
                    || flags.is_letter || flags.is_number);
                if has_leading { pos += 1; }
                let mut has_letters = false;
                while get_flags(pos).is_letter && !unicode_cpt_is_han(get_cpt(pos)) {
                    has_letters = true;
                    pos += 1;
                }
                if has_letters
                    || (!has_leading && get_flags(pos).is_letter && !unicode_cpt_is_han(get_cpt(pos)))
                {
                    if !has_letters { pos += 1; }
                    while get_flags(pos).is_letter && !unicode_cpt_is_han(get_cpt(pos)) {
                        pos += 1;
                    }
                    // optional contractions
                    if get_cpt(pos) == b'\'' as u32 && pos + 1 < offset_end {
                        let next = unicode_tolower(get_cpt(pos + 1));
                        if next == b's' as u32 || next == b't' as u32
                            || next == b'm' as u32 || next == b'd' as u32
                        {
                            pos += 2;
                        } else if pos + 2 < offset_end {
                            let nn = unicode_tolower(get_cpt(pos + 2));
                            if (next == b'r' as u32 && nn == b'e' as u32)
                                || (next == b'v' as u32 && nn == b'e' as u32)
                                || (next == b'l' as u32 && nn == b'l' as u32)
                            {
                                pos += 3;
                            }
                        }
                    }
                    add_token(pos, &mut bpe_offsets, &mut prev_end);
                    pos = prev_end; continue;
                } else if has_leading {
                    pos -= 1;
                }
            }

            // \p{N}{1,3}
            if flags.is_number {
                let ini = pos;
                while get_flags(pos).is_number {
                    pos += 1;
                    if pos - ini >= 3 {
                        add_token(pos, &mut bpe_offsets, &mut prev_end);
                        break;
                    }
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let flags2 = if cpt == b' ' as u32 { get_flags(pos + 1) } else { flags };
            if !(flags2.is_whitespace || flags2.is_letter || flags2.is_number) && flags2.as_uint() != 0 {
                pos += (cpt == b' ' as u32) as usize;
                let mut f2 = flags2;
                while !(f2.is_whitespace || f2.is_letter || f2.is_number) && f2.as_uint() != 0 {
                    f2 = get_flags({ pos += 1; pos });
                }
                let mut cpt2 = get_cpt(pos);
                while cpt2 == b'\r' as u32 || cpt2 == b'\n' as u32 {
                    pos += 1; cpt2 = get_cpt(pos);
                }
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }

            let mut num_ws = 0usize;
            let mut last_rn = 0usize;
            loop {
                let f = get_flags(pos + num_ws);
                if !f.is_whitespace { break; }
                let c2 = get_cpt(pos + num_ws);
                if c2 == b'\r' as u32 || c2 == b'\n' as u32 { last_rn = pos + num_ws + 1; }
                num_ws += 1;
            }
            if last_rn > 0 {
                pos = last_rn;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 1 && get_cpt(pos + num_ws) != out_of_range {
                pos += num_ws - 1;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            if num_ws > 0 {
                pos += num_ws;
                add_token(pos, &mut bpe_offsets, &mut prev_end);
                pos = prev_end; continue;
            }
            pos += 1;
            add_token(pos, &mut bpe_offsets, &mut prev_end);
            pos = prev_end;
        }
    }
    bpe_offsets
}

// AFMoE: digit groups based on length mod 3
fn unicode_regex_split_custom_afmoe(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let get_flags = |pos: usize| -> UnicodeCptFlags {
            if pos >= offset_ini && pos < offset_end {
                unicode_cpt_flags_from_cpt(cpts[pos])
            } else {
                UnicodeCptFlags::default()
            }
        };

        let mut prev_end = offset_ini;
        let add_token = |end: usize, bpe: &mut Vec<usize>, prev: &mut usize| {
            let len = end - *prev;
            if len > 0 { bpe.push(len); }
            *prev = end;
        };

        let mut pos = offset_ini;
        while pos < offset_end {
            let flags = get_flags(pos);
            if flags.is_number {
                let digit_start = pos;
                while get_flags(pos).is_number && pos < offset_end { pos += 1; }
                let digit_count = pos - digit_start;
                let remainder = digit_count % 3;
                let mut cur = digit_start;
                if remainder > 0 {
                    add_token(cur + remainder, &mut bpe_offsets, &mut prev_end);
                    cur += remainder;
                }
                while cur < digit_start + digit_count {
                    add_token(cur + 3, &mut bpe_offsets, &mut prev_end);
                    cur += 3;
                }
                continue;
            }
            pos += 1;
        }
        if prev_end < offset_end {
            add_token(offset_end, &mut bpe_offsets, &mut prev_end);
        }
    }
    bpe_offsets
}

// [^\n]+|[\n]+
fn unicode_regex_split_custom_newlines(text: &str, offsets: &[usize]) -> Vec<usize> {
    let cpts = unicode_cpts_from_utf8(text);
    let mut bpe_offsets = Vec::with_capacity(offsets.len());

    let mut start = 0usize;
    for &offset in offsets {
        let offset_ini = start;
        let offset_end = start + offset;
        start = offset_end;

        let mut pos = offset_ini;
        while pos < offset_end {
            let is_newline = cpts[pos] == b'\n' as u32;
            let run_start = pos;
            while pos < offset_end && (cpts[pos] == b'\n' as u32) == is_newline {
                pos += 1;
            }
            bpe_offsets.push(pos - run_start);
        }
    }
    bpe_offsets
}

fn unicode_regex_split_custom(text: &str, regex_expr: &str, offsets: &[usize]) -> Vec<usize> {
    match regex_expr {
        "'s|'t|'re|'ve|'m|'ll|'d| ?\\p{L}+| ?\\p{N}+| ?[^\\s\\p{L}\\p{N}]+|\\s+(?!\\S)" =>
            unicode_regex_split_custom_gpt2(text, offsets),

        "(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\\r\\n\\p{L}\\p{N}]?\\p{L}+|\\p{N}{1,3}| ?[^\\s\\p{L}\\p{N}]+[\\r\\n]*|\\s*[\\r\\n]+|\\s+(?!\\S)|\\s+" |
        "(?:'[sS]|'[tT]|'[rR][eE]|'[vV][eE]|'[mM]|'[lL][lL]|'[dD])|[^\\r\\n\\p{L}\\p{N}]?\\p{L}+|\\p{N}{1,3}| ?[^\\s\\p{L}\\p{N}]+[\\r\\n]*|\\s*[\\r\\n]+|\\s+(?!\\S)|\\s+" =>
            unicode_regex_split_custom_llama3(text, offsets),

        "(?:'[sS]|'[tT]|'[rR][eE]|'[vV][eE]|'[mM]|'[lL][lL]|'[dD])|[^\\r\\n\\p{L}\\p{N}]?\\p{L}+|\\p{N}| ?[^\\s\\p{L}\\p{N}]+[\\r\\n]*|\\s*[\\r\\n]+|\\s+(?!\\S)|\\s+" =>
            unicode_regex_split_custom_qwen2(text, offsets),

        "\\p{Han}+" =>
            unicode_regex_split_custom_kimi_k2(text, offsets),

        "\\p{AFMoE_digits}" | "\\d{1,3}(?=(?:\\d{3})*\\b)" =>
            unicode_regex_split_custom_afmoe(text, offsets),

        "[^\\n]+|[\\n]+" =>
            unicode_regex_split_custom_newlines(text, offsets),

        _ => vec![],
    }
}

// ── unicode_regex_split (public API) ─────────────────────────────────────────

pub fn unicode_regex_split(
    text: &str,
    regex_exprs: &[&str],
    byte_encode: bool,
) -> Vec<String> {
    // unicode category placeholders (collapsed representation)
    let k_ucat_enum: &[(&str, u16)] = &[
        ("\\p{N}", NUMBER),
        ("\\p{L}", LETTER),
        ("\\p{P}", PUNCTUATION),
        ("\\p{M}", ACCENT_MARK),
        ("\\p{S}", SYMBOL),
        ("\\p{Lu}", LETTER),
        ("\\p{Ll}", LETTER),
        ("\\p{Lt}", LETTER),
        ("\\p{Lm}", LETTER),
        ("\\p{Lo}", LETTER),
    ];
    let k_ucat_cpt: &[(u16, u8)] = &[
        (NUMBER,      0xD1),
        (LETTER,      0xD2),
        (PUNCTUATION, 0xD3),
        (ACCENT_MARK, 0xD4),
        (SYMBOL,      0xD5),
    ];
    let k_ucat_map: &[(u16, &str)] = &[
        (NUMBER,      "\\x30-\\x39"),
        (LETTER,      "\\x41-\\x5A\\x61-\\x7A"),
        (PUNCTUATION, "\\x21-\\x23\\x25-\\x2A\\x2C-\\x2F\\x3A-\\x3B\\x3F-\\x40\\x5B-\\x5D\\x5F\\x7B\\x7D"),
        (ACCENT_MARK, ""),
        (SYMBOL,      "\\x24\\x2B\\x3C-\\x3E\\x5E\\x60\\x7C"),
    ];

    let need_collapse = regex_exprs.iter().any(|re| {
        k_ucat_enum.iter().any(|(pat, _)| re.contains(pat))
    });

    let cpts = unicode_cpts_from_utf8(text);

    let text_collapsed: Vec<u8> = if need_collapse {
        cpts.iter().map(|&c| {
            if c < 128 { return c as u8; }
            let flags = unicode_cpt_flags_from_cpt(c);
            if flags.is_whitespace { return 0x0B; }
            let cat = flags.category_flag();
            if let Some(&(_, byte)) = k_ucat_cpt.iter().find(|&&(f, _)| f == cat) {
                byte
            } else {
                0xD0
            }
        }).collect()
    } else {
        vec![]
    };

    let mut bpe_offsets: Vec<usize> = vec![cpts.len()];

    for &regex_expr in regex_exprs {
        let tmp = unicode_regex_split_custom(text, regex_expr, &bpe_offsets);
        if !tmp.is_empty() {
            bpe_offsets = tmp;
            continue;
        }

        // fallback: use the `regex` crate
        let use_collapsed = k_ucat_enum.iter().any(|(pat, _)| regex_expr.contains(pat));
        let cpts_regex = unicode_cpts_from_utf8(regex_expr);

        if use_collapsed {
            // build collapsed regex string
            let mut collapsed = String::new();
            let bytes = regex_expr.as_bytes();
            let mut inside = false;
            let mut i = 0usize;
            while i < bytes.len() {
                if bytes[i] == b'[' && (i == 0 || bytes[i-1] != b'\\') {
                    collapsed.push('[');
                    inside = true;
                    i += 1; continue;
                }
                if inside && bytes[i] == b']' && bytes[i-1] != b'\\' {
                    collapsed.push(']');
                    inside = false;
                    i += 1; continue;
                }
                if i + 3 < bytes.len()
                    && bytes[i] == b'\\'
                    && bytes[i+1] == b'p'
                    && bytes[i+2] == b'{'
                {
                    if let Some(close) = regex_expr[i+3..].find('}') {
                        let close = close + i + 3;
                        if close <= i + 10 {
                            let pat = &regex_expr[i..=close];
                            if let Some(&(_, flag)) = k_ucat_enum.iter().find(|&&(p, _)| p == pat) {
                                if let Some(&(_, byte)) = k_ucat_cpt.iter().find(|&&(f, _)| f == flag) {
                                    if let Some(&(_, map_str)) = k_ucat_map.iter().find(|&&(f, _)| f == flag) {
                                        if !inside { collapsed.push('['); }
                                        collapsed.push(byte as char);
                                        collapsed.push_str(map_str);
                                        if !inside { collapsed.push(']'); }
                                        i = close + 1; continue;
                                    }
                                }
                            }
                        }
                    }
                }
                collapsed.push(bytes[i] as char);
                i += 1;
            }

            let collapsed_text: String = text_collapsed.iter().map(|&b| b as char).collect();
            match regex::Regex::new(&collapsed) {
                Ok(re) => {
                    bpe_offsets = apply_regex_offsets_str(&re, &collapsed_text, &bpe_offsets);
                }
                Err(e) => {
                    eprintln!("Failed to compile regex '{}': {}", collapsed, e);
                }
            }
        } else {
            // wstring fallback: replace non-ASCII whitespace with \x0B
            let wtext: Vec<char> = cpts.iter().map(|&c| {
                if c > 0x7F && unicode_cpt_flags_from_cpt(c).is_whitespace {
                    '\x0B'
                } else {
                    char::from_u32(c).unwrap_or('\u{FFFD}')
                }
            }).collect();
            let wtext_str: String = wtext.into_iter().collect();
            let wregex_str: String = cpts_regex.iter()
                .map(|&c| char::from_u32(c).unwrap_or('\u{FFFD}'))
                .collect();
            match regex::Regex::new(&wregex_str) {
                Ok(re) => {
                    bpe_offsets = apply_regex_offsets_str(&re, &wtext_str, &bpe_offsets);
                }
                Err(e) => {
                    eprintln!("Failed to compile regex '{}': {}", wregex_str, e);
                }
            }
        }
    }

    // assemble words from codepoint offsets
    let mut bpe_words: Vec<String> = Vec::with_capacity(bpe_offsets.len());
    let mut cursor = 0usize;
    for &off in &bpe_offsets {
        let word: String = cpts[cursor..cursor+off]
            .iter()
            .map(|&c| unicode_cpt_to_utf8(c))
            .collect();
        bpe_words.push(word);
        cursor += off;
    }

    if byte_encode {
        unicode_byte_encoding_process(&bpe_words)
    } else {
        bpe_words
    }
}

fn apply_regex_offsets_str(re: &regex::Regex, text: &str, offsets: &[usize]) -> Vec<usize> {
    let chars: Vec<char> = text.chars().collect();
    let mut result = Vec::new();
    let mut start = 0usize;

    for &offset in offsets {
        let chunk: String = chars[start..start+offset].iter().collect();
        let mut start_idx = 0i64;
        for m in re.find_iter(&chunk) {
            let _pos = m.start() as i64; // byte offset in chunk string
            // convert byte offset to char offset
            let char_pos = chunk[..m.start()].chars().count() as i64;
            let char_len = m.as_str().chars().count() as i64;
            if char_pos > start_idx {
                result.push((char_pos - start_idx) as usize);
            }
            result.push(char_len as usize);
            start_idx = char_pos + char_len;
        }
        let chunk_char_len = chunk.chars().count() as i64;
        if start_idx < chunk_char_len {
            result.push((chunk_char_len - start_idx) as usize);
        }
        start += offset;
    }
    result
}

// ── tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unicode_len_utf8() {
        assert_eq!(unicode_len_utf8(b'a'), 1);
        assert_eq!(unicode_len_utf8(0xC0), 2);
        assert_eq!(unicode_len_utf8(0xE0), 3);
        assert_eq!(unicode_len_utf8(0xF0), 4);
    }

    #[test]
    fn test_unicode_cpt_to_utf8() {
        assert_eq!(unicode_cpt_to_utf8(0x41), "A");
        assert_eq!(unicode_cpt_to_utf8(0xE4), "ä");
        assert_eq!(unicode_cpt_to_utf8(0x20AC), "€");
    }

    #[test]
    fn test_unicode_cpts_from_utf8() {
        assert_eq!(unicode_cpts_from_utf8("hello"), vec![104, 101, 108, 108, 111]);
    }

    #[test]
    fn test_unicode_cpt_is_han() {
        assert!(unicode_cpt_is_han(0x4E00));
        assert!(unicode_cpt_is_han(0x9FFF));
        assert!(!unicode_cpt_is_han(0x0041));
    }

    #[test]
    fn test_unicode_flags() {
        let f = UnicodeCptFlags::new(LETTER);
        assert!(f.is_letter);
        assert!(!f.is_number);
    }

    #[test]
    fn test_unicode_cpt_flags_from_cpt() {
        let f = unicode_cpt_flags_from_cpt(b'A' as u32);
        assert!(f.is_letter || f.is_uppercase || f.is_number); // just verify it doesn't panic
    }

    #[test]
    fn test_unicode_tolower() {
        assert_eq!(unicode_tolower(b'A' as u32), b'a' as u32);
        assert_eq!(unicode_tolower(b'z' as u32), b'z' as u32);
    }

    #[test]
    fn test_unicode_cpts_normalize_nfd() {
        let input = vec![0x41u32]; // 'A' – no NFD mapping
        let result = unicode_cpts_normalize_nfd(&input);
        assert_eq!(result, vec![0x41]);
    }

    #[test]
    fn test_byte_to_utf8_round_trip() {
        let s = unicode_byte_to_utf8(b'A');
        assert_eq!(s, "A");
        let b = unicode_utf8_to_byte("A");
        assert_eq!(b, Some(b'A'));
    }
}
