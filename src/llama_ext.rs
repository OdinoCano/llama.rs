use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct LlamaQuantModelDesc {
    pub architecture: String,
    pub n_embd: u32,
    pub n_ff: u32,
    pub n_layer: u32,
    pub n_head: u32,
    pub n_head_kv: u32,
    pub n_expert: u32,
    pub n_embd_head_k: u32,
    pub n_embd_head_v: u32,
}

impl LlamaQuantModelDesc {
    pub fn new() -> Self {
        Self {
            architecture: String::new(),
            n_embd: 0,
            n_ff: 0,
            n_layer: 0,
            n_head: 0,
            n_head_kv: 0,
            n_expert: 0,
            n_embd_head_k: 0,
            n_embd_head_v: 0,
        }
    }
}

impl Default for LlamaQuantModelDesc {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
pub struct LlamaMemoryBreakdownData {
    pub model: usize,
    pub context: usize,
    pub compute: usize,
}

impl LlamaMemoryBreakdownData {
    pub fn total(&self) -> usize {
        self.model + self.context + self.compute
    }
}

#[derive(Debug, Clone)]
pub struct LlamaDeviceMemoryData {
    pub total: i64,
    pub free: i64,
    pub mb: LlamaMemoryBreakdownData,
}

impl LlamaDeviceMemoryData {
    pub fn new() -> Self {
        Self {
            total: 0,
            free: 0,
            mb: LlamaMemoryBreakdownData::default(),
        }
    }
}

impl Default for LlamaDeviceMemoryData {
    fn default() -> Self {
        Self::new()
    }
}

pub type LlamaMemoryBreakdown = HashMap<u32, LlamaMemoryBreakdownData>;

pub struct QuantStateImpl {
    _priv: (),
}

impl QuantStateImpl {
    pub fn new() -> Self {
        Self { _priv: () }
    }
}

impl Default for QuantStateImpl {
    fn default() -> Self {
        Self::new()
    }
}

pub fn llama_ftype_get_default_type(_ftype: i32) -> i32 {
    0
}

pub fn llama_quant_tensor_allows_quantization(_qs: &QuantStateImpl, _tensor_name: &str) -> bool {
    true
}

pub fn llama_model_n_expert(_model: usize) -> i32 {
    0
}

pub fn llama_model_n_devices(_model: usize) -> i32 {
    1
}

pub fn llama_get_memory_breakdown(_ctx: usize) -> LlamaMemoryBreakdown {
    LlamaMemoryBreakdown::new()
}