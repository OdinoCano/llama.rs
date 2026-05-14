/// N-gram lookup map for speculative decoding (ported from common/ngram-map.cpp).
///
/// Two algorithms:
/// 1. `NgramSimple` — pattern search in token history (no statistics).
/// 2. `NgramMap`    — full map with occurrence statistics for smarter drafting.

const MAX_VALUES: usize = 4;
const MAX_VALUE_COUNT: u16 = 16380;
const HASH_MAP_SIZE: usize = 262144; // 2^18
const LCG_FACTOR: u32 = 2_654_435_761;

// ── helpers ──────────────────────────────────────────────────────────────────

fn ngram_hash(tokens: &[u32], start: usize, len: usize) -> u32 {
    let mut hash: u32 = 0;
    for i in 0..len {
        hash = hash.wrapping_mul(LCG_FACTOR).wrapping_add(tokens[start + i]);
    }
    hash
}

// ── NgramSimple ──────────────────────────────────────────────────────────────

/// Config for the simple n-gram speculative draft.
#[derive(Debug, Clone, Copy)]
pub struct NgramSimpleConfig {
    /// Size of the n-gram pattern to match in history.
    pub size_ngram: usize,
    /// Size of the m-gram draft to emit after the match.
    pub size_mgram: usize,
}

/// Perform speculative generation by searching for `pattern = history[-n+1..] + sampled`
/// in the earlier token history and returning the `m` tokens that followed it.
pub fn ngram_simple_draft(config: &NgramSimpleConfig, tokens: &[u32], sampled: u32) -> Vec<u32> {
    let n = config.size_ngram;
    let m = config.size_mgram;
    let cur_len = tokens.len();

    if cur_len <= n + m + 1 {
        return vec![];
    }

    // Build the search pattern: last (n-1) tokens + sampled.
    let mut pattern = Vec::with_capacity(n);
    for j in (cur_len - n + 1)..cur_len {
        pattern.push(tokens[j]);
    }
    pattern.push(sampled);

    // Search backwards, skip the current position.
    let mut match_pos = 0usize;
    let limit = cur_len - n - 1;
    for j in (1..=limit).rev() {
        if tokens[j..j + n] == pattern[..] {
            match_pos = j;
            break;
        }
    }
    if match_pos == 0 {
        return vec![];
    }

    let copy_max = (cur_len - (match_pos + n)).min(m);
    if copy_max < n {
        return vec![];
    }

    tokens[match_pos + n..match_pos + n + copy_max].to_vec()
}

// ── NgramMap ─────────────────────────────────────────────────────────────────

/// Occurrence statistics for one m-gram value following a known n-gram key.
#[derive(Debug, Clone, Default)]
pub struct NgramMapValue {
    pub value_idx: usize,   // index of m-gram start in token history (0 = unused)
    pub value_num: u16,     // occurrence count
    pub n_accepted: i16,    // tokens accepted at last draft (-1 = unused)
}

/// Statistics for one n-gram key.
#[derive(Debug, Clone)]
pub struct NgramMapKey {
    pub key_idx:  usize,
    pub stat_idx: usize,
    pub key_num:  u16,
    pub values:   [NgramMapValue; MAX_VALUES],
}

impl Default for NgramMapKey {
    fn default() -> Self {
        NgramMapKey {
            key_idx:  0,
            stat_idx: 0,
            key_num:  0,
            values:   Default::default(),
        }
    }
}

/// Full n-gram map: tracks n-gram → m-gram statistics in a rolling token window.
pub struct NgramMap {
    pub size_key:   usize,
    pub size_value: usize,
    pub key_only:   bool,
    pub min_hits:   u16,

    pub keys:       Vec<NgramMapKey>,
    pub key_map:    Vec<u32>, // hash → token index

    size_last_begin:      usize,
    last_draft_created:   bool,
    last_draft_key_idx:   usize,
    last_draft_value_idx: usize,
    idx_last_check:       usize,
    key_map_last_idx:     u32,
}

impl NgramMap {
    pub fn new(size_key: usize, size_value: usize, key_only: bool, min_hits: u16) -> Self {
        NgramMap {
            size_key,
            size_value,
            key_only,
            min_hits,
            keys: Vec::new(),
            key_map: vec![0u32; HASH_MAP_SIZE],
            size_last_begin: 0,
            last_draft_created: false,
            last_draft_key_idx: 0,
            last_draft_value_idx: 0,
            idx_last_check: 0,
            key_map_last_idx: 0,
        }
    }

