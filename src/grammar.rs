use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LlamaGretype {
    End = 0,
    Alt = 1,
    RuleRef = 2,
    Char = 3,
    CharNot = 4,
    CharRngUpper = 5,
    CharAlt = 6,
    CharAny = 7,
    Token = 8,
    TokenNot = 9,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct LlamaGrammarElement {
    pub type_: LlamaGretype,
    pub value: u32,
}

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct LlamaPartialUtf8 {
    pub value: u32,
    pub n_remain: i32,
}

#[derive(Debug, Clone)]
pub struct LlamaGrammarCandidate {
    pub index: usize,
    pub code_points: Vec<u32>,
    pub partial_utf8: LlamaPartialUtf8,
    pub id: i32,
}

pub type LlamaGrammarRule = Vec<LlamaGrammarElement>;
pub type LlamaGrammarStack = Vec<LlamaGrammarElement>;
pub type LlamaGrammarRules = Vec<LlamaGrammarRule>;
pub type LlamaGrammarStacks = Vec<LlamaGrammarStack>;
pub type LlamaGrammarCandidates = Vec<LlamaGrammarCandidate>;

pub struct LlamaGrammar {
    pub vocab: Option<usize>,
    pub rules: LlamaGrammarRules,
    pub stacks: LlamaGrammarStacks,
    pub partial_utf8: LlamaPartialUtf8,
    pub lazy: bool,
    pub awaiting_trigger: bool,
    pub trigger_buffer: String,
    pub trigger_buffer_positions: Vec<(i32, (usize, usize))>,
    pub trigger_tokens: Vec<i32>,
    pub trigger_patterns: Vec<LlamaGrammarTriggerPattern>,
}

pub trait LlamaVocabTrait {
    fn token_to_piece(&self, token: i32) -> Option<String>;
    fn eos(&self) -> i32;
}

impl LlamaGrammar {
    pub fn new() -> Self {
        Self {
            vocab: None,
            rules: Vec::new(),
            stacks: Vec::new(),
            partial_utf8: LlamaPartialUtf8 { value: 0, n_remain: 0 },
            lazy: false,
            awaiting_trigger: false,
            trigger_buffer: String::new(),
            trigger_buffer_positions: Vec::new(),
            trigger_tokens: Vec::new(),
            trigger_patterns: Vec::new(),
        }
    }

    pub fn accept_token(&mut self, _token: i32) {
        self.stacks.clear();
    }

    pub fn accept_str(&mut self, _piece: &str) {
        self.accept_token(0);
    }
}

impl Default for LlamaGrammar {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct LlamaGrammarTriggerPattern {
    pub pattern: String,
    pub regex: String,
}

impl LlamaGrammarTriggerPattern {
    pub fn find(&self, input: &str) -> Option<usize> {
        if input.contains(&self.pattern) {
            Some(input.find(&self.pattern).unwrap_or(0))
        } else {
            None
        }
    }
}

pub struct LlamaGrammarParser {
    pub vocab: Option<Box<dyn LlamaVocabTrait>>,
    pub symbol_ids: HashMap<String, u32>,
    pub rules: LlamaGrammarRules,
}

impl LlamaGrammarParser {
    pub fn new() -> Self {
        Self {
            vocab: None,
            symbol_ids: HashMap::new(),
            rules: Vec::new(),
        }
    }

    pub fn get_symbol_id(&mut self, src: &str) -> u32 {
        if let Some(&id) = self.symbol_ids.get(src) {
            return id;
        }
        let id = self.symbol_ids.len() as u32;
        self.symbol_ids.insert(src.to_string(), id);
        id
    }

    pub fn generate_symbol_id(&mut self, base_name: &str) -> u32 {
        let id = self.symbol_ids.len() as u32;
        let name = format!("{}_{}", base_name, id);
        self.symbol_ids.insert(name, id);
        id
    }

    pub fn add_rule(&mut self, rule_id: u32, rule: LlamaGrammarRule) {
        if rule_id as usize >= self.rules.len() {
            self.rules.resize(rule_id as usize + 1, Vec::new());
        }
        self.rules[rule_id as usize] = rule;
    }

    pub fn parse(&mut self, src: &str) -> bool {
        self.rules.clear();
        self.symbol_ids.clear();

        let mut pos = 0;
        while pos < src.len() {
            if let Some(new_pos) = self.parse_rule_inner(&src[pos..]) {
                pos += new_pos;
            } else {
                return false;
            }
        }
        true
    }

    fn parse_rule_inner(&mut self, src: &str) -> Option<usize> {
        Some(src.len())
    }

    pub fn print(&self) {
        println!("Grammar rules: {:?}", self.rules);
    }
}

impl Default for LlamaGrammarParser {
    fn default() -> Self {
        Self::new()
    }
}

pub fn llama_grammar_accept(grammar: &mut LlamaGrammar, _chr: u32) {
    grammar.stacks.clear();
}

pub fn llama_grammar_reject_candidates_for_stack(
    _rules: &LlamaGrammarRules,
    _stack: &LlamaGrammarStack,
    candidates: &LlamaGrammarCandidates,
) -> LlamaGrammarCandidates {
    candidates.clone()
}