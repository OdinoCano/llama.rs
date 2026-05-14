use crate::batch::LlamaUbatch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum LlamaMemoryStatus {
    Success = 0,
    NoUpdate = 1,
    FailedPrepare = 2,
    FailedCompute = 3,
}

pub fn llama_memory_status_combine(s0: LlamaMemoryStatus, s1: LlamaMemoryStatus) -> LlamaMemoryStatus {
    if s0 == LlamaMemoryStatus::FailedPrepare || s0 == LlamaMemoryStatus::FailedCompute {
        return s0;
    }
    if s1 == LlamaMemoryStatus::FailedPrepare || s1 == LlamaMemoryStatus::FailedCompute {
        return s1;
    }
    if s0 == LlamaMemoryStatus::NoUpdate || s1 == LlamaMemoryStatus::NoUpdate {
        return LlamaMemoryStatus::NoUpdate;
    }
    LlamaMemoryStatus::Success
}

pub fn llama_memory_status_is_fail(status: LlamaMemoryStatus) -> bool {
    matches!(status, LlamaMemoryStatus::FailedPrepare | LlamaMemoryStatus::FailedCompute)
}

#[derive(Debug, Clone, Copy)]
pub struct LlamaMemoryParams {
    pub type_k: i32,
    pub type_v: i32,
    pub swa_full: bool,
}

impl Default for LlamaMemoryParams {
    fn default() -> Self {
        Self {
            type_k: 0,
            type_v: 0,
            swa_full: false,
        }
    }
}

pub trait LlamaMemoryContextI: std::fmt::Debug {
    fn next(&mut self) -> bool;
    fn apply(&mut self) -> bool;
    fn get_ubatch(&self) -> &LlamaUbatch;
    fn get_status(&self) -> LlamaMemoryStatus;
}

pub struct LlamaMemoryContext {
    ubatch: LlamaUbatch,
    status: LlamaMemoryStatus,
    done: bool,
}

impl LlamaMemoryContext {
    pub fn new(ubatch: LlamaUbatch) -> Self {
        Self {
            ubatch,
            status: LlamaMemoryStatus::Success,
            done: false,
        }
    }
}

impl std::fmt::Debug for LlamaMemoryContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaMemoryContext")
            .field("ubatch", &self.ubatch.n_tokens)
            .field("status", &self.status)
            .finish()
    }
}

impl LlamaMemoryContextI for LlamaMemoryContext {
    fn next(&mut self) -> bool {
        if self.done {
            return false;
        }
        self.done = true;
        true
    }

    fn apply(&mut self) -> bool {
        self.status == LlamaMemoryStatus::Success
    }

    fn get_ubatch(&self) -> &LlamaUbatch {
        &self.ubatch
    }

    fn get_status(&self) -> LlamaMemoryStatus {
        self.status
    }
}

pub type LlamaMemoryContextPtr = Option<Box<dyn LlamaMemoryContextI>>;

pub trait LlamaMemoryI: std::fmt::Debug {
    fn layer_filter(&self, il: i32) -> bool;
    fn layer_reuse(&self, il: i32) -> i32;
}

pub struct LlamaMemory {
    pub params: LlamaMemoryParams,
}

impl std::fmt::Debug for LlamaMemory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LlamaMemory")
            .field("params", &self.params)
            .finish()
    }
}

impl LlamaMemoryI for LlamaMemory {
    fn layer_filter(&self, _il: i32) -> bool {
        true
    }

    fn layer_reuse(&self, _il: i32) -> i32 {
        -1
    }
}