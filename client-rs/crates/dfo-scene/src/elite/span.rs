//! A circle's span pieces as models (`src/scenes/eliteGates/egSpan.js`): the plain slab, a Drop's walled landing, a
//! Pendulum's weight, a Cooling Slag's crust and molten lane, a Collapsing Tube's vault, a false wall, a Spirebridge's
//! plank and its look, and a Drift's hang (its chains and its band's anchor) with the clearance under a floor above.
//! The pieces' movement is the law's (dfo-events `elite::span`); this module only lays what is drawn and the
//! colliders' triangles the law's floors stand as.
// `!(x > y)` keeps the JS's NaN arm: a NaN height is no floor over the deck.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use serde_json::Value;

use super::ground::rec as R;
use super::kit::{MeshKit, Out, QUAD_UV, TRI_UV};
use crate::makers::js::{cos, round, sin, PI};
use crate::mesh::ModelMesh;
use crate::sd::steps::SD_PENDULUM;
use crate::sd::steps_law::SD_STEP_THICK;
use crate::sd::{Faces, Uv, SD_REALM_BRASS_RECORD, SD_REALM_EDGE_RECORD, SD_REALM_FLOOR_RECORD, V3};

/// src/world/superDungeon/sdRealm.js SD_REALM_ROOT_RECORD and SD_REALM_PILLAR_RECORD.
const ROOT: u32 = 2;
const PILLAR: u32 = 56;

/// src/net/eliteGates/egSpanLaw.js EG_PEND_HALF: a Pendulum's weight, this far either way of its middle (m).
pub const EG_PEND_HALF: f64 = 0.5;
/// src/net/eliteGates/egSpanLaw.js EG_DROP_WALL_H: a Drop's walls over its landing (m).
pub const EG_DROP_WALL_H: f64 = 7.5;

/// A bucket's triangles, unindexed (nine floats a triangle), as the collider takes them.
pub type Tris = Vec<f32>;

const P: fn(f64, f64, f64) -> V3 = |a, b, c| [a, b, c];

/// egSlabModel: a plain slab (a still step, a ledge), its top's centre the origin, `w` across, `d` along.
pub fn eg_slab_model(w: f64, d: f64) -> ModelMesh {
    let mut f = Faces::new();
    slab_faces(&mut f, w, d, SD_REALM_FLOOR_RECORD, SD_REALM_BRASS_RECORD, SD_REALM_FLOOR_RECORD);
    f.pack()
}

/// The four sides of a slab's top, each with its outward normal in plan.
fn rim(x: f64, z: f64) -> [(V3, V3, [f64; 2]); 4] {
    [
        (P(-x, 0.0, -z), P(x, 0.0, -z), [0.0, -1.0]),
        (P(x, 0.0, -z), P(x, 0.0, z), [1.0, 0.0]),
        (P(x, 0.0, z), P(-x, 0.0, z), [0.0, 1.0]),
        (P(-x, 0.0, z), P(-x, 0.0, -z), [-1.0, 0.0]),
    ]
}

/// The gold edge line just out of a side from `a` to `b` (normal `n` in plan), `a`'s and `b`'s own heights kept.
fn edge_line(f: &mut Faces, a: V3, b: V3, n: [f64; 2]) {
    let o = 0.02;
    f.quad(
        SD_REALM_EDGE_RECORD,
        P(a[0] + n[0] * o, a[1] + 0.004, a[2] + n[1] * o),
        P(a[0] + n[0] * o, a[1] - 0.05, a[2] + n[1] * o),
        P(b[0] + n[0] * o, b[1] - 0.05, b[2] + n[1] * o),
        P(b[0] + n[0] * o, b[1] + 0.004, b[2] + n[1] * o),
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [1.0, 0.0],
    );
}

/// slabFaces (and the slag crust's, which wears other records): its top, its sides with their edge line, its underside.
fn slab_faces(f: &mut Faces, w: f64, d: f64, top: u32, side: u32, under: u32) {
    let (x, z, h) = (w / 2.0, d / 2.0, SD_STEP_THICK);
    f.quad(
        top,
        P(-x, 0.0, -z),
        P(-x, 0.0, z),
        P(x, 0.0, z),
        P(x, 0.0, -z),
        [0.0, 0.0],
        [0.0, d / 2.0],
        [w / 2.0, d / 2.0],
        [w / 2.0, 0.0],
    );
    for (a, b, n) in rim(x, z) {
        f.quad(side, a, P(a[0], -h, a[2]), P(b[0], -h, b[2]), b, [0.0, 0.0], [0.0, 0.3], [1.0, 0.3], [1.0, 0.0]);
        edge_line(f, a, b, n);
    }
    f.quad(
        under,
        P(-x, -h, -z),
        P(x, -h, -z),
        P(x, -h, z),
        P(-x, -h, z),
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    );
}