    /// Call before a new generation pass to refresh the map when context shrinks.
    pub fn begin(&mut self, tokens: &[u32]) {
        let size_begin = tokens.len();

        if !self.key_map.is_empty() && size_begin < self.idx_last_check {
            // Clear hash-map entries that point into the removed range.
            for entry in self.key_map.iter_mut() {
                if (*entry as usize) >= self.size_last_begin {
                    *entry = 0;
                }
            }
            self.key_map_last_idx = if self.size_last_begin > 0 {
                (self.size_last_begin - 1) as u32
            } else {
                0
            };
        }

        if size_begin < self.idx_last_check && !self.keys.is_empty() {
            self.keys.retain(|k| {
                if k.key_idx >= self.size_last_begin {
                    return false;
                }
                true
            });
            // Remove stale values from remaining keys.
            for key in self.keys.iter_mut() {
                for v in 0..MAX_VALUES {
                    if key.values[v].value_idx >= self.size_last_begin {
                        key.values[v..].rotate_left(1);
                        let last = &mut key.values[MAX_VALUES - 1];
                        last.value_idx = 0;
                        last.value_num = 0;
                    }
                }
            }
            // Drop keys with no values left.
            self.keys.retain(|k| k.values[0].value_idx != 0 || k.key_only_mode());
        }

        self.idx_last_check = size_begin;
        self.size_last_begin = size_begin;
    }

    /// Search for a draft given the current token history and the last sampled token.
    /// Appends found draft tokens to `draft`.
    pub fn draft(&mut self, inp: &[u32], sampled: u32, draft: &mut Vec<u32>) {
        self.last_draft_created   = false;
        self.last_draft_key_idx   = 0;
        self.last_draft_value_idx = 0;

        let cur_len = inp.len();
        let n = self.size_key;
        let m = self.size_value;

        if cur_len < 2 * n + m {
            return;
        }

        // Build key pattern.
        let mut key_tokens: Vec<u32> = Vec::with_capacity(n);
        for j in (cur_len - n + 1)..cur_len {
            key_tokens.push(inp[j]);
        }
        key_tokens.push(sampled);

        let mut match_pos = 0usize;

        // Hash-map fast path.
        if !self.key_map.is_empty() {
            let h = (ngram_hash(&key_tokens, 0, n) as usize) % self.key_map.len();
            let idx_key = self.key_map[h] as usize;
            if idx_key != 0 && idx_key + n + m + 1 < cur_len {
                if inp[idx_key..idx_key + n] == key_tokens[..n] {
                    match_pos = idx_key;
                }
            }
        }

        // Linear fallback.
        if match_pos == 0 && self.size_last_begin > n + m + 1 {
            let limit = self.size_last_begin - n - m - 1;
            for j in (self.key_map_last_idx as usize + 1..=limit).rev() {
                if inp[j..j + n] == key_tokens[..n] {
                    match_pos = j;
                    break;
                }
            }
        }
        if match_pos == 0 {
            let start = self.size_last_begin.max(self.key_map_last_idx as usize + 1);
            let limit = cur_len.saturating_sub(n + m + 1);
            for j in (start..=limit).rev() {
                if inp[j..j + n] == key_tokens[..n] {
                    match_pos = j;
                    break;
                }
            }
        }

        // Update hash map with newly seen n-grams.
        if !self.key_map.is_empty() {
            let start1 = (self.key_map_last_idx as usize + 1)
                .max(1)
                .min(self.size_last_begin.saturating_sub(n + m + 1));
            let end1   = self.size_last_begin.saturating_sub(n + m + 1);
            for j in start1..=end1 {
                let h = (ngram_hash(inp, j, n) as usize) % self.key_map.len();
                if self.key_map[h] == 0 {
                    self.key_map[h] = j as u32;
                }
            }
            let start2 = self.size_last_begin.max(self.key_map_last_idx as usize + 1);
            let end2   = cur_len.saturating_sub(n + m + 1);
            for j in start2..=end2 {
                let h = (ngram_hash(inp, j, n) as usize) % self.key_map.len();
                if self.key_map[h] == 0 {
                    self.key_map[h] = j as u32;
                }
            }
            let new_last = cur_len.saturating_sub(n + m + 1) as u32;
            self.key_map_last_idx = self.key_map_last_idx.max(new_last);
        }

        self.idx_last_check = cur_len;

        if match_pos == 0 {
            return;
        }

        // Find or create the key entry.
        let key_offset = self.keys.iter().position(|k| {
            inp[k.key_idx..k.key_idx + n] == key_tokens[..n]
        });
        let key_offset = key_offset.unwrap_or_else(|| {
            let mut new_key = NgramMapKey::default();
            new_key.key_idx = match_pos;
            for v in 0..MAX_VALUES {
                new_key.values[v].n_accepted = m as i16;
            }
            self.keys.push(new_key);
            self.keys.len() - 1
        });

        let key = &mut self.keys[key_offset];
        key.key_num = key.key_num.saturating_add(1).min(MAX_VALUE_COUNT);

        if self.key_only {
            let n_draft = (m as i16).min(key.values[0].n_accepted).max(0) as usize;
            for i in 0..n_draft {
                draft.push(inp[match_pos + n + i]);
            }
            self.last_draft_created   = true;
            self.last_draft_key_idx   = key_offset;
            self.last_draft_value_idx = 0;
            return;
        }

        if key.key_num < self.min_hits {
            return;
        }

        // Update value statistics.
        let stat_end = key.stat_idx;
        for i in stat_end..=match_pos {
            if inp[i..i + n] != key_tokens[..n] {
                continue;
            }
            let idx_v_begin = i + n;
            let found = (0..MAX_VALUES).find(|&v| {
                let vv = &key.values[v];
                if vv.value_idx == 0 {
                    return true; // empty slot
                }
                inp[vv.value_idx..vv.value_idx + m] == inp[idx_v_begin..idx_v_begin + m]
            });
            if let Some(slot) = found {
                if key.values[slot].value_idx == 0 {
                    key.values[slot].value_idx = idx_v_begin;
                    key.values[slot].value_num = 0;
                    key.values[slot].n_accepted = m as i16;
                }
                key.values[slot].value_num =
                    key.values[slot].value_num.saturating_add(1).min(MAX_VALUE_COUNT);
            }
        }
        key.stat_idx = match_pos;

        // Pick the value with the highest occurrence.
        let (slot_max, max_occur) = (0..MAX_VALUES)
            .map(|v| (v, key.values[v].value_num))
            .max_by_key(|&(_, n)| n)
            .unwrap_or((0, 0));

        let sum_other: u32 = (0..MAX_VALUES)
            .filter(|&v| v != slot_max)
            .map(|v| key.values[v].value_num as u32)
            .sum();

        if sum_other > 0 && (max_occur as u32) < 2 * sum_other {
            return;
        }

        let n_draft = (m as i16).min(key.values[slot_max].n_accepted).max(0) as usize;
        for i in 0..n_draft {
            draft.push(inp[match_pos + n + i]);
        }

        self.last_draft_created   = true;
        self.last_draft_key_idx   = key_offset;
        self.last_draft_value_idx = slot_max;
    }

