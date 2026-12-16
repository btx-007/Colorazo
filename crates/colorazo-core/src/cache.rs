//! The preview's stack cache (BUILD_PLAN §5.1): the output of every filter of the last render, keyed by
//! `(source id, hash of stack[0..=i])`. While the user drags a slider of filter k, rendering restarts from
//! the cached output of filter k − 1.
//!
//! Memory: one image per filter. Use it for the proxy (≈ 20 MB per filter at 1600 px), not full size.

use crate::space::ImageE;
use alloc::vec::Vec;

#[derive(Clone, Debug, Default)]
pub struct StackCache {
    source: Option<u64>,
    /// `(prefix key, output of that filter)`, one per filter from the top.
    steps: Vec<(u64, ImageE)>,
}

impl StackCache {
    /// Where to start rendering and from which image: the first filter whose key differs from the cache.
    /// A new source invalidates everything.
    pub fn resume(&mut self, source: u64, keys: &[u64], src: &ImageE) -> (usize, ImageE) {
        if self.source != Some(source) {
            self.source = Some(source);
            self.steps.clear();
        }
        let same = self
            .steps
            .iter()
            .zip(keys)
            .take_while(|((k, _), key)| k == *key)
            .count();
        match same {
            0 => (0, src.clone()),
            n => (n, self.steps[n - 1].1.clone()),
        }
    }

    /// Keeps the first `n` steps.
    pub fn truncate(&mut self, n: usize) {
        self.steps.truncate(n);
    }

    pub fn push(&mut self, key: u64, out: &ImageE) {
        self.steps.push((key, out.clone()));
    }

    /// Number of cached filter outputs.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn clear(&mut self) {
        self.source = None;
        self.steps.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::testing::photo;
    use crate::registry::FilterKind;
    use crate::render::{render, render_cached, RenderCtx};
    use crate::stack::Settings;

    #[test]
    fn cached_render_equals_a_full_render() {
        let img = photo(50, 40);
        let mut s = Settings::default();
        s.add(FilterKind::Haze).unwrap();
        s.add(FilterKind::Global).unwrap();
        s.add(FilterKind::Hsl).unwrap();
        let mut cache = StackCache::default();
        let mut ctx = RenderCtx::default();
        let a = render_cached(&img, 7, &s, &mut ctx, &mut cache);
        assert_eq!(a, render(&img, &s, &mut RenderCtx::default()));
        assert_eq!(cache.len(), 3);
        // Change the last filter: the first two come from the cache.
        s.stack[2].params = FilterKind::Hsl.look(1).unwrap();
        let keys = crate::stats::prefix_keys(&s.stack);
        assert_eq!(cache.clone().resume(7, &keys, &img).0, 2);
        let b = render_cached(&img, 7, &s, &mut ctx, &mut cache);
        assert_eq!(b, render(&img, &s, &mut RenderCtx::default()));
        // Another source starts over.
        assert_eq!(cache.resume(8, &keys, &img).0, 0);
    }
}
