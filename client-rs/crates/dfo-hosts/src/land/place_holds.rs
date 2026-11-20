//! The built places' keep (src/scenes/placeHolds.js): each place (a streamed pixel, an interior, a dungeon) holds the
//! meshes, pictures and tile arrays it asks for; a place that goes is kept warm on its kind's shelf, the oldest dropped
//! past the keep; what nobody holds or pinned is freed at the next sweep, a model first so its pictures go with it.
//! The freeing itself is the renderer's (the `free` callback).

use std::collections::{HashMap, HashSet, VecDeque};

/// How many places that have gone are kept warm, by kind (DFU's TerrainDistance 3 for pixels).
pub const PLACES_KEPT: [(&str, usize); 3] = [("pixel", 49), ("interior", 4), ("dungeon", 2)];

/// What a place holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Mesh,
    Tex,
    Tile,
}
const WHATS: [What; 3] = [What::Mesh, What::Tex, What::Tile];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldState {
    Live,
    Kept,
    Dropped,
}

/// A place's hold, by id.
pub type HoldId = usize;

struct Hold {
    kind: String,
    key: String,
    state: HoldState,
    holds: HashMap<What, HashSet<String>>,
}

/// The keep of every place's holds.
#[derive(Default)]
pub struct PlaceHolds {
    held: HashMap<(What, String), u32>,
    pinned: HashSet<(What, String)>,
    loose: HashMap<What, Vec<String>>,
    mesh_tex: HashMap<String, Vec<String>>,
    keep: HashMap<String, usize>,
    shelves: HashMap<String, VecDeque<HoldId>>,
    holds: Vec<Hold>,
    /// How many places stand.
    pub live: usize,
}

impl PlaceHolds {
    pub fn new() -> Self {
        let mut p = Self::default();
        for (k, n) in PLACES_KEPT {
            p.keep.insert(k.to_string(), n);
        }
        p
    }

    fn add(&mut self, w: What, k: &str) {
        *self.held.entry((w, k.to_string())).or_default() += 1;
    }

    fn sub(&mut self, w: What, k: &str) {
        let key = (w, k.to_string());
        let n = self.held.get(&key).copied().unwrap_or(0).saturating_sub(1);
        if n > 0 {
            self.held.insert(key, n);
        } else {
            self.held.remove(&key);
            self.loose.entry(w).or_default().push(k.to_string());
        }
    }

    fn kept_or_pinned(&self, w: What, k: &str) -> bool {
        let key = (w, k.to_string());
        self.held.contains_key(&key) || self.pinned.contains(&key)
    }

    /// sweep: free what was let go and is neither held nor pinned. `free(what, key)` answers whether it freed it (a
    /// model still building is not yet freeable; pictures and tiles always are).
    pub fn sweep(&mut self, free: &mut dyn FnMut(What, &str) -> bool) {
        let meshes = self.loose.remove(&What::Mesh).unwrap_or_default();
        for k in meshes {
            if self.kept_or_pinned(What::Mesh, &k) || !free(What::Mesh, &k) {
                continue;
            }
            for t in self.mesh_tex.remove(&k).unwrap_or_default() {
                self.sub(What::Tex, &t);
            }
        }
        for w in [What::Tex, What::Tile] {
            for k in self.loose.remove(&w).unwrap_or_default() {
                if !self.kept_or_pinned(w, &k) {
                    free(w, &k);
                }
            }
        }
    }

    fn drop_hold(&mut self, id: HoldId) {
        self.holds[id].state = HoldState::Dropped;
        for w in WHATS {
            let keys = self.holds[id].holds.remove(&w).unwrap_or_default();
            for k in keys {
                self.sub(w, &k);
            }
        }
    }

    fn trim(&mut self, kind: &str) {
        let limit = self.keep.get(kind).copied().unwrap_or(0);
        while self.shelves.get(kind).is_some_and(|s| s.len() > limit) {
            let oldest = self.shelves.get_mut(kind).and_then(|s| s.pop_front()).expect("a shelf over its keep");
            self.drop_hold(oldest);
        }
    }

    /// place: a new place's hold.
    pub fn place(&mut self, kind: &str, key: &str) -> HoldId {
        self.live += 1;
        self.holds.push(Hold { kind: kind.into(), key: key.into(), state: HoldState::Live, holds: HashMap::new() });
        self.holds.len() - 1
    }

    pub fn state(&self, id: HoldId) -> HoldState {
        self.holds[id].state
    }

    /// hold: one thing a place asks for; a dropped place holds nothing (what it made comes loose).
    pub fn hold(&mut self, id: HoldId, w: What, k: &str) {
        if self.holds[id].state == HoldState::Dropped {
            if !self.kept_or_pinned(w, k) {
                self.loose.entry(w).or_default().push(k.into());
            }
            return;
        }
        if self.holds[id].holds.entry(w).or_default().insert(k.into()) {
            self.add(w, k);
        }
    }

    fn shelf_find(&self, kind: &str, key: &str) -> Option<(usize, HoldId)> {
        self.shelves.get(kind)?.iter().enumerate().find(|(_, &h)| self.holds[h].key == key).map(|(i, &h)| (i, h))
    }

