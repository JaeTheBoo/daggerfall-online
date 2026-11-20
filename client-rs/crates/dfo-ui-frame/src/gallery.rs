//! The screenshot gallery's rules (src/systems/shotGallery.js): the kept copy's size, the cap, the order the pane and
//! the loading screen read, the loading screen's pick and the store itself, in memory.
//!
//! The JS keeps the gallery in IndexedDB and falls back to this memory store when the database will not open. The
//! encoding (a JPEG and a thumbnail from a canvas) and a store on disk are the host's: it hands [`Gallery::keep`] the
//! encoded bytes.

use crate::loading::GALLERY_MAX;

/// The kept copy's long edge, in pixels.
pub const FULL_EDGE: f64 = 1920.0;
/// The thumbnail's width.
pub const THUMB_W: f64 = 320.0;
/// The kept copy's JPEG quality.
pub const JPEG_Q: f64 = 0.86;
/// The thumbnail's JPEG quality.
pub const THUMB_Q: f64 = 0.72;

/// `fitWithin`: `w` x `h` scaled to fit within `edge` on its long side, never up - whole pixels, at least 1.
pub fn fit_within(w: f64, h: f64, edge: f64) -> (f64, f64) {
    // Math.round (halves up), with `Number(x) || 0`'s NaN as 0.
    let whole = |v: f64| {
        let f = v.floor();
        if v.is_nan() {
            0.0
        } else if v - f >= 0.5 {
            f + 1.0
        } else {
            f
        }
    };
    let w = whole(w).max(1.0);
    let h = whole(h).max(1.0);
    let s = (edge / w.max(h)).min(1.0);
    (whole(w * s).max(1.0), whole(h * s).max(1.0))
}

/// One kept screenshot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShotRecord {
    pub id: u64,
    /// When it was taken (ms since the epoch).
    pub at: f64,
    pub place: String,
    pub w: f64,
    pub h: f64,
    /// In the loading screens' turn.
    pub loading: bool,
    pub blob: Vec<u8>,
    pub thumb: Vec<u8>,
}

/// `pickLoadingShot`: a uniform pick among the shots still in the loading screens' turn, or none. `roll` is [0, 1).
pub fn pick_loading_shot(list: &[ShotRecord], roll: f64) -> Option<&ShotRecord> {
    let pool: Vec<&ShotRecord> = list.iter().filter(|s| s.loading).collect();
    if pool.is_empty() {
        return None;
    }
    let i = ((roll.max(0.0) * pool.len() as f64).floor() as usize).min(pool.len() - 1);
    Some(pool[i])
}

/// `sortShots`: newest first by `at`, then by id.
pub fn sort_shots(list: &mut [ShotRecord]) {
    dfo_js::sort_by(list, |a, b| {
        let d = b.at - a.at;
        if d != 0.0 && !d.is_nan() {
            d
        } else {
            b.id as f64 - a.id as f64
        }
    });
}

/// What keeping a shot came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    Id(u64),
    /// The gallery already holds [`GALLERY_MAX`].
    Full,
}

/// `memoryGalleryBackend` with the gallery's own rules over it (`keepShot`, `setShotLoading`, `deleteShot`).
#[derive(Clone, Debug)]
pub struct Gallery {
    rows: Vec<ShotRecord>,
    next: u64,
}

impl Default for Gallery {
    fn default() -> Self {
        Self { rows: Vec::new(), next: 1 }
    }
}

impl Gallery {
    /// A store over records kept elsewhere: the next id follows the largest.
    pub fn from_records(rows: Vec<ShotRecord>) -> Self {
        let next = rows.iter().map(|r| r.id + 1).max().unwrap_or(1);
        Self { rows, next }
    }

    pub fn count(&self) -> usize {
        self.rows.len()
    }

    /// `keepShot`: a new shot, in the loading turn, unless the gallery is full.
    pub fn keep(&mut self, at: f64, place: &str, w: f64, h: f64, blob: Vec<u8>, thumb: Vec<u8>) -> Kept {
        if self.rows.len() >= GALLERY_MAX {
            return Kept::Full;
        }
        let id = self.next;
        self.next += 1;
        self.rows.push(ShotRecord { id, at, place: place.to_string(), w, h, loading: true, blob, thumb });
        Kept::Id(id)
    }

    /// `listShots`: every shot, newest first.
    pub fn list(&self) -> Vec<ShotRecord> {
        let mut v = self.rows.clone();
        sort_shots(&mut v);
        v
    }

    pub fn get(&self, id: u64) -> Option<&ShotRecord> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// `deleteShot`.
    pub fn delete(&mut self, id: u64) {
        self.rows.retain(|r| r.id != id);
    }

    /// `setShotLoading`: in or out of the loading screens' turn; false for no such shot.
    pub fn set_loading(&mut self, id: u64, on: bool) -> bool {
        match self.rows.iter_mut().find(|r| r.id == id) {
            Some(r) => {
                r.loading = on;
                true
            }
            None => false,
        }
    }

    /// `loadingShot`: the shot a loading screen stands on.
    pub fn loading_shot(&self, roll: f64) -> Option<ShotRecord> {
        pick_loading_shot(&self.list(), roll).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cap_and_the_turn() {
        let mut g = Gallery::default();
        for i in 0..GALLERY_MAX {
            assert_eq!(g.keep(i as f64, "", 1.0, 1.0, vec![], vec![]), Kept::Id(i as u64 + 1));
        }
        assert_eq!(g.keep(0.0, "", 1.0, 1.0, vec![], vec![]), Kept::Full);
        assert_eq!(g.list()[0].id, GALLERY_MAX as u64);
        for id in 1..=GALLERY_MAX as u64 {
            if id != 7 {
                g.set_loading(id, false);
            }
        }
        assert_eq!(g.loading_shot(0.99).unwrap().id, 7);
        g.delete(7);
        assert!(g.loading_shot(0.5).is_none());
        assert!(!g.set_loading(7, true));
        let g2 = Gallery::from_records(g.list());
        assert_eq!(g2.next, GALLERY_MAX as u64 + 1);
    }
}
