//! The town mods' stand-ins (`src/world/townStandIns.js`): the port's own models for the pieces Beautiful Villages and
//! Beautiful Cities borrow from mods the port does not carry - the framed paintings, Rosy's hangings and rugs, the RMB
//! Resource Pack's rocks, hills, market stalls, stone blocks, domes and docks - and the recoloured bedclothes. The hill
//! seat and pads (`seat`) and the city-wall fill (`slice`) live beside it. Procedural: no ARENA2 bytes are read.

pub mod seat;
pub mod slice;
pub mod sprites;

use crate::makers::js::{cos, hypot, round, sin, PI};
use crate::makers::meshkit::{MeshBuilder, Model, Tex, Uv, QUAD_UV, V3};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// MeshReader.GlobalScale: one classic unit in metres.
pub const U: f64 = 0.025;

// ---- the beds ------------------------------------------------------------------------------------------------------

pub const TOWN_BED_FIRST: u32 = 42069;
/// The mods' bed faces half a turn from Daggerfall's; the alias turns the room's record back by this.
pub const TOWN_BED_TURN: u32 = 1024;
pub const TOWN_BED_COUNT: u32 = 18;
/// The port's archive of recoloured bedclothes: record `colour * 3 + cloth`.
pub const TOWN_BED_ARCHIVE: u32 = 38201;
pub const TOWN_BED_MODELS: [u32; 3] = [41000, 41001, 41002];
/// TEXTURE.090's cover, side and foot, which all three beds wear.
pub const TOWN_BEDCLOTHS: [u32; 3] = [5, 6, 7];

/// A bedcloth colour: the green's hue set to `hue`, its saturation and value multiplied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedColour {
    pub name: &'static str,
    pub hue: f64,
    pub sat: f64,
    pub val: f64,
}

pub const TOWN_BED_COLOURS: [BedColour; 6] = [
    BedColour { name: "blue", hue: 213.6, sat: 1.758, val: 1.536 },
    BedColour { name: "brown", hue: 28.3, sat: 2.505, val: 1.144 },
    BedColour { name: "grey", hue: 0.0, sat: 0.0, val: 0.969 },
    BedColour { name: "orange", hue: 15.1, sat: 2.596, val: 1.818 },
    BedColour { name: "purple", hue: 315.7, sat: 1.023, val: 1.138 },
    BedColour { name: "yellow", hue: 50.6, sat: 2.788, val: 1.425 },
];

/// A town bed id's classic bed model and colour index.
pub fn town_bed_of(id: u32) -> Option<(u32, usize)> {
    let k = id.checked_sub(TOWN_BED_FIRST)?;
    (k < TOWN_BED_COUNT).then(|| (TOWN_BED_MODELS[(k % 3) as usize], (k / 3) as usize))
}

pub fn bedcloth_record(colour: usize, cloth: usize) -> u32 {
    (colour * 3 + cloth) as u32
}

fn hsv_of(r: f64, g: f64, b: f64) -> [f64; 3] {
    let (r, g, b) = (r / 255.0, g / 255.0, b / 255.0);
    let mx = r.max(g).max(b);
    let d = mx - r.min(g).min(b);
    let mut h = 0.0;
    if d != 0.0 {
        h = if mx == r {
            ((g - b) / d) % 6.0
        } else if mx == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
    }
    [h, if mx != 0.0 { d / mx } else { 0.0 }, mx]
}

fn rgb_of(h: f64, s: f64, v: f64) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let [r, g, b] = if h < 60.0 {
        [c, x, 0.0]
    } else if h < 120.0 {
        [x, c, 0.0]
    } else if h < 180.0 {
        [0.0, c, x]
    } else if h < 240.0 {
        [0.0, x, c]
    } else if h < 300.0 {
        [x, 0.0, c]
    } else {
        [c, 0.0, x]
    };
    [round((r + m) * 255.0) as u8, round((g + m) * 255.0) as u8, round((b + m) * 255.0) as u8]
}

/// The green of Daggerfall's bedclothes, not the sheet's white or the frame's brown.
pub fn is_bedcloth_green(h: f64, s: f64) -> bool {
    s > 0.18 && h > 70.0 && h < 170.0
}

/// A classic bedcloth picture (top-down RGBA) in one colour: the green recoloured, all else kept, opaque.
pub fn recolour_bedcloth(rgba: &[u8], colour: &BedColour) -> Vec<u8> {
    let mut out = vec![0u8; rgba.len()];
    for (o, px) in out.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        let (mut r, mut g, mut b) = (px[0], px[1], px[2]);
        let [h, s, v] = hsv_of(r as f64, g as f64, b as f64);
        if is_bedcloth_green(h, s) {
            [r, g, b] = rgb_of(colour.hue, (s * colour.sat).min(1.0), (v * colour.val).min(1.0));
        }
        o.copy_from_slice(&[r, g, b, 255]);
    }
    out
}

// ---- the paintings -------------------------------------------------------------------------------------------------

/// TEXTURE.048's six framed paintings: [record, width px, height px], a pixel a classic unit.
pub const CLASSIC_PAINTINGS: [[u32; 3]; 6] =
    [[0, 50, 31], [1, 45, 37], [2, 38, 27], [3, 41, 30], [4, 23, 26], [5, 21, 22]];

