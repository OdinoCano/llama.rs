use std::os::raw::c_int;

pub const LLAMA_MAX_SEQ: u32 = 256;

#[derive(Debug, Clone)]
#[repr(C)]
pub struct LlamaCparams {
    pub n_ctx: u32,
    pub n_ctx_seq: u32,
    pub n_batch: u32,
    pub n_ubatch: u32,
    pub n_seq_max: u32,
    pub n_threads: c_int,
    pub n_threads_batch: c_int,
    pub rope_freq_base: f32,
    pub rope_freq_scale: f32,
    pub n_ctx_orig_yarn: u32,
    pub yarn_ext_factor: f32,
    pub yarn_attn_factor: f32,
    pub yarn_beta_fast: f32,
    pub yarn_beta_slow: f32,
    pub embeddings: bool,
    pub causal_attn: bool,
    pub offload_kqv: bool,
    pub flash_attn: bool,
    pub auto_fa: bool,
    pub fused_gdn_ar: bool,
    pub fused_gdn_ch: bool,
    pub auto_fgdn: bool,
    pub no_perf: bool,
    pub warmup: bool,
    pub op_offload: bool,
    pub kv_unified: bool,
    pub pipeline_parallel: bool,
    pub pooling_type: i32,
    pub cb_eval: Option<extern "C" fn(*mut std::ffi::c_void, i32, *const f32, *const f32, bool)>,
    pub cb_eval_user_data: *mut std::ffi::c_void,
}

impl Default for LlamaCparams {
    fn default() -> Self {
        Self {
            n_ctx: 0,
            n_ctx_seq: 0,
            n_batch: 0,
            n_ubatch: 0,
            n_seq_max: 0,
            n_threads: 0,
            n_threads_batch: 0,
            rope_freq_base: 10000.0,
            rope_freq_scale: 1.0,
            n_ctx_orig_yarn: 0,
            yarn_ext_factor: 0.0,
            yarn_attn_factor: 0.0,
            yarn_beta_fast: 0.0,
            yarn_beta_slow: 0.0,
            embeddings: false,
            causal_attn: true,
            offload_kqv: true,
            flash_attn: false,
            auto_fa: false,
            fused_gdn_ar: false,
            fused_gdn_ch: false,
            auto_fgdn: false,
            no_perf: false,
            warmup: false,
            op_offload: false,
            kv_unified: false,
            pipeline_parallel: false,
            pooling_type: 0,
            cb_eval: None,
            cb_eval_user_data: std::ptr::null_mut(),
        }
    }
}

#[no_mangle]
pub extern "C" fn llama_max_parallel_sequences() -> usize {
    LLAMA_MAX_SEQ as usize
}