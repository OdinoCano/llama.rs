pub const LLAMA_MAX_LAYERS: u32 = 512;
pub const LLAMA_MAX_EXPERTS: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LlamaExpertGatingFuncType {
    None = 0,
    Softmax = 1,
    Sigmoid = 2,
    SoftmaxWeight = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LlamaSwaType {
    None = 0,
    Standard = 1,
    Chunked = 2,
    Symmetric = 3,
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct LlamaHparamsPosnet {
    pub n_embd: u32,
    pub n_layer: u32,
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct LlamaHparamsConvnext {
    pub n_embd: u32,
    pub n_layer: u32,
}

#[derive(Debug, Clone)]
pub struct LlamaHparams {
    pub vocab_only: bool,
    pub no_alloc: bool,
    pub rope_finetuned: bool,
    pub use_par_res: bool,
    pub swin_norm: bool,
    pub n_ctx_train: u32,
    pub n_embd: u32,
    pub n_layer: u32,
    pub n_layer_kv_from_start: i32,
    pub n_expert: u32,
    pub n_expert_used: u32,
    pub n_rel_attn_bkts: u32,
    pub n_embd_head_k_full: u32,
    pub n_embd_head_v_full: u32,
    pub n_embd_head_k_swa: u32,
    pub n_embd_head_v_swa: u32,
    pub n_rot_full: u32,
    pub n_rot_swa: u32,
    pub n_embd_head_k_mla_impl: u32,
    pub n_embd_head_v_mla_impl: u32,
    pub posnet: LlamaHparamsPosnet,
    pub convnext: LlamaHparamsConvnext,
    pub n_shortconv_l_cache: u32,
    pub n_head_arr: Vec<u32>,
    pub n_head_kv_arr: Vec<u32>,
    pub n_ff_arr: Vec<u32>,
    pub n_layer_dense_lead: u32,
    pub n_lora_q: u32,
    pub n_lora_kv: u32,
    pub n_ff_exp: u32,
    pub n_ff_shexp: u32,
    pub n_ff_chexp: u32,
    pub n_expert_shared: u32,
    pub n_norm_groups: u32,
    pub n_expert_groups: u32,
    pub n_group_used: u32,
    pub n_group_experts: u32,
    pub expert_group_scale: f32,
    pub expert_weights_scale: f32,
    pub expert_weights_norm: bool,
    pub expert_gating_func: LlamaExpertGatingFuncType,
    pub moe_every_n_layers: u32,
    pub moe_latent_size: u32,
    pub nextn_predict_layers: u32,
    pub f_norm_eps: f32,
    pub f_norm_rms_eps: f32,
    pub f_norm_group_eps: f32,
    pub f_attn_logit_softcapping: f32,
    pub f_router_logit_softcapping: f32,
    pub f_final_logit_softcapping: f32,
    pub rescale_every_n_layers: u32,
    pub time_mix_extra_dim: u32,
    pub time_decay_extra_dim: u32,
    pub wkv_head_size: u32,
    pub token_shift_count: u32,
    pub n_lora_decay: u32,
    pub n_lora_iclr: u32,
    pub n_lora_value_res_mix: u32,
    pub n_lora_gate: u32,
    pub rope_attn_factor: f32,
    pub rope_freq_base_train: f32,
    pub rope_freq_base_train_swa: f32,
    pub rope_freq_scale_train: f32,
    pub rope_freq_scale_train_swa: f32,
    pub rope_scaling_alpha: f32,
    pub n_ctx_orig_yarn: u32,
    pub rope_yarn_log_mul: f32,
    pub yarn_ext_factor: f32,
    pub yarn_attn_factor: f32,
    pub yarn_beta_fast: f32,
    pub yarn_beta_slow: f32,
    pub rope_sections: [i32; 4],
    pub swa_type: LlamaSwaType,
    pub n_swa: u32,
    pub swa_layers: Vec<u32>,
    pub ssm_d_conv: u32,
    pub ssm_d_inner: u32,
    pub ssm_d_state: u32,
    pub ssm_dt_rank: u32,
    pub ssm_n_group: u32,
    pub n_embd_head_kda: u32,
    pub recurrent_layer_arr: Vec<bool>,
    pub ssm_dt_b_c_rms: bool,
    pub f_clamp_kqv: f32,
    pub f_max_alibi_bias: f32,
    pub f_logit_scale: f32,
    pub f_residual_scale: f32,
    pub f_embedding_scale: f32,
    pub f_attention_scale: f32,
    pub f_attn_out_scale: f32,
    pub attn_temp_length: u32,
    pub causal_attn: bool,
    pub use_alibi: bool,
    pub attn_soft_cap: bool,
    pub use_kq_norm: bool,
    pub n_cls_out: u32,
    pub n_embd_out_impl: u32,
    pub n_moe_layer_step: u32,
    pub n_no_rope_layer_step: u32,
    pub n_attn_temp_floor_scale: u32,
    pub f_attn_temp_scale: f32,
    pub f_attn_temp_offset: f32,
    pub n_altup: u32,
    pub i_altup_act: u32,
    pub laurel_rank: u32,
    pub n_embd_altup: u32,
    pub dense_2_feat_in: u32,
    pub dense_2_feat_out: u32,
    pub dense_3_feat_in: u32,
    pub dense_3_feat_out: u32,
    pub xielu_alpha_n: Vec<f32>,
    pub xielu_alpha_p: Vec<f32>,
    pub xielu_beta: Vec<f32>,
    pub xielu_eps: Vec<f32>,
    pub indexer_n_head: u32,
    pub indexer_head_size: u32,
    pub indexer_top_k: u32,
    pub n_deepstack_layers: u32,
    pub n_embd_per_layer: u32,
    pub dec_start_token_id: i32,
    pub dec_n_layer: u32,
    pub pooling_type: i32,
    pub rope_type: i32,
    pub rope_scaling_type_train: i32,
    pub swiglu_clamp_exp: Vec<f32>,
    pub swiglu_clamp_shexp: Vec<f32>,
}

impl Default for LlamaHparams {
    fn default() -> Self {
        let max_layers = LLAMA_MAX_LAYERS as usize;
        Self {
            vocab_only: false,
            no_alloc: false,
            rope_finetuned: false,
            use_par_res: false,
            swin_norm: false,
            n_ctx_train: 0,
            n_embd: 0,
            n_layer: 0,
            n_layer_kv_from_start: -1,
            n_expert: 0,
            n_expert_used: 0,
            n_rel_attn_bkts: 0,
            n_embd_head_k_full: 0,
            n_embd_head_v_full: 0,
            n_embd_head_k_swa: 0,
            n_embd_head_v_swa: 0,
            n_rot_full: 0,
            n_rot_swa: 0,
            n_embd_head_k_mla_impl: 0,
            n_embd_head_v_mla_impl: 0,
            posnet: LlamaHparamsPosnet::default(),
            convnext: LlamaHparamsConvnext::default(),
            n_shortconv_l_cache: 0,
            n_head_arr: vec![0; max_layers],
            n_head_kv_arr: vec![0; max_layers],
            n_ff_arr: vec![0; max_layers],
            n_layer_dense_lead: 0,
            n_lora_q: 0,
            n_lora_kv: 0,
            n_ff_exp: 0,
            n_ff_shexp: 0,
            n_ff_chexp: 0,
            n_expert_shared: 0,
            n_norm_groups: 0,
            n_expert_groups: 0,
            n_group_used: 0,
            n_group_experts: 0,
            expert_group_scale: 0.05,
            expert_weights_scale: 0.0,
            expert_weights_norm: false,
            expert_gating_func: LlamaExpertGatingFuncType::None,
            moe_every_n_layers: 0,
            moe_latent_size: 0,
            nextn_predict_layers: 0,
            f_norm_eps: 0.0,
            f_norm_rms_eps: 0.0,
            f_norm_group_eps: 0.0,
            f_attn_logit_softcapping: 50.0,
            f_router_logit_softcapping: 30.0,
            f_final_logit_softcapping: 30.0,
            rescale_every_n_layers: 0,
            time_mix_extra_dim: 0,
            time_decay_extra_dim: 0,
            wkv_head_size: 0,
            token_shift_count: 2,
            n_lora_decay: 0,
            n_lora_iclr: 0,
            n_lora_value_res_mix: 0,
            n_lora_gate: 0,
            rope_attn_factor: 1.0,
            rope_freq_base_train: 0.0,
            rope_freq_base_train_swa: 10000.0,
            rope_freq_scale_train: 0.0,
            rope_freq_scale_train_swa: 1.0,
            rope_scaling_alpha: 0.0,
            n_ctx_orig_yarn: 0,
            rope_yarn_log_mul: 0.0,
            yarn_ext_factor: -1.0,
            yarn_attn_factor: 1.0,
            yarn_beta_fast: 32.0,
            yarn_beta_slow: 1.0,
            rope_sections: [0; 4],
            swa_type: LlamaSwaType::None,
            n_swa: 0,
            swa_layers: vec![0; max_layers],
            ssm_d_conv: 0,
            ssm_d_inner: 0,
            ssm_d_state: 0,
            ssm_dt_rank: 0,
            ssm_n_group: 0,
            n_embd_head_kda: 0,
            recurrent_layer_arr: vec![false; max_layers],
            ssm_dt_b_c_rms: false,
            f_clamp_kqv: 0.0,
            f_max_alibi_bias: 0.0,
            f_logit_scale: 0.0,
            f_residual_scale: 0.0,
            f_embedding_scale: 0.0,
            f_attention_scale: 0.0,
            f_attn_out_scale: 0.0,
            attn_temp_length: 0,
            causal_attn: true,
            use_alibi: false,
            attn_soft_cap: false,
            use_kq_norm: false,
            n_cls_out: 1,
            n_embd_out_impl: 0,
            n_moe_layer_step: 0,
            n_no_rope_layer_step: 4,
            n_attn_temp_floor_scale: 0,
            f_attn_temp_scale: 0.0,
            f_attn_temp_offset: 0.0,
            n_altup: 4,
            i_altup_act: 0,
            laurel_rank: 64,
            n_embd_altup: 256,
            dense_2_feat_in: 0,
            dense_2_feat_out: 0,
            dense_3_feat_in: 0,
            dense_3_feat_out: 0,
            xielu_alpha_n: vec![0.0; max_layers],
            xielu_alpha_p: vec![0.0; max_layers],
            xielu_beta: vec![0.0; max_layers],
            xielu_eps: vec![0.0; max_layers],
            indexer_n_head: 0,
            indexer_head_size: 0,
            indexer_top_k: 0,
            n_deepstack_layers: 0,
            n_embd_per_layer: 0,
            dec_start_token_id: 0,
            dec_n_layer: 0,
            pooling_type: 0,
            rope_type: 0,
            rope_scaling_type_train: 0,
            swiglu_clamp_exp: vec![0.0; max_layers],
            swiglu_clamp_shexp: vec![0.0; max_layers],
        }
    }
}

impl LlamaHparams {
    pub fn set_swa_pattern(&mut self, n_pattern: u32, dense_first: bool) {
        let n_layer = self.n_layer as usize;
        for i in 0..n_layer {
            let dense = if dense_first {
                (i as u32) % n_pattern == 0
            } else {
                (i as u32) % n_pattern != 0
            };
            self.swa_layers[i] = if dense { 0 } else { 1 };
        }
    }

    pub fn is_swa_any(&self) -> bool {
        self.swa_layers.iter().any(|&x| x != 0)
    }

    pub fn n_head(&self, il: usize) -> u32 {
        if il < self.n_head_arr.len() {
            self.n_head_arr[il]
        } else {
            0
        }
    }

    pub fn n_head_kv(&self, il: usize) -> u32 {
        if il < self.n_head_kv_arr.len() {
            self.n_head_kv_arr[il]
        } else {
            0
        }
    }

    pub fn n_ff(&self, il: usize) -> u32 {
        if il < self.n_ff_arr.len() {
            self.n_ff_arr[il]
        } else {
            0
        }
    }

    pub fn n_gqa(&self, il: usize) -> u32 {
        let n_head = self.n_head(il);
        let n_head_kv = self.n_head_kv(il);
        if n_head_kv > 0 { n_head / n_head_kv } else { 0 }
    }

    pub fn n_rot(&self, il: usize) -> u32 {
        let is_swa = self.is_swa(il);
        if is_swa { self.n_rot_swa } else { self.n_rot_full }
    }

    pub fn n_embd_inp(&self) -> u32 {
        self.n_embd
    }

    pub fn n_embd_out(&self) -> u32 {
        if self.n_embd_out_impl > 0 { self.n_embd_out_impl } else { self.n_embd }
    }

    pub fn n_embd_head_k(&self, il: usize) -> u32 {
        let is_swa = self.is_swa(il);
        if is_swa { self.n_embd_head_k_swa } else { self.n_embd_head_k_full }
    }

    pub fn n_embd_head_v(&self, il: usize) -> u32 {
        let is_swa = self.is_swa(il);
        if is_swa { self.n_embd_head_v_swa } else { self.n_embd_head_v_full }
    }

    pub fn n_embd_k_gqa(&self, il: usize) -> u32 {
        self.n_embd_head_k(il) * self.n_head_kv(il)
    }

    pub fn n_embd_v_gqa(&self, il: usize) -> u32 {
        self.n_embd_head_v(il) * self.n_head_kv(il)
    }

    pub fn is_n_embd_k_gqa_variable(&self) -> bool {
        if self.n_layer <= 1 { return false; }
        let first = self.n_embd_k_gqa(0);
        for i in 1..self.n_layer as usize {
            if self.n_embd_k_gqa(i) != first { return true; }
        }
        false
    }

    pub fn is_n_embd_v_gqa_variable(&self) -> bool {
        if self.n_layer <= 1 { return false; }
        let first = self.n_embd_v_gqa(0);
        for i in 1..self.n_layer as usize {
            if self.n_embd_v_gqa(i) != first { return true; }
        }
        false
    }

    pub fn n_embd_k_gqa_max(&self) -> u32 {
        (0..self.n_layer as usize).map(|i| self.n_embd_k_gqa(i)).max().unwrap_or(0)
    }

    pub fn n_embd_v_gqa_max(&self) -> u32 {
        (0..self.n_layer as usize).map(|i| self.n_embd_v_gqa(i)).max().unwrap_or(0)
    }

    pub fn n_embd_r(&self) -> u32 {
        self.ssm_d_inner + self.time_mix_extra_dim
    }

    pub fn n_embd_s(&self) -> u32 {
        self.ssm_d_state
    }

    pub fn is_recurrent(&self, il: usize) -> bool {
        if il < self.recurrent_layer_arr.len() {
            self.recurrent_layer_arr[il]
        } else {
            false
        }
    }

    pub fn n_pos_per_embd(&self) -> u32 {
        1
    }

    pub fn is_swa(&self, il: usize) -> bool {
        if il < self.swa_layers.len() {
            self.swa_layers[il] != 0
        } else {
            false
        }
    }

    pub fn is_mla(&self) -> bool {
        self.n_embd_head_k_mla_impl > 0
    }

    pub fn n_embd_head_k_mla(&self) -> u32 {
        self.n_embd_head_k_mla_impl
    }

    pub fn n_embd_head_v_mla(&self) -> u32 {
        self.n_embd_head_v_mla_impl
    }

    pub fn has_kv(&self, il: usize) -> bool {
        if self.n_layer_kv_from_start < 0 {
            true
        } else {
            (il as i32) < self.n_layer_kv_from_start
        }
    }

    pub fn n_layer_kv(&self) -> u32 {
        if self.n_layer_kv_from_start < 0 {
            self.n_layer
        } else {
            self.n_layer_kv_from_start as u32
        }
    }

    pub fn is_masked_swa(n_swa: u32, swa_type: LlamaSwaType, p0: i32, p1: i32) -> bool {
        if p0 < 0 || p1 < 0 { return false; }

        match swa_type {
            LlamaSwaType::None => false,
            LlamaSwaType::Standard => p1 - p0 >= n_swa as i32,
            LlamaSwaType::Chunked => {
                let pos_chunk_start = (p1 / n_swa as i32) * n_swa as i32;
                p0 < pos_chunk_start
            },
            LlamaSwaType::Symmetric => {
                let half_n_swa = n_swa as i32 / 2;
                let pos_diff = p1 - p0;
                pos_diff < -half_n_swa || pos_diff > half_n_swa
            },
        }
    }

    pub fn use_mrope(&self) -> bool {
        false
    }
}