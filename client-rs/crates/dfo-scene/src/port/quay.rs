//! A berth's quay and its gangway (`src/world/quayModel.js`): the deck, the jetty and its ramp, the piles, bollards,
//! lanterns, cargo and the pier's dress (joists, braces, fenders, ladders, cleats, coils, the crane, the jetty's lamps),
//! all from a plan `src/systems/naval/quays.js` planQuay lays. The plan is the rules' side; this is how it is drawn.

use crate::makers::js::round;
use crate::makers::meshkit::{MeshBuilder, Model, Sub, Tex, V3};
use crate::mesh::js_hypot;
use crate::townstand::cylinder_x;
use serde::Deserialize;

const WOOD: Tex = [67, 0];
const WOOD_DARK: Tex = [67, 8];
const IRON: Tex = [0, 79];
const GLOW: Tex = [0, 10];
const ROPE: Tex = [0, 77];

/// quays.js: the deck's depth, the piles', bollards' and lanterns' sizes, the kerb and the dress's widths (m).
pub const QUAY_DECK_T: f64 = 0.3;
pub const PILE_R: f64 = 0.22;
pub const BOLLARD_R: f64 = 0.18;
pub const BOLLARD_H: f64 = 0.55;
pub const LANTERN_UP: f64 = 3.2;
pub const LANTERN_ARM: f64 = 0.45;
pub const LANTERN_DROP: f64 = 0.35;
pub const QUAY_KERB_W: f64 = 0.3;
pub const QUAY_KERB_H: f64 = 0.15;
pub const BRACE_W: f64 = 0.14;
pub const FENDER_W: f64 = 0.26;

/// The jetty's rails, the joists under a deck and a ladder's rungs (m).
pub const RAIL_UP: f64 = 1.0;
pub const RAIL_STEP: f64 = 2.0;
pub const JOIST_STEP: f64 = 1.2;
pub const JOIST_H: f64 = 0.18;
pub const RUNG_STEP: f64 = 0.3;
pub const LADDER_GRAB: f64 = 0.6;

/// An x/z rectangle in the berth's frame.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Rect {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
}

/// The ramp down to a beach: a slab along x from (x0, y0) to (x1, y1), across z0..z1.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Ramp {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z0: f64,
    pub z1: f64,
}

/// A crate (stacked `stack` high, `s` its side) or a barrel (`s` its radius).
#[derive(Clone, Debug, Deserialize)]
pub struct Cargo {
    pub kind: String,
    pub x: f64,
    pub z: f64,
    pub s: f64,
    #[serde(default)]
    pub stack: u32,
}

/// The first berth's cargo crane: its post at (x, z), `up` tall, its jib `jib` along z toward `dir`, the hook `hook` up.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Crane {
    pub x: f64,
    pub z: f64,
    pub dir: f64,
    pub up: f64,
    pub jib: f64,
    pub hook: f64,
}

/// planQuay's plan, the parts the model draws.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuayPlan {
    pub deck: f64,
    pub quay: Rect,
    pub jetty: Option<Rect>,
    pub ramp: Option<Ramp>,
    /// [x, z, foot].
    pub piles: Vec<[f64; 3]>,
    pub bollards: Vec<[f64; 2]>,
    pub lanterns: Vec<[f64; 2]>,
    pub cargo: Vec<Cargo>,
    #[serde(default)]
    pub braces: Vec<[V3; 2]>,
    /// [z, foot].
    #[serde(default)]
    pub fenders: Vec<[f64; 2]>,
    /// [z, foot].
    #[serde(default)]
    pub ladders: Vec<[f64; 2]>,
    #[serde(default)]
    pub cleats: Vec<[f64; 2]>,
    /// [x, z, r].
    #[serde(default)]
    pub coils: Vec<[f64; 3]>,
    pub crane: Option<Crane>,
    /// [x, z, side].
    #[serde(default)]
    pub jetty_lanterns: Vec<[f64; 3]>,
}

/// The quay's model and the part of it that collides: its first `solid_vertices` vertices and `solid_indices` indices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuayModel {
    pub model: Model,
    pub solid_vertices: usize,
    pub solid_indices: usize,
}

