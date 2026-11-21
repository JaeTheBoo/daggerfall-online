//! The Shattered Hour's meshes and pictures (`src/world/superDungeon`): the hall, its stones and orrery, the steps, the
//! Rift, the Remnant, the islands' hang and the works, and the pictures each wears, all made in code. This module holds
//! what they share: the realm's frame and stages (`src/net/superDungeon/sdBrain.js`), the gate's face builder
//! (`src/world/gate/gateModel.js` `faces`), the realm's pack and island (`src/world/superDungeon/sdRealm.js` `packRealmFaces`, `realmIsland`), the
//! paint box (`src/world/superDungeon/sdPixelKit.js`) and the look (`src/world/superDungeon/sdLook.js`).

pub mod brass_sky;
pub mod dungeon;
pub mod hall;
pub mod hall_art;
pub mod hang_art;
pub mod island;
pub mod look;
pub mod orrery;
pub mod pillar;
pub mod pixel_kit;
pub mod realm_art;
pub mod remnant;
pub mod remnant_art;
pub mod rift;
pub mod rift_art;
pub mod sky_art;
pub mod steps;
pub mod steps_art;
pub mod steps_law;
pub mod works;

use std::collections::BTreeMap;

use crate::makers::js::{cos, sin, PI};
use crate::mesh::{js_hypot, ModelMesh, SubMeshDraw};

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];

/// src/net/superDungeon/sdBrain.js SD_REALM_ORIGIN: the Threshold's centre in the dungeon's frame.
pub const SD_REALM_ORIGIN: V3 = [25.6, 0.0, 25.6];

/// A stage of the realm: a disc about (x, z), radius r (the realm's frame).
#[derive(Clone, Copy, Debug)]
pub struct Disc {
    pub x: f64,
    pub z: f64,
    pub r: f64,
}

pub const SD_THRESHOLD: Disc = Disc { x: 0.0, z: 0.0, r: 8.0 };
pub const SD_ORRERY: Disc = Disc { x: 0.0, z: 42.0, r: 18.0 };
pub const SD_ARENA: Disc = Disc { x: 0.0, z: 246.0, r: 26.0 };
/// src/net/superDungeon/sdBrain.js SD_WALK.
pub const SD_WALK: (f64, f64, f64, f64) = (0.0, 7.0, 25.0, 2.0);
/// src/net/superDungeon/sdBrain.js SD_STEPS (z0, z1).
pub const SD_STEPS: (f64, f64) = (60.0, 220.0);
pub const SD_PILLAR_R: f64 = 16.0;
pub const SD_PILLAR_W: f64 = 1.6;
pub const SD_PILLAR_H: f64 = 14.0;
/// The stones' count (src/net/superDungeon/sdBrain.js SD_STONES).
pub const SD_STONE_COUNT: usize = 6;
pub const SD_STONE_RING_R: f64 = 11.0;
pub const SD_HOURS: u32 = 12;

/// src/net/superDungeon/sdBrain.js realmToDungeon.
pub fn realm_to_dungeon(x: f64, y: f64, z: f64) -> V3 {
    [SD_REALM_ORIGIN[0] + x, SD_REALM_ORIGIN[1] + y, SD_REALM_ORIGIN[2] + z]
}

/// src/net/superDungeon/sdBrain.js SD_STONE_BEARINGS: each stone's bearing from +z, radians.
pub fn stone_bearings() -> [f64; SD_STONE_COUNT] {
    [30.0, 90.0, 150.0, 210.0, 270.0, 330.0].map(|d: f64| (d * PI) / 180.0)
}

/// src/net/superDungeon/sdBrain.js SD_STONE_POS: where each stone stands (x, z), the realm's frame.
pub fn stone_pos() -> [[f64; 2]; SD_STONE_COUNT] {
    stone_bearings().map(|b| [SD_ORRERY.x + SD_STONE_RING_R * sin(b), SD_ORRERY.z + SD_STONE_RING_R * cos(b)])
}

