/// Chat-template PEG parser (ported from common/chat-peg-parser.cpp).
///
/// Maps PEG parse results → chat messages + tool calls and provides
/// builder helpers for constructing per-model parsers.
use std::collections::HashMap;
use serde_json::Value as JsonValue;

// ── tag constants ─────────────────────────────────────────────────────────────

pub const REASONING_BLOCK:      &str = "reasoning-block";
pub const REASONING:            &str = "reasoning";
pub const CONTENT:              &str = "content";
pub const TOOL:                 &str = "tool";
pub const TOOL_OPEN:            &str = "tool-open";
pub const TOOL_CLOSE:           &str = "tool-close";
pub const TOOL_ID:              &str = "tool-id";
pub const TOOL_NAME:            &str = "tool-name";
pub const TOOL_ARGS:            &str = "tool-args";
pub const TOOL_ARG:             &str = "tool-arg";
pub const TOOL_ARG_OPEN:        &str = "tool-arg-open";
pub const TOOL_ARG_CLOSE:       &str = "tool-arg-close";
pub const TOOL_ARG_NAME:        &str = "tool-arg-name";
pub const TOOL_ARG_VALUE:       &str = "tool-arg-value";
pub const TOOL_ARG_STRING_VALUE:&str = "tool-arg-string-value";

// ── data types ────────────────────────────────────────────────────────────────

/// A parsed tool call embedded in a model response.
#[derive(Debug, Clone, Default)]
pub struct ToolCall {
    pub id:        String,
    pub name:      String,
    pub arguments: String,
}

/// Result of parsing a model's assistant message.
#[derive(Debug, Clone, Default)]
pub struct ChatParsed {
    pub content:           String,
    pub reasoning_content: String,
    pub tool_calls:        Vec<ToolCall>,
}

// ── string helpers ────────────────────────────────────────────────────────────

pub fn trim_trailing_space(s: &str, max: Option<usize>) -> &str {
    let mut end = s.len();
    let mut count = 0;
    for b in s.as_bytes().iter().rev() {
        if !b.is_ascii_whitespace() {
            break;
        }
        if let Some(m) = max {
            if count >= m {
                break;
            }
        }
        end -= 1;
        count += 1;
    }
    &s[..end]
}

pub fn trim_leading_space(s: &str, max: Option<usize>) -> &str {
    let mut start = 0;
    let mut count = 0;
    for b in s.as_bytes() {
        if !b.is_ascii_whitespace() {
            break;
        }
        if let Some(m) = max {
            if count >= m {
                break;
            }
        }
        start += 1;
        count += 1;
    }
    &s[start..]
}

pub fn trim_one(s: &str) -> &str {
    trim_trailing_space(trim_leading_space(s, Some(1)), None)
}

/// Count unclosed `{` braces in a JSON-like string (skips quoted content).
pub fn json_brace_depth(s: &str) -> i32 {
    let mut depth = 0i32;
    let mut in_string = false;
    let mut escaped = false;
    for c in s.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' && in_string {
            escaped = true;
            continue;
        }
        if c == '"' {
            in_string = !in_string;
            continue;
        }
        if !in_string {
            if c == '{' { depth += 1; }
            else if c == '}' { depth -= 1; }
        }
    }
    depth
}

/// JSON-escape `s` and return just the inner content (no surrounding quotes).
pub fn escape_json_string_inner(s: &str) -> String {
    let escaped = serde_json::to_string(s).unwrap_or_default();
    if escaped.len() >= 2 {
        escaped[1..escaped.len() - 1].to_string()
    } else {
        escaped
    }
}

/// Convert Python-style single-quoted keys/values to JSON double-quoted ones.
pub fn normalize_quotes_to_json(input: &str) -> String {
    let mut result = String::with_capacity(input.len() + 16);
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut in_single = false;
    let mut in_double = false;

    while i < bytes.len() {
        let c = bytes[i] as char;

        // Handle escape sequences.
        if c == '\\' && i + 1 < bytes.len() {
            let next = bytes[i + 1] as char;
            if in_single {
                if next == '\'' {
                    result.push('\'');
                    i += 2;
                    continue;
                }
                if next == '"' {
                    result.push_str("\\\"");
                    i += 2;
                    continue;
                }
            }
            result.push(c);
            result.push(next);
            i += 2;
            continue;
        }

        if c == '"' {
            if in_single {
                result.push_str("\\\"");
            } else {
                in_double = !in_double;
                result.push(c);
            }
        } else if c == '\'' {
            if in_double {
                result.push(c);
            } else if in_single {
                in_single = false;
                result.push('"');
            } else {
                in_single = true;
                result.push('"');
            }
        } else {
            result.push(c);
        }
        i += 1;
    }
    result
}

