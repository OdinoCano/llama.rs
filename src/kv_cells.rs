use crate::cparams::LLAMA_MAX_SEQ;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, Default)]
pub struct LlamaKvCellExt {
    pub x: i32,
    pub y: i32,
}

impl LlamaKvCellExt {
    pub fn new() -> Self {
        Self { x: 0, y: 0 }
    }

    pub fn is_2d_gt(&self, ox: i32, oy: i32) -> bool {
        self.y > oy || (self.y == oy && self.x > ox)
    }

    pub fn reset(&mut self) {
        self.x = 0;
        self.y = 0;
    }
}

#[derive(Debug, Clone)]
pub struct LlamaKvCells {
    pub pos: Vec<i32>,
    pub ext: Vec<LlamaKvCellExt>,
    pub shift: Vec<i32>,
    pub seq: Vec<HashSet<i32>>,
    pub has_shift: bool,
    pub used: Vec<u32>,
    pub seq_pos: Vec<HashSet<i32>>,
}

impl LlamaKvCells {
    pub fn new() -> Self {
        Self {
            pos: Vec::new(),
            ext: Vec::new(),
            shift: Vec::new(),
            seq: Vec::new(),
            has_shift: false,
            used: Vec::new(),
            seq_pos: vec![HashSet::new(); LLAMA_MAX_SEQ as usize],
        }
    }

    pub fn reset(&mut self) {
        for i in 0..self.pos.len() {
            self.pos[i] = -1;
            self.ext[i].reset();
            self.shift[i] = 0;
            self.seq[i].clear();
        }
        self.has_shift = false;
        self.used.clear();
        for s in 0..LLAMA_MAX_SEQ as usize {
            self.seq_pos[s].clear();
        }
    }

    pub fn reset_shift(&mut self) {
        self.has_shift = false;
        for s in &mut self.shift {
            *s = 0;
        }
    }

    pub fn size(&self) -> u32 {
        self.pos.len() as u32
    }

    pub fn resize(&mut self, n: u32) {
        let n = n as usize;
        self.pos.resize(n, -1);
        self.ext.resize(n, LlamaKvCellExt::new());
        self.shift.resize(n, 0);
        self.seq.resize(n, HashSet::new());
        self.reset();
    }

    pub fn is_empty(&self, i: u32) -> bool {
        self.pos[i as usize] == -1
    }

    pub fn get_used(&self) -> u32 {
        self.used.len() as u32
    }

    pub fn find_empty(&self) -> Option<u32> {
        for (i, &p) in self.pos.iter().enumerate() {
            if p == -1 {
                return Some(i as u32);
            }
        }
        None
    }
}

impl Default for LlamaKvCells {
    fn default() -> Self {
        Self::new()
    }
}