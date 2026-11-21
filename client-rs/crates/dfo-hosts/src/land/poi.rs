//! The places of interest standing in the world (src/scenes/poiHost.js), their display side: whether a new document
//! only moves a build or replaces it, the press ray against a part's box and faces, a POI's height on its ground, and
//! each part's drawn matrix and box in the scene. The documents, their matrices and lights are dfo-actors::poi's
//! (src/poi/poiRuntime.js); loading, decoding and the collider's filing are the app's.

use dfo_actors::poi::runtime::{box_through, part_matrix, place_matrix, Mat4};
use serde_json::Value;

/// The ground under a POI is read again at most every this many frames while it holds still.
pub const POI_GROUND_EVERY: u32 = 30;
/// A POI that failed to load is tried again after this long (ms).
pub const POI_RETRY_MS: f64 = 60_000.0;
/// The stand work's budget a frame (ms).
pub const POI_STAND_BUDGET_MS: f64 = 4.0;
/// A height moved by less than this is no move (a recentre's ulp).
pub const POI_Y_EPS: f64 = 1e-4;
/// The decoded pictures kept (bytes).
pub const POI_DECODED_KEEP_BYTES: usize = 32 * 1024 * 1024;
/// A light's flicker: steps a second, and how far it dips.
pub const FLICKER_HZ: f64 = 12.0;
pub const FLICKER_DEPTH: f64 = 0.25;

fn parts(d: &Value) -> &[Value] {
    d.get("parts").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn pick(p: &Value, keys: &[&str]) -> Vec<Value> {
    keys.iter().map(|k| p.get(*k).cloned().unwrap_or(Value::Null)).collect()
}

/// `sameBuild`: do two documents stand the same parts (meshes, materials, colliders, shadows, in order), so one is the
/// other moved?
pub fn same_build(a: &Value, b: &Value) -> bool {
    let build = |d: &Value| -> Vec<Vec<Value>> {
        parts(d).iter().map(|p| pick(p, &["key", "mesh", "materials", "collide", "shadow"])).collect()
    };
    parts(a).len() == parts(b).len() && build(a) == build(b)
}

/// `sameStand`: do two documents of one build stand in the same place (the place, each part's transform, the lights)?
/// Then the second only replaces the first: nothing is placed again.
pub fn same_stand(a: &Value, b: &Value) -> bool {
    let at = |d: &Value| {
        (
            d.get("place").cloned().unwrap_or(Value::Null),
            parts(d).iter().map(|p| pick(p, &["t", "r", "s"])).collect::<Vec<_>>(),
            d.get("lights").cloned().filter(|l| !l.is_null()).unwrap_or(Value::Array(Vec::new())),
        )
    };
    at(a) == at(b)
}

/// `rayBox`: does the ray o + t d meet the box [minX, minY, minZ, maxX, maxY, maxZ] before `max`? The slab test.
pub fn ray_box(o: [f64; 3], d: [f64; 3], b: [f64; 6], max: f64) -> bool {
    let (mut lo, mut hi) = (0.0f64, max);
    for a in 0..3 {
        if d[a].abs() < 1e-12 {
            if o[a] < b[a] || o[a] > b[a + 3] {
                return false;
            }
            continue;
        }
        let (mut t0, mut t1) = ((b[a] - o[a]) / d[a], (b[a + 3] - o[a]) / d[a]);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        lo = lo.max(t0);
        hi = hi.min(t1);
        if lo > hi {
            return false;
        }
    }
    true
}

/// `rayTriangles`: the nearest face the ray meets before `max` (Möller-Trumbore), or None.
pub fn ray_triangles(o: [f64; 3], d: [f64; 3], pos: &[f32], idx: &[u32], max: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    let p = |i: usize| pos[i] as f64;
    for tri in idx.chunks_exact(3) {
        let (a, b, c) = (tri[0] as usize * 3, tri[1] as usize * 3, tri[2] as usize * 3);
        let (e1x, e1y, e1z) = (p(b) - p(a), p(b + 1) - p(a + 1), p(b + 2) - p(a + 2));
        let (e2x, e2y, e2z) = (p(c) - p(a), p(c + 1) - p(a + 1), p(c + 2) - p(a + 2));
        let (px, py, pz) = (d[1] * e2z - d[2] * e2y, d[2] * e2x - d[0] * e2z, d[0] * e2y - d[1] * e2x);
        let det = e1x * px + e1y * py + e1z * pz;
        if det.abs() < 1e-12 {
            continue;
        }
        let inv = 1.0 / det;
        let (tx, ty, tz) = (o[0] - p(a), o[1] - p(a + 1), o[2] - p(a + 2));
        let u = (tx * px + ty * py + tz * pz) * inv;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let (qx, qy, qz) = (ty * e1z - tz * e1y, tz * e1x - tx * e1z, tx * e1y - ty * e1x);
        let v = (d[0] * qx + d[1] * qy + d[2] * qz) * inv;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let t = (e2x * qx + e2y * qy + e2z * qz) * inv;
        if t > 1e-6 && t < best.unwrap_or(max) {
            best = Some(t);
        }
    }
    best
}

/// A scale's hand: true where it mirrors (an odd number of its axes negative).
pub fn mirrors(s: [f64; 3]) -> bool {
    s[0] * s[1] * s[2] < 0.0
}

/// `inside`: are the feet within a part's box (`b` in its pixel's frame, `t` the pixel's translation), the capsule's
/// half a pace about it? A collider is never filed round the body standing in it.
pub fn feet_inside(b: [f64; 6], f: [f64; 3], t: [f64; 3]) -> bool {
    f[0] > b[0] + t[0] - 0.5
        && f[0] < b[3] + t[0] + 0.5
        && f[2] > b[2] + t[2] - 0.5
        && f[2] < b[5] + t[2] + 0.5
        && f[1] + 1.8 > b[1] + t[1]
        && f[1] < b[4] + t[1]
}

/// `heightOf`: a POI's height in its pixel's frame: its own where its place says `ground: "absolute"`, else the
/// ground under it (`ground`, scene height) less the pixel's translation, plus its place's y. NaN: no ground yet.
pub fn poi_height(place: &Value, ground: f64, t: [f64; 3]) -> f64 {
    let y = place.get("y").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if place.get("ground").and_then(Value::as_str) == Some("absolute") {
        return y;
    }
    if ground.is_finite() {
        ground - t[1] + y
    } else {
        f64::NAN
    }
}

/// One part placed: its matrix in the pixel's frame and its box there.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedPart {
    pub local: Mat4,
    pub local_box: [f64; 6],
}