/// quays.js lanternHead: a quay lantern's glass for a post at (lx, lz).
pub fn lantern_head(lx: f64, lz: f64, deck: f64) -> V3 {
    [lx - LANTERN_ARM, deck + LANTERN_UP - LANTERN_DROP, lz]
}

/// quays.js jettyLanternHead: a jetty lamp's glass for a post at (lx, lz) on the rail of `side`.
pub fn jetty_lantern_head(lx: f64, lz: f64, side: f64, deck: f64) -> V3 {
    [lx, deck + LANTERN_UP - LANTERN_DROP, lz + side * LANTERN_ARM]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = js_hypot(&a);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
fn neg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

/// A squared timber from `a` to `b`, `w` across: its four sides and its two ends.
fn beam(m: &mut MeshBuilder, tex: Tex, a: V3, b: V3, w: f64) {
    let d = sub(b, a);
    let u = unit(d);
    let len = js_hypot(&d);
    let s = unit(cross(u, if u[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    let t = unit(cross(s, u));
    let h = w / 2.0;
    let at = |p: V3, i: f64, j: f64| {
        [p[0] + (s[0] * i + t[0] * j) * h, p[1] + (s[1] * i + t[1] * j) * h, p[2] + (s[2] * i + t[2] * j) * h]
    };
    let uv = [[0.0, 0.0], [len, 0.0], [len, -w], [0.0, -w]];
    for (i0, j0, i1, j1, n) in
        [(-1., -1., 1., -1., neg(t)), (1., -1., 1., 1., s), (1., 1., -1., 1., t), (-1., 1., -1., -1., neg(s))]
    {
        m.quad_uv(tex, at(a, i0, j0), at(b, i0, j0), at(b, i1, j1), at(a, i1, j1), n, uv);
    }
    m.quad(tex, at(a, -1., -1.), at(a, 1., -1.), at(a, 1., 1.), at(a, -1., 1.), neg(u));
    m.quad(tex, at(b, -1., -1.), at(b, -1., 1.), at(b, 1., 1.), at(b, 1., -1.), u);
}

/// A lantern's head about its glass's middle: its cap, its lit glass (`glass` across) and its iron frame.
fn hang_lantern(m: &mut MeshBuilder, [x, y, z]: V3, glass: f64) {
    m.box_(IRON, [x, y + 0.2, z], [0.24, 0.05, 0.24], 1.0);
    m.box_(GLOW, [x, y, z], [glass, 0.32, glass], 1.0);
    for (dx, dz) in [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)] {
        m.box_(IRON, [x + dx, y, z + dz], [0.025, 0.34, 0.025], 1.0);
    }
    m.box_(IRON, [x, y - 0.19, z], [0.22, 0.05, 0.22], 1.0);
}

/// A slab along x from (xa, ya) to (xb, yb), `t` thick, across z0..z1: a ramp.
#[allow(clippy::too_many_arguments)]
fn slab(m: &mut MeshBuilder, tex: Tex, xa: f64, ya: f64, xb: f64, yb: f64, z0: f64, z1: f64, t: f64) {
    let len = js_hypot(&[xb - xa, yb - ya]);
    let len = if len == 0.0 || len.is_nan() { 1.0 } else { len };
    let n = [-(yb - ya) / len, (xb - xa) / len, 0.0];
    let uv = [[0.0, 0.0], [len * 0.5, 0.0], [len * 0.5, -(z1 - z0) * 0.5], [0.0, -(z1 - z0) * 0.5]];
    m.quad_uv(tex, [xa, ya, z0], [xb, yb, z0], [xb, yb, z1], [xa, ya, z1], n, uv);
    m.quad_uv(tex, [xa, ya - t, z1], [xb, yb - t, z1], [xb, yb - t, z0], [xa, ya - t, z0], [-n[0], -n[1], 0.0], uv);
    m.quad(tex, [xa, ya - t, z0], [xb, yb - t, z0], [xb, yb, z0], [xa, ya, z0], [0.0, 0.0, -1.0]);
    m.quad(tex, [xb, yb - t, z1], [xa, ya - t, z1], [xa, ya, z1], [xb, yb, z1], [0.0, 0.0, 1.0]);
    m.quad(tex, [xb, yb - t, z0], [xb, yb - t, z1], [xb, yb, z1], [xb, yb, z0], [1.0, 0.0, 0.0]);
    m.quad(tex, [xa, ya - t, z1], [xa, ya - t, z0], [xa, ya, z0], [xa, ya, z1], [-1.0, 0.0, 0.0]);
}

/// One rail along x from `xa` to `xb` at `z`: posts every RAIL_STEP and the rail over them.
fn rail_x(m: &mut MeshBuilder, xa: f64, xb: f64, z: f64, deck: f64) {
    if xb - xa < 0.5 {
        return;
    }
    let n = round((xb - xa) / RAIL_STEP).max(1.0) as u32;
    for k in 0..=n {
        let x = xa + ((xb - xa) * k as f64) / n as f64;
        m.box_(WOOD_DARK, [x, deck + RAIL_UP / 2.0, z], [0.12, RAIL_UP, 0.12], 2.0);
    }
    m.box_(WOOD_DARK, [(xa + xb) / 2.0, deck + RAIL_UP, z], [xb - xa, 0.1, 0.1], 1.0);
}

/// buildQuayModel: a berth's quay as a model in its frame, the solid faces first, then the loose (drawn, never collided).
pub fn build_quay_model(plan: &QuayPlan) -> QuayModel {
    let (mut m, mut loose) = (MeshBuilder::new(), MeshBuilder::new());
    let (deck, q, t) = (plan.deck, plan.quay, QUAY_DECK_T);
    let qz = (q.z0 + q.z1) / 2.0;
    m.box_(WOOD, [(q.x0 + q.x1) / 2.0, deck - t / 2.0, qz], [q.x1 - q.x0, t, q.z1 - q.z0], 0.5);
    m.box_(
        WOOD_DARK,
        [q.x0 + QUAY_KERB_W / 2.0, deck + QUAY_KERB_H / 2.0, qz],
        [QUAY_KERB_W, QUAY_KERB_H, q.z1 - q.z0],
        1.0,
    );
    m.box_(WOOD_DARK, [q.x0 + 0.12, deck - t - 0.2, qz], [0.24, 0.4, q.z1 - q.z0], 1.0);
    if let Some(j) = plan.jetty.filter(|j| j.x1 - j.x0 > 0.05) {
        m.box_(WOOD, [(j.x0 + j.x1) / 2.0, deck - t / 2.0, (j.z0 + j.z1) / 2.0], [j.x1 - j.x0, t, j.z1 - j.z0], 0.5);
        let end = j.x1 - if plan.ramp.is_some() { 0.0 } else { 1.5 };
        rail_x(&mut m, j.x0 + 0.3, end, j.z0 + 0.06, deck);
        rail_x(&mut m, j.x0 + 0.3, end, j.z1 - 0.06, deck);
    }
    if let Some(r) = plan.ramp {
        slab(&mut m, WOOD, r.x0, r.y0, r.x1, r.y1, r.z0, r.z1, t);
    }
    for &[x, z, foot] in &plan.piles {
        let top = deck - t;
        if top - foot > 0.05 {
            m.cylinder_y(WOOD_DARK, [x, foot, z], PILE_R, top - foot, 6, 1.2, false);
        }
    }
    for &[x, z] in &plan.bollards {
        m.cylinder_y(IRON, [x, deck, z], BOLLARD_R, BOLLARD_H, 8, 0.5, true);
        m.cylinder_y(IRON, [x, deck + BOLLARD_H, z], BOLLARD_R * 1.35, 0.08, 8, 0.5, true);
    }
    for &[x, z] in &plan.lanterns {
        m.cylinder_y(WOOD_DARK, [x, deck, z], 0.09, LANTERN_UP + 0.1, 6, 0.6, true);
        m.box_(WOOD_DARK, [x - LANTERN_ARM / 2.0, deck + LANTERN_UP + 0.04, z], [LANTERN_ARM + 0.12, 0.08, 0.08], 4.0);
        let head = lantern_head(x, z, deck);
        m.box_(IRON, [head[0], deck + LANTERN_UP - 0.04, head[2]], [0.03, 0.08, 0.03], 1.0);
        hang_lantern(&mut m, head, 0.18);
    }
    pier_dress(&mut m, &mut loose, plan);
    for c in &plan.cargo {
        if c.kind == "crate" {
            for k in 0..c.stack {
                let k = k as f64;
                m.box_(WOOD_DARK, [c.x, deck + c.s / 2.0 + k * c.s, c.z + k * 0.08], [c.s, c.s, c.s], 1.0 / c.s);
            }
        } else {
            m.cylinder_y(WOOD_DARK, [c.x, deck, c.z], c.s, 0.95, 8, 0.95, true);
            m.cylinder_y(IRON, [c.x, deck + 0.18, c.z], c.s + 0.015, 0.05, 8, 0.5, false);
            m.cylinder_y(IRON, [c.x, deck + 0.72, c.z], c.s + 0.015, 0.05, 8, 0.5, false);
        }
    }
    join(m.build(), loose.build())
}

/// joinModels: the solid's faces then the loose's, one model; the collider is the solid's prefix.
fn join(mut solid: Model, loose: Model) -> QuayModel {
    let (nv, ni) = (solid.positions.len() / 3, solid.indices.len());
    solid.positions.extend(&loose.positions);
    solid.normals.extend(&loose.normals);
    solid.uvs.extend(&loose.uvs);
    solid.indices.extend(loose.indices.iter().map(|&k| k + nv as u32));
    solid.sub_meshes.extend(loose.sub_meshes.iter().map(|s| Sub { start_index: s.start_index + ni as u32, ..*s }));
    QuayModel { model: solid, solid_vertices: nv, solid_indices: ni }
}

/// pierDress: the timbers under the decks, braces, fenders, ladders, cleats, coils, the crane and the jetty's lamps.
fn pier_dress(m: &mut MeshBuilder, loose: &mut MeshBuilder, plan: &QuayPlan) {
    let (deck, q) = (plan.deck, plan.quay);
    let under = deck - QUAY_DECK_T;
    let mut z = q.z0 + 0.3;
    while z <= q.z1 - 0.3 + 1e-6 {
        loose.box_(WOOD_DARK, [(q.x0 + q.x1) / 2.0, under - JOIST_H / 2.0, z], [q.x1 - q.x0 - 0.5, JOIST_H, 0.12], 1.0);
        z += JOIST_STEP;
    }
    loose.box_(WOOD_DARK, [q.x1 - 0.12, under - 0.2, (q.z0 + q.z1) / 2.0], [0.24, 0.4, q.z1 - q.z0], 1.0);
    if let Some(j) = plan.jetty.filter(|j| j.x1 - j.x0 > 0.5) {
        let mut x = j.x0 + 0.6;
        while x <= j.x1 - 0.3 + 1e-6 {
            loose.box_(
                WOOD_DARK,
                [x, under - JOIST_H / 2.0, (j.z0 + j.z1) / 2.0],
                [0.12, JOIST_H, j.z1 - j.z0 - 0.1],
                1.0,
            );
            x += JOIST_STEP;
        }
        for z in [j.z0 + 0.12, j.z1 - 0.12] {
            loose.box_(WOOD_DARK, [(j.x0 + j.x1) / 2.0, under - 0.16, z], [j.x1 - j.x0, 0.32, 0.2], 1.0);
        }
    }
    for &[a, b] in &plan.braces {
        beam(loose, WOOD_DARK, a, b, BRACE_W);
    }
    for &[z, foot] in &plan.fenders {
        let top = deck - 0.04;
        if top - foot < 0.1 {
            continue;
        }
        m.box_(WOOD_DARK, [q.x0 - 0.11, (top + foot) / 2.0, z], [0.2, top - foot, FENDER_W - 0.02], 1.0);
        m.box_(IRON, [q.x0 - 0.11, top - 0.04, z], [0.22, 0.06, FENDER_W], 1.0);
    }
    for &[z, foot] in &plan.ladders {
        let (lx, top) = (q.x0 - 0.1, deck + LADDER_GRAB);
        for dz in [-0.22, 0.22] {
            m.box_(IRON, [lx, (top + foot) / 2.0, z + dz], [0.05, top - foot, 0.05], 1.0);
        }
        m.box_(IRON, [lx + 0.12, top, z], [0.29, 0.05, 0.49], 1.0);
        let mut y = deck - 0.25;
        while y > foot + 0.1 {
            m.box_(IRON, [lx, y, z], [0.04, 0.04, 0.44], 1.0);
            y -= RUNG_STEP;
        }
    }
    for &[x, z] in &plan.cleats {
        loose.box_(IRON, [x, deck + 0.04, z], [0.12, 0.08, 0.16], 1.0);
        loose.box_(IRON, [x, deck + 0.11, z], [0.09, 0.06, 0.46], 1.0);
    }
    for &[x, z, r] in &plan.coils {
        loose.cylinder_y(ROPE, [x, deck, z], r, 0.07, 10, 0.3, true);
        loose.cylinder_y(ROPE, [x, deck + 0.07, z], r * 0.8, 0.06, 10, 0.3, true);
    }
    if let Some(c) = plan.crane {
        let (up, end) = (deck + c.up, c.z + c.dir * c.jib);
        m.box_(WOOD_DARK, [c.x, deck + c.up / 2.0, c.z], [0.34, c.up, 0.34], 1.0);
        m.box_(WOOD_DARK, [c.x, deck + 0.12, c.z], [0.9, 0.24, 0.9], 1.0);
        beam(m, WOOD_DARK, [c.x, up - 0.1, c.z - c.dir * 0.35], [c.x, up - 0.1, end + c.dir * 0.2], 0.24);
        beam(m, WOOD_DARK, [c.x, up - 1.9, c.z + c.dir * 0.17], [c.x, up - 0.22, c.z + c.dir * 1.9], 0.16);
        m.box_(IRON, [c.x, up - 0.32, end], [0.3, 0.2, 0.1], 1.0);
        m.box_(ROPE, [c.x, (up - 0.35 + deck + c.hook) / 2.0, end], [0.04, up - 0.35 - deck - c.hook, 0.04], 1.0);
        m.box_(IRON, [c.x, deck + c.hook - 0.06, end], [0.12, 0.12, 0.12], 1.0);
        m.box_(IRON, [c.x, deck + c.hook - 0.22, end + 0.04], [0.03, 0.2, 0.03], 1.0);
        m.box_(IRON, [c.x, deck + c.hook - 0.33, end + 0.08], [0.03, 0.03, 0.1], 1.0);
        m.box_(ROPE, [c.x, up / 2.0 + (deck + 1.1) / 2.0, c.z + c.dir * 0.2], [0.035, up - deck - 1.1, 0.035], 1.0);
        cylinder_x(m, ROPE, [c.x - 0.3, deck + 1.0, c.z + c.dir * 0.42], 0.13, 0.6, 8);
        for dx in [-0.36, 0.36] {
            m.box_(WOOD_DARK, [c.x + dx, deck + 0.55, c.z + c.dir * 0.42], [0.08, 1.1, 0.4], 1.0);
        }
    }
    for &[x, z, side] in &plan.jetty_lanterns {
        m.cylinder_y(WOOD_DARK, [x, deck, z], 0.09, LANTERN_UP + 0.1, 6, 0.6, true);
        m.box_(
            WOOD_DARK,
            [x, deck + LANTERN_UP + 0.04, z + (side * LANTERN_ARM) / 2.0],
            [0.08, 0.08, LANTERN_ARM + 0.12],
            4.0,
        );
        let head = jetty_lantern_head(x, z, side, deck);
        m.box_(IRON, [head[0], deck + LANTERN_UP - 0.04, head[2]], [0.03, 0.08, 0.03], 1.0);
        hang_lantern(m, head, 0.17);
    }
}

/// buildGangwayModel: a plank a metre long along +z, 0.9 wide, its lines either side; a matrix stretches it.
pub fn build_gangway_model() -> Model {
    let mut m = MeshBuilder::new();
    m.box_(WOOD, [0.0, 0.04, 0.5], [0.9, 0.08, 1.0], 1.0);
    for x in [-0.42, 0.42] {
        m.box_(ROPE, [x, 0.75, 0.5], [0.035, 0.035, 1.0], 1.0);
    }
    for k in 0..=4 {
        m.box_(WOOD_DARK, [0.0, 0.09, (k as f64 / 4.0) * 0.96 + 0.02], [0.86, 0.03, 0.04], 1.0);
    }
    m.build()
}
