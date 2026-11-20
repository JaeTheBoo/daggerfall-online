//! Low Poly Trees' door in the game (src/systems/lowPolyTreesAssets.js): the pictures a season paints over a classic
//! record, a submesh's alpha, the eye's regather test, the bands an atlas level uploads in, and the sweep that gives
//! back the far pictures and atlases nobody holds.
//!
//! The door's fetches, its GPU buffers and the paint itself (src/world/lowPolyTrees.js paintAtlas, impostorSteps,
//! gatherNear, cullNear) are not here: the host runs them and keeps its handles and atlases in a [`TreeDoor`].

use std::collections::{HashMap, HashSet};

/// The eye moves this far (m) before the near set is gathered again.
pub const LPT_REGATHER_M: f64 = 3.0;
/// Seconds a handle no pixel holds (and an atlas no live handle reads) is kept before it is given back.
pub const LPT_IDLE_S: f64 = 30.0;
/// Seconds an atlas's CPU picture is kept after a far picture was last drawn from it.
pub const LPT_PIC_IDLE_S: f64 = 10.0;
/// Rows of an atlas's level uploaded between breaths.
pub const LPT_ATLAS_BAND: usize = 128;
/// The vendored mod's files, from the repository root.
pub const LPT_FILES: [&str; 3] = [
    "vendor/low-poly-trees/Trees/trees.json",
    "vendor/low-poly-trees/Trees/trees.bin",
    "vendor/low-poly-trees/Trees/atlases.bin",
];

/// `nearestRgba`: a top-down RGBA picture resampled (nearest) to `w` x `h`. The same size comes back unchanged.
pub fn nearest_rgba(pw: usize, ph: usize, pic: &[u8], w: usize, h: usize) -> Vec<u8> {
    if pw == w && ph == h {
        return pic.to_vec();
    }
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        let sy = (ph - 1).min(((y as f64 + 0.5) * ph as f64 / h as f64).floor() as usize);
        for x in 0..w {
            let sx = (pw - 1).min(((x as f64 + 0.5) * pw as f64 / w as f64).floor() as usize);
            let s = (sy * pw + sx) * 4;
            data[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&pic[s..s + 4]);
        }
    }
    data
}

/// `topDownOf`: a port-order (bottom-up) colour picture back top-down, its alpha cut to 0 or 255 as a flat's is.
pub fn top_down_of(w: usize, h: usize, src: &[u8]) -> Vec<u8> {
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let s = ((h - 1 - y) * w + x) * 4;
            let d = (y * w + x) * 4;
            data[d..d + 3].copy_from_slice(&src[s..s + 3]);
            data[d + 3] = if src[s + 3] >= 128 { 255 } else { 0 };
        }
    }
    data
}

/// `lptAlphaOf`: a submesh's alpha multiplier - 0 an opaque card, else what brings its cut to the flats' 0.5.
pub fn lpt_alpha_of(opaque: bool, cutoff: Option<f64>) -> f64 {
    if opaque {
        0.0
    } else {
        0.5 / 1e-3f64.max(cutoff.unwrap_or(0.5))
    }
}

/// The frame's regather test: the eye moved more than [`LPT_REGATHER_M`] on the ground since the last gather.
pub fn eye_moved(last: Option<[f64; 3]>, eye: [f64; 3]) -> bool {
    last.is_none_or(|l| dfo_js::jsmath::hypot(&[eye[0] - l[0], eye[2] - l[2]]) > LPT_REGATHER_M)
}

