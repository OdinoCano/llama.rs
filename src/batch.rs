use crate::cparams::LLAMA_MAX_SEQ;

pub struct LlamaUbatch {
    pub b_equal_seqs: u32,
    pub n_tokens: u32,
    pub n_seq_tokens: u32,
    pub n_seqs: u32,
    pub n_seqs_unq: u32,
    pub n_pos: u32,
    pub token: Vec<i32>,
    pub embd: Vec<f32>,
    pub pos: Vec<i32>,
    pub n_seq_id: Vec<i32>,
    pub seq_id: Vec<Vec<i32>>,
    pub seq_id_unq: Vec<i32>,
    pub seq_idx: Vec<i32>,
    pub output: Vec<i8>,
}

impl LlamaUbatch {
    pub fn equal_seqs(&self) -> bool {
        self.b_equal_seqs != 0
    }

    pub fn is_pos_2d(&self) -> bool {
        self.n_pos >= 3
    }

    pub fn new() -> Self {
        Self {
            b_equal_seqs: 0,
            n_tokens: 0,
            n_seq_tokens: 0,
            n_seqs: 0,
            n_seqs_unq: 0,
            n_pos: 1,
            token: Vec::new(),
            embd: Vec::new(),
            pos: Vec::new(),
            n_seq_id: Vec::new(),
            seq_id: Vec::new(),
            seq_id_unq: Vec::new(),
            seq_idx: Vec::new(),
            output: Vec::new(),
        }
    }
}

impl Default for LlamaUbatch {
    fn default() -> Self {
        Self::new()
    }
}

pub struct UbatchData {
    pub token: Vec<i32>,
    pub embd: Vec<f32>,
    pub pos: Vec<i32>,
    pub n_seq_id: Vec<i32>,
    pub seq_id: Vec<Vec<i32>>,
    pub seq_id_unq: Vec<i32>,
    pub seq_idx: Vec<i32>,
    pub output: Vec<i8>,
    pub seq_id_data: Vec<i32>,
}

#[allow(dead_code)]
pub struct BatchAllocr {
    batch: Batch,
    vocab: Option<Box<dyn LlamaVocab>>,
    n_pos_per_embd: u32,
    n_embd: u32,
    n_seq_max: u32,
    n_outputs: u32,
    seq_id_0: [i32; 1],
    pos: Vec<i32>,
    n_seq_id: Vec<i32>,
    seq_id: Vec<Vec<i32>>,
    seq_id_unq: Vec<i32>,
    seq_idx: Vec<i32>,
    output: Vec<i8>,
    has_cpl: bool,
    seq_pos: Vec<Vec<i32>>,
    seq_cpl: Vec<Vec<bool>>,
    seq_set: Vec<u64>,
    seq_set_map: std::collections::HashMap<u64, Vec<i32>>,
    out_ids: Vec<i32>,
    n_used: u32,
    used: Vec<bool>,
}

#[allow(dead_code)]
trait LlamaVocab: std::fmt::Debug {
    fn token_bos(&self) -> i32;
    fn token_eos(&self) -> i32;
}

impl BatchAllocr {
    pub fn new(n_pos_per_embd: u32) -> Self {
        Self {
            batch: Batch::new(),
            vocab: None,
            n_pos_per_embd,
            n_embd: 0,
            n_seq_max: 0,
            n_outputs: 0,
            seq_id_0: [0],
            pos: Vec::new(),
            n_seq_id: Vec::new(),
            seq_id: Vec::new(),
            seq_id_unq: Vec::new(),
            seq_idx: Vec::new(),
            output: Vec::new(),
            has_cpl: false,
            seq_pos: Vec::new(),
            seq_cpl: Vec::new(),
            seq_set: Vec::new(),
            seq_set_map: std::collections::HashMap::new(),
            out_ids: Vec::new(),
            n_used: 0,
            used: Vec::new(),
        }
    }

    pub fn get_batch(&self) -> &Batch {
        &self.batch
    }

    pub fn get_n_tokens(&self) -> u32 {
        self.batch.n_tokens
    }

    pub fn get_n_outputs(&self) -> u32 {
        self.n_outputs
    }

    pub fn get_n_used(&self) -> u32 {
        self.n_used
    }

    pub fn get_out_ids(&mut self) -> &mut Vec<i32> {
        &mut self.out_ids
    }

    pub fn split_reset(&mut self) {
        self.n_used = 0;
        for used in &mut self.used {
            *used = false;
        }
    }

    pub fn split_simple(&mut self, n_ubatch: u32) -> LlamaUbatch {
        let remaining = self.batch.n_tokens - self.n_used;
        if remaining == 0 {
            return LlamaUbatch::new();
        }

        let take = std::cmp::min(n_ubatch, remaining) as usize;
        let idxs: Vec<i32> = (self.n_used as usize..self.n_used as usize + take)
            .map(|i| i as i32)
            .collect();

        self.n_used += take as u32;
        self.ubatch_add(idxs, 1, false)
    }

    pub fn split_equal(&mut self, n_ubatch: u32, _sequential: bool) -> LlamaUbatch {
        if self.batch.n_tokens == 0 {
            return LlamaUbatch::new();
        }

        let n_seqs = self.batch.n_seqs;
        let tokens_per_seq = self.batch.n_tokens / n_seqs.max(1);
        let take = std::cmp::min(n_ubatch, tokens_per_seq);

        let mut idxs = Vec::new();
        for s in 0..n_seqs {
            for t in 0..take {
                let idx = s * tokens_per_seq + t;
                if (idx as u32) < self.batch.n_tokens {
                    idxs.push(idx as i32);
                }
            }
        }

        self.n_used += (take * n_seqs) as u32;
        self.ubatch_add(idxs, n_seqs, true)
    }

