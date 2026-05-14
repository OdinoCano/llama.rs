pub const LLAMA_NGRAM_MIN: u32 = 1;
pub const LLAMA_NGRAM_MAX: u32 = 4;
pub const LLAMA_NGRAM_STATIC: u32 = 2;

pub const LLAMA_TOKEN_NULL: i32 = -1;

#[derive(Debug, Clone)]
pub struct CommonNgram {
    tokens: [i32; 4],
}

impl Default for CommonNgram {
    fn default() -> Self {
        Self {
            tokens: [LLAMA_TOKEN_NULL; 4],
        }
    }
}

impl CommonNgram {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_tokens(input: &[i32], ngram_size: usize) -> Self {
        let mut tokens = [LLAMA_TOKEN_NULL; 4];
        for (i, &token) in input.iter().take(4).enumerate() {
            if i < ngram_size {
                tokens[i] = token;
            }
        }
        Self { tokens }
    }

    pub fn token(&self, idx: usize) -> i32 {
        if idx < 4 {
            self.tokens[idx]
        } else {
            LLAMA_TOKEN_NULL
        }
    }
}

impl PartialEq for CommonNgram {
    fn eq(&self, other: &Self) -> bool {
        self.tokens == other.tokens
    }
}

pub fn token_hash(token: i32) -> usize {
    (token as usize).wrapping_mul(11400714819323198485usize)
}

pub fn ngram_hash(ngram: &CommonNgram) -> usize {
    let mut hash = token_hash(ngram.token(0));
    for i in 1..4 {
        hash ^= token_hash(ngram.token(i));
    }
    hash
}

pub type NgramCachePart = std::collections::HashMap<i32, i32>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ngram_new() {
        let ngram = CommonNgram::new();
        assert_eq!(ngram.token(0), LLAMA_TOKEN_NULL);
    }

    #[test]
    fn test_ngram_from_tokens() {
        let ngram = CommonNgram::from_tokens(&[1, 2, 3], 3);
        assert_eq!(ngram.token(0), 1);
        assert_eq!(ngram.token(1), 2);
        assert_eq!(ngram.token(2), 3);
        assert_eq!(ngram.token(3), LLAMA_TOKEN_NULL);
    }

    #[test]
    fn test_token_hash() {
        let h = token_hash(42);
        assert!(h != 0);
    }

    #[test]
    fn test_ngram_hash() {
        let ngram = CommonNgram::from_tokens(&[1, 2, 3], 3);
        let h = ngram_hash(&ngram);
        assert!(h != 0);
    }
}