// ── TagBasedPegMapper ─────────────────────────────────────────────────────────

/// Collects `tag → text` pairs from a flat parse tree.
#[derive(Debug, Default)]
pub struct TagBasedPegMapper {
    pub tags: HashMap<String, String>,
}

impl TagBasedPegMapper {
    pub fn insert(&mut self, tag: impl Into<String>, text: impl Into<String>) {
        self.tags.insert(tag.into(), text.into());
    }

    pub fn get(&self, tag: &str) -> Option<&str> {
        self.tags.get(tag).map(String::as_str)
    }
}

// ── ChatPegMapper ─────────────────────────────────────────────────────────────

/// Stateful mapper: receives tagged nodes in document order and builds
/// a `ChatParsed` (content + reasoning + tool calls).
#[derive(Debug, Default)]
pub struct ChatPegMapper {
    pub result: ChatParsed,

    pending_tool_call:   Option<ToolCall>,
    current_tool_idx:    Option<usize>,
    arg_count:           usize,
    args_buffer:         String,
    closing_quote_pending: bool,
}

impl ChatPegMapper {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call with each (tag, text) pair from the parse tree in order.
    pub fn map(&mut self, tag: &str, text: &str) {
        match tag {
            REASONING => {
                self.result.reasoning_content.push_str(text);
            }
            CONTENT => {
                self.result.content.push_str(text);
            }
            TOOL_OPEN => {
                self.pending_tool_call = Some(ToolCall::default());
                self.arg_count = 0;
                self.args_buffer.clear();
                self.closing_quote_pending = false;
            }
            TOOL_ID => {
                if let Some(tc) = self.current_tool_mut() {
                    let t = trim_trailing_space(text, None);
                    let t = if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
                        &t[1..t.len() - 1]
                    } else {
                        t
                    };
                    tc.id = t.to_string();
                }
            }
            TOOL_NAME => {
                let name = trim_trailing_space(text, None).to_string();
                if let Some(mut tc) = self.pending_tool_call.take() {
                    tc.name = name;
                    if !self.args_buffer.is_empty() {
                        tc.arguments = std::mem::take(&mut self.args_buffer);
                    } else if tc.arguments.is_empty() {
                        tc.arguments = "{".to_string();
                    }
                    self.result.tool_calls.push(tc);
                    self.current_tool_idx = Some(self.result.tool_calls.len() - 1);
                }
            }
            TOOL_ARGS => {
                let t = trim_trailing_space(text, None);
                if t.starts_with('{') {
                    if let Some(idx) = self.current_tool_idx {
                        self.result.tool_calls[idx].arguments = t.to_string();
                    } else {
                        self.args_buffer = t.to_string();
                    }
                }
            }
            TOOL_ARG_OPEN => {
                self.closing_quote_pending = false;
            }
            TOOL_ARG_NAME => {
                let t = trim_one(text);
                let entry = if self.arg_count > 0 {
                    format!(",{}:", serde_json::to_string(t).unwrap_or_default())
                } else {
                    format!("{}:", serde_json::to_string(t).unwrap_or_default())
                };
                self.arg_count += 1;
                let target = self.args_target();
                if target.is_empty() {
                    *target = "{".to_string();
                }
                target.push_str(&entry);
            }
            TOOL_ARG_VALUE | TOOL_ARG_STRING_VALUE => {
                let is_string_value = tag == TOOL_ARG_STRING_VALUE;
                let value_content = trim_trailing_space(
                    trim_leading_space(text, Some(1)), Some(1)
                ).to_string();

                let value_to_add = if value_content.is_empty() && is_string_value {
                    self.closing_quote_pending = true;
                    "\"".to_string()
                } else if !value_content.is_empty() && is_string_value {
                    if !self.closing_quote_pending {
                        self.closing_quote_pending = true;
                        format!("\"{}",  escape_json_string_inner(&value_content))
                    } else {
                        escape_json_string_inner(&value_content)
                    }
                } else if !value_content.is_empty() {
                    let is_container = value_content.starts_with('[') || value_content.starts_with('{');
                    let content = if is_container {
                        normalize_quotes_to_json(&value_content)
                    } else {
                        value_content.clone()
                    };

                    match serde_json::from_str::<JsonValue>(&content) {
                        Ok(v) if v.is_string() => {
                            let mut s = serde_json::to_string(&v).unwrap_or_default();
                            if s.ends_with('"') { s.pop(); }
                            self.closing_quote_pending = true;
                            s
                        }
                        Ok(_) => content,
                        Err(_) => {
                            if !self.closing_quote_pending {
                                self.closing_quote_pending = true;
                                format!("\"{}",  escape_json_string_inner(&content))
                            } else {
                                escape_json_string_inner(&content)
                            }
                        }
                    }
                } else {
                    String::new()
                };
                let target = self.args_target();
                target.push_str(&value_to_add);
            }
            TOOL_ARG_CLOSE => {
                if self.closing_quote_pending {
                    let target = self.args_target();
                    target.push('"');
                    self.closing_quote_pending = false;
                }
            }
            TOOL_CLOSE => {
                if let Some(mut tc) = self.pending_tool_call.take() {
                    if !self.args_buffer.is_empty() {
                        tc.arguments = std::mem::take(&mut self.args_buffer);
                    }
                    if self.closing_quote_pending && !tc.arguments.is_empty() {
                        tc.arguments.push('"');
                    }
                    if !tc.name.is_empty() {
                        self.result.tool_calls.push(tc);
                    }
                }
                self.current_tool_idx = None;
                self.closing_quote_pending = false;
            }
            _ => {}
        }
    }

    /// Finalize: flush pending tool call and discard whitespace-only reasoning.
    pub fn finish(&mut self) {
        if let Some(mut tc) = self.pending_tool_call.take() {
            if !self.args_buffer.is_empty() {
                tc.arguments = std::mem::take(&mut self.args_buffer);
            }
            if self.closing_quote_pending && !tc.arguments.is_empty() {
                tc.arguments.push('"');
            }
            if !tc.name.is_empty() {
                self.result.tool_calls.push(tc);
            }
        }

        if !self.result.reasoning_content.is_empty()
            && self.result.reasoning_content.chars().all(|c| c.is_whitespace())
        {
            self.result.reasoning_content.clear();
        }
    }

    // ── private helpers ───────────────────────────────────────────────────────

    fn current_tool_mut(&mut self) -> Option<&mut ToolCall> {
        if let Some(idx) = self.current_tool_idx {
            return self.result.tool_calls.get_mut(idx);
        }
        self.pending_tool_call.as_mut()
    }

    fn args_target(&mut self) -> &mut String {
        if let Some(idx) = self.current_tool_idx {
            let tc = &mut self.result.tool_calls[idx];
            if !tc.name.is_empty() {
                return &mut tc.arguments;
            }
        }
        if self.pending_tool_call.as_ref().map_or(false, |tc| !tc.name.is_empty()) {
            return &mut self.pending_tool_call.as_mut().unwrap().arguments;
        }
        &mut self.args_buffer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trim() {
        assert_eq!(trim_trailing_space("hello  ", None), "hello");
        assert_eq!(trim_leading_space("  world", Some(1)), " world");
        assert_eq!(trim_one("  hi  "), " hi"); // max 1 leading, unlimited trailing
    }

    #[test]
    fn test_json_brace_depth() {
        assert_eq!(json_brace_depth(r#"{"a": 1}"#), 0);
        assert_eq!(json_brace_depth(r#"{"a": {"b":"#), 2);
        assert_eq!(json_brace_depth(r#"{"msg": "}"}"#), 0); // closing brace in string
    }

    #[test]
    fn test_normalize_quotes() {
        let input = "{'key': 'value'}";
        let out = normalize_quotes_to_json(input);
        assert_eq!(out, r#"{"key": "value"}"#);
    }

    #[test]
    fn test_mapper_content() {
        let mut m = ChatPegMapper::new();
        m.map(CONTENT, "Hello, world!");
        m.finish();
        assert_eq!(m.result.content, "Hello, world!");
        assert!(m.result.tool_calls.is_empty());
    }

    #[test]
    fn test_mapper_tool_call() {
        let mut m = ChatPegMapper::new();
        m.map(TOOL_OPEN, "");
        m.map(TOOL_NAME, "get_weather");
        m.map(TOOL_ARG_OPEN, "");
        m.map(TOOL_ARG_NAME, "city");
        m.map(TOOL_ARG_VALUE, "Paris");
        m.map(TOOL_ARG_CLOSE, "");
        m.map(TOOL_CLOSE, "");
        m.finish();
        assert_eq!(m.result.tool_calls.len(), 1);
        assert_eq!(m.result.tool_calls[0].name, "get_weather");
    }

    #[test]
    fn test_whitespace_reasoning_cleared() {
        let mut m = ChatPegMapper::new();
        m.map(REASONING, "   \n  ");
        m.finish();
        assert!(m.result.reasoning_content.is_empty());
    }
}
