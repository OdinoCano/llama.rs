use crate::arch::LlmArch;
use crate::hparams::LlamaHparams;
use crate::vocab::LlamaVocab;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlmType {
    Unknown = 0,
    L14M = 1,
    L17M = 2,
    L22M = 3,
    L33M = 4,
    L47M = 5,
    L60M = 6,
    L70M = 7,
    L80M = 8,
    L109M = 9,
    L137M = 10,
    L140M = 11,
    L149M = 12,
    L160M = 13,
    L190M = 14,
    L220M = 15,
    L250M = 16,
    L256M = 17,
    L270M = 18,
    L335M = 19,
    L350M = 20,
    L360M = 21,
    L395M = 22,
    L410M = 23,
    L450M = 24,
    L475M = 25,
    L558M = 26,
    L700M = 27,
    L770M = 28,
    L780M = 29,
    L950M = 30,
    L0_3B = 31,
    L0_5B = 32,
    L0_6B = 33,
    L0_8B = 34,
    L1B = 35,
    L1_2B = 36,
    L1_3B = 37,
    L1_4B = 38,
    L1_5B = 39,
    L1_6B = 40,
    L1_7B = 41,
    L1_8B = 42,
    L2B = 43,
    L2_6B = 44,
    L2_8B = 45,
    L2_9B = 46,
    L3B = 47,
    L4B = 48,
    L6B = 49,
    L6_9B = 50,
    L7B = 51,
    L8B = 52,
    L9B = 53,
    L11B = 54,
    L12B = 55,
    L13B = 56,
    L14B = 57,
    L15B = 58,
    L16B = 59,
    L20B = 60,
    L26B = 61,
    L27B = 62,
    L30B = 63,
    L31B = 64,
    L32B = 65,
    L34B = 66,
    L35B = 67,
    L36B = 68,
    L40B = 69,
    L65B = 70,
    L70B = 71,
    L120B = 72,
    L142B = 73,
    L236B = 74,
    L290B = 75,
    L314B = 76,
    L405B = 77,
}

impl LlmType {
    pub fn from_params(n_params: u64) -> Self {
        match n_params {
            14_000_000 => LlmType::L14M,
            17_000_000 => LlmType::L17M,
            22_000_000 => LlmType::L22M,
            33_000_000 => LlmType::L33M,
            47_000_000 => LlmType::L47M,
            60_000_000 => LlmType::L60M,
            70_000_000 => LlmType::L70M,
            80_000_000 => LlmType::L80M,
            109_000_000 => LlmType::L109M,
            137_000_000 => LlmType::L137M,
            140_000_000 => LlmType::L140M,
            149_000_000 => LlmType::L149M,
            160_000_000 => LlmType::L160M,
            190_000_000 => LlmType::L190M,
            220_000_000 => LlmType::L220M,
            250_000_000 => LlmType::L250M,
            256_000_000 => LlmType::L256M,
            270_000_000 => LlmType::L270M,
            335_000_000 => LlmType::L335M,
            350_000_000 => LlmType::L350M,
            360_000_000 => LlmType::L360M,
            395_000_000 => LlmType::L395M,
            410_000_000 => LlmType::L410M,
            450_000_000 => LlmType::L450M,
            475_000_000 => LlmType::L475M,
            558_000_000 => LlmType::L558M,
            700_000_000 => LlmType::L700M,
            770_000_000 => LlmType::L770M,
            780_000_000 => LlmType::L780M,
            950_000_000 => LlmType::L950M,
            _ => LlmType::Unknown,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            LlmType::Unknown => "unknown",
            LlmType::L14M => "14M",
            LlmType::L17M => "17M",
            LlmType::L22M => "22M",
            LlmType::L33M => "33M",
            LlmType::L47M => "47M",
            LlmType::L60M => "60M",
            LlmType::L70M => "70M",
            LlmType::L80M => "80M",
            LlmType::L109M => "109M",
            LlmType::L137M => "137M",
            LlmType::L140M => "140M",
            LlmType::L149M => "149M",
            LlmType::L160M => "160M",
            LlmType::L190M => "190M",
            LlmType::L220M => "220M",
            LlmType::L250M => "250M",
            LlmType::L256M => "256M",
            LlmType::L270M => "270M",
            LlmType::L335M => "335M",
            LlmType::L350M => "350M",
            LlmType::L360M => "360M",
            LlmType::L395M => "395M",
            LlmType::L410M => "410M",
            LlmType::L450M => "450M",
            LlmType::L475M => "475M",
            LlmType::L558M => "558M",
            LlmType::L700M => "700M",
            LlmType::L770M => "770M",
            LlmType::L780M => "780M",
            LlmType::L950M => "950M",
            LlmType::L0_3B => "0.3B",
            LlmType::L0_5B => "0.5B",
            LlmType::L0_6B => "0.6B",
            LlmType::L0_8B => "0.8B",
            LlmType::L1B => "1B",
            LlmType::L1_2B => "1.2B",
            LlmType::L1_3B => "1.3B",
            LlmType::L1_4B => "1.4B",
            LlmType::L1_5B => "1.5B",
            LlmType::L1_6B => "1.6B",
            LlmType::L1_7B => "1.7B",
            LlmType::L1_8B => "1.8B",
            LlmType::L2B => "2B",
            LlmType::L2_6B => "2.6B",
            LlmType::L2_8B => "2.8B",
            LlmType::L2_9B => "2.9B",
            LlmType::L3B => "3B",
            LlmType::L4B => "4B",
            LlmType::L6B => "6B",
            LlmType::L6_9B => "6.9B",
            LlmType::L7B => "7B",
            LlmType::L8B => "8B",
            LlmType::L9B => "9B",
            LlmType::L11B => "11B",
            LlmType::L12B => "12B",
            LlmType::L13B => "13B",
            LlmType::L14B => "14B",
            LlmType::L15B => "15B",
            LlmType::L16B => "16B",
            LlmType::L20B => "20B",
            LlmType::L26B => "26B",
            LlmType::L27B => "27B",
            LlmType::L30B => "30B",
            LlmType::L31B => "31B",
            LlmType::L32B => "32B",
            LlmType::L34B => "34B",
            LlmType::L35B => "35B",
            LlmType::L36B => "36B",
            LlmType::L40B => "40B",
            LlmType::L65B => "65B",
            LlmType::L70B => "70B",
            LlmType::L120B => "120B",
            LlmType::L142B => "142B",
            LlmType::L236B => "236B",
            LlmType::L290B => "290B",
            LlmType::L314B => "314B",
            LlmType::L405B => "405B",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LlamaModel {
    pub arch: LlmArch,
    pub hparams: LlamaHparams,
    pub vocab: LlamaVocab,
    pub type_: LlmType,
}

impl LlamaModel {
    pub fn new() -> Self {
        Self {
            arch: LlmArch::Unknown,
            hparams: LlamaHparams::default(),
            vocab: LlamaVocab::new(),
            type_: LlmType::Unknown,
        }
    }

    pub fn n_embd(&self) -> u32 {
        self.hparams.n_embd
    }

    pub fn n_layer(&self) -> u32 {
        self.hparams.n_layer
    }

    pub fn n_params(&self) -> u64 {
        let n_embd = self.hparams.n_embd as u64;
        let n_layer = self.hparams.n_layer as u64;
        let vocab_size = self.vocab.n_tokens() as u64;
        let ff_mult = 4;
        n_embd * (n_embd + n_layer * (n_embd * ff_mult + vocab_size))
    }
}

impl Default for LlamaModel {
    fn default() -> Self {
        Self::new()
    }
}