// src/world/superDungeon/sdRealm.js: the realm's pseudo-archive and its records.
pub const SD_REALM_ARCHIVE: u32 = 38151;
pub const SD_REALM_FLOOR_RECORD: u32 = 0;
pub const SD_REALM_BRASS_RECORD: u32 = 1;
pub const SD_REALM_ROOT_RECORD: u32 = 2;
pub const SD_REALM_DIAL_RECORD: u32 = 3;
pub const SD_REALM_ARENA_RECORD: u32 = 4;
pub const SD_REALM_COBBLE_RECORD: u32 = 31;
pub const SD_REALM_EDGE_RECORD: u32 = 32;
pub const SD_REALM_PILLAR_RECORD: u32 = 56;
pub const SD_ISLAND_SIDES: usize = 48;
pub const SD_ROOT_DEPTH: f64 = 22.0;
pub const SD_LIP: f64 = 0.5;
pub const SD_RIM_W: f64 = 0.35;
pub const SD_RIM_H: f64 = 0.12;
pub const SD_FLOOR_TILE_M: f64 = 2.0;
pub const SD_TOOTH_PITCH: f64 = 1.2;
pub const SD_TOOTH_OUT: f64 = 0.22;
pub const SD_TOOTH_W: f64 = 0.42;
pub const SD_TOOTH_FOOT: f64 = -0.42;
pub const SD_TOOTH_TOP: f64 = SD_RIM_H - 0.05;
pub const SD_EDGE_LINE: f64 = 0.03;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// src/world/gate/gateModel.js norm: a zero vector stays zero (its length read as 1).
pub fn norm(v: V3) -> V3 {
    let l = js_hypot(&v);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

/// One record's flat-shaded triangles, in the JS's numbers until they are packed.
#[derive(Clone, Debug, Default)]
pub struct FaceGroup {
    pub p: Vec<f64>,
    pub n: Vec<f64>,
    pub uv: Vec<f64>,
}

/// src/world/gate/gateModel.js faces(): flat-shaded triangles gathered by texture record.
#[derive(Clone, Debug, Default)]
pub struct Faces {
    pub by_rec: BTreeMap<u32, FaceGroup>,
}

impl Faces {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let g = self.by_rec.entry(rec).or_default();
        let n = norm(cross(sub(b, a), sub(c, a)));
        for (v, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend_from_slice(&v);
            g.n.extend_from_slice(&n);
            g.uv.extend_from_slice(&u);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv) {
        self.tri(rec, a, b, c, ua, ub, uc);
        self.tri(rec, a, c, d, ua, uc, ud);
    }

    /// src/world/superDungeon/sdRealm.js packRealmFaces in an archive of the caller's (the realm's by default).
    pub fn pack_in(&self, archive: u32) -> ModelMesh {
        let mut m = ModelMesh::default();
        let mut v = 0u32;
        for (&rec, g) in &self.by_rec {
            let n = (g.p.len() / 3) as u32;
            m.positions.extend(g.p.iter().map(|&x| x as f32));
            m.normals.extend(g.n.iter().map(|&x| x as f32));
            m.uvs.extend(g.uv.iter().map(|&x| x as f32));
            m.indices.extend(v..v + n);
            m.draws.push(SubMeshDraw { archive, record: rec, start_index: v, index_count: n });
            v += n;
        }
        m
    }

    /// src/world/superDungeon/sdRealm.js packRealmFaces: the realm's records, sorted, each a sub-mesh; indices 0..n.
    pub fn pack(&self) -> ModelMesh {
        self.pack_in(SD_REALM_ARCHIVE)
    }
}

/// src/world/superDungeon/sdRealm.js tileUv: the floor's tile, SD_FLOOR_TILE_M a repeat.
pub fn tile_uv(x: f64, z: f64) -> Uv {
    [x / SD_FLOOR_TILE_M, z / SD_FLOOR_TILE_M]
}

const UP: V3 = [0.0, 1.0, 0.0];

/// src/world/superDungeon/sdRealm.js quadFacing: a quad wound to face `want` whichever way its corners were listed.
#[allow(clippy::too_many_arguments)]
pub fn quad_facing(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, want: V3) {
    let (u, v) = (sub(b, a), sub(c, a));
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    if n[0] * want[0] + n[1] * want[1] + n[2] * want[2] >= 0.0 {
        f.quad(rec, a, b, c, d, ua, ub, uc, ud);
    } else {
        f.quad(rec, d, c, b, a, ud, uc, ub, ua);
    }
}

/// realmIsland's options (the JS's defaults: tile uv, y 0, no bands, teeth and floor).
pub struct IslandOpts<'a> {
    pub uv_of: &'a dyn Fn(f64, f64) -> Uv,
    pub y: f64,
    pub bands: u32,
    pub teeth: bool,
    pub floor: bool,
}

