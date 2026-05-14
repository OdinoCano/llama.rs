use crate::arch::{LlmArch, LlmKv};

pub fn llama_model_saver_supports_arch(arch: LlmArch) -> bool {
    arch != LlmArch::Unknown
}

#[derive(Debug)]
pub struct LlamaModelSaver {
    pub gguf_ctx: usize,
    pub gguf_ctx_owned: bool,
    pub model: usize,
    pub llm_kv: LlmKv,
}

impl LlamaModelSaver {
    pub fn new(model: usize) -> Self {
        Self {
            gguf_ctx: 0,
            gguf_ctx_owned: false,
            model,
            llm_kv: LlmKv::GeneralArchitecture,
        }
    }

    pub fn from_arch(_arch: LlmArch, gguf_ctx: usize) -> Self {
        Self {
            gguf_ctx,
            gguf_ctx_owned: false,
            model: 0,
            llm_kv: LlmKv::GeneralArchitecture,
        }
    }

    pub fn add_kv_u32(&mut self, _key: LlmKv, _value: u32) {}
    pub fn add_kv_i32(&mut self, _key: LlmKv, _value: i32) {}
    pub fn add_kv_f32(&mut self, _key: LlmKv, _value: f32) {}
    pub fn add_kv_bool(&mut self, _key: LlmKv, _value: bool) {}
    pub fn add_kv_str(&mut self, _key: LlmKv, _value: &str) {}

    pub fn add_kv_from_model(&mut self) {}
    pub fn add_tensors_from_model(&mut self) {}

    pub fn save(&self, path_model: &str) {
        println!("Saving model to: {}", path_model);
    }
}