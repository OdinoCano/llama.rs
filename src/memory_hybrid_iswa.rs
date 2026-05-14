use crate::batch::BatchAllocr;
use crate::hparams::LlamaHparams;
use crate::kv_cache_iswa::LlamaKvCacheIswa;
use crate::memory::{LlamaMemoryContextPtr, LlamaMemoryStatus};
use crate::memory_recurrent::LlamaMemoryRecurrent;
use std::collections::HashMap;

pub struct LlamaMemoryHybridIswa {
    pub hparams: LlamaHparams,
    pub mem_attn: Option<Box<LlamaKvCacheIswa>>,
    pub mem_recr: Option<Box<LlamaMemoryRecurrent>>,
    pub unified: bool,
}

impl LlamaMemoryHybridIswa {
    pub fn new(
        hparams: LlamaHparams,
        _type_k: i32,
        _type_v: i32,
        _v_trans: bool,
        _swa_full: bool,
        _kv_size: u32,
        _n_ubatch: u32,
        _n_pad: u32,
        _type_r: i32,
        _type_s: i32,
        _rs_size: u32,
        _n_seq_max: u32,
        _offload: bool,
        unified: bool,
    ) -> Self {
        Self {
            hparams,
            mem_attn: None,
            mem_recr: None,
            unified,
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

    pub fn get_mem_attn(&self) -> Option<&LlamaKvCacheIswa> {
        self.mem_attn.as_deref()
    }

    pub fn get_mem_recr(&self) -> Option<&LlamaMemoryRecurrent> {
        self.mem_recr.as_deref()
    }
}

impl std::fmt::Debug for LlamaMemoryHybridIswa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaMemoryHybridIswa")
            .field("unified", &self.unified)
            .finish()
    }
}

#[derive(Debug)]
pub struct LlamaMemoryHybridIswaContext {
    pub status: LlamaMemoryStatus,
}

impl LlamaMemoryHybridIswaContext {
    pub fn from_status(status: LlamaMemoryStatus) -> Self {
        Self { status }
    }

    pub fn from_memory(_mem: &LlamaMemoryHybridIswa) -> Self {
        Self {
            status: LlamaMemoryStatus::Success,
        }
    }
}

impl crate::memory::LlamaMemoryContextI for LlamaMemoryHybridIswaContext {
    fn next(&mut self) -> bool {
        true
    }

    fn apply(&mut self) -> bool {
        self.status == LlamaMemoryStatus::Success
    }

    fn get_ubatch(&self) -> &crate::batch::LlamaUbatch {
        static UBATCH: crate::batch::LlamaUbatch = crate::batch::LlamaUbatch {
            b_equal_seqs: 0,
            n_tokens: 0,
            n_seq_tokens: 0,
            n_seqs: 0,
            n_seqs_unq: 0,
            n_pos: 1,
            token: vec![],
            embd: vec![],
            pos: vec![],
            n_seq_id: vec![],
            seq_id: vec![],
            seq_id_unq: vec![],
            seq_idx: vec![],
            output: vec![],
        };
        &UBATCH
    }

    fn get_status(&self) -> LlamaMemoryStatus {
        self.status
    }
}