    pub fn split_seq(&mut self, n_ubatch: u32) -> LlamaUbatch {
        if self.batch.n_tokens == 0 || self.batch.n_seqs == 0 {
            return LlamaUbatch::new();
        }

        let tokens_per_seq = self.batch.n_tokens / self.batch.n_seqs;
        let take = std::cmp::min(n_ubatch, tokens_per_seq);

        let mut idxs = Vec::new();
        for s in 0..self.batch.n_seqs {
            for t in 0..take {
                let idx = s * tokens_per_seq + t;
                if (idx as u32) < self.batch.n_tokens {
                    idxs.push(idx as i32);
                }
            }
        }

        self.n_used += take as u32;
        self.ubatch_add(idxs, 1, true)
    }

    pub fn ubatch_reserve(&mut self, n_seq_tokens: u32, n_seqs: u32) -> LlamaUbatch {
        let n_tokens = n_seq_tokens * n_seqs;
        let n_pos = self.n_pos_per_embd;

        let mut ubatch = LlamaUbatch::new();
        ubatch.n_tokens = n_tokens;
        ubatch.n_seq_tokens = n_seq_tokens;
        ubatch.n_seqs = n_seqs;
        ubatch.n_seqs_unq = n_seqs;
        ubatch.n_pos = n_pos;

        ubatch.token = vec![0; n_tokens as usize];
        ubatch.pos = vec![0; (n_tokens * n_pos) as usize];
        ubatch.n_seq_id = vec![1; n_tokens as usize];
        ubatch.seq_id = vec![vec![0; 1]; n_tokens as usize];
        ubatch.seq_id_unq = (0..n_seqs).map(|i| i as i32).collect();
        ubatch.seq_idx = vec![0; LLAMA_MAX_SEQ as usize];
        ubatch.output = vec![0; n_tokens as usize];

        ubatch
    }

    fn ubatch_add(&mut self, idxs: Vec<i32>, n_seqs: u32, equal_seqs: bool) -> LlamaUbatch {
        if idxs.is_empty() {
            return LlamaUbatch::new();
        }

        let n_tokens = idxs.len() as u32;
        let n_pos = self.batch.n_pos;

        let mut ubatch = LlamaUbatch::new();
        ubatch.n_tokens = n_tokens;
        ubatch.n_seq_tokens = n_tokens / n_seqs.max(1);
        ubatch.n_seqs = n_seqs;
        ubatch.n_seqs_unq = n_seqs;
        ubatch.n_pos = n_pos;
        ubatch.b_equal_seqs = if equal_seqs { 1 } else { 0 };

        ubatch.token = Vec::with_capacity(n_tokens as usize);
        ubatch.pos = Vec::with_capacity((n_tokens * n_pos) as usize);
        ubatch.n_seq_id = Vec::with_capacity(n_tokens as usize);
        ubatch.seq_id = Vec::with_capacity(n_tokens as usize);
        ubatch.output = Vec::with_capacity(n_tokens as usize);

        for &idx in &idxs {
            let idx = idx as usize;
            if idx < self.batch.token.len() {
                ubatch.token.push(self.batch.token[idx]);
            }
            if idx < self.batch.pos.len() {
                for p in 0..n_pos as usize {
                    if idx * n_pos as usize + p < self.batch.pos.len() {
                        ubatch.pos.push(self.batch.pos[idx * n_pos as usize + p]);
                    }
                }
            }
            if idx < self.batch.n_seq_id.len() {
                ubatch.n_seq_id.push(self.batch.n_seq_id[idx]);
            }
            if idx < self.batch.seq_id.len() {
                ubatch.seq_id.push(self.batch.seq_id[idx].clone());
            }
            if idx < self.batch.output.len() {
                ubatch.output.push(self.batch.output[idx]);
            }
        }

        ubatch
    }

    #[allow(dead_code)]
    fn clear(&mut self) {
        self.pos.clear();
        self.n_seq_id.clear();
        self.seq_id.clear();
        self.seq_id_unq.clear();
        self.seq_idx.clear();
        self.output.clear();
        self.seq_pos.clear();
        self.seq_cpl.clear();
        self.seq_set.clear();
        self.seq_set_map.clear();
        self.out_ids.clear();
        self.used.clear();
    }
}

#[derive(Debug, Clone)]
pub struct Batch {
    pub n_tokens: u32,
    pub embd: Vec<f32>,
    pub token: Vec<i32>,
    pub pos: Vec<i32>,
    pub n_seq_id: Vec<i32>,
    pub seq_id: Vec<Vec<i32>>,
    pub output: Vec<i8>,
    pub n_seqs: u32,
    pub n_pos: u32,
}

impl Batch {
    pub fn new() -> Self {
        Self {
            n_tokens: 0,
            embd: Vec::new(),
            token: Vec::new(),
            pos: Vec::new(),
            n_seq_id: Vec::new(),
            seq_id: Vec::new(),
            output: Vec::new(),
            n_seqs: 0,
            n_pos: 1,
        }
    }
}

impl Default for Batch {
    fn default() -> Self {
        Self::new()
    }
}