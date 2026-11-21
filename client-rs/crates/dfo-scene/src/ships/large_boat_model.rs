//! Port of src/world/ships/largeBoatModel.js: the large boat's measurements and the parts built on the bench alone -
//! her rudder with its stock and tiller (in her sternpost's frame), the helmsman's step, her swivel guns, and where her
//! helm, anchor, lanterns and batteries stand. Her hull, deck and mast come out of the bake (faceSkin over
//! galleonModel.js bakedPartGeometry), her clips and her prefab (largeBoatClips, largeBoatPrefab) are Come Sail Away's
//! node data: none of those are here.

use super::bench::{add, box_, prism, sub, BoxOpts, Geometry, MeshBench, PrismOpts, V3};
use super::galleon::{chaser_geometry, tile};
use super::galleon_art::tex;
use super::large_boat_art::LARGE_BOAT_ARCHIVE;
use crate::makers::js::{atan2, cos, hypot, sin, PI};

/// The prefab's id in Come Sail Away's table, and the node her frame is.
pub const LARGE_BOAT_PREFAB_ID: u32 = 112411;
pub const LARGE_BOAT_HULL_NODE: &str = "NewLargeBoat";

/// src/player/motor.js CAPSULE_HEIGHT.
const CAPSULE_HEIGHT: f64 = 1.8;

/// MEASURED: her measurements in the boat's frame (metres).
pub mod measured {
    pub const DECK_Y: f64 = 0.9032;
    pub const GUNWALE_Y: f64 = 2.2488;
    pub const KEEL_Y: f64 = -0.6147;
    pub const INNER_X: f64 = 1.5214;
    pub const OUTER_X: f64 = 2.0271;
    pub const CAP_OUTER_X: f64 = 1.8869;
    pub const STEM_HEAD: [f64; 3] = [0.0, 2.2488, 6.2388];
    pub const STEM_KNEE: [f64; 3] = [0.0, 1.1773, 5.659];
    pub const POST_FOOT: [f64; 3] = [0.0, -0.6147, -5.907];
    pub const POST_HEAD: [f64; 3] = [0.0, 1.1773, -6.2427];
    /// the rail round her stern: its cap, and its run along her
    pub const STERN_RAIL_CAP_Y: f64 = 2.5939;
    pub const STERN_RAIL_Z: [f64; 2] = [-5.8977, -3.1467];
    pub const MAST_X: f64 = -0.0171;
    pub const MAST_Z: f64 = -0.5993;
    pub const MAST_FOOT_Y: f64 = 0.8116;
    pub const MAST_TOP_Y: f64 = 6.3471;
}

/// RUDDER: her rudder's blade, stock and tiller.
pub mod rudder {
    pub const CLEAR: f64 = 0.04;
    pub const Y0: f64 = 0.08;
    pub const Y1: f64 = 1.72;
    pub const CHORD: [f64; 2] = [0.52, 0.4];
    pub const T: f64 = 0.07;
    pub const STOCK_R: f64 = 0.045;
    pub const STOCK_TOP: f64 = 3.42;
    pub const TILLER: f64 = 1.68;
}

/// The post's unit direction up it.
pub fn post_up() -> V3 {
    let d = sub(measured::POST_HEAD, measured::POST_FOOT);
    let l = hypot(&[d[0], d[1], d[2]]);
    [d[0] / l, d[1] / l, d[2] / l]
}

/// POST_RAKE_DEG: the post's rake, degrees about x (Unity's: +y toward +z).
pub fn post_rake_deg() -> f64 {
    let u = post_up();
    (atan2(u[2], u[1]) * 180.0) / PI
}

/// STEP: the helmsman's step at her stern and its tread.
pub mod step {
    pub const TOP_Y: f64 = 1.55;
    pub const Z0: f64 = -5.0;
    pub const Z1: f64 = -3.9;
    pub const HALF_X: f64 = 1.15;
    pub const TREAD_Y: f64 = 1.2266;
    pub const TREAD_Z1: f64 = -3.6;
}

/// HELM: where the helmsman stands (half a capsule over the step) and its trigger's node.
pub const HELM_STAND: V3 = [0.0, step::TOP_Y + CAPSULE_HEIGHT / 2.0, -4.4];
pub const HELM_TRIGGER: V3 = [0.0, 2.75, -5.1];
/// Where the mod's anchor stands stowed on her foredeck (z).
pub const ANCHOR_Z: f64 = 3.4;
/// Her lanterns' tall pole (x, z) on her starboard bow's cap, and its yaw.
pub const LANTERN_BOW: [f64; 2] = [0.85, 4.6];
pub const LANTERN_BOW_YAW: f64 = -123.0;

/// SWIVELS: her swivel guns' posts, three a side and one at her port bow.
pub mod swivels {
    pub const Z: [f64; 3] = [-2.3, 0.3, 2.3];
    pub const POST_X: f64 = 1.7;
    pub const Y: f64 = 2.62;
    pub const MUZZLE: f64 = 0.95;
    pub const BOW: [f64; 2] = [-0.35, 5.3];
}

/// LARGE_BOAT_BATTERIES: the starboard muzzles (the port its mirror) and the bow's.
pub fn batteries() -> ([V3; 3], [V3; 1]) {
    use swivels::*;
    (Z.map(|z| [POST_X + MUZZLE, Y, z]), [[BOW[0], Y, BOW[1] + MUZZLE]])
}

/// toPost: a point of her frame in the post's (its foot the origin, +y up the post).
pub fn to_post(p: V3) -> V3 {
    let d = sub(p, measured::POST_FOOT);
    let a = (-post_rake_deg() * PI) / 180.0;
    let (c, s) = (cos(a), sin(a));
    [d[0], d[1] * c - d[2] * s, d[1] * s + d[2] * c]
}