fn tri_quad(out: &mut Tris, a: V3, b: V3, c: V3, e: V3) {
    for v in [a, b, c, a, c, e] {
        out.extend(v.iter().map(|&x| x as f32));
    }
}

/// egSlabTris: a slab's collider triangles (its own frame): its top and sides.
pub fn eg_slab_tris(w: f64, d: f64) -> Tris {
    let (x, z, h) = (w / 2.0, d / 2.0, SD_STEP_THICK);
    let mut o = Vec::new();
    tri_quad(&mut o, [-x, 0.0, -z], [x, 0.0, -z], [x, 0.0, z], [-x, 0.0, z]);
    tri_quad(&mut o, [-x, -h, -z], [x, -h, -z], [x, 0.0, -z], [-x, 0.0, -z]);
    tri_quad(&mut o, [-x, -h, z], [x, -h, z], [x, 0.0, z], [-x, 0.0, z]);
    tri_quad(&mut o, [-x, -h, -z], [-x, -h, z], [-x, 0.0, z], [-x, 0.0, -z]);
    tri_quad(&mut o, [x, -h, -z], [x, -h, z], [x, 0.0, z], [x, 0.0, -z]);
    o
}

const DROP_WALL_T: f64 = 0.3;
/// DROP_DOOR: the doorway the far wall keeps on the course's line (w, h).
pub const DROP_DOOR: [f64; 2] = [2.4, 3.0];

/// farWall: the far wall's pieces `[x0, x1, y0]` (to the wall's top), either side of the doorway, and its lintel.
fn far_wall(x: f64, t: f64) -> [[f64; 3]; 3] {
    let h = DROP_DOOR[0] / 2.0;
    [[-x - t, -h, -SD_STEP_THICK], [h, x + t, -SD_STEP_THICK], [-h, h, DROP_DOOR[1]]]
}

/// egDropModel: a Drop's landing, a slab `w` by `d` walled on its far side and both flanks to `big_h` over its top.
pub fn eg_drop_model(w: f64, d: f64, big_h: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (x, z, t) = (w / 2.0, d / 2.0, DROP_WALL_T);
    let b = SD_REALM_BRASS_RECORD;
    let boxf = |f: &mut Faces, x0: f64, x1: f64, z0: f64, z1: f64, y0: f64, y1: f64| {
        let (dy, dx, dz) = (y1 - y0, x1 - x0, z1 - z0);
        f.quad(
            b,
            P(x0, y0, z0),
            P(x0, y1, z0),
            P(x1, y1, z0),
            P(x1, y0, z0),
            [0.0, 0.0],
            [0.0, dy],
            [dx, dy],
            [dx, 0.0],
        );
        f.quad(
            b,
            P(x1, y0, z1),
            P(x1, y1, z1),
            P(x0, y1, z1),
            P(x0, y0, z1),
            [0.0, 0.0],
            [0.0, dy],
            [dx, dy],
            [dx, 0.0],
        );
        f.quad(
            b,
            P(x0, y0, z1),
            P(x0, y1, z1),
            P(x0, y1, z0),
            P(x0, y0, z0),
            [0.0, 0.0],
            [0.0, dy],
            [dz, dy],
            [dz, 0.0],
        );
        f.quad(
            b,
            P(x1, y0, z0),
            P(x1, y1, z0),
            P(x1, y1, z1),
            P(x1, y0, z1),
            [0.0, 0.0],
            [0.0, dy],
            [dz, dy],
            [dz, 0.0],
        );
        f.quad(
            SD_REALM_EDGE_RECORD,
            P(x0, y1, z0),
            P(x0, y1, z1),
            P(x1, y1, z1),
            P(x1, y1, z0),
            [0.0, 0.0],
            [0.0, 1.0],
            [1.0, 1.0],
            [1.0, 0.0],
        );
    };
    for [x0, x1, y0] in far_wall(x, t) {
        boxf(&mut f, x0, x1, z, z + t, y0, big_h);
    }
    boxf(&mut f, -x - t, -x, -z, z, -SD_STEP_THICK, big_h);
    boxf(&mut f, x, x + t, -z, z, -SD_STEP_THICK, big_h);
    slab_faces(&mut f, w, d, SD_REALM_FLOOR_RECORD, SD_REALM_BRASS_RECORD, SD_REALM_FLOOR_RECORD);
    f.pack()
}

