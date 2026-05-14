use crate::batch::BatchAllocr;
use crate::kv_cells::LlamaKvCells;
use crate::memory::{LlamaMemoryContextPtr, LlamaMemoryI};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct StreamCopyInfo {
    pub ssrc: Vec<u32>,
    pub sdst: Vec<u32>,
}

impl StreamCopyInfo {
    pub fn new() -> Self {
        Self {
            ssrc: Vec::new(),
            sdst: Vec::new(),
        }
    }

    pub fn empty(&self) -> bool {
        self.ssrc.is_empty()
    }
}

impl Default for StreamCopyInfo {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct SlotInfo {
    pub s0: u32,
    pub s1: u32,
    pub strm: Vec<i32>,
    pub idxs: Vec<Vec<u32>>,
}

impl SlotInfo {
    pub fn new() -> Self {
        Self {
            s0: 0,
            s1: 0,
            strm: Vec::new(),
            idxs: Vec::new(),
        }
    }

    pub fn head(&self) -> u32 {
        self.idxs.first().and_then(|v| v.first()).copied().unwrap_or(0)
    }

    pub fn resize(&mut self, n: usize) {
        self.strm.resize(n, 0);
        self.idxs.resize(n, Vec::new());
    }

    pub fn size(&self) -> usize {
        self.idxs.first().map(|v| v.len()).unwrap_or(0)
    }

    pub fn n_stream(&self) -> usize {
        self.strm.len()
    }

    pub fn empty(&self) -> bool {
        self.idxs.is_empty()
    }

    pub fn clear(&mut self) {
        self.idxs.clear();
    }

    pub fn is_contiguous(&self) -> bool {
        if self.idxs.is_empty() || self.idxs[0].is_empty() {
            return true;
        }
        let head = self.idxs[0][0];
        for (i, &idx) in self.idxs[0].iter().enumerate() {
            if idx != head + i as u32 {
                return false;
            }
        }
        true
    }
}

impl Default for SlotInfo {
    fn default() -> Self {
        Self::new()
    }
}

pub type SlotInfoVec = Vec<SlotInfo>;

pub struct LlamaKvCacheMain {
    pub head: u32,
    pub size: u32,
    pub used: u32,
    pub cells: LlamaKvCells,
    pub n_seq_max: u32,
    pub offload: bool,
    pub v_trans: bool,
    pub slot_info: SlotInfoVec,
}

impl LlamaKvCacheMain {
    pub fn new(
        _model: &crate::model::LlamaModel,
        _type_k: i32,
        _type_v: i32,
        v_trans: bool,
        offload: bool,
        _kv_size: u32,
        n_seq_max: u32,
    ) -> Self {
        Self {
            head: 0,
            size: 0,
            used: 0,
            cells: LlamaKvCells::new(),
            n_seq_max,
            offload,
            v_trans,
            slot_info: Vec::new(),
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

    pub fn clear(&mut self, data: bool) {
        if data {
            self.cells.reset();
        }
        self.head = 0;
        self.used = 0;
    }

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

impl std::fmt::Debug for LlamaKvCacheMain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaKvCacheMain")
            .field("size", &self.size)
            .field("used", &self.used)
            .finish()
    }
}

impl LlamaMemoryI for LlamaKvCacheMain {
    fn layer_filter(&self, _il: i32) -> bool {
        true
    }

    fn layer_reuse(&self, _il: i32) -> i32 {
        -1
    }
}