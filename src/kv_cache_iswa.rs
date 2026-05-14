use crate::batch::BatchAllocr;
use crate::hparams::LlamaHparams;
use crate::memory::LlamaMemoryContextPtr;
use std::collections::HashMap;

pub struct LlamaKvCacheIswa {
    pub hparams: LlamaHparams,
    pub unified: bool,
    pub kv_base: Option<Box<crate::kv_cache::LlamaKvCacheMain>>,
    pub kv_swa: Option<Box<crate::kv_cache::LlamaKvCacheMain>>,
}

impl LlamaKvCacheIswa {
    pub fn new(
        hparams: LlamaHparams,
        _type_k: i32,
        _type_v: i32,
        _v_trans: bool,
        _offload: bool,
        _swa_full: bool,
        unified: bool,
        _kv_size: u32,
        _n_seq_max: u32,
        _n_ubatch: u32,
        _n_pad: u32,
        _filter: Box<dyn Fn(i32) -> bool>,
        _reuse: Box<dyn Fn(i32) -> i32>,
    ) -> Self {
        Self {
            hparams,
            unified,
            kv_base: None,
            kv_swa: None,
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

    pub fn get_base(&self) -> Option<&crate::kv_cache::LlamaKvCacheMain> {
        self.kv_base.as_deref()
    }

    pub fn get_swa(&self) -> Option<&crate::kv_cache::LlamaKvCacheMain> {
        self.kv_swa.as_deref()
    }
}

impl std::fmt::Debug for LlamaKvCacheIswa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaKvCacheIswa")
            .field("unified", &self.unified)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct LlamaKvCacheBase {
    pub size: u32,
    pub n_seq_max: u32,
}

impl LlamaKvCacheBase {
    pub fn new() -> Self {
        Self {
            size: 0,
            n_seq_max: 0,
        }
    }
}

impl Default for LlamaKvCacheBase {
    fn default() -> Self {
        Self::new()
    }
}