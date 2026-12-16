//! Whole-image measurements (BUILD_PLAN §5.1 "Stats") and the stack-prefix hash.
//!
//! A filter that needs numbers about the whole image (for example the atmospheric light of Haze Removal)
//! measures them once, on the proxy, and stores them under the hash of the stack up to and including that
//! filter. The full-resolution render and every tile find them there, so all renders agree.

use crate::stack::FilterInstance;
use alloc::vec::Vec;

/// What one filter measured. The meaning of `values` belongs to the filter.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub values: Vec<f32>,
}

impl Stats {
    pub fn one(v: f32) -> Self {
        Self {
            values: alloc::vec![v],
        }
    }
    /// Value `i`, if present.
    pub fn get(&self, i: usize) -> Option<f32> {
        self.values.get(i).copied()
    }
}

/// Measurements of one render, keyed by stack-prefix hash.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatsStore {
    entries: Vec<(u64, Stats)>,
}

impl StatsStore {
    pub fn get(&self, key: u64) -> Option<&Stats> {
        self.entries.iter().find(|e| e.0 == key).map(|e| &e.1)
    }
    pub fn insert(&mut self, key: u64, s: Stats) {
        match self.entries.iter_mut().find(|e| e.0 == key) {
            Some(e) => e.1 = s,
            None => self.entries.push((key, s)),
        }
    }
    /// Forgets everything not in `keys` (measurements of filters that changed or were removed).
    pub fn retain(&mut self, keys: &[u64]) {
        self.entries.retain(|e| keys.contains(&e.0));
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a over `bytes`, continuing from `h`.
pub fn fnv1a(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

/// `keys[i]` = hash of `stack[0..=i]` (the serialised filters; UI-only fields left out). Each key depends
/// on every filter above it, so a change in filter k changes the keys of k and everything below.
pub fn prefix_keys(stack: &[FilterInstance]) -> Vec<u64> {
    let mut h = FNV_OFFSET;
    stack
        .iter()
        .map(|f| {
            h = fnv1a(h, &f.hash_bytes());
            h
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::FilterKind;
    use crate::stack::Settings;

    #[test]
    fn keys_follow_the_prefix() {
        let mut s = Settings::default();
        s.add(FilterKind::Global).unwrap();
        s.add(FilterKind::Haze).unwrap();
        let a = prefix_keys(&s.stack);
        // UI-only changes keep the keys.
        s.stack[0].collapsed = true;
        s.stack[0].look = Some(3);
        assert_eq!(a, prefix_keys(&s.stack));
        // A change in the second filter keeps the first key only.
        s.stack[1].mix = 50.0;
        let b = prefix_keys(&s.stack);
        assert_eq!(a[0], b[0]);
        assert_ne!(a[1], b[1]);
        // A change in the first changes both.
        s.stack[0].opacity = 10.0;
        let c = prefix_keys(&s.stack);
        assert_ne!(b[0], c[0]);
        assert_ne!(b[1], c[1]);
    }

    #[test]
    fn store_keeps_only_live_keys() {
        let mut st = StatsStore::default();
        st.insert(1, Stats::one(0.5));
        st.insert(2, Stats::one(0.7));
        st.insert(1, Stats::one(0.6));
        assert_eq!(st.get(1).and_then(|s| s.get(0)), Some(0.6));
        st.retain(&[2]);
        assert!(st.get(1).is_none());
        assert_eq!(st.len(), 1);
    }
}