/// How a painting hangs (src/world/townStandIns.js TOWN_PAINTINGS).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hang {
    /// Upright, facing +Z.
    V,
    /// Facing -X, its top along +Z.
    Y,
    /// Facing -X, its top along +Y.
    Yup,
    /// Facing -Y, its top along +Z.
    H,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Painting {
    pub hang: Hang,
    pub picture: usize,
    pub mirror: bool,
}

const PAINTINGS_V: [u32; 42] = [
    69424, 69426, 69428, 69429, 69431, 69432, 69435, 69436, 69437, 69440, 69441, 69444, 69445, 69446, 69447, 69448,
    69449, 69450, 69451, 69452, 69453, 69454, 69455, 69456, 69457, 69458, 69459, 69460, 69461, 69463, 69464, 79014,
    79016, 79018, 79019, 79021, 79025, 79026, 79027, 79028, 79029, 79030,
];
const PAINTINGS_Y: [u32; 11] = [69420, 69421, 69422, 69423, 69425, 69427, 79010, 79012, 79013, 79015, 79017];
const PAINTINGS_H: [u32; 8] = [69430, 69433, 69434, 69462, 79020, 79022, 79023, 79024];

/// Every painting id and how it hangs, by id; the k-th id wears picture k % 6, mirrored on odd sixes.
pub fn town_paintings() -> Vec<(u32, Painting)> {
    let mut ids: Vec<(u32, Hang)> = PAINTINGS_V.iter().map(|&i| (i, Hang::V)).collect();
    ids.extend(PAINTINGS_Y.iter().map(|&i| (i, Hang::Y)));
    ids.push((79011, Hang::Yup));
    ids.extend(PAINTINGS_H.iter().map(|&i| (i, Hang::H)));
    ids.sort_by_key(|p| p.0);
    ids.into_iter()
        .enumerate()
        .map(|(k, (id, hang))| (id, Painting { hang, picture: k % 6, mirror: (k / 6) % 2 == 1 }))
        .collect()
}

/// The back and edges of a frame.
const FRAME_BACK: Tex = [0, 46];

/// A painting's model: the classic picture on the face, a thin dark board behind it, the origin at the back's middle.
pub fn painting_model(p: Painting) -> Model {
    let [record, pw, ph] = CLASSIC_PAINTINGS[p.picture];
    let (w, h, back) = (pw as f64 * U, ph as f64 * U, 2.0 * U);
    let mut m = MeshBuilder::new();
    let tex = [48, record];
    let (u0, u1) = if p.mirror { (1.0, 0.0) } else { (0.0, 1.0) };
    let face: [V3; 4] =
        [[w / 2.0, h / 2.0, 0.0], [-w / 2.0, h / 2.0, 0.0], [-w / 2.0, -h / 2.0, 0.0], [w / 2.0, -h / 2.0, 0.0]];
    let uvs: [Uv; 4] = [[u0, 0.0], [u1, 0.0], [u1, -1.0], [u0, -1.0]];
    let lay = |[x, y, z]: V3| -> V3 {
        match p.hang {
            Hang::V => [x, y, z],
            Hang::Yup => [-z, y, x],
            Hang::Y => [-z, -x, y],
            Hang::H => [x, -z, y],
        }
    };
    let n = lay([0.0, 0.0, 1.0]);
    let pp = face.map(lay);
    m.quad_uv(tex, pp[0], pp[1], pp[2], pp[3], n, uvs);
    let bb = face.map(|f| lay([f[0], f[1], -back]));
    for i in 0..4 {
        let j = (i + 1) % 4;
        let mid = lay([(face[i][0] + face[j][0]) / 2.0, (face[i][1] + face[j][1]) / 2.0, 0.0]);
        let l = or_one(hypot(&mid));
        m.quad(FRAME_BACK, pp[i], pp[j], bb[j], bb[i], [mid[0] / l, mid[1] / l, mid[2] / l]);
    }
    m.quad(FRAME_BACK, bb[3], bb[2], bb[1], bb[0], [-n[0], -n[1], -n[2]]);
    m.build()
}

