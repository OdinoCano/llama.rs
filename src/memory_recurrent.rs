use crate::batch::{BatchAllocr, LlamaUbatch};
use crate::memory::LlamaMemoryContextPtr;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct MemCell {
    pub pos: i32,
    pub src: i32,
    pub src0: i32,
    pub tail: i32,
    pub seq_id: HashSet<i32>,
}

impl MemCell {
    pub fn new() -> Self {
        Self {
            pos: -1,
            src: -1,
            src0: -1,
            tail: -1,
            seq_id: HashSet::new(),
        }
    }

    pub fn has_seq_id(&self, id: i32) -> bool {
        self.seq_id.contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.seq_id.is_empty()
    }

    pub fn is_same_seq(&self, other: &MemCell) -> bool {
        self.seq_id == other.seq_id
    }
}

impl Default for MemCell {
    fn default() -> Self {
        Self::new()
    }
}

pub struct LlamaMemoryRecurrent {
    pub head: u32,
    pub size: u32,
    pub used: u32,
    pub n: u32,
    pub rs_z: i32,
    pub cells: Vec<MemCell>,
    pub offload: bool,
}

impl LlamaMemoryRecurrent {
    pub fn new(
        _type_r: i32,
        _type_s: i32,
        offload: bool,
        mem_size: u32,
        _n_seq_max: u32,
        _filter: Box<dyn Fn(i32) -> bool>,
    ) -> Self {
        Self {
            head: 0,
            size: mem_size,
            used: 0,
            n: 0,
            rs_z: -1,
            cells: vec![MemCell::new(); mem_size as usize],
            offload,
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

    pub fn clear(&mut self, data: bool) {
        if data {
            for cell in &mut self.cells {
                *cell = MemCell::new();
            }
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

    pub fn prepare(&mut self, _ubatches: &[LlamaUbatch]) -> bool {
        true
    }

    pub fn find_slot(&mut self, ubatch: &LlamaUbatch) -> bool {
        if ubatch.n_tokens as usize > self.cells.len() {
            return false;
        }
        self.head = (self.head + ubatch.n_tokens) % self.size;
        self.used = self.used.saturating_add(ubatch.n_tokens);
        true
    }

    pub fn get_can_shift(&self) -> bool {
        true
    }
}

impl std::fmt::Debug for LlamaMemoryRecurrent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaMemoryRecurrent")
            .field("size", &self.size)
            .field("used", &self.used)
            .finish()
    }
}