impl Default for IslandOpts<'_> {
    fn default() -> Self {
        Self { uv_of: &tile_uv, y: 0.0, bands: 0, teeth: true, floor: true }
    }
}

/// src/world/superDungeon/sdRealm.js realmIsland: one island's floor, brass lip, torn edge, edge line and teeth.
pub fn realm_island(f: &mut Faces, cx: f64, cz: f64, r: f64, rec: u32, o: &IslandOpts) {
    let y0 = o.y;
    let c = |x: f64, y: f64, z: f64| realm_to_dungeon(cx + x, y0 + y, cz + z);
    let e = |rr: f64, a: f64, y: f64| c(cos(a) * rr, y, sin(a) * rr);
    let sides = SD_ISLAND_SIDES as f64;
    for k in 0..SD_ISLAND_SIDES {
        let kf = k as f64;
        let (a0, a1) = ((kf / sides) * PI * 2.0, ((kf + 1.0) / sides) * PI * 2.0);
        let (x0, z0, x1, z1) = (cos(a0) * r, sin(a0) * r, cos(a1) * r, sin(a1) * r);
        if o.floor && o.bands > 0 {
            for b in 0..o.bands {
                let bands = o.bands as f64;
                let (r0, r1) = ((r * b as f64) / bands, (r * (b as f64 + 1.0)) / bands);
                let um = (r0 + r1) / 2.0 / SD_FLOOR_TILE_M;
                let (u0, u1) = (a0 * um, a1 * um);
                quad_facing(
                    f,
                    rec,
                    e(r0, a0, 0.0),
                    e(r0, a1, 0.0),
                    e(r1, a1, 0.0),
                    e(r1, a0, 0.0),
                    [u0, 0.0],
                    [u1, 0.0],
                    [u1, 1.0],
                    [u0, 1.0],
                    UP,
                );
            }
        } else if o.floor {
            f.tri(
                rec,
                c(0.0, 0.0, 0.0),
                c(x1, 0.0, z1),
                c(x0, 0.0, z0),
                (o.uv_of)(cx, cz),
                (o.uv_of)(cx + x1, cz + z1),
                (o.uv_of)(cx + x0, cz + z0),
            );
        }
        let ri = r - SD_RIM_W;
        let (xi0, zi0, xi1, zi1) = (cos(a0) * ri, sin(a0) * ri, cos(a1) * ri, sin(a1) * ri);
        let h = SD_RIM_H;
        let brass = SD_REALM_BRASS_RECORD;
        f.quad(
            brass,
            c(xi0, h, zi0),
            c(xi1, h, zi1),
            c(x1, h, z1),
            c(x0, h, z0),
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0, 0.2],
            [0.0, 0.2],
        );
        f.quad(
            brass,
            c(x0, 0.0, z0),
            c(x0, h, z0),
            c(x1, h, z1),
            c(x1, 0.0, z1),
            [0.0, 0.0],
            [0.0, 0.1],
            [1.0, 0.1],
            [1.0, 0.0],
        );
        f.quad(
            brass,
            c(xi1, 0.0, zi1),
            c(xi1, h, zi1),
            c(xi0, h, zi0),
            c(xi0, 0.0, zi0),
            [0.0, 0.0],
            [0.0, 0.1],
            [1.0, 0.1],
            [1.0, 0.0],
        );
        f.quad(
            SD_REALM_ROOT_RECORD,
            c(x0, -SD_LIP, z0),
            c(x0, 0.0, z0),
            c(x1, 0.0, z1),
            c(x1, -SD_LIP, z1),
            [kf / 8.0, 0.02],
            [kf / 8.0, 0.0],
            [(kf + 1.0) / 8.0, 0.0],
            [(kf + 1.0) / 8.0, 0.02],
        );
        let (re, ro, ye, am) = (r - SD_EDGE_LINE, r + 0.004, SD_RIM_H + 0.004, (a0 + a1) / 2.0);
        let q = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        quad_facing(
            f,
            SD_REALM_EDGE_RECORD,
            e(re, a0, ye),
            e(re, a1, ye),
            e(ro, a1, ye),
            e(ro, a0, ye),
            q[0],
            q[1],
            q[2],
            q[3],
            UP,
        );
        quad_facing(
            f,
            SD_REALM_EDGE_RECORD,
            e(ro, a0, ye - SD_EDGE_LINE),
            e(ro, a1, ye - SD_EDGE_LINE),
            e(ro, a1, ye),
            e(ro, a0, ye),
            q[0],
            q[1],
            q[2],
            q[3],
            sub(e(r + 1.0, am, 0.0), e(r, am, 0.0)),
        );
    }
    if !o.teeth {
        return;
    }
    let n = crate::makers::js::round((2.0 * PI * r) / SD_TOOTH_PITCH) as i64;
    for k in 0..n {
        let a = ((k as f64 + 0.5) / n as f64) * PI * 2.0;
        let (ca, sa) = (cos(a), sin(a));
        let at = |out: f64, side: f64, y: f64| c(ca * out - sa * side, y, sa * out + ca * side);
        for (q, want) in tooth_quads(r - 0.02, r + SD_TOOTH_OUT, SD_TOOTH_W / 2.0, &at) {
            quad_facing(
                f,
                SD_REALM_BRASS_RECORD,
                q[0],
                q[1],
                q[2],
                q[3],
                [0.0, 0.0],
                [0.2, 0.0],
                [0.2, 0.2],
                [0.0, 0.2],
                want,
            );
        }
    }
}