/// JS's `x || 1` for a length.
fn or_one(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

// ---- Rosy's other pieces -------------------------------------------------------------------------------------------

/// src/world/townPictures.js's archive.
pub const TOWN_PICTURE_ARCHIVE: u32 = 38202;
/// Rosy's small hangings (69467-69469) and rugs (69471, 69472) and the townPictures record each wears
/// (PICTURE.smallHanging(k) = 45 + k, PICTURE.rug(k) = 40 + k % 4).
pub const ROSYS_PICTURES: [(u32, u32); 5] = [(69467, 45), (69468, 46), (69469, 47), (69471, 42), (69472, 43)];

/// A small hanging: cloth on a rod, its picture on both faces.
pub fn small_hanging(record: u32) -> Model {
    let mut m = MeshBuilder::new();
    let tex = [TOWN_PICTURE_ARCHIVE, record];
    let (w, h, z) = (0.4, 0.6, 0.004);
    for side in [1.0, -1.0] {
        let l = (w / 2.0) * side;
        m.quad_uv(
            tex,
            [l, 0.0, z * side],
            [-l, 0.0, z * side],
            [-l, -h, z * side],
            [l, -h, z * side],
            [0.0, 0.0, side],
            QUAD_UV,
        );
    }
    cylinder_x(&mut m, [67, 0], [-w / 2.0 - 0.03, 0.0, 0.0], 0.012, w + 0.06, 6);
    m.build()
}

/// MeshBuilder.cylinderX: a cylinder along +X from `base` (a rung, a rod).
pub fn cylinder_x(m: &mut MeshBuilder, tex: Tex, [bx, by, bz]: V3, r: f64, len: f64, seg: u32) {
    for i in 0..seg {
        let a0 = (i as f64 / seg as f64) * PI * 2.0;
        let a1 = ((i + 1) as f64 / seg as f64) * PI * 2.0;
        let am = (a0 + a1) / 2.0;
        let p = |a: f64, x: f64| [bx + x, by + cos(a) * r, bz + sin(a) * r];
        let uv = [[0.0, 0.0], [len * 2.0, 0.0], [len * 2.0, -0.25], [0.0, -0.25]];
        m.quad_uv(tex, p(a0, 0.0), p(a1, 0.0), p(a1, len), p(a0, len), [0.0, cos(am), sin(am)], uv);
    }
}

/// A rug: its picture on top, a plain underside.
pub fn rug(record: u32) -> Model {
    let mut m = MeshBuilder::new();
    let tex = [TOWN_PICTURE_ARCHIVE, record];
    let (hw, hd, t) = (0.8, 0.5, 0.012);
    m.quad_uv(tex, [hw, t, -hd], [-hw, t, -hd], [-hw, t, hd], [hw, t, hd], [0.0, 1.0, 0.0], QUAD_UV);
    m.quad([0, 45], [hw, 0.0, hd], [-hw, 0.0, hd], [-hw, 0.0, -hd], [hw, 0.0, -hd], [0.0, -1.0, 0.0]);
    m.build()
}

// ---- the crop fields -----------------------------------------------------------------------------------------------

/// The four crop prefabs: [id, rangeX, rangeZ, spacing, noise] (src/world/flatFields.js sows them).
pub const TOWN_CROP_FIELDS: [(u32, f64, f64, f64, f64); 4] = [
    (53211, 85.0, 85.0, 4.0, 0.5),
    (53212, 35.0, 85.0, 4.0, 0.5),
    (53213, 85.0, 35.0, 4.0, 0.5),
    (53214, 35.0, 35.0, 4.0, 0.5),
];

// ---- the rocks -----------------------------------------------------------------------------------------------------

/// Each rock's mesh box [x0, x1, depth below, height above, z0, z1] and its prefab's scale.
#[allow(clippy::approx_constant)] // measured numbers, not pi
pub const RMBRP_ROCKS: [(u32, [f64; 6], f64); 23] = [
    (53006, [-0.273, 0.263, 0.123, 0.327, -0.308, 0.286], 6.0),
    (53012, [-0.431, 0.416, 0.13, 0.278, -0.282, 0.26], 5.0),
    (53014, [-0.475, 0.636, 0.001, 0.349, -0.421, 0.561], 4.0),
    (53017, [-0.228, 0.356, 0.003, 0.639, -0.382, 0.483], 6.0),
    (53020, [-0.738, 0.82, 0.004, 0.961, -0.562, 0.734], 4.0),
    (53023, [-0.814, 0.555, 0.255, 0.523, -0.619, 0.576], 2.0),
    (53029, [-0.356, 0.224, 0.092, 0.167, -0.319, 0.234], 6.0),
    (53030, [-0.343, 0.215, 0.069, 0.167, -0.221, 0.203], 8.0),
    (53031, [-0.307, 0.219, 0.085, 0.176, -0.236, 0.223], 6.0),
    (53032, [-0.504, 0.506, 0.124, 0.224, -0.553, 0.501], 3.0),
    (53033, [-0.333, 0.325, 0.102, 0.119, -0.36, 0.286], 4.0),
    (53035, [-0.349, 0.415, 0.09, 0.496, -0.414, 0.404], 4.0),
    (53036, [-0.335, 0.35, 0.103, 0.541, -0.294, 0.318], 6.0),
    (53037, [-0.898, 1.076, 0.141, 0.715, -0.788, 0.945], 4.0),
    (53038, [-0.93, 0.891, 0.176, 0.468, -0.618, 0.872], 4.0),
    (53039, [-1.194, 1.095, 0.164, 0.658, -0.875, 0.726], 4.0),
    (53040, [-1.005, 1.212, 0.189, 0.523, -1.161, 1.346], 3.0),
    (53042, [-0.99, 1.04, 0.114, 0.224, -1.176, 1.041], 4.0),
    (53054, [-0.387, 0.505, 0.0, 0.133, -0.316, 0.252], 8.0),
    (53064, [-0.397, 0.396, 0.0, 0.367, -0.45, 0.401], 6.0),
    (53083, [-0.387, 0.387, 0.0, 0.133, -0.252, 0.252], 6.0),
    (53085, [-0.255, 0.403, 0.0, 0.136, -0.405, 0.236], 8.0),
    (53086, [-1.305, 0.891, 0.0, 0.56, -0.611, 0.65], 4.0),
];

const ROCK: Tex = [302, 3];
const GRASS: Tex = [302, 2];

/// A rock's boulder over its mesh's box at its prefab's scale, or None for an id that is no rock.
pub fn rock_mesh(id: u32) -> Option<Model> {
    let (_, b, k) = RMBRP_ROCKS.iter().find(|r| r.0 == id)?;
    let [x0, x1, down, up, z0, z1] = b.map(|v| v * k);
    Some(boulder_mesh(x1 - x0, up, down, z1 - z0, id, (x0 + x1) / 2.0, (z0 + z1) / 2.0))
}

/// A boulder face's picture along the axis its normal leans on most, a repeat a metre.
pub fn boulder_uv(p: V3, n: V3) -> Uv {
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    if ay >= ax && ay >= az {
        return [p[0], -p[2]];
    }
    if ax >= az {
        [p[2], -p[1]]
    } else {
        [p[0], -p[1]]
    }
}

/// An eight-sided lump `w` x `l` across round (cx, cz), `up` above its origin and `down` below, pushed in by a seed;
/// each face looks out of it.
pub fn boulder_mesh(w: f64, up: f64, down: f64, l: f64, seed: u32, cx: f64, cz: f64) -> Model {
    const N: usize = 8;
    let mut m = MeshBuilder::new();
    let mut h = seed;
    let mut rnd = || {
        h = (h ^ (h >> 15)).wrapping_mul(2246822507).wrapping_add(0x9e3779b9);
        (h & 0xffff) as f64 / 0xffff as f64
    };
    let mut ring = |y: f64, k: f64| -> Vec<V3> {
        (0..N)
            .map(|i| {
                let a = (i as f64 / N as f64) * PI * 2.0;
                let r = k * (0.82 + rnd() * 0.18);
                [cx + cos(a) * (w / 2.0) * r, y, cz + sin(a) * (l / 2.0) * r]
            })
            .collect()
    };
    let low = -down.max(0.05);
    let base = ring(low, 0.92);
    let mid = ring(up * 0.45, 1.0);
    let top = ring(up * 0.85, 0.62);
    let (crown, foot) = ([cx, up, cz], [cx, low, cz]);
    let mut face = |a: V3, b: V3, c: V3| {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let g = [(a[0] + b[0] + c[0]) / 3.0 - cx, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0 - cz];
        let sign = if n[0] * g[0] + n[1] * g[1] + n[2] * g[2] < 0.0 { -1.0 } else { 1.0 };
        let l2 = sign * or_one(hypot(&n));
        let nn = [n[0] / l2, n[1] / l2, n[2] / l2];
        m.tri_uv(ROCK, a, b, c, nn, boulder_uv(a, nn), boulder_uv(b, nn), boulder_uv(c, nn));
    };
    for i in 0..N {
        let j = (i + 1) % N;
        for (lo, hi) in [(&base, &mid), (&mid, &top)] {
            face(lo[i], hi[j], hi[i]);
            face(lo[i], lo[j], hi[j]);
        }
        face(top[i], crown, top[j]);
        face(base[j], base[i], foot);
    }
    m.build()
}

// ---- the hills -----------------------------------------------------------------------------------------------------

/// The pack's hills and the surface each wears.
pub const RMBRP_HILLS: [(u32, bool); 23] = [
    (52012, false),
    (52018, false),
    (52022, false),
    (52025, false),
    (52028, false),
    (52035, false),
    (52058, false),
    (52458, false),
    (52463, true),
    (52508, false),
    (52543, true),
    (52548, false),
    (52599, true),
    (52613, true),
    (52638, false),
    (52663, true),
    (52683, true),
    (52703, true),
    (52713, true),
    (52725, false),
    (52758, false),
    (52816, true),
    (52973, true),
];
/// src/world/rmbrpHillShapes.js: bearings and rings of a hill's polar profile.
pub const SHAPE_BEARINGS: usize = 16;
pub const SHAPE_RINGS: usize = 10;

/// A hill's measured polar profile (src/world/rmbrpHillShapes.js RMBRP_HILL_SHAPES).
#[derive(Clone, Debug, Deserialize)]
pub struct HillShape {
    pub c: [f64; 2],
    pub top: f64,
    pub reach: Vec<f64>,
    pub rings: Vec<Vec<f64>>,
}

/// Every hill's shape by id (the JS table, copied as JSON; the conformance hashes catch a drift).
pub fn hill_shapes() -> &'static BTreeMap<u32, HillShape> {
    static SHAPES: OnceLock<BTreeMap<u32, HillShape>> = OnceLock::new();
    SHAPES.get_or_init(|| serde_json::from_str(include_str!("hill_shapes.json")).expect("hill shapes are JSON"))
}

