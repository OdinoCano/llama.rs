use std::collections::HashMap;

pub const TENSOR_NOT_REQUIRED: i32 = 1 << 0;
pub const TENSOR_DUPLICATED: i32 = 1 << 1;
pub const TENSOR_SKIP: i32 = 1 << 2;
pub const TENSOR_SKIP_IF_VIRTUAL: i32 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlamaFver {
    V1 = 1,
    V2 = 2,
    V3 = 3,
}

impl LlamaFver {
    pub fn name(&self) -> &'static str {
        match self {
            LlamaFver::V1 => "GGUF V1",
            LlamaFver::V2 => "GGUF V2",
            LlamaFver::V3 => "GGUF V3",
        }
    }
}

pub fn llama_file_version_name(version: LlamaFver) -> &'static str {
    version.name()
}

#[derive(Debug, Clone)]
pub struct LlamaTensorWeight {
    pub idx: u16,
    pub offs: usize,
    pub name: String,
}

impl LlamaTensorWeight {
    pub fn new(idx: u16, offs: usize, name: String) -> Self {
        Self { idx, offs, name }
    }
}

pub type LlamaBufMap = HashMap<u32, usize>;
pub type BuftList = Vec<(usize, u32)>;

#[derive(Debug, Clone)]
pub struct LlamaModelLoader {
    pub n_kv: i32,
    pub n_tensors: i32,
    pub n_created: i32,
    pub n_elements: u64,
    pub n_bytes: usize,
    pub use_mmap: bool,
    pub use_direct_io: bool,
    pub check_tensors: bool,
}

impl LlamaModelLoader {
    pub fn new() -> Self {
        Self {
            n_kv: 0,
            n_tensors: 0,
            n_created: 0,
            n_elements: 0,
            n_bytes: 0,
            use_mmap: false,
            use_direct_io: false,
            check_tensors: true,
        }
    }
}

impl Default for LlamaModelLoader {
    fn default() -> Self {
        Self::new()
    }
}

pub struct WeightNameComparer;

impl WeightNameComparer {
    pub fn compare(&self, a: &str, b: &str) -> std::cmp::Ordering {
        let a_layer = Self::extract_layer(a);
        let b_layer = Self::extract_layer(b);

        if a_layer != b_layer {
            return a_layer.cmp(&b_layer);
        }
        a.cmp(b)
    }

    fn extract_layer(s: &str) -> i32 {
        if let Some(pos) = s.find("blk.") {
            let rest = &s[pos + 4..];
            if let Some(end) = rest.find('.') {
                return rest[..end].parse().unwrap_or(-1);
            }
        }
        -1
    }
}

pub fn compare_weight_names(a: &str, b: &str) -> std::cmp::Ordering {
    let comparer = WeightNameComparer;
    comparer.compare(a, b)
}