/// src/world/superDungeon/sdRealm.js toothQuads: a tooth's five faces, each with the way it faces.
fn tooth_quads(i: f64, o: f64, hw: f64, at: &dyn Fn(f64, f64, f64) -> V3) -> [([V3; 4], V3); 5] {
    let (t, fo) = (SD_TOOTH_TOP, SD_TOOTH_FOOT);
    let mid = at((i + o) / 2.0, 0.0, (t + fo) / 2.0);
    let face = |q: [V3; 4]| {
        let m = [(q[0][0] + q[2][0]) / 2.0, (q[0][1] + q[2][1]) / 2.0, (q[0][2] + q[2][2]) / 2.0];
        (q, sub(m, mid))
    };
    [
        face([at(i, -hw, t), at(i, hw, t), at(o, hw, t), at(o, -hw, t)]),
        face([at(o, -hw, fo), at(o, hw, fo), at(o, hw, t), at(o, -hw, t)]),
        face([at(i, -hw, fo), at(o, -hw, fo), at(o, -hw, t), at(i, -hw, t)]),
        face([at(i, hw, fo), at(o, hw, fo), at(o, hw, t), at(i, hw, t)]),
        face([at(i, -hw, fo), at(i, hw, fo), at(o, hw, fo), at(o, -hw, fo)]),
    ]
}