/// A hill's texture coordinates: a plan view in its own frame, a picture every 4 m.
pub fn hill_plan_uv(x: f64, z: f64) -> Uv {
    [x / 4.0, -z / 4.0]
}

/// One hill at its polar profile, each triangle facing up along its own normal.
pub fn hill_mesh(shape: &HillShape, rock: bool) -> Model {
    let mut m = MeshBuilder::new();
    let tex = if rock { ROCK } else { GRASS };
    let (kk, nn) = (SHAPE_BEARINGS, SHAPE_RINGS);
    let [cx, cz] = shape.c;
    let p = |k: usize, j: usize| -> V3 {
        if j == 0 {
            return [cx, shape.top, cz];
        }
        let b = k % kk;
        let a = (b as f64 / kk as f64) * PI * 2.0;
        let r = (shape.reach[b] * j as f64) / nn as f64;
        [cx + cos(a) * r, shape.rings[b][j - 1], cz + sin(a) * r]
    };
    let uv = |q: V3| hill_plan_uv(q[0], q[2]);
    let mut face = |a: V3, b: V3, c: V3| {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = or_one(hypot(&n));
        let sgn = if n[1] < 0.0 { -1.0 } else { 1.0 };
        m.tri_uv(tex, a, b, c, [(sgn * n[0]) / l, (sgn * n[1]) / l, (sgn * n[2]) / l], uv(a), uv(b), uv(c));
    };
    for j in 1..=nn {
        for k in 0..kk {
            let (a, b, c, d) = (p(k, j), p(k + 1, j), p(k + 1, j - 1), p(k, j - 1));
            if j == 1 {
                face(a, b, d);
            } else {
                face(a, b, c);
                face(a, c, d);
            }
        }
    }
    m.build()
}

