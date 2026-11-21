//! The near 3D trees' frame (src/scenes/treesHost.js `createTreesHost`): which built pixels' tree sets stand this frame
//! (the eye's pixel and its eight neighbours) and which let their trees go (past the 5 x 5). The picks are dfo-hosts `land::nature`.
//!
//! Seams: Low Poly Trees' and the jungle's doors (their atlases, their far pictures' handles and the renderer's slot)
//! and the yards' placed trees (`yard_tree_set`) are not stood in the app; the host answers which sets the slot takes and which it drops.

use dfo_hosts::land::nature::{tree_set_pick, SetPick};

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
}