/// `uploadAtlas`'s bands for one level of `w` x `h` top-down rows: each `(dst_row, band)` - the rows flipped bottom-up
/// (a mesh's uv v=0 is its picture's bottom), [`LPT_ATLAS_BAND`] rows a band, `dst_row` its first row in the texture.
pub fn atlas_bands(w: usize, h: usize, data: &[u8]) -> Vec<(usize, Vec<u8>)> {
    let row = w * 4;
    let mut out = Vec::new();
    let mut y0 = 0;
    while y0 < h {
        let y1 = h.min(y0 + LPT_ATLAS_BAND);
        let mut band = vec![0u8; (y1 - y0) * row];
        for y in y0..y1 {
            let d = (y1 - 1 - y) * row;
            band[d..d + row].copy_from_slice(&data[y * row..(y + 1) * row]);
        }
        out.push((h - y1, band));
        y0 = y1;
    }
    out
}

/// A prototype's handle under a source (`farPicture`'s entry): who holds it and which atlases it reads.
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    /// Pixels standing a batch of its far pictures.
    pub refs: u32,
    /// When the last holder let it go (ms).
    pub idle_at: f64,
    /// `${atlas}|${source}` of each atlas it reads.
    pub atlas_keys: Vec<String>,
    /// Its far picture's texture, `(archive, record)`; none for a near-only handle.
    pub far: Option<(u32, String)>,
}

/// An atlas under a source.
#[derive(Clone, Debug, PartialEq)]
pub struct Atlas {
    /// When a live handle last read it (ms).
    pub last_live: f64,
    /// When a far picture was last drawn from its CPU picture (ms).
    pub pic_at: f64,
    /// Its CPU picture is held.
    pub has_pic: bool,
    /// Its picture is being painted.
    pub painting: bool,
    /// Its texture is uploaded.
    pub has_tex: bool,
}

/// A handle still being made: the atlases it will read.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    Pending { atlas_keys: Vec<String>, settled: bool },
    Ready(Handle),
}

/// What a sweep gives back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Freed {
    /// Far pictures to release (`renderer.releaseTexture`).
    pub far_pictures: Vec<(u32, String)>,
    /// Atlases whose texture to release; their keys are gone from the door.
    pub atlases: Vec<String>,
    /// Atlases whose CPU picture was let go.
    pub pictures: Vec<String>,
}

/// The door's bookkeeping: handles by `${proto.key}|${source}`, atlases by `${atlas}|${source}`.
#[derive(Clone, Debug, Default)]
pub struct TreeDoor {
    pub handles: HashMap<String, Entry>,
    pub atlases: HashMap<String, Atlas>,
    last_sweep: Option<f64>,
}

impl TreeDoor {
    /// `acquire`: a pixel stands a batch of the handle's far pictures.
    pub fn acquire(&mut self, key: &str) {
        if let Some(Entry::Ready(h)) = self.handles.get_mut(key) {
            h.refs += 1;
        }
    }

    /// `release`: the pixel lets it go; the last one starts its idle clock.
    pub fn release(&mut self, key: &str, now: f64) {
        if let Some(Entry::Ready(h)) = self.handles.get_mut(key) {
            h.refs = h.refs.saturating_sub(1);
            if h.refs == 0 {
                h.idle_at = now;
            }
        }
    }

    /// The frame's sweep, at most once a second: `sweep` when a second has passed since the last.
    pub fn tick(&mut self, t: f64) -> Option<Freed> {
        if self.last_sweep.is_some_and(|l| t - l <= 1000.0) {
            return None;
        }
        Some(self.sweep(t))
    }