/// The hill drawn for `id` while the town stand-ins are on, built once; None for an id that is no hill.
pub fn rmbrp_hill_model(id: u32) -> Option<&'static Model> {
    static HILLS: OnceLock<BTreeMap<u32, Model>> = OnceLock::new();
    HILLS
        .get_or_init(|| RMBRP_HILLS.iter().map(|&(id, rock)| (id, hill_mesh(&hill_shapes()[&id], rock))).collect())
        .get(&id)
}

// ---- the market stalls ---------------------------------------------------------------------------------------------

/// Each stall's awning cloth.
pub const RMBRP_STALLS: [(u32, Tex); 17] = [
    (53100, [49, 5]),
    (53101, [449, 1]),
    (53102, [449, 2]),
    (53103, [449, 3]),
    (53104, [49, 0]),
    (53106, [49, 2]),
    (53107, [49, 3]),
    (53108, [49, 4]),
    (53109, [49, 5]),
    (53113, [49, 5]),
    (53115, [449, 2]),
    (53117, [49, 0]),
    (53118, [49, 1]),
    (53121, [49, 4]),
    (53122, [49, 5]),
    (53123, [49, 6]),
    (53124, [49, 8]),
];
pub const RMBRP_STALL_SCALE: f64 = 0.75;
pub const RMBRP_STALL_OPEN_FIRST: u32 = 53113;
pub const RMBRP_STALL_OPEN_SHIFT: V3 = [-0.2, 0.206, 0.066];

/// The pack's stall, measured (src/world/townStandIns.js RMBRP_STALL_FRAME), before the prefab's scale.
mod frame {
    pub const BACK: [f64; 2] = [-2.75, -2.382];
    pub const FRONT: [f64; 2] = [-0.257, 0.118];
    pub const SIDES: [[f64; 2]; 2] = [[-2.48, -2.105], [2.02, 2.4]];
    pub const TOPS: [f64; 2] = [4.4, 3.638];
    pub const BEAM: [f64; 2] = [3.76, 4.138];
    pub const LINTEL: [f64; 2] = [3.01, 3.388];
    pub const VALANCE: f64 = 0.5;
    pub const COUNTER_X: [f64; 2] = [-1.07, 0.4];
    pub const COUNTER_Z: [f64; 2] = [-1.792, 1.708];
    pub const COUNTER_TOP: f64 = 1.388;
}
const STALL_WOOD: Tex = [67, 1];
const STALL_FRINGE: Tex = [49, 9];

