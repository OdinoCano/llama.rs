#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlamaVocabPreType {
    Default = 0,
    Llama3 = 1,
    DeepseekLlm = 2,
    DeepseekCoder = 3,
    Falcon = 4,
    Mpt = 5,
    Starcoder = 6,
    Gpt2 = 7,
    Refact = 8,
    CommandR = 9,
    StableLm2 = 10,
    Qwen2 = 11,
    Olmo = 12,
    Dbrx = 13,
    Smaug = 14,
    Poro = 15,
    ChatGlm3 = 16,
    ChatGlm4 = 17,
    Viking = 18,
    Jais = 19,
    Tekken = 20,
    Smollm = 21,
    CodeShell = 22,
    Bloom = 23,
    Gpt3Finnish = 24,
    ExaOne = 25,
    Chameleon = 26,
    Minerva = 27,
    Deepseek3Llm = 28,
    Gpt4O = 29,
    SuperBpe = 30,
    Trillion = 31,
    BailingMoe = 32,
    Llama4 = 33,
    Pixtral = 34,
    SeedCoder = 35,
    Hunyuan = 36,
    KimiK2 = 37,
    HunyuanDense = 38,
    Grok2 = 39,
    GraniteDocling = 40,
    MinimaxM2 = 41,
    AfMoe = 42,
    SolarOpen = 43,
    Youtu = 44,
    ExaOneMoe = 45,
    Qwen35 = 46,
    TinyAya = 47,
    JoyAiLlm = 48,
    Jais2 = 49,
    Gemma4 = 50,
}

#[derive(Debug, Clone)]
pub struct TokenData {
    pub text: String,
    pub score: f32,
    pub attr: i32,
}

#[derive(Debug, Clone)]
pub struct LlamaVocab {
    pub tokens: Vec<TokenData>,
    pub token_type: i32,
    pub pre_type: LlamaVocabPreType,
    pub tokenizer_model: String,
    pub tokenizer_pre: String,
}

impl LlamaVocab {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            token_type: 0,
            pre_type: LlamaVocabPreType::Default,
            tokenizer_model: String::new(),
            tokenizer_pre: String::new(),
        }
    }

    pub fn n_tokens(&self) -> u32 {
        self.tokens.len() as u32
    }

    pub fn n_token_types(&self) -> u32 {
        0
    }

    pub fn type_name(&self) -> String {
        "unknown".to_string()
    }

    pub fn is_normal(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x01 != 0
        } else {
            false
        }
    }

    pub fn is_unknown(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x02 != 0
        } else {
            false
        }
    }

    pub fn is_control(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x04 != 0
        } else {
            false
        }
    }

    pub fn is_byte(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x08 != 0
        } else {
            false
        }
    }

    pub fn is_user_defined(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x10 != 0
        } else {
            false
        }
    }

    pub fn is_unused(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x20 != 0
        } else {
            false
        }
    }

    pub fn is_eog(&self, id: i32) -> bool {
        if let Some(token) = self.tokens.get(id as usize) {
            token.attr & 0x40 != 0
        } else {
            false
        }
    }

    pub fn get_tokenizer_model(&self) -> &str {
        &self.tokenizer_model
    }

    pub fn get_tokenizer_pre(&self) -> &str {
        &self.tokenizer_pre
    }

    pub fn get_type(&self) -> i32 {
        self.token_type
    }

    pub fn get_pre_type(&self) -> LlamaVocabPreType {
        self.pre_type
    }
}

impl Default for LlamaVocab {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlamaVocabType {
    Bpe = 0,
    Spm = 1,
    Wpm = 2,
    Rwkv = 3,
}