    /// release: the place has gone: kept on its kind's shelf (an older keep of it gives way), the shelf trimmed.
    pub fn release(&mut self, id: HoldId, free: &mut dyn FnMut(What, &str) -> bool) {
        if self.holds[id].state != HoldState::Live {
            return;
        }
        self.live -= 1;
        self.holds[id].state = HoldState::Kept;
        let (kind, key) = (self.holds[id].kind.clone(), self.holds[id].key.clone());
        if let Some((i, older)) = self.shelf_find(&kind, &key) {
            self.shelves.get_mut(&kind).map(|s| s.remove(i));
            self.drop_hold(older);
        }
        self.shelves.entry(kind.clone()).or_default().push_back(id);
        self.trim(&kind);
        self.sweep(free);
    }

    /// settle: the place stands again, built: its last visit's keep is dropped.
    pub fn settle(&mut self, id: HoldId, free: &mut dyn FnMut(What, &str) -> bool) {
        let (kind, key) = (self.holds[id].kind.clone(), self.holds[id].key.clone());
        let Some((i, older)) = self.shelf_find(&kind, &key) else { return };
        if older == id {
            return;
        }
        self.shelves.get_mut(&kind).map(|s| s.remove(i));
        self.drop_hold(older);
        self.sweep(free);
    }

    /// rekey: a live place built under a second key is its place's from now.
    pub fn rekey(&mut self, id: HoldId, to: &str) {
        if self.holds[id].state == HoldState::Live {
            self.holds[id].key = to.into();
        }
    }

    /// pin: asked for outside any place, never freed.
    pub fn pin(&mut self, w: What, k: &str) {
        self.pinned.insert((w, k.into()));
    }

    /// meshBuilt: a model holds the pictures it uploaded while it stands; one nobody holds is loose from birth.
    pub fn mesh_built(&mut self, k: &str, pictures: Vec<String>) {
        for t in &pictures {
            self.add(What::Tex, t);
        }
        if let Some(was) = self.mesh_tex.insert(k.into(), pictures) {
            for t in was {
                self.sub(What::Tex, &t);
            }
        }
        if !self.kept_or_pinned(What::Mesh, k) {
            self.loose.entry(What::Mesh).or_default().push(k.into());
        }
    }

    /// keep: a kind's keep, the shelf brought down to it at once.
    pub fn set_keep(&mut self, kind: &str, n: usize, free: &mut dyn FnMut(What, &str) -> bool) {
        self.keep.insert(kind.into(), n);
        self.trim(kind);
        self.sweep(free);
    }

    /// How many places of a kind are kept.
    pub fn kept(&self, kind: &str) -> usize {
        self.shelves.get(kind).map_or(0, |s| s.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_warm_and_frees_the_oldest() {
        let mut freed: Vec<(What, String)> = Vec::new();
        {
            let mut free = |w: What, k: &str| {
                freed.push((w, k.to_string()));
                true
            };
            let mut p = PlaceHolds::new();
            p.set_keep("dungeon", 1, &mut free);
            let a = p.place("dungeon", "a");
            p.hold(a, What::Mesh, "m1");
            p.hold(a, What::Tile, "t1");
            p.mesh_built("m1", vec!["x".into()]);
            p.pin(What::Tile, "pinned");
            p.hold(a, What::Tile, "pinned");
            p.release(a, &mut free);
            assert_eq!(p.kept("dungeon"), 1);
            assert!(free_list(&mut p, &mut free).is_empty());
            let b = p.place("dungeon", "b");
            p.release(b, &mut free);
            assert_eq!(p.state(a), HoldState::Dropped);
        }
        assert!(freed.contains(&(What::Mesh, "m1".into())));
        assert!(freed.contains(&(What::Tex, "x".into())));
        assert!(freed.contains(&(What::Tile, "t1".into())));
        assert!(!freed.contains(&(What::Tile, "pinned".into())));
    }

    fn free_list(p: &mut PlaceHolds, free: &mut dyn FnMut(What, &str) -> bool) -> Vec<String> {
        let mut out = Vec::new();
        p.sweep(&mut |w, k| {
            out.push(k.to_string());
            free(w, k)
        });
        out
    }

    #[test]
    fn a_revisit_settles_its_old_keep() {
        let mut freed = Vec::new();
        {
            let mut free = |_: What, k: &str| {
                freed.push(k.to_string());
                true
            };
            let mut p = PlaceHolds::new();
            let a = p.place("pixel", "1,1");
            p.hold(a, What::Tile, "old");
            p.hold(a, What::Tile, "both");
            p.release(a, &mut free);
            let b = p.place("pixel", "1,1");
            p.hold(b, What::Tile, "both");
            p.settle(b, &mut free);
            assert_eq!(p.kept("pixel"), 0);
            p.release(b, &mut free);
            let c = p.place("pixel", "9,9");
            p.rekey(c, "2,2");
            assert_eq!(p.live, 1);
        }
        assert_eq!(freed, vec!["old".to_string()]);
    }
}