/// A market stall wearing `cloth`; `open` the pack's second mesh (shifted, no counter).
pub fn stall(cloth: Tex, open: bool) -> Model {
    use frame::*;
    let [dx, dy, dz] = if open { RMBRP_STALL_OPEN_SHIFT } else { [0.0; 3] };
    let mut m = MeshBuilder::new();
    let (x, y, z) = (|v: f64| v + dx, |v: f64| v + dy, |v: f64| v + dz);
    let block = |m: &mut MeshBuilder, tex: Tex, [x0, x1]: [f64; 2], [y0, y1]: [f64; 2], [z0, z1]: [f64; 2]| {
        m.box_(tex, [(x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0], [x1 - x0, y1 - y0, z1 - z0], 0.5)
    };
    for side in SIDES {
        block(&mut m, STALL_WOOD, BACK.map(x), [0.0, y(TOPS[0])], side.map(z));
        block(&mut m, STALL_WOOD, FRONT.map(x), [0.0, y(TOPS[1])], side.map(z));
    }
    let (near, far) = (z(SIDES[0][0]), z(SIDES[1][1]));
    let inner = [z(SIDES[0][1]), z(SIDES[1][0])];
    let v = VALANCE;
    let (bx, fx, by, fy) = (x(BACK[1]), x(FRONT[0]), y(BEAM[1]), y(LINTEL[1]));
    let run = hypot(&[fx - bx, fy - by]);
    block(&mut m, STALL_WOOD, [x(BACK[0]) + 0.01, bx], BEAM.map(y), inner);
    block(&mut m, STALL_WOOD, [fx, x(FRONT[1]) - 0.005], LINTEL.map(y), inner);
    let across = inner[1] - inner[0];
    let hem = [[0.0, 0.0], [0.0, -across], [1.0, -across], [1.0, 0.0]];
    for (px, top, nx) in [(x(BACK[0]), by, -1.0), (x(FRONT[1]), fy, 1.0)] {
        let (i0, i1) = (inner[0], inner[1]);
        m.sheet(STALL_FRINGE, [px, top - v, i0], [px, top - v, i1], [px, top, i1], [px, top, i0], [nx, 0.0, 0.0], hem);
    }
    let awning = [[0.0, 0.0], [(far - near) / 2.0, 0.0], [(far - near) / 2.0, -run / 2.0], [0.0, -run / 2.0]];
    let up = [(by - fy) / run, (fx - bx) / run, 0.0];
    m.sheet(cloth, [bx, by, near], [bx, by, far], [fx, fy, far], [fx, fy, near], up, awning);
    for (pz, nz) in [(near, -1.0), (far, 1.0)] {
        let uv = [[0.0, 0.0], [0.0, -run], [1.0, -run], [1.0, 0.0]];
        m.sheet(STALL_FRINGE, [bx, by - v, pz], [fx, fy - v, pz], [fx, fy, pz], [bx, by, pz], [0.0, 0.0, nz], uv);
    }
    if !open {
        block(&mut m, STALL_WOOD, COUNTER_X, [0.0, COUNTER_TOP], COUNTER_Z);
    }
    let mut built = m.build();
    // a uniform scale: the normals and the winding hold
    for p in &mut built.positions {
        *p = (*p as f64 * RMBRP_STALL_SCALE) as f32;
    }
    built
}

// ---- the stone blocks, the domes -----------------------------------------------------------------------------------

/// The pack's stone block in centimetres, and each prefab's scale.
pub const RMBRP_BLOCK_CM: V3 = [320.0, 160.0, 320.0];

fn rmbrp_block(scale: f64, tex: Tex) -> Model {
    let mut m = MeshBuilder::new();
    let k = scale / 100.0;
    m.box_(tex, [0.0; 3], RMBRP_BLOCK_CM.map(|c| c * k), 0.5);
    m.build()
}

/// Metres a unit of the domes' meshes.
pub const DOME_UNIT: f64 = 0.01 * 4.6875;
/// The domes' profile, [corner radius, height] in their units.
pub const DOME_PROFILE: [[f64; 2]; 7] =
    [[102.4, 1.15], [102.4, 77.4], [94.6, 116.6], [72.4, 149.8], [39.2, 172.0], [19.7, 175.9], [6.4, 179.8]];
pub const DOME_SPIRE: [[f64; 2]; 2] = [[4.8, 205.4], [0.0, 229.4]];
/// Where the meshes change picture.
pub const DOME_BANDS: [f64; 2] = [116.6, 179.8];

/// A dome: `low`, `high` and `spire` the three bands' pictures; no spire, a crown closed flat.
pub fn dome_model(low: Tex, high: Tex, spire: Option<Tex>) -> Model {
    const N: usize = 8;
    let mut m = MeshBuilder::new();
    let crown = DOME_PROFILE[DOME_PROFILE.len() - 1][1];
    let mut prof = DOME_PROFILE.to_vec();
    match spire {
        Some(_) => prof.extend_from_slice(&DOME_SPIRE),
        None => prof.push([0.0, crown]),
    }
    let p = |r: f64, y: f64, a: f64| [cos(a) * r * DOME_UNIT, y * DOME_UNIT, sin(a) * r * DOME_UNIT];
    for k in 0..prof.len() - 1 {
        let ([r0, y0], [r1, y1]) = (prof[k], prof[k + 1]);
        // past the bands only a spire's profile runs
        let tex = if y1 <= DOME_BANDS[0] {
            low
        } else if y1 <= DOME_BANDS[1] {
            high
        } else {
            spire.unwrap_or(high)
        };
        let (dr, dy) = (r1 - r0, y1 - y0);
        let l = hypot(&[dr, dy]);
        for i in 0..N {
            let a0 = (i as f64 / N as f64) * PI * 2.0;
            let a1 = ((i + 1) as f64 / N as f64) * PI * 2.0;
            let am = (a0 + a1) / 2.0;
            let n = [(cos(am) * dy) / l, -dr / l, (sin(am) * dy) / l];
            let (v0, v1) = ((-y0 * DOME_UNIT) / 2.0, (-y1 * DOME_UNIT) / 2.0);
            let (u0, u1) = (i as f64 / 2.0, (i + 1) as f64 / 2.0);
            if r1 == 0.0 {
                m.tri_uv(
                    tex,
                    p(r0, y0, a0),
                    p(r0, y0, a1),
                    p(0.0, y1, 0.0),
                    n,
                    [u0, v0],
                    [u1, v0],
                    [(u0 + u1) / 2.0, v1],
                );
            } else {
                let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
                m.quad_uv(tex, p(r0, y0, a0), p(r0, y0, a1), p(r1, y1, a1), p(r1, y1, a0), n, uv);
            }
        }
    }
    m.build()
}

// ---- the docks -----------------------------------------------------------------------------------------------------

pub const DOCK_SCALE: f64 = 2.0;
const DOCK_PLANK: Tex = [67, 7];
const DOCK_PILE: Tex = [67, 2];

/// A dock piece: its decks [x0, x1, z0, z1] and piles [x, z] in the mesh's own units.
pub struct Dock {
    pub decks: &'static [[f64; 4]],
    pub piles: &'static [[f64; 2]],
}

pub const RMBRP_DOCKS: [(u32, Dock); 3] = [
    (53140, Dock { decks: &[[-1.0, 1.0, 1.0, 5.0]], piles: &[[-1.0, 1.0], [1.0, 1.0], [-1.0, 5.0], [1.0, 5.0]] }),
    (
        53141,
        Dock {
            decks: &[[-1.0, 1.0, 0.0, 5.0]],
            piles: &[[-1.0, 0.1], [1.0, 0.1], [-1.0, 2.635], [1.0, 2.635], [-1.0, 5.0], [1.0, 5.0]],
        },
    ),
    (
        53142,
        Dock {
            decks: &[[-1.0, 1.0, 0.0, 5.0], [-3.5, -1.0, 3.5, 5.0], [1.0, 3.5, 3.5, 5.0]],
            piles: &[
                [-1.0, 0.1],
                [1.0, 0.1],
                [-1.0, 3.5],
                [1.0, 3.5],
                [-1.0, 5.0],
                [1.0, 5.0],
                [-3.5, 3.5],
                [3.5, 3.5],
                [-3.5, 5.0],
                [3.5, 5.0],
            ],
        },
    ),
];

/// A point of a dock's mesh in Unity's frame (x mirrored) at the prefab's scale.
fn dock_point(x: f64, y: f64, z: f64) -> V3 {
    [-x * DOCK_SCALE, y * DOCK_SCALE, z * DOCK_SCALE]
}

pub fn dock(d: &Dock) -> Model {
    let mut m = MeshBuilder::new();
    let s = DOCK_SCALE;
    for &[x0, x1, z0, z1] in d.decks {
        let c = dock_point((x0 + x1) / 2.0, -0.05, (z0 + z1) / 2.0);
        m.box_(DOCK_PLANK, c, [(x1 - x0) * s, 0.1 * s, (z1 - z0) * s], 0.5);
    }
    for &[x, z] in d.piles {
        m.cylinder_y(DOCK_PILE, dock_point(x, -2.5, z), 0.15 * s, 3.0 * s, 5, 1.0, true);
    }
    m.build()
}

/// A prism of four (x, y) `corners` from z0 to z1, its sides wound by the corners' own order (read off their area).
pub fn prism_z(m: &mut MeshBuilder, tex: Tex, corners: &[[f64; 2]; 4], z0: f64, z1: f64) {
    let mut area = 0.0;
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        area += a[0] * b[1] - b[0] * a[1];
    }
    let mut pts = *corners;
    if area < 0.0 {
        pts.reverse();
    }
    let at = |p: [f64; 2], z: f64| [p[0], p[1], z];
    m.quad(tex, at(pts[0], z1), at(pts[1], z1), at(pts[2], z1), at(pts[3], z1), [0.0, 0.0, 1.0]);
    m.quad(tex, at(pts[3], z0), at(pts[2], z0), at(pts[1], z0), at(pts[0], z0), [0.0, 0.0, -1.0]);
    for i in 0..4 {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = or_one(hypot(&d));
        m.quad(tex, at(a, z0), at(b, z0), at(b, z1), at(a, z1), [d[1] / l, -d[0] / l, 0.0]);
    }
}

