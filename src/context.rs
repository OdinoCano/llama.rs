use crate::cparams::LlamaCparams;
use crate::model::LlamaModel;

pub struct LlamaContextParams {
    pub n_ctx: u32,
    pub n_seq_max: u32,
    pub n_batch: u32,
    pub n_ubatch: u32,
    pub rope_scaling_type: i32,
    pub rope_freq_base: f32,
    pub rope_freq_scale: f32,
    pub yarn_ext_factor: f32,
    pub yarn_attn_factor: f32,
    pub yarn_beta_fast: f32,
    pub yarn_beta_slow: f32,
    pub n_threads: i32,
    pub n_threads_batch: i32,
    pub pooling_type: i32,
}

impl Default for LlamaContextParams {
    fn default() -> Self {
        Self {
            n_ctx: 512,
            n_seq_max: 1,
            n_batch: 512,
            n_ubatch: 512,
            rope_scaling_type: 0,
            rope_freq_base: 10000.0,
            rope_freq_scale: 1.0,
            yarn_ext_factor: 0.0,
            yarn_attn_factor: 1.0,
            yarn_beta_fast: 32.0,
            yarn_beta_slow: 1.0,
            n_threads: 1,
            n_threads_batch: 1,
            pooling_type: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LlamaContext {
    pub model: LlamaModel,
    pub cparams: LlamaCparams,
    pub n_ctx: u32,
    pub n_batch: u32,
    pub n_ubatch: u32,
    pub n_seq_max: u32,
    pub n_threads: u32,
    pub n_threads_batch: u32,
    pub logits: Vec<f32>,
    pub embeddings: Vec<f32>,
    pub sampled_tokens: Vec<i32>,
    pub sampled_logits: Vec<f32>,
    pub sampled_probs: Vec<f32>,
}

impl LlamaContext {
    pub fn new(model: LlamaModel, params: LlamaContextParams) -> Self {
        Self {
            model,
            cparams: LlamaCparams::default(),
            n_ctx: params.n_ctx,
            n_batch: params.n_batch,
            n_ubatch: params.n_ubatch,
            n_seq_max: params.n_seq_max,
            n_threads: params.n_threads as u32,
            n_threads_batch: params.n_threads_batch as u32,
            logits: Vec::new(),
            embeddings: Vec::new(),
            sampled_tokens: Vec::new(),
            sampled_logits: Vec::new(),
            sampled_probs: Vec::new(),
        }
    }

    pub fn get_model(&self) -> &LlamaModel {
        &self.model
    }

    pub fn get_cparams(&self) -> &LlamaCparams {
        &self.cparams
    }

    pub fn n_ctx(&self) -> u32 {
        self.n_ctx
    }

    pub fn n_batch(&self) -> u32 {
        self.n_batch
    }

    pub fn n_ubatch(&self) -> u32 {
        self.n_ubatch
    }

    pub fn n_seq_max(&self) -> u32 {
        self.n_seq_max
    }

    pub fn n_threads(&self) -> u32 {
        self.n_threads
    }

    pub fn n_threads_batch(&self) -> u32 {
        self.n_threads_batch
    }

    pub fn get_logits(&mut self) -> &mut [f32] {
        &mut self.logits
    }

    pub fn get_logits_ith(&mut self, _i: i32) -> *mut f32 {
        self.logits.as_mut_ptr()
    }

    pub fn get_embeddings(&mut self) -> &mut [f32] {
        &mut self.embeddings
    }

    pub fn get_embeddings_ith(&mut self, _i: i32) -> *mut f32 {
        self.embeddings.as_mut_ptr()
    }

    pub fn get_embeddings_seq(&mut self, _seq_id: i32) -> *mut f32 {
        self.embeddings.as_mut_ptr()
    }

    pub fn get_sampled_tokens(&self) -> &[i32] {
        &self.sampled_tokens
    }

    pub fn get_sampled_token_ith(&self, idx: i32) -> i32 {
        self.sampled_tokens.get(idx as usize).copied().unwrap_or(0)
    }

    pub fn get_sampled_logits_ith(&mut self, _idx: i32) -> *mut f32 {
        self.sampled_logits.as_mut_ptr()
    }

    pub fn get_sampled_logits_count(&mut self, _idx: i32) -> usize {
        self.sampled_logits.len()
    }

    pub fn get_sampled_probs_ith(&mut self, _idx: i32) -> *mut f32 {
        self.sampled_probs.as_mut_ptr()
    }

    pub fn get_sampled_probs_count(&mut self, _idx: i32) -> usize {
        self.sampled_probs.len()
    }

    pub fn synchronize(&self) {}

    pub fn sched_reserve(&self) {}

    pub fn memory_update(&self, _optimize: bool) -> bool {
        true
    }

    pub fn pooling_type(&self) -> i32 {
        self.cparams.pooling_type
    }
}

pub fn llama_context_default_params() -> LlamaContextParams {
    LlamaContextParams::default()
}