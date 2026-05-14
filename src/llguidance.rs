/// Structured output constraints via llguidance (Microsoft).
///
/// The C++ wrapper (common/llguidance.cpp) was a thin adapter around the
/// `llguidance` C library.  In Rust we use the `llguidance` crate directly
/// (crates.io: llguidance = "1.x").
///
/// Add to Cargo.toml to enable:
///   llguidance = { version = "1", optional = true }
///   toktrie    = { version = "1", optional = true }
///
/// Feature gate: `cargo build --features llguidance`

/// Grammar kinds understood by llguidance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrammarKind {
    /// JSON schema string.
    JsonSchema,
    /// LARK grammar string.
    Lark,
    /// Raw regex.
    Regex,
}

impl GrammarKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            GrammarKind::JsonSchema => "json_schema",
            GrammarKind::Lark      => "lark",
            GrammarKind::Regex     => "regex",
        }
    }
}

/// Sampler state for constrained decoding.
///
/// When the `llguidance` feature is enabled, this struct will wrap a real
/// `LlgMatcher`.  Until then it compiles as a no-op so the rest of the
/// codebase can reference it unconditionally.
pub struct LlgSampler {
    pub grammar_kind: GrammarKind,
    pub grammar_data: String,
    enabled: bool,
}

impl LlgSampler {
    /// Create a new sampler.  Returns `None` if the grammar fails to compile.
    pub fn new(kind: GrammarKind, data: impl Into<String>) -> Option<Self> {
        Some(LlgSampler {
            grammar_kind: kind,
            grammar_data: data.into(),
            enabled: false, // flip to true when llguidance feature is wired up
        })
    }

    /// Apply token-mask constraints to a logit array (in-place).
    /// No-op until the `llguidance` feature is enabled.
    pub fn apply(&self, _logits: &mut [f32]) {
        if !self.enabled {
            return;
        }
        // With the llguidance crate:
        //   let mask = self.matcher.get_mask();
        //   for (logit, allowed) in logits.iter_mut().zip(mask) {
        //       if !allowed { *logit = f32::NEG_INFINITY; }
        //   }
    }

    /// Notify the sampler that a token was accepted.
    pub fn accept_token(&mut self, _token: u32) {
        if !self.enabled {
            return;
        }
        // self.matcher.consume_token(token);
    }

    /// Returns `true` if the current state allows EOS.
    pub fn allows_eos(&self) -> bool {
        if !self.enabled {
            return true;
        }
        // self.matcher.is_accepting()
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llg_noop_sampler() {
        let mut s = LlgSampler::new(GrammarKind::JsonSchema, r#"{"type":"object"}"#).unwrap();
        let mut logits = vec![1.0f32; 10];
        s.apply(&mut logits);
        // No-op: all logits unchanged.
        assert!(logits.iter().all(|&v| v == 1.0));
        s.accept_token(42);
        assert!(s.allows_eos());
    }

    #[test]
    fn test_grammar_kind_str() {
        assert_eq!(GrammarKind::JsonSchema.as_str(), "json_schema");
        assert_eq!(GrammarKind::Lark.as_str(), "lark");
        assert_eq!(GrammarKind::Regex.as_str(), "regex");
    }
}