/// egDropTris: a Drop's collider triangles, the slab's then its walls'.
pub fn eg_drop_tris(w: f64, d: f64, big_h: f64) -> Tris {
    let mut o = eg_slab_tris(w, d);
    let (x, z, t) = (w / 2.0, d / 2.0, DROP_WALL_T);
    let boxt = |o: &mut Tris, x0: f64, x1: f64, z0: f64, z1: f64, y0: f64, y1: f64| {
        tri_quad(o, [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]);
        tri_quad(o, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
        tri_quad(o, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
        tri_quad(o, [x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]);
        tri_quad(o, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]);
    };
    for [x0, x1, y0] in far_wall(x, t) {
        boxt(&mut o, x0, x1, z, z + t, y0, big_h);
    }
    boxt(&mut o, -x - t, -x, -z, z, -SD_STEP_THICK, big_h);
    boxt(&mut o, x, x + t, -z, z, -SD_STEP_THICK, big_h);
    o
}

const PEND_CHAIN_H: f64 = 6.0;

/// egPendModel: a Pendulum's weight, a brass block EG_PEND_HALF either way on a chain to its anchor 6 m up.
pub fn eg_pend_model() -> ModelMesh {
    let mut f = Faces::new();
    let (h, c) = (EG_PEND_HALF, 0.06);
    let uv: [Uv; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    let boxf = |f: &mut Faces, r: u32, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64| {
        for q in [
            [P(x0, y0, z0), P(x0, y1, z0), P(x1, y1, z0), P(x1, y0, z0)],
            [P(x1, y0, z1), P(x1, y1, z1), P(x0, y1, z1), P(x0, y0, z1)],
            [P(x0, y0, z1), P(x0, y1, z1), P(x0, y1, z0), P(x0, y0, z0)],
            [P(x1, y0, z0), P(x1, y1, z0), P(x1, y1, z1), P(x1, y0, z1)],
            [P(x0, y1, z0), P(x0, y1, z1), P(x1, y1, z1), P(x1, y1, z0)],
            [P(x0, y0, z1), P(x0, y0, z0), P(x1, y0, z0), P(x1, y0, z1)],
        ] {
            f.quad(r, q[0], q[1], q[2], q[3], uv[0], uv[1], uv[2], uv[3]);
        }
    };
    boxf(&mut f, SD_REALM_BRASS_RECORD, -h, h, 0.0, 2.0 * h, -h, h);
    boxf(&mut f, SD_REALM_EDGE_RECORD, -c, c, 2.0 * h, 2.0 * h + PEND_CHAIN_H, -c, c);
    f.pack()
}

/// egSlagCrustModel: one spout's platform, the band's root on sides of its liquid, the edge line round its top.
pub fn eg_slag_crust_model(w: f64, d: f64) -> ModelMesh {
    let mut f = Faces::new();
    slab_faces(&mut f, w, d, ROOT, R::MOLTEN, R::MOLTEN);
    f.pack()
}

/// EG_SLAG_MOLTEN_SINK: how far under the walk a spill's molten lane lies (m).
pub const EG_SLAG_MOLTEN_SINK: f64 = 0.15;

/// egSlagMoltenModel: a spill's molten lane over one spout's crossing while it pours (no collider: magma is the void).
pub fn eg_slag_molten_model(w: f64, d: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (x, z, y) = (w / 2.0, d / 2.0, -EG_SLAG_MOLTEN_SINK);
    f.quad(
        R::MOLTEN,
        [-x, y, -z],
        [-x, y, z],
        [x, y, z],
        [x, y, -z],
        [0.0, 0.0],
        [0.0, d / 2.0],
        [w / 2.0, d / 2.0],
        [w / 2.0, 0.0],
    );
    f.pack()
}

/// tubeLidModel: a Collapsing Tube's vault over one segment, a slab of rock `height` up, the walls' width across.
pub fn tube_vault_model(w: f64, d: f64, height: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (x, z, y0, y1) = (w / 2.0 + 0.6, d / 2.0, height, height + 1.0);
    let (hw, hd) = (w / 2.0, d / 2.0);
    f.quad(ROOT, P(-x, y0, -z), P(x, y0, -z), P(x, y0, z), P(-x, y0, z), [0.0, 0.0], [hw, 0.0], [hw, hd], [0.0, hd]);
    f.quad(ROOT, P(-x, y1, -z), P(-x, y1, z), P(x, y1, z), P(x, y1, -z), [0.0, 0.0], [0.0, hd], [hw, hd], [hw, 0.0]);
    for zz in [-z, z] {
        f.quad(
            ROOT,
            P(-x, y0, zz),
            P(-x, y1, zz),
            P(x, y1, zz),
            P(x, y0, zz),
            [0.0, 0.0],
            [0.0, 0.5],
            [hw, 0.5],
            [hw, 0.0],
        );
    }
    f.pack()
}

/// sealParts: a false wall across an alcove's doorway (`door` its foot's middle, the dungeon's frame; `side` which way
/// the niche runs; `y` its foot; `along` the wall's way in plan, or a code-built niche's z) - its model and its triangles.
pub fn seal_parts(door: V3, side: f64, y: f64, along: Option<[f64; 2]>) -> (ModelMesh, Tris) {
    let mut f = Faces::new();
    let u = along.unwrap_or([0.0, 1.0]);
    let n = if along.is_some() { [u[1], -u[0]] } else { [1.0, 0.0] };
    let (t, hw, h) = (0.2, 1.0, 2.6);
    let (y0, y1) = (y, y + h);
    let c = |a: f64, b: f64, yy: f64| [door[0] + n[0] * a + u[0] * b, yy, door[2] + n[1] * a + u[1] * b];
    let quads = [
        [c(-t, -hw, y0), c(-t, hw, y0), c(-t, hw, y1), c(-t, -hw, y1)],
        [c(t, hw, y0), c(t, -hw, y0), c(t, -hw, y1), c(t, hw, y1)],
        [c(-t, -hw, y0), c(-t, -hw, y1), c(t, -hw, y1), c(t, -hw, y0)],
        [c(t, hw, y0), c(t, hw, y1), c(-t, hw, y1), c(-t, hw, y0)],
        [c(-t, -hw, y1), c(-t, hw, y1), c(t, hw, y1), c(t, -hw, y1)],
    ];
    for q in &quads {
        f.quad(PILLAR, q[0], q[1], q[2], q[3], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
    }
    // the seam: a thin gold line down the face the passage sees (the face away from the niche)
    let a_s = (if side > 0.0 { -1.0 } else { 1.0 }) * (t + 0.004) * (if n[0] < 0.0 { -1.0 } else { 1.0 });
    f.quad(
        SD_REALM_EDGE_RECORD,
        c(a_s, -0.03, y0 + 0.1),
        c(a_s, 0.03, y0 + 0.1),
        c(a_s, 0.03, y1 - 0.2),
        c(a_s, -0.03, y1 - 0.2),
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    );
    let mut tris = Vec::new();
    for q in &quads {
        tri_quad(&mut tris, q[0], q[1], q[2], q[3]);
    }
    (f.pack(), tris)
}

/// A Spirebridge's plank: how deep it stands (m), how long it lays itself across (s), its last stretch (s) and how fast
/// it falters through it (Hz).
pub const EG_SB_THICK: f64 = 0.12;
pub const EG_SB_GROW_S: f64 = 0.25;
pub const EG_SB_LAST_S: f64 = 1.0;
pub const EG_SB_FALTER_HZ: f64 = 2.0;

/// egBridgeModel: a plank (its near end's top centre the origin, +z across the gap), its top gold rising `dy` over
/// `len`, `w` across, brass sides under the edge line.
pub fn eg_bridge_model(len: f64, w: f64, dy: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (x, h) = (w / 2.0, EG_SB_THICK);
    let (a, b, c, d) = (P(-x, 0.0, 0.0), P(x, 0.0, 0.0), P(x, dy, len), P(-x, dy, len));
    f.quad(SD_REALM_EDGE_RECORD, a, d, c, b, [0.0, 0.0], [0.0, len / 2.0], [w / 2.0, len / 2.0], [w / 2.0, 0.0]);
    for (p, q, n) in [(a, b, [0.0, -1.0]), (b, c, [1.0, 0.0]), (c, d, [0.0, 1.0]), (d, a, [-1.0, 0.0])] {
        f.quad(
            SD_REALM_BRASS_RECORD,
            p,
            P(p[0], p[1] - h, p[2]),
            P(q[0], q[1] - h, q[2]),
            q,
            [0.0, 0.0],
            [0.0, 0.3],
            [1.0, 0.3],
            [1.0, 0.0],
        );
        edge_line(&mut f, p, q, n);
    }
    f.quad(
        SD_REALM_FLOOR_RECORD,
        P(-x, -h, 0.0),
        P(x, -h, 0.0),
        P(x, dy - h, len),
        P(-x, dy - h, len),
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    );
    f.pack()
}

/// egBridgeTris: a plank's collider triangles (its top and its sides).
pub fn eg_bridge_tris(len: f64, w: f64, dy: f64) -> Tris {
    let (x, h) = (w / 2.0, EG_SB_THICK);
    let mut o = Vec::new();
    tri_quad(&mut o, [-x, 0.0, 0.0], [x, 0.0, 0.0], [x, dy, len], [-x, dy, len]);
    tri_quad(&mut o, [-x, -h, 0.0], [x, -h, 0.0], [x, 0.0, 0.0], [-x, 0.0, 0.0]);
    tri_quad(&mut o, [-x, dy - h, len], [x, dy - h, len], [x, dy, len], [-x, dy, len]);
    tri_quad(&mut o, [-x, -h, 0.0], [-x, dy - h, len], [-x, dy, len], [-x, 0.0, 0.0]);
    tri_quad(&mut o, [x, -h, 0.0], [x, dy - h, len], [x, dy, len], [x, 0.0, 0.0]);
    o
}

/// A plank's look at relay ms: whether it holds, how far across it has laid itself, whether it draws this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeLook {
    pub stand: bool,
    pub grow: f64,
    pub seen: bool,
}

/// egBridgeLook: plank `[from, until]` (relay ms) at `ms`; `still` under reduced motion.
pub fn eg_bridge_look(from: f64, until: f64, ms: f64, still: bool) -> BridgeLook {
    let stand = ms >= from && ms < until;
    let (left, since) = ((until - ms) / 1000.0, (ms - from) / 1000.0);
    let grow = if !stand {
        0.0
    } else if still {
        1.0
    } else {
        (since / EG_SB_GROW_S).clamp(0.05, 1.0)
    };
    let falter = !still && left <= EG_SB_LAST_S && (left * EG_SB_FALTER_HZ * 2.0).floor().rem_euclid(2.0) == 1.0;
    BridgeLook { stand, grow, seen: stand && !falter }
}

/// EG_CHAIN: a link's length, its width and its bar (m).
pub const EG_CHAIN: [f64; 3] = [0.9, 0.22, 0.05];
/// EG_HANG_TOP: how far each band's anchor stands over its pivot (m).
pub const EG_HANG_TOP: [f64; 4] = [1.08, 0.22, 1.74, 0.45];
pub const EG_HANG_CABLE_M: f64 = 6.0;
/// EG_HANG_HALF: the anchor's reach across and along and down under the pivot; the chains' reach about the deck's line.
pub struct HangHalf {
    pub x: f64,
    pub z: f64,
    pub down: f64,
    pub chain_x: f64,
    pub chain_z: f64,
}
pub const EG_HANG_HALF: HangHalf =
    HangHalf { x: 3.5, z: 1.05, down: 1.6, chain_x: SD_PENDULUM.foot + 0.25, chain_z: 0.25 };
const EG_HANG_SLAB: f64 = 0.6;
const EG_HANG_MIN: f64 = 2.4;
const EG_HANG_OVER: f64 = 2.4;

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn num_or(v: &Value, k: &str, d: f64) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(d)
}
fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// egHangReach: how long drift `s`'s chains and the crane's cable are drawn in hall `spec` (band `band`'s anchor) -
/// `(len, over)`; SD_PENDULUM.len and EG_HANG_CABLE_M where no floor stands over it. `spec` and `s` are the law's JSON.
pub fn eg_hang_reach(spec: &Value, s: &Value, band: i64) -> (f64, f64) {
    let top = EG_HANG_TOP.get(band as usize).copied().unwrap_or(EG_HANG_TOP[0]);
    let h = &EG_HANG_HALF;
    let a = num_or(s, "amp", 0.0);
    let (sx, sy, sz) = (num(s, "x"), num(s, "y"), num(s, "z"));
    let mut clear = f64::INFINITY;
    let mut over = |ax0: f64, az0: f64, ax1: f64, az1: f64, y: f64, r: f64| {
        let u = y - EG_HANG_SLAB - sy;
        let hi = u >= SD_PENDULUM.len - h.down;
        let (rx, rz) = (a + if hi { h.x } else { h.chain_x }, if hi { h.z } else { h.chain_z });
        if !(y - sy > EG_HANG_OVER) {
            return;
        }
        if r > 0.0 {
            let (cx, cz) = ((ax0 + ax1) / 2.0, (az0 + az1) / 2.0);
            let dx = cx - (sx - rx).max((sx + rx).min(cx));
            let dz = cz - (sz - rz).max((sz + rz).min(cz));
            if crate::mesh::js_hypot(&[dx, dz]) > r {
                return;
            }
        } else if !(ax0 < sx + rx && ax1 > sx - rx && az0 < sz + rz && az1 > sz - rz) {
            return;
        }
        clear = clear.min(u);
    };
    for d in list(spec, "discs") {
        let (x, z, r) = (num(d, "x"), num(d, "z"), num(d, "r"));
        over(x - r, z - r, x + r, z + r, num_or(d, "y", 0.0), r);
    }
    for b in list(spec, "bands") {
        let (x, hw) = (num(b, "x"), num(b, "halfW"));
        over(x - hw, num(b, "z0"), x + hw, num(b, "z1"), num_or(b, "y", 0.0), 0.0);
    }
    for l in list(spec, "lanes") {
        let (ax, az, bx, bz, hw) = (num(l, "ax"), num(l, "az"), num(l, "bx"), num(l, "bz"), num(l, "hw"));
        over(ax.min(bx) - hw, az.min(bz) - hw, ax.max(bx) + hw, az.max(bz) + hw, num_or(l, "y", 0.0), 0.0);
    }
    for r in list(spec, "ramps") {
        let (ax, az, bx, bz, hw) = (num(r, "ax"), num(r, "az"), num(r, "bx"), num(r, "bz"), num(r, "hw"));
        over(ax.min(bx) - hw, az.min(bz) - hw, ax.max(bx) + hw, az.max(bz) + hw, num(r, "y0").min(num(r, "y1")), 0.0);
    }
    for q in list(spec, "heroes") {
        for f in list(q, "floors") {
            let (mut fx0, mut fz0, mut fx1, mut fz1) = (f64::INFINITY, f64::INFINITY, -f64::INFINITY, -f64::INFINITY);
            for p in list(f, "poly") {
                let (px, pz) = (p[0].as_f64().unwrap_or(f64::NAN), p[1].as_f64().unwrap_or(f64::NAN));
                fx0 = fx0.min(px);
                fz0 = fz0.min(pz);
                fx1 = fx1.max(px);
                fz1 = fz1.max(pz);
            }
            over(fx0, fz0, fx1, fz1, num_or(f, "y", 0.0), 0.0);
        }
        if let Some(b) = q.get("box").and_then(Value::as_array) {
            let g = |i: usize| b.get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
            over(g(0), g(2), g(3), g(5), g(1) + EG_HANG_SLAB, 0.0);
        }
    }
    for c in list(spec, "caves") {
        let open = c.get("open").and_then(Value::as_bool).unwrap_or(false);
        let (cx, hw, z0, z1, cy) = (num(c, "x"), num(c, "halfW"), num(c, "z0"), num(c, "z1"), num(c, "y"));
        if !open && (sx - cx).abs() <= hw && sz >= z0 && sz <= z1 && sy >= cy - 0.5 {
            over(cx - hw, z0, cx + hw, z1, cy + num(c, "height") + EG_HANG_SLAB, 0.0);
        }
    }
    let crane = band == 3;
    if !(clear < SD_PENDULUM.len + if crane { EG_HANG_CABLE_M } else { top }) {
        return (SD_PENDULUM.len, EG_HANG_CABLE_M);
    }
    let len = round(100.0 * EG_HANG_MIN.max(SD_PENDULUM.len.min(clear - top))) / 100.0;
    let over = if crane { round(100.0 * 0f64.max(EG_HANG_CABLE_M.min(clear - len))) / 100.0 } else { EG_HANG_CABLE_M };
    (len, over)
}

/// egHangModel: a Drift's hang, band `band`'s, in the pendulum's frame (its pivot the origin): its two chains with their
/// brackets in the band's metal and the band's anchor (the arch rib, the ribcage, the moon-shard, the crane hook), in
/// the band's archive (`archive`, src/world/eliteGates/egBandArt.js egBandArchive).
pub fn eg_hang_model(band: i64, len: f64, over: f64, archive: u32) -> ModelMesh {
    let mut k = MeshKit::new();
    let p = SD_PENDULUM;
    let f = p.foot;
    let l = EG_CHAIN[0];
    let low = -(len + p.into);
    let n = (-low / l).ceil() as i64;
    let b = SD_REALM_BRASS_RECORD;
    for sx in [-1.0, 1.0] {
        let x = sx * f;
        for i in 0..n {
            let fi = i as f64;
            let (y1, y0) = (-fi * l + EG_CHAIN[2], low.max(-(fi + 1.0) * l - EG_CHAIN[2]));
            let flat = i % 2 == 0;
            let (hx, hz) = if flat { (EG_CHAIN[1] / 2.0, EG_CHAIN[2]) } else { (EG_CHAIN[2], EG_CHAIN[1] / 2.0) };
            let skip: &[&str] = if flat { &["top", "bottom", "nx", "px"] } else { &["top", "bottom", "nz", "pz"] };
            k.cuboid(b, [x - hx, y0, -hz], [x + hx, y1, hz], skip, 0.5);
        }
        let (a0, a1, r) = ((sx * p.eye).min(x), (sx * p.eye).max(x), p.rod / 2.0);
        k.cuboid(b, [a0 - r, low - r, -r], [a1 + r, low + r, r], &[], 0.5);
    }
    let sq = |h: f64, w: f64| vec![[-w / 2.0, -h / 2.0], [w / 2.0, -h / 2.0], [w / 2.0, h / 2.0], [-w / 2.0, h / 2.0]];
    if band == 1 {
        k.sweep(b, &sq(0.22, 0.22), &[[-f - 0.8, 0.11, 0.0], [f + 0.8, 0.11, 0.0]], false, 0.5);
        for i in -2..=2 {
            for s in [-1.0, 1.0] {
                let x = (i as f64 / 2.0) * f;
                k.sweep(b, &sq(0.12, 0.12), &[[x, 0.11, 0.0], [x, -0.2, 0.9 * s], [x, -1.3, 0.95 * s]], false, 0.5);
            }
        }
    } else if band == 2 {
        let ring = |x: f64, r: f64, y: f64| -> Vec<V3> {
            (0..6)
                .map(|j| {
                    let a = (j as f64 / 6.0) * PI * 2.0 + x;
                    let k = if j % 2 == 1 { 0.8 } else { 1.0 };
                    [x, y + cos(a) * r * k, sin(a) * r * k]
                })
                .collect()
        };
        let (p0, p4) = ([-f - 1.0, 0.7, 0.0], [f + 0.9, 0.65, 0.1]);
        let rings = [ring(-1.3, 0.55, 0.75), ring(0.15, 0.85, 0.9), ring(1.4, 0.5, 0.7)];
        let axis = |q: V3| [q[0], 0.75, 0.0];
        for r in 0..3 {
            let ra = &rings[r];
            for j in 0..6 {
                let (a, bb) = (ra[j], ra[(j + 1) % 6]);
                if r == 0 {
                    k.tri(b, p0, a, bb, Out::From(axis(a)), TRI_UV);
                }
                if r < 2 {
                    let rb = &rings[r + 1];
                    k.quad(b, a, bb, rb[(j + 1) % 6], rb[j], Out::From(axis(a)), QUAD_UV);
                } else {
                    k.tri(b, a, bb, p4, Out::From(axis(a)), TRI_UV);
                }
            }
        }
    } else if band == 3 {
        k.cuboid(b, [-f - 0.5, 0.0, -0.22], [f + 0.5, 0.45, 0.22], &[], 0.5);
        if over > 0.45 {
            k.cuboid(b, [-0.05, 0.45, -0.05], [0.05, over, 0.05], &[], 0.5);
        }
        let path = [[0.0, 0.0, 0.0], [0.0, -0.9, 0.0], [0.3, -1.25, 0.0], [0.62, -1.0, 0.0], [0.62, -0.82, 0.0]];
        k.sweep(b, &sq(0.14, 0.14), &path, false, 0.5);
    } else {
        let big_r = 3.4;
        let yc = -(big_r * big_r - f * f).sqrt();
        let a0 = libm::acos(3.2 / big_r);
        let ang = |i: usize| a0 + ((PI - 2.0 * a0) * i as f64) / 8.0;
        let crown: Vec<V3> =
            (0..=8).map(|i| [(big_r + 0.28) * cos(ang(i)), yc + (big_r + 0.28) * sin(ang(i)), 0.0]).collect();
        let v = R::VOUSSOIR;
        let (ri, ro, zt) = (big_r - 0.25, big_r + 0.25, 0.3);
        let pt = |i: usize, rr: f64, z: f64| [rr * cos(ang(i)), yc + rr * sin(ang(i)), z];
        let u = |i: usize| ((ang(i) - a0) * big_r) / 2.0;
        for i in 0..8 {
            let m = (ang(i) + ang(i + 1)) / 2.0;
            let d = [cos(m), sin(m), 0.0];
            let (u0, u1) = (u(i), u(i + 1));
            k.quad(
                v,
                pt(i, ro, -zt),
                pt(i + 1, ro, -zt),
                pt(i + 1, ro, zt),
                pt(i, ro, zt),
                Out::Dir(d),
                [[u0, 0.25], [u1, 0.25], [u1, 0.25], [u0, 0.25]],
            );
            k.quad(
                v,
                pt(i, ri, -zt),
                pt(i + 1, ri, -zt),
                pt(i + 1, ri, zt),
                pt(i, ri, zt),
                Out::Dir([-d[0], -d[1], 0.0]),
                [[u0, 0.0], [u1, 0.0], [u1, 0.0], [u0, 0.0]],
            );
            for z in [-zt, zt] {
                k.quad(
                    v,
                    pt(i, ri, z),
                    pt(i + 1, ri, z),
                    pt(i + 1, ro, z),
                    pt(i, ro, z),
                    Out::Dir([0.0, 0.0, z.signum()]),
                    [[u0, 0.0], [u1, 0.0], [u1, 0.25], [u0, 0.25]],
                );
            }
        }
        for (i, s) in [(0usize, -1.0), (8, 1.0)] {
            let t = [-sin(ang(i)) * s, cos(ang(i)) * s, 0.0];
            k.quad(
                v,
                pt(i, ri, -zt),
                pt(i, ro, -zt),
                pt(i, ro, zt),
                pt(i, ri, zt),
                Out::Dir(t),
                [[0.0, 0.0], [0.0, 0.25], [0.3, 0.25], [0.3, 0.0]],
            );
        }
        k.sweep(b, &sq(0.06, 0.64), &crown, false, 0.5);
    }
    k.pack(archive)
}

/// THE CIRCLE'S GHOSTS at most (the ghosts' pass's uniforms' count).
pub const EG_GHOSTS_MAX: usize = 48;
/// A ghost slab: how long a peer's word holds it lit (s) and its top's light (a share of its ghost's).
pub const EG_GHOST_SLAB_HOLD: f64 = 0.3;
pub const EG_GHOST_SLAB_FILL: f64 = 0.35;

/// yawAbout: a turn by `yw` about y (0 faces +z) then the move to (x, y, z), column-major.
pub fn yaw_about(yw: f64, x: f64, y: f64, z: f64) -> [f32; 16] {
    let (c, s) = (cos(yw), sin(yw));
    let mut o = [0f32; 16];
    o[0] = c as f32;
    o[2] = -s as f32;
    o[5] = 1.0;
    o[8] = s as f32;
    o[10] = c as f32;
    o[15] = 1.0;
    o[12] = x as f32;
    o[13] = y as f32;
    o[14] = z as f32;
    o
}

/// mul4: `a x b`, column-major 4x4 (the cull's view-projection).
pub fn mul4(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] =
                a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
        }
    }
    o
}

