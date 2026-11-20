//! The trees and plants the land hosts stand, their display side: a yard's placed nature flats and low-poly trees
//! (src/scenes/yardNature.js), the pixels whose tree sets the trees host frames (src/scenes/treesHost.js) and the
//! jungle's roadside pairs left standing (src/scenes/roadsidePairs.js). The pictures and the sway come in from their
//! own homes (src/world/naturePicture.js, src/systems/wind/windDrive.js, src/systems/windfall.js).

/// src/world/lowPolyTrees.js LPT_SET_FLOATS: [handle, x, y, z, scale, yaw].
pub const LPT_SET_FLOATS: usize = 6;
/// src/world/lowPolyTrees.js LPT_SCALE_MAX: a far picture is painted at this scale.
pub const LPT_SCALE_MAX: f64 = 1.4;

/// src/world/climateSwaps.js SEASON.Winter.
pub const SEASON_WINTER: u32 = 1;
const NATURE_WINTER_SETS: [u32; 4] = [504, 506, 508, 510];
const NATURE_SETS: [u32; 8] = [500, 501, 502, 503, 504, 506, 508, 510];

/// src/world/climateSwaps.js `getNatureArchive`: a nature set's archive for the season (a winter set's snowy one in Winter); an
/// archive no set names is the temperate woodland's, or itself past 511.
pub fn get_nature_archive(base: u32, season: u32) -> u32 {
    if !NATURE_SETS.contains(&base) {
        return if base > 511 { base } else { 504 };
    }
    if season == SEASON_WINTER && NATURE_WINTER_SETS.contains(&base) {
        base + 1
    } else {
        base
    }
}

/// The parts of a yard piece the nature law reads.
#[derive(Clone, Debug, Default)]
pub struct YardPiece {
    pub model: Option<u32>,
    pub flat: Option<[u32; 2]>,
    pub item: bool,
    pub pos: [f64; 3],
    pub rot: [f64; 3],
    pub scale: f64,
    pub mirrored: bool,
}

/// `isNaturePiece`: a flat of a nature archive with no model and no item behind it.
pub fn is_nature_piece(p: &YardPiece) -> bool {
    p.model.is_none() && !p.item && p.flat.is_some_and(|f| (500..=511).contains(&f[0]))
}

/// `yardNatureFlat`: the flat's archive for the season, its record as it is.
pub fn yard_nature_flat(flat: [u32; 2], season: u32) -> [u32; 2] {
    [get_nature_archive(flat[0], season), flat[1]]
}

/// `yardTreeYaw`: a piece's turn about the up axis (radians) from its first rotation (degrees).
pub fn yard_tree_yaw(p: &YardPiece) -> f64 {
    let r = p.rot[0];
    (if r.is_nan() { 0.0 } else { r }) * (std::f64::consts::PI / 180.0)
}

/// A yard's tree as the trees host draws it.
#[derive(Clone, Debug)]
pub struct YardTree<H> {
    pub handle: H,
    pub pos: [f64; 3],
    pub scale: f64,
    pub yaw: f64,
}

/// `yardTreeSet`: a yard's trees as one tree set: its distinct handles, the packed rows and the centres.
pub fn yard_tree_set<H: PartialEq + Clone>(trees: &[YardTree<H>]) -> (Vec<H>, Vec<f32>, Vec<[f64; 3]>) {
    let mut handles: Vec<H> = Vec::new();
    let mut out = Vec::with_capacity(trees.len() * LPT_SET_FLOATS);
    for t in trees {
        let h = handles.iter().position(|x| *x == t.handle).unwrap_or_else(|| {
            handles.push(t.handle.clone());
            handles.len() - 1
        });
        out.extend([h as f64, t.pos[0], t.pos[1], t.pos[2], t.scale, t.yaw].map(|v| v as f32));
    }
    (handles, out, trees.iter().map(|t| t.pos).collect())
}

/// How a yard's nature piece is drawn: a flat (its size, negative width where it is mirrored) or a far tree picture
/// (its size at LPT_SCALE_MAX and the per-instance scale), with its spot in the scene.
#[derive(Clone, Debug, PartialEq)]
pub enum YardDraw {
    Flat { size: [f64; 2], at: [f64; 3] },
    Tree { size: [f64; 2], scale: f64, at: [f64; 3] },
}

/// `stand`'s draw: the picture's size (`far` true where a far 3D tree stands for it, its size the far picture's) at
/// the piece's scale, at the yard's spot `at`. Also the size the piece's box is measured by.
pub fn yard_draw(p: &YardPiece, pic_size: [f64; 2], far: bool, at: [f64; 3]) -> (YardDraw, [f64; 2]) {
    let where_ = [at[0] + p.pos[0], at[1] + p.pos[1], at[2] + p.pos[2]];
    let base = if far { [pic_size[0] / LPT_SCALE_MAX, pic_size[1] / LPT_SCALE_MAX] } else { pic_size };
    let size = [base[0] * p.scale, base[1] * p.scale];
    let draw = if far {
        YardDraw::Tree { size: pic_size, scale: p.scale / LPT_SCALE_MAX, at: where_ }
    } else {
        YardDraw::Flat { size: if p.mirrored { [-size[0], size[1]] } else { size }, at: where_ }
    };
    (draw, size)
}

/// What the trees host does with a pixel's tree set this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetPick {
    /// Within the eye's eight neighbours: built (if not yet) and framed.
    Frame,
    /// Past the next ring: its built trees let go.
    Drop,
    /// Kept as it is, not framed.
    Keep,
}

/// `createTreesHost().frame`'s pick for a pixel `dist2` grid squares from the eye (squared), with its translation
/// known or not.
pub fn tree_set_pick(dist2: f64, has_translation: bool) -> SetPick {
    if dist2 > 2.0 {
        return if dist2 > 8.0 { SetPick::Drop } else { SetPick::Keep };
    }
    if has_translation {
        SetPick::Frame
    } else {
        SetPick::Keep
    }
}

/// `keptPairs`: the roadside pairs whose trees both stand (`keep(x, z)`), a felled or lone tree leaving none.
pub fn kept_pairs<P>(pairs: Vec<P>, trees: impl Fn(&P) -> Vec<(f64, f64)>, keep: impl Fn(f64, f64) -> bool) -> Vec<P> {
    pairs.into_iter().filter(|p| trees(p).into_iter().all(|(x, z)| keep(x, z))).collect()
}
