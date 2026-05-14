use std::collections::HashMap;
use std::str::Chars;
use std::string::String;

pub enum ParseResultType {
    Fail,
    Success,
    NeedMoreInput,
}

pub struct ParseResult {
    pub type_: ParseResultType,
    pub data: Option<String>,
    pub error: Option<String>,
}

impl ParseResult {
    pub fn fail(error: String) -> Self {
        ParseResult {
            type_: ParseResultType::Fail,
            data: None,
            error: Some(error),
        }
    }

    pub fn success(data: String) -> Self {
        ParseResult {
            type_: ParseResultType::Success,
            data: Some(data),
            error: None,
        }
    }

    pub fn need_more_input() -> Self {
        ParseResult {
            type_: ParseResultType::NeedMoreInput,
            data: None,
            error: None,
        }
    }
}

pub fn parse_result_type_name(typ: &ParseResultType) -> &'static str {
    match typ {
        ParseResultType::Fail => "fail",
        ParseResultType::Success => "success",
        ParseResultType::NeedMoreInput => "need_more_input",
    }
}

fn is_hex_digit(c: char) -> bool {
    c.is_ascii_hexdigit()
}

struct TrieNode {
    children: HashMap<char, usize>,
    is_word: bool,
}

pub enum MatchResult {
    NoMatch,
    PartialMatch,
    CompleteMatch,
}

pub struct Trie {
    nodes: Vec<TrieNode>,
}

impl Trie {
    pub fn new(words: &[String]) -> Self {
        let mut trie = Trie { nodes: vec![] };
        trie.create_node();
        for w in words {
            trie.insert(w);
        }
        trie
    }

    fn create_node(&mut self) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(TrieNode {
            children: HashMap::new(),
            is_word: false,
        });
        idx
    }

    pub fn insert(&mut self, word: &str) {
        let mut current = 0;
        for c in word.chars() {
            if let Some(&next) = self.nodes[current].children.get(&c) {
                current = next;
            } else {
                let new_idx = self.create_node();
                self.nodes[current].children.insert(c, new_idx);
                current = new_idx;
            }
        }
        self.nodes[current].is_word = true;
    }

    pub fn check_at(&self, s: &str, start_pos: usize) -> MatchResult {
        let mut current = 0;
        let mut pos = start_pos;

        let chars: Vec<char> = s.chars().collect();
        while pos < chars.len() {
            let c = chars[pos];
            if let Some(&next) = self.nodes[current].children.get(&c) {
                current = next;
                pos += 1;
                if self.nodes[current].is_word {
                    return MatchResult::CompleteMatch;
                }
            } else {
                return MatchResult::NoMatch;
            }
        }

        if current != 0 {
            MatchResult::PartialMatch
        } else {
            MatchResult::NoMatch
        }
    }
}

pub struct UntilParser {
    delimiters: Vec<String>,
    trie: Trie,
    greedy: bool,
}

impl UntilParser {
    pub fn new(delimiters: Vec<String>, greedy: bool) -> Self {
        UntilParser {
            delimiters: delimiters.clone(),
            trie: Trie::new(&delimiters),
            greedy,
        }
    }

    pub fn parse(&self, input: &str, mut pos: usize) -> ParseResult {
        let start = pos;
        let bytes = input.as_bytes();

        while pos < bytes.len() {
            match self.trie.check_at(input, pos) {
                MatchResult::CompleteMatch => {
                    let result = &input[start..pos];
                    return ParseResult::success(result.to_string());
                }
                MatchResult::PartialMatch => {
                    pos += 1;
                }
                MatchResult::NoMatch => {
                    pos += 1;
                }
            }
        }

        if self.greedy {
            if pos > start {
                ParseResult::success(input[start..pos].to_string())
            } else {
                ParseResult::need_more_input()
            }
        } else {
            ParseResult::need_more_input()
        }
    }
}

pub struct GrammarParser {
    rules: HashMap<String, String>,
}

impl GrammarParser {
    pub fn new() -> Self {
        GrammarParser {
            rules: HashMap::new(),
        }
    }

    pub fn parse(&mut self, grammar: &str) -> Result<(), String> {
        for line in grammar.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some((name, rule)) = line.split_once("::=") {
                let name = name.trim().to_string();
                let rule = rule.trim().to_string();
                self.rules.insert(name, rule);
            }
        }
        Ok(())
    }

    pub fn get_rule(&self, name: &str) -> Option<&String> {
        self.rules.get(name)
    }
}

pub fn parse_peg_grammar(grammar: &str) -> Result<GrammarParser, String> {
    let mut parser = GrammarParser::new();
    parser.parse(grammar)?;
    Ok(parser)
}

pub fn parse_json(s: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(s).map_err(|e| e.to_string())
}