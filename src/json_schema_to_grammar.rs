use std::collections::{HashMap, HashSet};
use std::string::String;

pub const SPACE_RULE: &str = "| \" \" | \"\\n\"{1,2} [ \\t]{0,20}";

#[derive(Clone)]
pub struct BuiltinRule {
    pub content: String,
    pub deps: Vec<String>,
}

lazy_static::lazy_static! {
    pub static ref PRIMITIVE_RULES: HashMap<String, BuiltinRule> = {
        let mut m = HashMap::new();
        m.insert("boolean".to_string(), BuiltinRule { content: "(\"true\" | \"false\") space".to_string(), deps: vec![] });
        m.insert("decimal-part".to_string(), BuiltinRule { content: "[0-9]{1,16}".to_string(), deps: vec![] });
        m.insert("integral-part".to_string(), BuiltinRule { content: "[0] | [1-9] [0-9]{0,15}".to_string(), deps: vec![] });
        m.insert("number".to_string(), BuiltinRule { content: "(\"-\"? integral-part) (\".\" decimal-part)? ([eE] [-+]? integral-part)? space".to_string(), deps: vec!["integral-part".to_string(), "decimal-part".to_string()] });
        m.insert("integer".to_string(), BuiltinRule { content: "(\"-\"? integral-part) space".to_string(), deps: vec!["integral-part".to_string()] });
        m.insert("value".to_string(), BuiltinRule { content: "object | array | string | number | boolean | null".to_string(), deps: vec!["object".to_string(), "array".to_string(), "string".to_string(), "number".to_string(), "boolean".to_string(), "null".to_string()] });
        m.insert("object".to_string(), BuiltinRule { content: "\"{\" space ( string \":\" space value (\",\" space string \":\" space value)* )? \"}\" space".to_string(), deps: vec!["string".to_string(), "value".to_string()] });
        m.insert("array".to_string(), BuiltinRule { content: "\"[\" space ( value (\",\" space value)* )? \"]\" space".to_string(), deps: vec!["value".to_string()] });
        m.insert("uuid".to_string(), BuiltinRule { content: "\"\\\"\" [0-9a-fA-F]{8} \"-\" [0-9a-fA-F]{4} \"-\" [0-9a-fA-F]{4} \"-\" [0-9a-fA-F]{4} \"-\" [0-9a-fA-F]{12} \"\\\"\" space".to_string(), deps: vec![] });
        m.insert("char".to_string(), BuiltinRule { content: "[^\"\\\\\\x7F\\x00-\\x1F] | [\\\\] ([\"\\\\bfnrt] | \"u\" [0-9a-fA-F]{4})".to_string(), deps: vec![] });
        m.insert("string".to_string(), BuiltinRule { content: "\"\\\"\" char* \"\\\"\" space".to_string(), deps: vec!["char".to_string()] });
        m.insert("null".to_string(), BuiltinRule { content: "\"null\" space".to_string(), deps: vec![] });
        m
    };

    pub static ref STRING_FORMAT_RULES: HashMap<String, BuiltinRule> = {
        let mut m = HashMap::new();
        m.insert("date".to_string(), BuiltinRule { content: "[0-9]{4} \"-\" ( \"0\" [1-9] | \"1\" [0-2] ) \"-\" ( \"0\" [1-9] | [1-2] [0-9] | \"3\" [0-1] )".to_string(), deps: vec![] });
        m.insert("time".to_string(), BuiltinRule { content: "([01] [0-9] | \"2\" [0-3]) \":\" [0-5] [0-9] \":\" [0-5] [0-9] ( \".\" [0-9]{3} )? ( \"Z\" | ( \"+\" | \"-\" ) ( [01] [0-9] | \"2\" [0-3] ) \":\" [0-5] [0-9] )".to_string(), deps: vec![] });
        m.insert("date-time".to_string(), BuiltinRule { content: "date \"T\" time".to_string(), deps: vec!["date".to_string(), "time".to_string()] });
        m.insert("date-string".to_string(), BuiltinRule { content: "\"\\\"\" date \"\\\"\" space".to_string(), deps: vec!["date".to_string()] });
        m.insert("time-string".to_string(), BuiltinRule { content: "\"\\\"\" time \"\\\"\" space".to_string(), deps: vec!["time".to_string()] });
        m.insert("date-time-string".to_string(), BuiltinRule { content: "\"\\\"\" date-time \"\\\"\" space".to_string(), deps: vec!["date-time".to_string()] });
        m
    };
}

fn is_reserved_name(name: &str) -> bool {
    if name == "root" {
        return true;
    }
    if PRIMITIVE_RULES.contains_key(name) {
        return true;
    }
    if STRING_FORMAT_RULES.contains_key(name) {
        return true;
    }
    false
}

fn repeat_string(s: &str, count: usize) -> String {
    s.repeat(count)
}

pub fn format_literal(literal: &str) -> String {
    let mut escaped = String::new();
    for c in literal.chars() {
        match c {
            '\r' => escaped.push_str("\\r"),
            '\n' => escaped.push_str("\\n"),
            '"' => escaped.push_str("\\\""),
            '-' => escaped.push_str("\\-"),
            ']' => escaped.push_str("\\]"),
            '\\' => escaped.push_str("\\\\"),
            _ => escaped.push(c),
        }
    }
    format!("\"{}\"", escaped)
}

pub fn build_repetition(item_rule: &str, min_items: usize, max_items: usize, separator_rule: &str) -> String {
    let has_max = max_items != usize::MAX;

    if max_items == 0 {
        return String::new();
    }
    if min_items == 0 && max_items == 1 {
        return format!("{}?", item_rule);
    }

    if separator_rule.is_empty() {
        if min_items == 1 && !has_max {
            return format!("{}+", item_rule);
        }
        if min_items == 0 && !has_max {
            return format!("{}*", item_rule);
        }
        if has_max {
            return format!("{{{}-{}}}", min_items, max_items);
        } else {
            return format!("{{{min_items},}}", min_items = min_items);
        }
    }

    let inner = format!(
        "{} {}",
        item_rule,
        build_repetition(
            &format!("({} {})", separator_rule, item_rule),
            if min_items == 0 { 0 } else { min_items - 1 },
            if has_max { max_items - 1 } else { max_items },
            ""
        )
    );
    if min_items == 0 {
        format!("({})?", inner)
    } else {
        inner
    }
}

pub fn gbnf_format_literal(literal: &str) -> String {
    format_literal(literal)
}