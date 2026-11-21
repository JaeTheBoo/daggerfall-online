//! Port of src/world/seasonReskin.js: which pixels a season re-skin rebuilds. Seasons of the Iliac Bay answers an
//! install by re-applying every billboard batch on an archive it has ever managed (DFU's forced
//! RefreshLoadedNatureBatches). This host bakes its batches into uploads, so its answer is a teardown and rebuild of
//! each pixel that qualifies: one built under an older install that carries a managed batch. The classic winter flip
//! still marks the whole grid. A pixel the snow turned is a skin, re-skinned in place, never rebuilt.
//!
//! Keys keep the order they were marked in, as the JS's Sets do.

/// A built pixel as the re-skin reads it: the install generation it was built under, its batches' archives and its
/// map pixel.
pub struct BuiltPixel<'a> {
    pub seasons_gen: Option<u64>,
    pub batch_archives: &'a [u32],
    pub px: f64,
    pub py: f64,
}

/// The pending re-skin: pixel keys to rebuild, the whole-grid flag the classic flip raises, and the snow's skins.
#[derive(Clone, Debug, Default)]
pub struct SeasonReskin<K> {
    keys: Vec<K>,
    skins: Vec<K>,
    all: bool,
}

fn add<K: PartialEq + Clone>(v: &mut Vec<K>, k: &K) {
    if !v.contains(k) {
        v.push(k.clone());
    }
}

impl<K: PartialEq + Clone> SeasonReskin<K> {
    pub fn new() -> Self {
        SeasonReskin { keys: Vec::new(), skins: Vec::new(), all: false }
    }
    /// One pixel key qualifies.
    pub fn mark(&mut self, key: &K) {
        add(&mut self.keys, key);
    }
    /// The refresh's filter over a built grid: a pixel on an older install that also carries a batch on an archive
    /// the mod has ever managed.
    pub fn mark_stale<'a>(
        &mut self,
        generation: u64,
        manages: &dyn Fn(u32) -> bool,
        built: impl IntoIterator<Item = (&'a K, BuiltPixel<'a>)>,
    ) where
        K: 'a,
    {
        for (key, p) in built {
            if p.seasons_gen != Some(generation) && p.batch_archives.iter().any(|&a| manages(a)) {
                add(&mut self.keys, key);
            }
        }
    }
    /// The classic winter flip: every key.
    pub fn mark_all(&mut self) {
        self.all = true;
    }
    /// One pixel the snow turned: re-skinned in place.
    pub fn skin(&mut self, key: &K) {
        add(&mut self.skins, key);
    }
    /// Is there anything to re-skin at all?
    pub fn pending(&self) -> bool {
        self.all || !self.keys.is_empty() || !self.skins.is_empty()
    }
    /// The teleport's quiet path: a real unload rebuilds everything anyway.
    pub fn clear(&mut self) {
        self.all = false;
        self.keys.clear();
        self.skins.clear();
    }
    /// The keys to rebuild now (`built` the built grid's keys, in its order), the pending state spent. A marked key
    /// no longer built is dropped; a rebuilt key's skin is spent.
    pub fn take(&mut self, built: &[K]) -> Vec<K> {
        let out: Vec<K> =
            if self.all { built.to_vec() } else { self.keys.iter().filter(|k| built.contains(k)).cloned().collect() };
        self.all = false;
        self.keys.clear();
        self.skins.retain(|k| !out.contains(k));
        out
    }
    /// The skin due next: the one standing nearest `at` (the player's pixel), spent; None for none. A key no longer
    /// built (`pos` None) is dropped.
    pub fn next_skin(&mut self, pos: &dyn Fn(&K) -> Option<(f64, f64)>, at: (f64, f64)) -> Option<K> {
        let mut best: Option<(usize, f64)> = None;
        let mut i = 0;
        while i < self.skins.len() {
            let Some((px, py)) = pos(&self.skins[i]) else {
                self.skins.remove(i);
                continue;
            };
            let d = dfo_motor::jsmath::hypot2(px - at.0, py - at.1);
            if best.is_none_or(|b| d < b.1) {
                best = Some((i, d));
            }
            i += 1;
        }
        best.map(|(i, _)| self.skins.remove(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilds_and_skins_as_the_js() {
        let mut r = SeasonReskin::<&str>::new();
        let built = ["a", "b", "c"];
        let arch: [&[u32]; 3] = [&[504], &[300], &[506]];
        let gens = [Some(1), Some(1), Some(2)];
        r.mark_stale(
            2,
            &|a| a >= 500,
            built
                .iter()
                .zip(arch.iter().zip(gens))
                .map(|(k, (a, g))| (k, BuiltPixel { seasons_gen: g, batch_archives: a, px: 0.0, py: 0.0 })),
        );
        r.mark(&"gone");
        r.skin(&"c");
        r.skin(&"a");
        assert!(r.pending());
        assert_eq!(r.take(&built), ["a"]);
        // the rebuilt key's skin is spent; "c" is the one left
        let pos = |k: &&str| match *k {
            "c" => Some((5.0, 5.0)),
            _ => None,
        };
        assert_eq!(r.next_skin(&pos, (0.0, 0.0)), Some("c"));
        assert!(!r.pending());
        r.mark_all();
        assert_eq!(r.take(&built), built);
    }
}
