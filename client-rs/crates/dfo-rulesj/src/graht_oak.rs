//! The graht-oak's mesh law (src/world/jungle/grahtOakMesh.js), the half the host and the bodies read and that
//! dfo-scene's `jungle::graht` does not already hold: the per-LOD detail (GRAHT_DETAIL), the submeshes' order
//! (GRAHT_SUBS), the trunk's axis (trunkAxis) and the buttress's whole section (finSection's snake, inner edge and
//! thicknesses), and the trunk's radius on V8's Math.pow and Math.exp ([`trunk_radius`]: dfo-scene's
//! `graht_trunk_radius` runs libm's and can land an ulp off). The seed and the skeleton are dfo-scene's
//! (`graht_seed`, `graht_skeleton`), proved here against the JS too; the vertex building (grahtOakMesh, icosphere, the
//! masses, cards and lianas) is dfo-scene's to draw.

use dfo_motor::camera::pow;
use dfo_motor::jsmath::{exp, sin};
use dfo_scene::jungle::graht::{Fin, Trunk};

pub use dfo_scene::jungle::graht::GRAHT_VARIANTS;
/// The LODs every variant is made at.
pub const GRAHT_LODS: usize = 3;
/// A mesh's submeshes, in order: its bark, its leaves (the crown's masses) and its cards (cut by their alpha).
pub const GRAHT_SUBS: [&str; 3] = ["bark", "leaves", "cards"];
/// GRAHT_SHAPE.fins.thick: a buttress's thickness at the trunk and at its edge (m).
const FIN_THICK: [f64; 2] = [3.4, 0.9];

/// One LOD's detail: the trunk's sides, a limb's sides and segments, a mass's subdivisions, and what it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    pub trunk_sides: u32,
    pub limb_sides: u32,
    pub limb_segments: u32,
    pub blob_sub: u32,
    pub roots: bool,
    pub fins: bool,
    pub cards: u32,
    pub vines: bool,
    pub merged: bool,
    pub forks: bool,
}

/// GRAHT_DETAIL, by LOD.
pub const GRAHT_DETAIL: [Detail; GRAHT_LODS] = [
    Detail {
        trunk_sides: 16,
        limb_sides: 6,
        limb_segments: 6,
        blob_sub: 1,
        roots: true,
        fins: true,
        cards: 7,
        vines: true,
        merged: false,
        forks: true,
    },
    Detail {
        trunk_sides: 10,
        limb_sides: 5,
        limb_segments: 4,
        blob_sub: 0,
        roots: false,
        fins: true,
        cards: 2,
        vines: false,
        merged: false,
        forks: true,
    },
    Detail {
        trunk_sides: 6,
        limb_sides: 3,
        limb_segments: 1,
        blob_sub: 0,
        roots: false,
        fins: false,
        cards: 0,
        vines: false,
        merged: true,
        forks: false,
    },
];

/// trunkAxis: the trunk's axis at height y (its gentle lean, nothing at the ground).
pub fn trunk_axis(t: &Trunk, y: f64) -> [f64; 3] {
    let yy = y.max(0.0);
    [
        t.lean[0] * (sin(yy / t.lean_k[0] + t.lean_p[0]) - sin(t.lean_p[0])),
        y,
        t.lean[1] * (sin(yy / t.lean_k[1] + t.lean_p[1]) - sin(t.lean_p[1])),
    ]
}

/// finSection's whole answer at `u` (0 the foot, 1 the top on the trunk).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FinSection {
    /// the height and how far the edge stands from the trunk's axis
    pub y: f64,
    pub out: f64,
    /// how far the edge snakes sideways
    pub sn: f64,
    /// where the inner edge stands inside the trunk
    pub inner: f64,
    /// the half thickness at the trunk and at the edge
    pub ti: f64,
    pub to: f64,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// grahtTrunkRadius: the trunk's radius at height y, before its flutes (the column's taper and the ground's flare).
pub fn trunk_radius(t: &Trunk, y: f64) -> f64 {
    let yy = y.max(0.0);
    if yy >= t.crown_from {
        return lerp(t.r_crown, t.r_top, 1f64.min((yy - t.crown_from) / (t.leader_top - t.crown_from)));
    }
    t.r_crown + (t.r0 - t.r_crown) * pow(1.0 - yy / t.crown_from, 1.4) + t.flare * exp(-yy / t.flare_h)
}

/// finSection: a buttress's cross-section at `u`.
pub fn fin_section_full(t: &Trunk, f: &Fin, u: f64) -> FinSection {
    let y = -3.0 + (f.rise + 3.0) * u;
    let r0 = trunk_radius(t, y);
    let out = r0 + (f.reach - r0) * pow(1.0 - u, 1.7);
    let sn = f.snake * sin(std::f64::consts::PI * 1f64.min((1.0 - u) * 1.2));
    let ti = lerp(FIN_THICK[0], FIN_THICK[0] * 0.55, u) / 2.0;
    FinSection { y, out, sn, inner: r0 * 0.62, ti, to: lerp(FIN_THICK[1], ti * 1.6, u) / 2.0 }
}
