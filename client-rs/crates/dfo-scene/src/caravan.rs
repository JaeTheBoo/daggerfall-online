//! The caravan's room as a model (`src/world/caravanRoomModel.js`): the inside of the caravan's body, every face
//! looking in, on the caravan's own pictures (src/world/wagonArt.js WAGON_ARCHIVE). Measures from src/world/wagonModels.js MEASURED.caravan.

use crate::makers::js::{cos, sin};
use crate::mesh::{ModelMesh, SubMeshDraw};
use crate::ships::bench::planar_uv;

type V3 = [f64; 3];
type Uv = [f64; 2];

/// src/world/wagonArt.js WAGON_ARCHIVE.
pub const WAGON_ARCHIVE: u32 = 38181;
/// src/world/wagonArt.js TEX's room records.
pub mod tex {
    pub const ROOM_SIDE: u32 = 15;
    pub const ROOM_FRONT: u32 = 16;
    pub const ROOM_REAR: u32 = 17;
    pub const ROOM_CEILING: u32 = 18;
    pub const ROOM_FLOOR: u32 = 19;
}
// src/world/wagonArt.js WAGON_TILE's room tiles, its side's band and the side window's texels.
const TILE_ROOM_SIDE: f64 = 2.9;
const TILE_ROOM_CEILING: [f64; 2] = [1.6, 1.6];
const TILE_ROOM_FLOOR: [f64; 2] = [1.6, 1.6];
const SIDE_Y0: f64 = 0.94;
const SIDE_Y1: f64 = 3.06;
const SIDE_WINDOW_X: [f64; 2] = [22.0, 42.0];
const TEX_SIZE: f64 = 64.0;
// src/world/wagonModels.js LIFT (src/systems/horse/horseCartLaw.js NORMAL_GROUND_OFFSET) and MEASURED.caravan.
const LIFT: f64 = 1.0;
const FLOOR_Y: f64 = 0.9425;
const SIDE_X: f64 = 1.36;
const BED_FRONT_Z: f64 = 5.1164;
const REAR_Z: f64 = -0.7077;
const END_TOP_Y: f64 = 3.5166;

/// The boards' thickness: how far the room's walls stand in from the body's outside (m).
pub const CARAVAN_WALL: f64 = 0.06;
/// How many facets the barrel ceiling is drawn in.
pub const CEILING_FACETS: u32 = 8;

/// CARAVAN_ROOM, in the lifted frame.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub half_x: f64,
    pub floor_y: f64,
    pub eaves_y: f64,
    pub peak_y: f64,
    pub rear_z: f64,
    pub front_z: f64,
}

pub const CARAVAN_ROOM: Room = Room {
    half_x: SIDE_X - CARAVAN_WALL,
    floor_y: FLOOR_Y - LIFT + 0.01,
    eaves_y: SIDE_Y1 - LIFT,
    peak_y: END_TOP_Y - LIFT - CARAVAN_WALL,
    rear_z: REAR_Z + CARAVAN_WALL,
    front_z: BED_FRONT_Z - CARAVAN_WALL,
};

/// Where a player stands entering the room: just inside its door, on its floor (lifted frame).
pub const CARAVAN_ENTER: V3 = [0.0, CARAVAN_ROOM.floor_y, CARAVAN_ROOM.rear_z + 0.3];
/// Where its lantern hangs: the barrel's peak, half way along the room (lifted frame).
pub const CARAVAN_LANTERN: V3 = [0.0, CARAVAN_ROOM.peak_y, (CARAVAN_ROOM.rear_z + CARAVAN_ROOM.front_z) / 2.0];

