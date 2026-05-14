use std::vec::Vec;
use crate::sampler::LlamaSamplerChain;

#[derive(Debug)]
pub struct SpeculativeParams {
    pub n_gram: usize,
    pub max_length: usize,
    pub threshold: f32,
}

impl Default for SpeculativeParams {
    fn default() -> Self {
        SpeculativeParams {
            n_gram: 10,
            max_length: 32,
            threshold: 0.5,
        }
    }
}

impl Clone for SpeculativeParams {
    fn clone(&self) -> Self {
        SpeculativeParams {
            n_gram: self.n_gram,
            max_length: self.max_length,
            threshold: self.threshold,
        }
    }
}

pub struct SpeculativeDraft {
    params: SpeculativeParams,
    ngram_cache: Vec<Vec<u32>>,
}

impl SpeculativeDraft {
    pub fn new(params: SpeculativeParams) -> Self {
        SpeculativeDraft {
            params,
            ngram_cache: vec![],
        }
    }

    pub fn add_tokens(&mut self, tokens: &[u32]) {
        for i in 0..tokens.len().saturating_sub(self.params.n_gram) {
            let mut ngram = Vec::with_capacity(self.params.n_gram);
            for j in 0..self.params.n_gram {
                if i + j < tokens.len() {
                    ngram.push(tokens[i + j]);
                }
            }
            if ngram.len() == self.params.n_gram {
                self.ngram_cache.push(ngram);
            }
        }
        if self.ngram_cache.len() > 10000 {
            self.ngram_cache.drain(0..5000);
        }
    }

    pub fn get_draft(&self, prefix: &[u32]) -> Vec<u32> {
        let prefix_len = prefix.len();
        if prefix_len < self.params.n_gram.saturating_sub(1) {
            return vec![];
        }

        let start = prefix_len.saturating_sub(self.params.n_gram - 1);
        for ngram in &self.ngram_cache {
            if ngram.len() >= self.params.n_gram && ngram[..self.params.n_gram - 1] == prefix[start..] {
                return vec![ngram[self.params.n_gram - 1]];
            }
        }
        vec![]
    }

    pub fn accept(&mut self, accepted: &[u32]) {
        self.add_tokens(accepted);
    }

    pub fn reset(&mut self) {
        self.ngram_cache.clear();
    }
}

pub struct SpeculativeGenerator {
    draft: SpeculativeDraft,
    target_sampler: LlamaSamplerChain,
    draft_sampler: LlamaSamplerChain,
}

impl SpeculativeGenerator {
    pub fn new(
        params: SpeculativeParams,
        target_sampler: LlamaSamplerChain,
        draft_sampler: LlamaSamplerChain,
    ) -> Self {
        SpeculativeGenerator {
            draft: SpeculativeDraft::new(params),
            target_sampler,
            draft_sampler,
        }
    }

    pub fn reset(&mut self) {
        self.draft.reset();
    }

    pub fn get_params(&self) -> &SpeculativeParams {
        &self.draft.params
    }
}

pub fn create_speculative_sampling(
    target_logits: &[f32],
    draft_logits: &[f32],
    params: &SpeculativeParams,
) -> Vec<u32> {
    let draft_len = draft_logits.len();
    let target_len = target_logits.len();

    if draft_len == 0 || target_len == 0 {
        return vec![];
    }

    let mut result = Vec::new();
    let max_draft = std::cmp::min(draft_len, params.max_length);

    for i in 0..max_draft {
        let draft_token = i;
        let target_token = if i < target_len { i } else { 0 };

        if draft_token < draft_len && target_token < target_len {
            let draft_prob = draft_logits[draft_token].exp();
            let target_prob = target_logits[target_token].exp();

            let acceptance = if target_prob > 0.0 {
                f32::min(1.0, draft_prob / target_prob * params.threshold)
            } else {
                0.0
            };

            if rand::random::<f32>() < acceptance {
                result.push(draft_token as u32);
            }
        }
    }

    result
}

pub struct SpeculativeModel {
    draft_model: Box<dyn Fn(&[u32]) -> Vec<f32>>,
    target_model: Box<dyn Fn(&[u32]) -> Vec<f32>>,
    params: SpeculativeParams,
}

impl SpeculativeModel {
    pub fn new(
        draft_model: Box<dyn Fn(&[u32]) -> Vec<f32>>,
        target_model: Box<dyn Fn(&[u32]) -> Vec<f32>>,
        params: SpeculativeParams,
    ) -> Self {
        SpeculativeModel {
            draft_model,
            target_model,
            params,
        }
    }

    pub fn generate(&self, prompt: &[u32]) -> Vec<u32> {
        let mut tokens = prompt.to_vec();
        let mut draft = SpeculativeDraft::new(self.params.clone());
        let mut all_accepted = Vec::new();

        while tokens.len() < self.params.max_length {
            let draft_tokens = draft.get_draft(&tokens);
            if draft_tokens.is_empty() {
                break;
            }

            let draft_logits = (self.draft_model)(&draft_tokens);
            let target_logits = (self.target_model)(&tokens);

            let accepted = create_speculative_sampling(
                &target_logits,
                &draft_logits,
                &self.params,
            );

            if accepted.is_empty() {
                break;
            }

            all_accepted.extend(&accepted);
            tokens.extend(&accepted);
            draft.accept(&accepted);
        }

        all_accepted
    }
}