/// The ramp (53143).
pub fn dock_ramp() -> Model {
    let mut m = MeshBuilder::new();
    let xy = |p: V3| [p[0], p[1]];
    let mut c = [
        xy(dock_point(0.0, 0.0, 0.0)),
        xy(dock_point(0.0, -0.2, 0.0)),
        xy(dock_point(-2.0, -0.7, 0.0)),
        xy(dock_point(-2.0, -0.5, 0.0)),
    ];
    c.reverse();
    prism_z(&mut m, DOCK_PLANK, &c, -2.0 * DOCK_SCALE, 0.0);
    m.build()
}

/// The steps (53144): five treads on two stringers.
pub fn dock_steps() -> Model {
    let mut m = MeshBuilder::new();
    let s = DOCK_SCALE;
    for k in 0..5 {
        let k = k as f64;
        m.box_(DOCK_PLANK, dock_point(-0.3 * (k + 0.5), -0.1 * k - 0.025, -1.0), [0.3 * s, 0.05 * s, 2.0 * s], 0.5);
    }
    for [z0, z1] in [[-1.9, -1.7], [-0.3, -0.1]] {
        let pts = [[0.0, -0.05], [-1.5, -0.55], [-1.5, -0.6], [0.0, -0.1]].map(|[x, y]| {
            let p = dock_point(x, y, 0.0);
            [p[0], p[1]]
        });
        prism_z(&mut m, DOCK_PLANK, &pts, z0 * s, z1 * s);
    }
    m.build()
}