/// ceilingArc: the barrel's circle across the room through both eaves and the peak: (centre's y, radius, half angle).
pub fn ceiling_arc(room: &Room) -> (f64, f64, f64) {
    let (x, e, p) = (room.half_x, room.eaves_y, room.peak_y);
    let cy = (x * x + e * e - p * p) / (2.0 * (e - p));
    // libm: fdlibm's asin, as V8's Math.asin rounds.
    (cy, p - cy, libm::asin(x / (p - cy)))
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// A point of the room in the caravan's bake frame (metres over the ground).
fn baked(p: V3) -> V3 {
    [p[0], p[1] + LIFT, p[2]]
}
/// src/world/wagonModels.js caravanSideU: u along the caravan's side from the body's middle, the side window centred.
fn caravan_side_u(p: V3, n: V3, tile: f64) -> f64 {
    let mid = (REAR_Z + BED_FRONT_Z) / 2.0;
    let window_u = (SIDE_WINDOW_X[0] + SIDE_WINDOW_X[1] + 1.0) / 2.0 / TEX_SIZE;
    planar_uv([p[0], p[1], p[2] - mid], n, [tile, 1.0])[0] + 0.5 + window_u
}
/// The side walls' picture: u the side's own, v up the side's band.
fn side_uv(out: V3) -> impl Fn(V3) -> Uv {
    move |p| {
        let b = baked(p);
        [caravan_side_u(b, out, TILE_ROOM_SIDE), 1f64.min(0f64.max((b[1] - SIDE_Y0) / (SIDE_Y1 - SIDE_Y0)))]
    }
}
/// An end's picture laid whole: `sign` -1 the front's, 1 the rear's, as seen from outside.
fn end_uv(sign: f64) -> impl Fn(V3) -> Uv {
    move |p| {
        let b = baked(p);
        [0.5 + (sign * b[0]) / (2.0 * SIDE_X), (b[1] - FLOOR_Y) / (END_TOP_Y - FLOOR_Y)]
    }
}

#[derive(Default)]
struct Group {
    p: Vec<f64>,
    n: Vec<f64>,
    uv: Vec<f64>,
    i: Vec<u32>,
}

impl Group {
    /// A convex polygon facing `n`, each triangle wound to face it; `uv` each corner's picture point, `normals` per
    /// corner (a curved face's) or n.
    fn poly(&mut self, corners: &[V3], n: V3, uv: &dyn Fn(usize, V3) -> Uv, normals: Option<&[V3]>) {
        let base = (self.p.len() / 3) as u32;
        for (i, &c) in corners.iter().enumerate() {
            self.p.extend(c);
            self.n.extend(normals.map_or(n, |ns| ns[i]));
            self.uv.extend(uv(i, c));
        }
        let flip = dot(cross(sub(corners[1], corners[0]), sub(corners[2], corners[0])), n) < 0.0;
        for i in 1..corners.len() as u32 - 1 {
            self.i.extend(if flip { [base, base + i + 1, base + i] } else { [base, base + i, base + i + 1] });
        }
    }
}

/// caravanRoomModel: the room's model on the caravan's pictures, `records` each room picture's stand-in record
/// (floor, side, ceiling, rear, front; a paint's) or the built ones.
pub fn caravan_room_model(records: Option<[u32; 5]>) -> ModelMesh {
    let r = CARAVAN_ROOM;
    let (cy, rad, half) = ceiling_arc(&r);
    let (x, f, e, zr, zf) = (r.half_x, r.floor_y, r.eaves_y, r.rear_z, r.front_z);
    let (mut floor, mut side, mut ceiling, mut rear, mut front) =
        (Group::default(), Group::default(), Group::default(), Group::default(), Group::default());
    floor.poly(
        &[[-x, f, zr], [x, f, zr], [x, f, zf], [-x, f, zf]],
        [0.0, 1.0, 0.0],
        &|_, p| planar_uv(p, [0.0, 1.0, 0.0], TILE_ROOM_FLOOR),
        None,
    );
    let (right, left) = (side_uv([1.0, 0.0, 0.0]), side_uv([-1.0, 0.0, 0.0]));
    side.poly(&[[x, f, zr], [x, f, zf], [x, e, zf], [x, e, zr]], [-1.0, 0.0, 0.0], &|_, p| right(p), None);
    side.poly(&[[-x, f, zr], [-x, f, zf], [-x, e, zf], [-x, e, zr]], [1.0, 0.0, 0.0], &|_, p| left(p), None);
    // the barrel: a facet each step of the arc, its normals the arc's, its v the arc's length
    let at = |k: u32| {
        let a = -half + (2.0 * half * k as f64) / CEILING_FACETS as f64;
        (rad * sin(a), cy + rad * cos(a), [-sin(a), -cos(a), 0.0], rad * (a + half))
    };
    let [tu, tv] = TILE_ROOM_CEILING;
    for k in 0..CEILING_FACETS {
        let ((ax, ay, an, as_), (bx, by, bn, bs)) = (at(k), at(k + 1));
        let m = -half + (2.0 * half * (k as f64 + 0.5)) / CEILING_FACETS as f64;
        let mid = [-sin(m), -cos(m), 0.0];
        let uvs = [[zr / tu, as_ / tv], [zr / tu, bs / tv], [zf / tu, bs / tv], [zf / tu, as_ / tv]];
        let corners = [[ax, ay, zr], [bx, by, zr], [bx, by, zf], [ax, ay, zf]];
        ceiling.poly(&corners, mid, &|i, _| uvs[i], Some(&[an, bn, bn, an]));
    }
    // the two ends: a wall to the eaves and the barrel's gable over it, one convex polygon each
    let end = |z: f64| -> Vec<V3> {
        let mut c = vec![[-x, f, z], [x, f, z]];
        c.extend((0..=CEILING_FACETS).rev().map(|k| {
            let (gx, gy, _, _) = at(k);
            [gx, gy, z]
        }));
        c
    };
    let (rear_uv, front_uv) = (end_uv(1.0), end_uv(-1.0));
    rear.poly(&end(zr), [0.0, 0.0, 1.0], &|_, p| rear_uv(p), None);
    front.poly(&end(zf), [0.0, 0.0, -1.0], &|_, p| front_uv(p), None);
    // one model: a sub-mesh a picture, in TEX order
    let recs = records.unwrap_or([tex::ROOM_FLOOR, tex::ROOM_SIDE, tex::ROOM_CEILING, tex::ROOM_REAR, tex::ROOM_FRONT]);
    let mut out = ModelMesh { positions: vec![], normals: vec![], uvs: vec![], indices: vec![], draws: vec![] };
    for (g, record) in [floor, side, ceiling, rear, front].into_iter().zip(recs) {
        let (base, start) = ((out.positions.len() / 3) as u32, out.indices.len() as u32);
        out.positions.extend(g.p.iter().map(|&v| v as f32));
        out.normals.extend(g.n.iter().map(|&v| v as f32));
        out.uvs.extend(g.uv.iter().map(|&v| v as f32));
        out.indices.extend(g.i.iter().map(|i| base + i));
        out.draws.push(SubMeshDraw {
            archive: WAGON_ARCHIVE,
            record,
            start_index: start,
            index_count: g.i.len() as u32,
        });
    }
    out
}