    /// `sweep`: handles no pixel held for [`LPT_IDLE_S`], atlases no live handle reads for as long, and the CPU
    /// pictures of atlases nothing new was drawn from for [`LPT_PIC_IDLE_S`].
    pub fn sweep(&mut self, t: f64) -> Freed {
        self.last_sweep = Some(t);
        let mut freed = Freed::default();
        let mut live = HashSet::new();
        let mut gone = Vec::new();
        for (key, e) in &self.handles {
            match e {
                Entry::Ready(h) if h.refs == 0 && t - h.idle_at > LPT_IDLE_S * 1000.0 => gone.push(key.clone()),
                Entry::Ready(h) => live.extend(h.atlas_keys.iter().cloned()),
                Entry::Pending { atlas_keys, settled: false } => live.extend(atlas_keys.iter().cloned()),
                Entry::Pending { .. } => {}
            }
        }
        for key in gone {
            if let Some(Entry::Ready(h)) = self.handles.remove(&key) {
                freed.far_pictures.extend(h.far);
            }
        }
        let mut keys: Vec<String> = self.atlases.keys().cloned().collect();
        keys.sort();
        for key in keys {
            let a = self.atlases.get_mut(&key).expect("listed");
            if live.contains(&key) {
                a.last_live = t;
                if a.has_pic && !a.painting && t - a.pic_at > LPT_PIC_IDLE_S * 1000.0 {
                    a.has_pic = false;
                    freed.pictures.push(key);
                }
                continue;
            }
            if t - a.last_live > LPT_IDLE_S * 1000.0 && !a.painting {
                self.atlases.remove(&key);
                freed.atlases.push(key);
            }
        }
        freed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(refs: u32, idle_at: f64, atlases: &[&str]) -> Entry {
        Entry::Ready(Handle {
            refs,
            idle_at,
            atlas_keys: atlases.iter().map(|s| s.to_string()).collect(),
            far: Some((504, "3#lpt".into())),
        })
    }
    fn atlas(last_live: f64, pic_at: f64) -> Atlas {
        Atlas { last_live, pic_at, has_pic: true, painting: false, has_tex: true }
    }

    #[test]
    fn the_sweep_gives_back_what_nobody_holds() {
        let mut d = TreeDoor::default();
        d.handles.insert("a|".into(), ready(0, 0.0, &["A|"]));
        d.handles.insert("b|".into(), ready(1, 0.0, &["B|"]));
        d.atlases.insert("A|".into(), atlas(0.0, 0.0));
        d.atlases.insert("B|".into(), atlas(0.0, 0.0));
        // 20 s: nothing idle long enough; B's picture past its 10 s is let go, A's too (A still live via its handle).
        let f = d.sweep(20_000.0);
        assert!(f.far_pictures.is_empty() && f.atlases.is_empty());
        assert_eq!(f.pictures, ["A|", "B|"]);
        // 31 s: handle a idle 31 s goes; its atlas is no longer live but was live at 20 s.
        let f = d.sweep(31_000.0);
        assert_eq!(f.far_pictures, [(504, "3#lpt".to_string())]);
        assert!(f.atlases.is_empty());
        let f = d.sweep(51_000.0);
        assert_eq!(f.atlases, ["A|"]);
        assert!(d.atlases.contains_key("B|"));
    }

    #[test]
    fn a_release_starts_the_idle_clock_and_the_tick_runs_once_a_second() {
        let mut d = TreeDoor::default();
        d.handles.insert("a|".into(), ready(0, 0.0, &[]));
        d.acquire("a|");
        d.release("a|", 5000.0);
        assert!(d.tick(1000.0).is_some());
        assert!(d.tick(1500.0).is_none());
        assert!(d.tick(34_000.0).unwrap().far_pictures.is_empty());
        assert_eq!(d.tick(35_001.0).unwrap().far_pictures.len(), 1);
    }

    #[test]
    fn the_regather_and_the_bands() {
        assert!(eye_moved(None, [0.0; 3]));
        assert!(!eye_moved(Some([0.0, 0.0, 0.0]), [3.0, 50.0, 0.0]));
        assert!(eye_moved(Some([0.0, 0.0, 0.0]), [3.0, 0.0, 0.1]));
        let h = 300;
        let data: Vec<u8> = (0..h).flat_map(|y| [y as u8; 4]).collect();
        let bands = atlas_bands(1, h, &data);
        assert_eq!(bands.iter().map(|b| b.0).collect::<Vec<_>>(), [172, 44, 0]);
        assert_eq!(bands[0].1[0], 127);
        assert_eq!(bands[2].1[0], (299u32 % 256) as u8);
    }
}