    /// Update acceptance statistics after a draft was evaluated.
    pub fn accept(&mut self, n_accepted: u16) {
        if !self.last_draft_created {
            return;
        }
        let k = self.last_draft_key_idx;
        let v = self.last_draft_value_idx;
        self.keys[k].values[v].n_accepted = n_accepted as i16;
    }
}

// Helper — not needed externally but avoids dead_code warning inside retain closure.
impl NgramMapKey {
    fn key_only_mode(&self) -> bool {
        false // the retain keeps this for non-key_only mode; field read in begin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_draft_finds_pattern() {
        let config = NgramSimpleConfig { size_ngram: 2, size_mgram: 2 };
        // history: [1,2,3,4,1,2] sampled=3 → should find [4] after [1,2,3]
        let tokens: Vec<u32> = vec![1, 2, 3, 4, 1, 2];
        let draft = ngram_simple_draft(&config, &tokens, 3);
        assert!(!draft.is_empty());
    }

    #[test]
    fn test_simple_draft_no_match() {
        let config = NgramSimpleConfig { size_ngram: 2, size_mgram: 2 };
        let tokens: Vec<u32> = vec![1, 2, 3, 4, 5, 6];
        let draft = ngram_simple_draft(&config, &tokens, 99);
        assert!(draft.is_empty());
    }

    #[test]
    fn test_ngram_map_basic() {
        let mut map = NgramMap::new(2, 2, true, 1);
        let tokens: Vec<u32> = vec![1, 2, 3, 4, 1, 2];
        map.begin(&tokens);
        let mut draft = Vec::new();
        map.draft(&tokens, 3, &mut draft);
        // After seeing [1,2,3], draft should contain [4].
        assert!(!draft.is_empty());
    }
}