/// The kinds a step's mesh is batched under (STEP_MESH_KIND): a Bone bridge wears the Crumble's cracks.
pub fn step_mesh_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "drift" => Some("drift"),
        "beat" => Some("beat"),
        "riser" => Some("riser"),
        "crumble" | "bone" => Some("crumble"),
        _ => None,
    }
}

/// EG_SPAN_MOVERS: the pieces that move on the clock, one batch kind apart from the still ones.
pub const EG_SPAN_MOVERS: [&str; 4] = ["drift", "rail", "drum", "moon"];
/// EG_SPAN_KINDS_MAX: the most batch kinds a circle's spans hold.
pub const EG_SPAN_KINDS_MAX: usize = 16;
/// EG_STEP_GONE_Y: where a gone step's bucket waits.
pub const EG_STEP_GONE_Y: f64 = -400.0;
/// EG_WALL_SEG_M: a Falling Wall's segment's length.
pub const EG_WALL_SEG_M: f64 = 2.0;

/// egStepKey: the bucket a circle's step stands as.
pub fn eg_step_key(h: i64, i: i64) -> String {
    format!("eg:step:{h}:{i}")
}

/// beatKind: a Beat's batch kind by its beat (the pieces of one beat share one picture map).
pub fn beat_kind(beat: f64) -> String {
    format!("beat@{}", round(beat * 1000.0))
}

/// egGhostRgb: a ghost's colour, the Standard's own, the palette's safety under any other (`safety` the palette's
/// when it is not the Standard).
pub fn eg_ghost_rgb(safety: Option<[f64; 3]>, standard: [f64; 3]) -> [f64; 3] {
    safety.unwrap_or(standard)
}
