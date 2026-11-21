//! A Recall anchor's landing (`src/scenes/world.js` anchorLanding): where an anchor (or an outdoor remains row's record
//! height) lands, in the frame the arrival speaks.
//!
//! A dungeon anchor's `local` is the landing: a dungeon's frame is its own, built at the same origin every mount.
//! Everything else lands off its native coordinates through the arrival origin, its height written free of the
//! streaming world's compensation and stood again on today's ground, then the live compensation put back on.
//!
//! The ground's law (`restandHeight`) is dfo-hosts `land::ground_frame::GroundFrame::restand_height`; the host hands it
//! in as `restand`, with its floating origin (`state.localFromWorld`) and compensation. `scaleOf` is applied here.

/// The prefab's terrain scale, for an anchor set before the scale stamp (`DEFAULT_TERRAIN_SCALE`,
/// src/world/terrain/terrainSampler.js).
// shortcut: private copy of dfo-hosts land::ground_frame::DEFAULT_TERRAIN_SCALE (that crate pulls in the renderer); dedupe at merge.
pub const DEFAULT_TERRAIN_SCALE: f64 = 1.5;

/// `scaleOf(stamp)`: the scale a record was written on, the prefab's where it has no stamp (NaN for none).
pub fn scale_of(stamp: f64) -> f64 {
    if stamp > 0.0 {
        stamp
    } else {
        DEFAULT_TERRAIN_SCALE
    }
}

/// The anchor's fields the landing reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    /// `insideDungeon`, as the JS reads it (truthy).
    pub inside_dungeon: bool,
    /// `local`: the dungeon frame's position, when the anchor holds one.
    pub local: Option<[f64; 3]>,
    pub native_x: f64,
    pub native_z: f64,
    /// `y`: the compensation-free height; None where it is null or missing (the JS lands it at 2).
    pub y: Option<f64>,
    /// `terrainScale`: the stamp (NaN for none).
    pub terrain_scale: f64,
    /// `groundFrame`: the frame law the height was written under (None for none).
    pub ground_frame: Option<f64>,
}

/// `anchorLanding(a)`: the landing position. `local_from_world(nx, nz)` is the floating origin's local x and z;
/// `restand(y, x, z, was, frame)` stands a height again on today's ground; `compensation_y` is the live compensation.
pub fn anchor_landing(
    a: &Anchor,
    local_from_world: impl Fn(f64, f64) -> (f64, f64),
    restand: impl Fn(f64, f64, f64, f64, Option<f64>) -> f64,
    compensation_y: f64,
) -> [f64; 3] {
    if let (true, Some(l)) = (a.inside_dungeon, a.local) {
        return l;
    }
    let (lx, lz) = local_from_world(a.native_x, a.native_z);
    [lx, restand(a.y.unwrap_or(2.0), lx, lz, scale_of(a.terrain_scale), a.ground_frame) + compensation_y, lz]
}