/// `place`'s matrices: each part's matrix through the place at height `y`, and its mesh's box (`bounds`, the part's
/// model min and max) through it.
pub fn place_parts(doc: &Value, y: f64, bounds: &[([f64; 3], [f64; 3])]) -> Vec<PlacedPart> {
    let pl = place_matrix(doc.get("place").unwrap_or(&Value::Null), y);
    parts(doc)
        .iter()
        .zip(bounds)
        .map(|(p, (min, max))| {
            let local = part_matrix(&pl, p);
            let (lo, hi) = box_through(&local, *min, *max);
            PlacedPart { local, local_box: [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]] }
        })
        .collect()
}

/// A part's scene matrix (its local one moved by the pixel's translation) and box this frame.
pub fn scene_part(p: &PlacedPart, t: [f64; 3]) -> (Mat4, [f64; 6]) {
    let mut m = p.local;
    m[12] = (m[12] as f64 + t[0]) as f32;
    m[13] = (m[13] as f64 + t[1]) as f32;
    m[14] = (m[14] as f64 + t[2]) as f32;
    let b = p.local_box;
    (m, [b[0] + t[0], b[1] + t[1], b[2] + t[2], b[3] + t[0], b[4] + t[1], b[5] + t[2]])
}

/// `drawnOf`: a part's drawn matrix (its scene matrix through the scale its models do not carry, `baked` the scale
/// they were modelled at) and whether its faces are wound for the hand it is drawn in (`s` the part's scale).
pub fn drawn_of(scene: &Mat4, baked: [f64; 3], s: [f64; 3]) -> (Mat4, bool) {
    let mut d = *scene;
    for c in 0..3 {
        let k = 1.0 / baked[c];
        for r in 0..3 {
            d[c * 4 + r] = (d[c * 4 + r] as f64 * k) as f32;
        }
    }
    (d, mirrors(s) == mirrors(baked))
}
