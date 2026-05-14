use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct LlamaAdapterCvec {
    pub layer_start: i32,
    pub layer_end: i32,
    pub tensors: Vec<usize>,
}

impl LlamaAdapterCvec {
    pub fn new() -> Self {
        Self {
            layer_start: -1,
            layer_end: -1,
            tensors: Vec::new(),
        }
    }

    pub fn tensor_for(&self, _il: i32) -> Option<usize> {
        None
    }

    pub fn apply(
        &mut self,
        _model: &crate::model::LlamaModel,
        _data: &[f32],
        _len: usize,
        _n_embd: i32,
        _il_start: i32,
        _il_end: i32,
    ) -> bool {
        true
    }
}

impl Default for LlamaAdapterCvec {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Default)]
pub struct LlamaAdapterLoraWeight {
    pub a_ptr: usize,
    pub b_ptr: usize,
}

impl LlamaAdapterLoraWeight {
    pub fn get_scale(&self, alpha: f32, adapter_scale: f32) -> f32 {
        let rank = 1.0;
        if alpha != 0.0 {
            adapter_scale * alpha / rank
        } else {
            adapter_scale
        }
    }
}

#[derive(Debug, Clone)]
pub struct LlamaAdapterLora {
    pub model_ptr: usize,
    pub ab_map: HashMap<String, LlamaAdapterLoraWeight>,
    pub alpha: f32,
    pub gguf_kv: HashMap<String, String>,
    pub alora_invocation_tokens: Vec<i32>,
}

impl LlamaAdapterLora {
    pub fn new(model_ptr: usize) -> Self {
        Self {
            model_ptr,
            ab_map: HashMap::new(),
            alpha: 0.0,
            gguf_kv: HashMap::new(),
            alora_invocation_tokens: Vec::new(),
        }
    }

    pub fn get_weight(&self, _w: usize) -> Option<&LlamaAdapterLoraWeight> {
        None
    }

    pub fn get_n_nodes(&self) -> u32 {
        (self.ab_map.len() * 6) as u32
    }
}

pub type LlamaAdapterLoras = HashMap<usize, f32>;

#[derive(Debug, Clone)]
pub struct LlamaAdapter {
    pub cvec: Option<LlamaAdapterCvec>,
    pub loras: LlamaAdapterLoras,
}

impl LlamaAdapter {
    pub fn new() -> Self {
        Self {
            cvec: None,
            loras: LlamaAdapterLoras::new(),
        }
    }
}

impl Default for LlamaAdapter {
    fn default() -> Self {
        Self::new()
    }
}