/// RMBRP_PIECES: the stand-in model the port draws for one of the pack's pieces, or None for an id that is none.
pub fn rmbrp_piece(id: u32) -> Option<Model> {
    if let Some(m) = rock_mesh(id) {
        return Some(m);
    }
    if let Some(m) = rmbrp_hill_model(id) {
        return Some(m.clone());
    }
    if let Some((_, cloth)) = RMBRP_STALLS.iter().find(|s| s.0 == id) {
        return Some(stall(*cloth, id >= RMBRP_STALL_OPEN_FIRST));
    }
    if let Some((_, d)) = RMBRP_DOCKS.iter().find(|d| d.0 == id) {
        return Some(dock(d));
    }
    Some(match id {
        53160 => rmbrp_block(1.0, [361, 1]),
        53170 => rmbrp_block(2.0, [317, 0]),
        53182 => dome_model([12, 1], [6, 2], Some([6, 3])),
        53187 => dome_model([38, 1], [38, 1], None),
        53194 => dome_model([12, 1], [6, 3], Some([6, 3])),
        53143 => dock_ramp(),
        53144 => dock_steps(),
        _ => return None,
    })
}

/// The town stand-in model for `id` (the paintings, Rosy's pieces and the pack's pieces; the city-wall fill needs the
/// player's own wall, `slice::city_wall_fill_model`), or None.
pub fn town_stand_in_model(id: u32) -> Option<Model> {
    if let Some((_, p)) = town_paintings().into_iter().find(|p| p.0 == id) {
        return Some(painting_model(p));
    }
    if let Some(&(_, rec)) = ROSYS_PICTURES.iter().find(|p| p.0 == id) {
        return Some(if id >= 69471 { rug(rec) } else { small_hanging(rec) });
    }
    rmbrp_piece(id)
}

// ---- the clutter, items and gardens (flat stand-ins: [archive, record] of Daggerfall's own picture) -------------------

pub const TOWN_CLUTTER_ARCHIVE: u32 = 56790;
pub const TOWN_CLUTTER: [(u32, Tex); 22] = [
    (1, [200, 1]),
    (2, [205, 12]),
    (3, [209, 3]),
    (7, [200, 0]),
    (16, [205, 9]),
    (18, [209, 7]),
    (19, [205, 11]),
    (20, [200, 3]),
    (21, [205, 14]),
    (22, [205, 1]),
    (23, [209, 5]),
    (24, [205, 15]),
    (25, [200, 2]),
    (4, [209, 0]),
    (5, [205, 4]),
    (8, [205, 2]),
    (9, [209, 6]),
    (10, [205, 31]),
    (11, [209, 1]),
    (12, [205, 3]),
    (13, [205, 7]),
    (14, [209, 2]),
];
/// Archive 1210/1230's items: [archive, record] -> Daggerfall's [archive, record] and a size.
pub const TOWN_ITEMS: [([u32; 2], Tex, f64); 13] = [
    ([1210, 10], [205, 14], 0.6),
    ([1210, 11], [205, 11], 0.6),
    ([1210, 12], [205, 34], 0.6),
    ([1210, 17], [211, 31], 0.5),
    ([1210, 18], [211, 40], 0.75),
    ([1210, 19], [205, 13], 1.0),
    ([1210, 20], [205, 16], 1.0),
    ([1210, 1], [209, 8], 0.5),
    ([1210, 3], [209, 5], 0.75),
    ([1210, 4], [209, 6], 0.5),
    ([1210, 8], [205, 9], 1.0),
    ([1210, 9], [205, 9], 1.0),
    ([1230, 30], [202, 6], 1.0),
];
pub const TOWN_GARDEN_ARCHIVE: u32 = 10035;
pub const TOWN_GARDEN: [(u32, Tex); 7] =
    [(1, [301, 18]), (2, [301, 12]), (3, [301, 15]), (4, [301, 16]), (5, [301, 13]), (6, [301, 14]), (7, [301, 17])];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beds_and_cloths() {
        assert_eq!(town_bed_of(42069), Some((41000, 0)));
        assert_eq!(town_bed_of(42069 + 17), Some((41002, 5)));
        assert_eq!(town_bed_of(42069 + 18), None);
        assert_eq!(town_bed_of(1), None);
        // grey: the green cloth loses its hue; the white sheet is kept
        let px = recolour_bedcloth(&[60, 120, 60, 7, 250, 250, 250, 0], &TOWN_BED_COLOURS[2]);
        assert_eq!(&px[4..], &[250, 250, 250, 255]);
        assert_eq!(px[0], px[1]);
        assert_eq!(px[3], 255);
    }

    #[test]
    fn every_piece_builds() {
        assert_eq!(town_paintings().len(), 62);
        for (id, ..) in RMBRP_ROCKS {
            assert!(rmbrp_piece(id).is_some());
        }
        for id in [53160, 53170, 53182, 53187, 53194, 53140, 53141, 53142, 53143, 53144, 52758, 53100, 53124] {
            assert!(rmbrp_piece(id).is_some_and(|m| !m.indices.is_empty()), "{id}");
        }
        assert!(town_stand_in_model(69424).is_some() && town_stand_in_model(69471).is_some());
        assert!(rmbrp_piece(1).is_none());
    }
}
