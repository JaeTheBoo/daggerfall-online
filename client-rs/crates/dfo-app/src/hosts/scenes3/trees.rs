//! The near 3D trees' frame (src/scenes/treesHost.js `createTreesHost`): which built pixels' tree sets stand this frame
//! (the eye's pixel and its eight neighbours) and which let their trees go (past the 5 x 5). The picks are dfo-hosts `land::nature`.
//!
//! Low Poly Trees' door is loaded once off the frame's thread ([`TreesHost::load`]: the vendored mod's table and
//! meshes read whole) and the frame's picks stepped over the built pixels ([`TreesHost::step`]).
//! Seams: the door's GPU buffers and atlases, the billboard program's mesh mode that draws them (renderer.js
//! `_drawLowPolyTrees`), the set's trees (world/lowPolyTrees.js buildTreeSet), the jungle's door and the yards' placed
//! trees (`yard_tree_set`) are not in the app: the host answers which sets stand and which are let go.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use dfo_hosts::land::nature::{tree_set_pick, SetPick};
use dfo_scene::jungle::lpt_door::LPT_FILES;

use super::workers::LandWorker;

/// A built pixel as the trees host reads it: its key, its squared grid distance from the eye's pixel, whether its
/// translation is known this frame and whether it carries a tree set.
#[derive(Clone, Copy, Debug)]
pub struct TreePixel {
    pub px: [i32; 2],
    pub dist2: f64,
    pub has_translation: bool,
    pub has_trees: bool,
}

/// The frame's answer: the sets framed (built first where they are not) and those whose trees are let go.
#[derive(Debug, Default, PartialEq)]
pub struct TreeFrame {
    pub framed: Vec<[i32; 2]>,
    pub dropped: Vec<[i32; 2]>,
}

/// `frame(pixels)`: each pixel's pick; `low_poly_on` the mod's switch, `jungle` whether a jungle door stands.
pub fn tree_frame(pixels: &[TreePixel], low_poly_on: bool, jungle: bool) -> TreeFrame {
    let mut out = TreeFrame::default();
    if !low_poly_on && !jungle {
        return out;
    }
    for p in pixels.iter().filter(|p| p.has_trees) {
        match tree_set_pick(p.dist2, p.has_translation) {
            SetPick::Frame => out.framed.push(p.px),
            SetPick::Drop => out.dropped.push(p.px),
            SetPick::Keep => {}
        }
    }
    out
}

/// Low Poly Trees' table and meshes under the repository root `root`, read whole: the meshes' count.
pub fn load_door(root: &Path) -> Result<usize, String> {
    let read = |f: &str| std::fs::read(root.join(f)).map_err(|e| format!("{f}: {e}"));
    let table: serde_json::Value = serde_json::from_slice(&read(LPT_FILES[0])?).map_err(|e| e.to_string())?;
    let meshes = table["meshes"].as_array().map_or(0, Vec::len);
    let need = table["vertexBytes"].as_u64().ok_or("trees.json has no vertexBytes")?;
    let bin = read(LPT_FILES[1])?.len() as u64;
    if meshes == 0 || bin <= need {
        return Err(format!("{} meshes, {bin} bytes of {need}", meshes));
    }
    Ok(meshes)
}

/// The ground's built pixels as the frame reads them about the player's pixel `at`: a pixel carries a tree set when one
/// of its nature flats has a Low Poly Trees prototype (looked for only in the eye's 3 x 3, where a set is made; past it a
/// pixel is taken to carry one, so a set that stands is let go).
pub fn tree_pixels(g: &crate::exterior::Ground, at: (i32, i32)) -> Vec<TreePixel> {
    g.held_pixels()
        .map(|(p, _)| {
            let (dx, dy) = (f64::from(p.0 - at.0), f64::from(p.1 - at.1));
            let dist2 = dx * dx + dy * dy;
            let flats = g.pixel_flats(p).unwrap_or_default();
            let lpt = || flats.iter().any(|f| dfo_terrain::lpt::lpt_crown(&format!("{}_{}", f.0, f.1)).is_some());
            TreePixel { px: [p.0, p.1], dist2, has_translation: true, has_trees: dist2 > 2.0 || lpt() }
        })
        .collect()
}

/// The near 3D trees' host: the door's load and the pixels whose tree sets stand.
#[derive(Default)]
pub struct TreesHost {
    loader: Option<LandWorker<(), PathBuf, Result<usize, String>>>,
    /// The door stands (the mod is on and its files read whole).
    pub door: bool,
    /// The pixels whose sets stand.
    sets: HashSet<[i32; 2]>,
}

impl TreesHost {
    /// The door asked of a worker thread, Low Poly Trees being on (its mod's declared default).
    pub fn load(root: PathBuf) -> TreesHost {
        let mut loader = LandWorker::spawn("dfo-lpt-door", |r: PathBuf| load_door(&r));
        if let Some(w) = loader.as_mut() {
            w.post((), root);
        }
        TreesHost { loader, ..TreesHost::default() }
    }

    /// The frame's picks over the built pixels, once the door stands; the sets made and let go are kept.
    pub fn step(&mut self, pixels: &[TreePixel]) -> TreeFrame {
        for ((), got) in self.loader.as_mut().map(LandWorker::take).unwrap_or_default() {
            match got {
                Ok(_) => self.door = true,
                Err(e) => eprintln!("dfo-app: no Low Poly Trees ({e}): the flats stay flats"),
            }
            self.loader = None;
        }
        let f = tree_frame(pixels, self.door, false);
        self.sets.extend(f.framed.iter().copied());
        self.sets.retain(|p| !f.dropped.contains(p));
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_sets_stand_and_far_ones_let_go() {
        let p = |x, d| TreePixel { px: [x, 0], dist2: d, has_translation: true, has_trees: true };
        let f = tree_frame(&[p(0, 0.0), p(1, 2.0), p(2, 5.0), p(3, 9.0)], true, false);
        assert_eq!(f, TreeFrame { framed: vec![[0, 0], [1, 0]], dropped: vec![[3, 0]] });
        assert_eq!(tree_frame(&[p(0, 0.0)], false, false), TreeFrame::default(), "no door, no trees");
    }

    #[test]
    fn the_door_loads_off_the_frame_and_then_sets_stand() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        assert!(load_door(&root).is_ok_and(|n| n > 0), "the vendored trees read whole");
        let mut h = TreesHost::load(root);
        let p = TreePixel { px: [1, 0], dist2: 1.0, has_translation: true, has_trees: true };
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !h.door && std::time::Instant::now() < until {
            h.step(&[]);
            std::thread::yield_now();
        }
        assert_eq!(h.step(&[p]).framed, vec![[1, 0]]);
        assert!(h.sets.contains(&[1, 0]));
        h.step(&[TreePixel { dist2: 9.0, ..p }]);
        assert!(h.sets.is_empty(), "let go past the 5 x 5");
    }
}
