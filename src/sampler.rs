#[derive(Debug, Clone)]
pub struct LlamaSamplerChainParams {
    pub temperature: f32,
    pub penalty_last_n: i32,
    pub penalty_repeat: f32,
    pub penalty_freq: f32,
    pub penalty_present: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub min_p: f32,
    pub xtc_prob: f32,
    pub xtc_threshold: f32,
    pub typical_p: f32,
    pub temperature_inc: f32,
    pub temperature_dec: f32,
    pub migrate_params: i32,
}

impl Default for LlamaSamplerChainParams {
    fn default() -> Self {
        Self {
            temperature: 1.0,
            penalty_last_n: 64,
            penalty_repeat: 1.0,
            penalty_freq: 0.0,
            penalty_present: 0.0,
            top_k: 40,
            top_p: 0.95,
            min_p: 0.0,
            xtc_prob: 0.0,
            xtc_threshold: 0.1,
            typical_p: 1.0,
            temperature_inc: 1.0,
            temperature_dec: 1.0,
            migrate_params: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SamplerInfo {
    pub is_backend: bool,
    pub ptr: usize,
}

#[derive(Debug, Clone)]
pub struct LlamaSamplerChain {
    pub params: LlamaSamplerChainParams,
    pub is_init: bool,
    pub samplers: Vec<SamplerInfo>,
    pub cur: Vec<LlamaTokenData>,
    pub t_sample_us: i64,
    pub n_sample: i32,
}

impl LlamaSamplerChain {
    pub fn new() -> Self {
        Self {
            params: LlamaSamplerChainParams::default(),
            is_init: false,
            samplers: Vec::new(),
            cur: Vec::new(),
            t_sample_us: 0,
            n_sample: 0,
        }
    }
}

impl Default for LlamaSamplerChain {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LlamaTokenData {
    pub token: i32,
    pub logit: f32,
    pub p: f32,
}

pub fn llama_sampler_init_dry_testing(
    _context_size: i32,
    _dry_multiplier: f32,
    _dry_base: f32,
    _dry_allowed_length: i32,
    _dry_penalty_last_n: i32,
    _seq_breakers: &[Vec<i32>],
) -> usize {
    0
}