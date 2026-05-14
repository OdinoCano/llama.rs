use std::collections::HashMap;

const EMPTY: i32 = -1;

pub struct CommonNgramMod {
    n: usize,
    used: usize,
    entries: Vec<i32>,
    keys: HashMap<usize, Vec<i32>>,
}

impl CommonNgramMod {
    pub fn new(n: u16, size: usize) -> Self {
        Self {
            n: n as usize,
            used: 0,
            entries: vec![EMPTY; size],
            keys: HashMap::new(),
        }
    }

    pub fn idx(&self, tokens: &[i32]) -> usize {
        let mut hash: usize = 0;
        for (_i, &token) in tokens.iter().enumerate().take(self.n) {
            hash = hash.wrapping_mul(31).wrapping_add(token as usize);
        }
        hash % self.entries.len()
    }

    pub fn add(&mut self, tokens: &[i32]) {
        let index = self.idx(tokens);
        if self.entries[index] == EMPTY {
            self.used += 1;
        }
        self.entries[index] = tokens.iter().take(self.n).sum();
        self.keys.insert(index, tokens.iter().take(self.n).cloned().collect());
    }

    pub fn get(&self, tokens: &[i32]) -> i32 {
        let index = self.idx(tokens);
        if let Some(key) = self.keys.get(&index) {
            if key == &tokens.iter().take(self.n).cloned().collect::<Vec<_>>() {
                return self.entries[index];
            }
        }
        EMPTY
    }

    pub fn reset(&mut self) {
        self.entries.fill(EMPTY);
        self.keys.clear();
        self.used = 0;
    }

    pub fn get_n(&self) -> usize {
        self.n
    }

    pub fn get_used(&self) -> usize {
        self.used
    }

    pub fn size(&self) -> usize {
        self.entries.len()
    }

    pub fn size_bytes(&self) -> usize {
        self.entries.len() * std::mem::size_of::<i32>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ngram_mod_new() {
        let ngram = CommonNgramMod::new(3, 100);
        assert_eq!(ngram.get_n(), 3);
        assert_eq!(ngram.size(), 100);
        assert_eq!(ngram.get_used(), 0);
    }

    #[test]
    fn test_ngram_mod_add_get() {
        let mut ngram = CommonNgramMod::new(2, 100);
        ngram.add(&[1, 2]);
        assert!(ngram.get(&[1, 2]) != EMPTY);
        assert_eq!(ngram.get_used(), 1);
    }

    #[test]
    fn test_ngram_mod_reset() {
        let mut ngram = CommonNgramMod::new(2, 100);
        ngram.add(&[1, 2]);
        ngram.reset();
        assert_eq!(ngram.get_used(), 0);
    }
}