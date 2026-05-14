use crate::batch::LlamaUbatch;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlmGraphType {
    Default = 0,
    Encoder = 1,
    Decoder = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlmFfnOpType {
    Silu = 0,
    Gelu = 1,
    Relu = 2,
    ReluSqr = 3,
    Swiglu = 4,
    Geglu = 5,
    Reglu = 6,
    SwigluOaiMoe = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlmFfnGateType {
    Seq = 0,
    Par = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlmNormType {
    Norm = 0,
    NormRms = 1,
    NormGroup = 2,
}

#[derive(Debug, Clone)]
pub struct LlamaCross {
    pub n_embd: i64,
    pub n_enc: i64,
    pub v_embd: Vec<f32>,
    pub seq_ids_enc: Vec<HashSet<i32>>,
}

impl LlamaCross {
    pub fn new() -> Self {
        Self {
            n_embd: 0,
            n_enc: 0,
            v_embd: Vec::new(),
            seq_ids_enc: Vec::new(),
        }
    }
}

impl Default for LlamaCross {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LlmGraphParams {
    pub n_tokens: u32,
    pub n_seqs: u32,
    pub n_outputs: u32,
    pub graph_type: LlmGraphType,
}

impl Default for LlmGraphParams {
    fn default() -> Self {
        Self {
            n_tokens: 0,
            n_seqs: 0,
            n_outputs: 0,
            graph_type: LlmGraphType::Default,
        }
    }
}

pub trait LlmGraphInputI: std::fmt::Debug {
    fn set_input(&mut self, ubatch: &LlamaUbatch);
    fn can_reuse(&self, params: &LlmGraphParams) -> bool;
}

#[derive(Debug, Clone)]
pub struct LlmGraphInput {
    pub debug: i32,
}

impl LlmGraphInput {
    pub fn new() -> Self {
        let debug = std::env::var("LLAMA_GRAPH_INPUT_DEBUG")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        Self { debug }
    }
}

impl Default for LlmGraphInput {
    fn default() -> Self {
        Self::new()
    }
}

impl LlmGraphInputI for LlmGraphInput {
    fn set_input(&mut self, _ubatch: &LlamaUbatch) {}

    fn can_reuse(&self, _params: &LlmGraphParams) -> bool {
        false
    }
}