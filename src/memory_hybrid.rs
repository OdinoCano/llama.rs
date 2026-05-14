use crate::hparams::LlamaSwaType;
use crate::batch::BatchAllocr;
use crate::kv_cache::LlamaKvCacheMain;
use crate::memory::LlamaMemoryContextPtr;
use std::collections::HashMap;

pub struct LlamaMemoryHybrid {
    pub kv_cache: Option<LlamaKvCacheMain>,
    pub recurrent: bool,
    pub unified: bool,
    pub n_swa: u32,
    pub swa_type: LlamaSwaType,
}

impl LlamaMemoryHybrid {
    pub fn new(
        _type_k: i32,
        _type_v: i32,
        _v_trans: bool,
        _kv_size: u32,
        _n_pad: u32,
        n_swa: u32,
        swa_type: LlamaSwaType,
        _type_r: i32,
        _type_s: i32,
        _rs_size: u32,
        _n_seq_max: u32,
        _offload: bool,
        unified: bool,
    ) -> Self {
        Self {
            kv_cache: None,
            recurrent: true,
            unified,
            n_swa,
            swa_type,
        }
    }

    pub fn init_batch(&mut self, _balloc: &mut BatchAllocr, _n_ubatch: u32, _embd_all: bool) -> LlamaMemoryContextPtr {
        None
    }

    pub fn init_full(&mut self) -> LlamaMemoryContextPtr {
        None
    }

    pub fn init_update(&mut self, _lctx: usize, _optimize: bool) -> LlamaMemoryContextPtr {
        None
    }

    pub fn get_can_shift(&self) -> bool {
        true
    }

    pub fn clear(&mut self, _data: bool) {}

    pub fn seq_rm(&mut self, _seq_id: i32, _p0: i32, _p1: i32) -> bool {
        true
    }

    pub fn seq_cp(&mut self, _seq_id_src: i32, _seq_id_dst: i32, _p0: i32, _p1: i32) {}

    pub fn seq_keep(&mut self, _seq_id: i32) {}

    pub fn seq_add(&mut self, _seq_id: i32, _p0: i32, _p1: i32, _shift: i32) {}

    pub fn seq_div(&mut self, _seq_id: i32, _p0: i32, _p1: i32, _d: i32) {}

    pub fn seq_pos_min(&self, _seq_id: i32) -> i32 {
        0
    }

    pub fn seq_pos_max(&self, _seq_id: i32) -> i32 {
        0
    }

    pub fn memory_breakdown(&self) -> HashMap<u32, usize> {
        HashMap::new()
    }
}

impl std::fmt::Debug for LlamaMemoryHybrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaMemoryHybrid")
            .field("unified", &self.unified)
            .field("n_swa", &self.n_swa)
            .finish()
    }
}