/// toPostInverse: a point of the post's frame in hers.
pub fn to_post_inverse(q: V3) -> V3 {
    let a = (post_rake_deg() * PI) / 180.0;
    let (c, s) = (cos(a), sin(a));
    add([q[0], q[1] * c - q[2] * s, q[1] * s + q[2] * c], measured::POST_FOOT)
}

/// tillerEnd: the tiller's end in her frame at rest.
pub fn tiller_end() -> V3 {
    let head = to_post_inverse([0.0, rudder::STOCK_TOP, -rudder::CLEAR - 0.05]);
    [0.0, head[1] + 0.05, head[2] + rudder::TILLER]
}

fn spar() -> PrismOpts {
    PrismOpts { smooth: true, tile_v: tile::SPAR[1], ..PrismOpts::default() }
}

/// rudderGeometry: her rudder, its straps, its stock and its tiller, in the post's frame.
pub fn rudder_geometry() -> Option<Geometry> {
    use rudder::*;
    let mut b = MeshBench::new(LARGE_BOAT_ARCHIVE);
    let at = |y: f64, back: f64| [0.0, y, -(CLEAR + back)];
    let [c0, c1] = CHORD;
    let (f0, f1, a0, a1) = (at(Y0, 0.0), at(Y1, 0.0), at(Y0, c0), at(Y1, c1));
    let th = T / 2.0;
    let ta = T * 0.3;
    let sides = |s: f64| -> [V3; 4] {
        [[s * th, f0[1], f0[2]], [s * th, f1[1], f1[2]], [s * ta, a1[1], a1[2]], [s * ta, a0[1], a0[2]]]
    };
    let uvs = [[0.0, 0.0], [0.0, 1.6], [0.5, 1.6], [0.5, 0.0]];
    for s in [1.0, -1.0] {
        let q = sides(s);
        b.quad(tex::HULL_BOTTOM, q[0], q[1], q[2], q[3], uvs, [s, 0.0, 0.0]);
    }
    let (ps, pp) = (sides(1.0), sides(-1.0));
    b.quad(tex::HULL_BOTTOM, ps[0], pp[0], pp[1], ps[1], uvs, [0.0, 0.0, 1.0]); // its front
    b.quad(tex::HULL_BOTTOM, ps[3], ps[2], pp[2], pp[3], uvs, [0.0, 0.0, -1.0]); // its after edge
    b.quad(tex::HULL_BOTTOM, ps[1], pp[1], pp[2], ps[2], uvs, [0.0, 1.0, 0.0]); // its head
    b.quad(tex::HULL_BOTTOM, ps[0], ps[3], pp[3], pp[0], uvs, [0.0, -1.0, 0.0]); // its foot
    let iron = BoxOpts { tile: tile::IRON, ..BoxOpts::default() };
    for y in [Y0 + 0.3, (Y0 + Y1) / 2.0, Y1 - 0.25] {
        box_(&mut b, tex::IRON, [0.0, y, -(CLEAR + 0.12)], [th + 0.01, 0.03, 0.14], &iron);
    }
    let z = -CLEAR - 0.05;
    prism(&mut b, tex::SPAR, [0.0, Y1 - 0.15, z], [0.0, STOCK_TOP, z], STOCK_R, STOCK_R * 0.9, 8, spar());
    let head = to_post_inverse([0.0, STOCK_TOP, z]);
    let end = [0.0, head[1] + 0.05, head[2] + TILLER];
    prism(&mut b, tex::SPAR, to_post(head), to_post(end), 0.05, 0.035, 8, spar());
    prism(
        &mut b,
        tex::IRON,
        [0.0, STOCK_TOP - 0.06, z],
        [0.0, STOCK_TOP + 0.07, z],
        0.07,
        0.07,
        8,
        PrismOpts::smooth(),
    );
    b.finish()
}

/// helmStepGeometry: the helmsman's step and its tread, planked on top, in her frame.
pub fn helm_step_geometry() -> Option<Geometry> {
    use step::*;
    let mut b = MeshBench::new(LARGE_BOAT_ARCHIVE);
    let y0 = measured::DECK_Y;
    let c = [0.0, (y0 + TOP_Y) / 2.0, (Z0 + Z1) / 2.0];
    let h = [HALF_X, (TOP_Y - y0) / 2.0, (Z1 - Z0) / 2.0];
    box_(&mut b, tex::GRATE, c, h, &BoxOpts { tile: tile::GRATE, skip: &[0, 1, 3, 4, 5], ..BoxOpts::default() });
    box_(&mut b, tex::TRIM, c, h, &BoxOpts { tile: tile::TRIM, skip: &[2, 3], ..BoxOpts::default() });
    box_(
        &mut b,
        tex::DECK,
        [0.0, (y0 + TREAD_Y) / 2.0, (Z1 + TREAD_Z1) / 2.0],
        [HALF_X * 0.6, (TREAD_Y - y0) / 2.0, (TREAD_Z1 - Z1) / 2.0],
        &BoxOpts { tile: tile::DECK, skip: &[3], ..BoxOpts::default() },
    );
    b.finish()
}

/// A swivel gun on its post on her gunwale's cap (the galleon's chaser), worn in her archive.
pub fn swivel_geometry() -> Option<Geometry> {
    let mut g = chaser_geometry(swivels::Y - measured::GUNWALE_Y)?;
    for sub in &mut g.model.sub_meshes {
        sub.tex[0] = LARGE_BOAT_ARCHIVE;
    }
    Some(g)
}
