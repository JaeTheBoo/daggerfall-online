//! Where banners hang (src/scenes/hallBanners.js, src/scenes/seatBanners.js): two beside a hall's or a palace's door, on its wall;
//! one beside each city gate on the town side. Each anchor is the cloth's top edge's middle, the wall's direction and
//! the face it hangs out along, in the pixel's own frame. Whose heraldry hangs there (a guild's, a seat's holder's)
//! is dfo-society's answer; the cloth itself is a bannerPass draw.

use dfo_render::{Banner, TexKey};

/// src/render/bannerPass.js's cloth.
pub const BANNER_W_M: f64 = 0.9;
pub const BANNER_H_M: f64 = 2.7;
pub const BANNERS_MAX: usize = 16;
pub const BANNER_TOP_M: f64 = 3.5;
pub const BANNER_SIDE_GAP_M: f64 = 0.35;
pub const BANNER_OUT_M: f64 = 0.15;
pub const BANNER_WALL_PAD_M: f64 = 0.05;
pub const BANNER_WALL_BEHIND_M: f64 = 1.2;
const WALL_RAY_FRONT_M: f64 = 0.3;
pub const GATE_BANNER_DROP_M: f64 = 0.6;
pub const SEAT_BANNER_OUT_M: f64 = 0.2;
/// src/net/townSeatLaw.js SEAT_BANNERS_MAX.
pub const SEAT_BANNERS_MAX: usize = 8;

/// A column-major 4x4 matrix, as the JS's.
pub type Mat4 = [f64; 16];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub top: [f64; 3],
    pub right: [f64; 3],
    pub out: [f64; 3],
}

impl Anchor {
    /// The banner dfo-render draws here: `texture` is the holder's heraldry, `phase` one of the phase picks below.
    pub fn banner(&self, texture: TexKey, phase: f64) -> Banner {
        let f = |v: [f64; 3]| v.map(|c| c as f32);
        Banner { texture, top: f(self.top), right: f(self.right), out: f(self.out), phase: phase as f32 }
    }
}

/// src/scenes/hallBanners.js: a guild hall's banner `i` on block `bk`, so neighbours do not swing as one.
pub fn hall_banner_phase(bk: u32, i: usize) -> f64 {
    (bk % 13) as f64 * 0.7 + i as f64 * 1.9
}

/// src/scenes/seatBanners.js (its festival's banners continue `i` past the seat's own) and src/scenes/chapterBanners.js (keyed by the
/// hall's block): banner `i` of `key`.
pub fn seat_banner_phase(key: u32, i: usize) -> f64 {
    (key % 11) as f64 * 0.9 + i as f64 * 1.7
}

/// The hosts' cut to the pass's cap: the banners nearest the eye on the ground plane first (src/scenes/seatBanners.js byEye),
/// ties kept in their order.
pub fn nearest_banners(mut banners: Vec<Banner>, eye: [f32; 3]) -> Vec<Banner> {
    let d = |b: &Banner| (b.top[0] - eye[0]).hypot(b.top[2] - eye[2]);
    dfo_js::sort_by(&mut banners, |a, b| f64::from(d(a)) - f64::from(d(b)));
    banners.truncate(BANNERS_MAX);
    banners
}

/// A building's model as the pixel build stood it: its positions and indices, through its matrix.
#[derive(Clone, Copy, Debug)]
pub struct Part<'a> {
    pub positions: &'a [f64],
    pub indices: &'a [u32],
    pub matrix: &'a Mat4,
}

/// A building's door, measured where its pixel is built: its box [min xyz, max xyz], its door's two corners, its
/// outward normal where known (a castle's entrance), and its models for the wall test (none: the box alone).
#[derive(Clone, Debug, Default)]
pub struct DoorFrame<'a> {
    pub box_: [f64; 6],
    pub door: ([f64; 3], [f64; 3]),
    pub normal: Option<[f64; 3]>,
    pub parts: Vec<Part<'a>>,
}

fn at(m: &Mat4, v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|r| m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r])
}

/// doorCornersOf: a door record's corners vert0 and vert2 through the building's matrix.
pub fn door_corners(v0: [f64; 3], v2: [f64; 3], m: &Mat4) -> Option<([f64; 3], [f64; 3])> {
    let (a, b) = (at(m, v0), at(m, v2));
    a.iter().chain(&b).all(|v| v.is_finite()).then_some((a, b))
}

/// doorNormalOf: a door record's normal through the matrix's rotation alone, unit length.
pub fn door_normal(n: [f64; 3], m: &Mat4) -> Option<[f64; 3]> {
    let v: [f64; 3] = std::array::from_fn(|r| m[r] * n[0] + m[4 + r] * n[1] + m[8 + r] * n[2]);
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (l > 1e-9).then(|| v.map(|c| c / l))
}

/// src/systems/siegeField.js doorFaceSign: the door's face, along its normal where it is clear, else away from the box's
/// middle.
fn door_face_sign(ox: f64, oz: f64, cx: f64, cz: f64, b: &[f64; 6], normal: Option<[f64; 3]>) -> (f64, f64) {
    if let Some(n) = normal {
        let dn = ox * n[0] + oz * n[2];
        if dn.is_finite() && dn.abs() >= 0.5 {
            return if dn < 0.0 { (-ox, -oz) } else { (ox, oz) };
        }
    }
    let (mx, mz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    if (cx - mx) * ox + (cz - mz) * oz < 0.0 {
        (-ox, -oz)
    } else {
        (ox, oz)
    }
}

/// src/systems/automap/automapPick.js rayTriangle (Moller-Trumbore): the hit's distance along `d`, or None.
fn ray_triangle(o: [f64; 3], d: [f64; 3], a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<f64> {
    let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let p = [d[1] * e2[2] - d[2] * e2[1], d[2] * e2[0] - d[0] * e2[2], d[0] * e2[1] - d[1] * e2[0]];
    let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
    if det > -1e-12 && det < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let t = [o[0] - a[0], o[1] - a[1], o[2] - a[2]];
    let u = (t[0] * p[0] + t[1] * p[1] + t[2] * p[2]) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = [t[1] * e1[2] - t[2] * e1[1], t[2] * e1[0] - t[0] * e1[2], t[0] * e1[1] - t[1] * e1[0]];
    let v = (d[0] * q[0] + d[1] * q[1] + d[2] * q[2]) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let dist = (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) * inv;
    (dist > 1e-9).then_some(dist)
}

/// wallBehind: whether a face of the building stands behind `p` on its door's plane - a ray from just before it,
/// back along the face `out` ([x, z]), meeting a triangle within BANNER_WALL_BEHIND_M of the plane.
pub fn wall_behind(parts: &[Part], p: [f64; 3], out: [f64; 2]) -> bool {
    let o = [p[0] + out[0] * WALL_RAY_FRONT_M, p[1], p[2] + out[1] * WALL_RAY_FRONT_M];
    let d = [-out[0], 0.0, -out[1]];
    let reach = WALL_RAY_FRONT_M + BANNER_WALL_BEHIND_M;
    parts.iter().any(|part| {
        // An index past the positions reads NaN in the JS and meets nothing; here it is skipped.
        let v = |i: u32| {
            let p = part.positions.get(i as usize * 3..i as usize * 3 + 3)?;
            Some(at(part.matrix, [p[0], p[1], p[2]]))
        };
        part.indices.chunks_exact(3).any(|t| match (v(t[0]), v(t[1]), v(t[2])) {
            (Some(a), Some(b), Some(c)) => ray_triangle(o, d, a, b, c).is_some_and(|h| h <= reach),
            _ => false,
        })
    })
}

/// hallBannerAnchors: the cloths beside a door, each hung only where both its ends meet the building's box and (with
/// the building's models) a wall stands behind it. None for a door narrower than 0.3 m.
pub fn hall_banner_anchors(f: &DoorFrame) -> Option<Vec<Anchor>> {
    let (da, db) = f.door;
    let b = &f.box_;
    let (mut rx, mut rz) = (db[0] - da[0], db[2] - da[2]);
    let w = rx.hypot(rz);
    if w.is_nan() || w < 0.3 {
        return None;
    }
    rx /= w;
    rz /= w;
    let (cx, cz) = ((da[0] + db[0]) / 2.0, (da[2] + db[2]) / 2.0);
    let foot = da[1].min(db[1]);
    let (ox, oz) = door_face_sign(-rz, rx, cx, cz, b, f.normal);
    // The width runs from the face, never from the door record's own vertex order.
    rx = 0.0 - oz;
    rz = ox + 0.0;
    let side = w / 2.0 + BANNER_SIDE_GAP_M + BANNER_W_M / 2.0;
    let on_wall = |x: f64, z: f64| {
        x >= b[0] - BANNER_WALL_PAD_M
            && x <= b[3] + BANNER_WALL_PAD_M
            && z >= b[2] - BANNER_WALL_PAD_M
            && z <= b[5] + BANNER_WALL_PAD_M
    };
    let end =
        |s: f64, e: f64| (cx + rx * (side * s + e * BANNER_W_M / 2.0), cz + rz * (side * s + e * BANNER_W_M / 2.0));
    let walled = |s: f64| {
        if f.parts.is_empty() {
            return true;
        }
        let bottom = foot + BANNER_TOP_M - BANNER_H_M;
        [-1.0, 1.0].iter().all(|&e| {
            [bottom + 0.1, bottom + BANNER_H_M / 2.0].iter().all(|&y| {
                let (x, z) = end(s, e);
                wall_behind(&f.parts, [x, y, z], [ox, oz])
            })
        })
    };
    Some(
        [-1.0, 1.0]
            .into_iter()
            .filter(|&s| [-1.0, 1.0].iter().all(|&e| on_wall(end(s, e).0, end(s, e).1)) && walled(s))
            .map(|s| Anchor {
                top: [
                    cx + rx * side * s + ox * BANNER_OUT_M,
                    foot + BANNER_TOP_M,
                    cz + rz * side * s + oz * BANNER_OUT_M,
                ],
                right: [rx, 0.0, rz],
                out: [ox, 0.0, oz],
            })
            .collect(),
    )
}

/// A model's own x and z axes on the ground, unit, or None for a degenerate one.
fn ground_axes(m: &Mat4) -> Option<(f64, f64, f64, f64)> {
    let (xl, zl) = (m[0].hypot(m[2]), m[8].hypot(m[10]));
    (xl > 1e-6 && zl > 1e-6).then(|| (m[0] / xl, m[2] / xl, m[8] / zl, m[10] / zl))
}

fn half_along(b: &[f64; 6], dx: f64, dz: f64) -> f64 {
    (dx.abs() * (b[3] - b[0]) + dz.abs() * (b[5] - b[2])) / 2.0
}

/// gateBannerAnchor: one cloth on the town side of a city gate, beside its post, its top below the gate's own.
pub fn gate_banner_anchor(local: &Mat4, b: &[f64; 6], centre: [f64; 2]) -> Option<Anchor> {
    let (_, _, fx, fz) = ground_axes(local)?;
    let (cx, cz) = ((b[0] + b[3]) / 2.0, (b[2] + b[5]) / 2.0);
    let (mut ox, mut oz) = (fx, fz);
    if (centre[0] - cx) * ox + (centre[1] - cz) * oz < 0.0 {
        ox = 0.0 - ox;
        oz = 0.0 - oz;
    }
    let (rx, rz) = (0.0 - oz, ox + 0.0);
    let side = (half_along(b, rx, rz) - BANNER_W_M / 2.0).max(0.0);
    let out = half_along(b, ox, oz) + SEAT_BANNER_OUT_M;
    Some(Anchor {
        top: [cx + rx * side + ox * out, b[4] - GATE_BANNER_DROP_M, cz + rz * side + oz * out],
        right: [rx, 0.0, rz],
        out: [ox, 0.0, oz],
    })
}

/// townCentreOf: the mean of the town's buildings' places on the ground, [x, z].
pub fn town_centre(places: impl IntoIterator<Item = [f64; 3]>) -> [f64; 2] {
    let (mut x, mut z, mut n) = (0.0, 0.0, 0usize);
    for p in places {
        x += p[0];
        z += p[2];
        n += 1;
    }
    if n == 0 {
        [0.0, 0.0]
    } else {
        [x / n as f64, z / n as f64]
    }
}

/// seatBannerAnchors: each palace door's pair while a pair fits, a crown castle's pair, a cloth at each city gate;
/// at most SEAT_BANNERS_MAX.
pub fn seat_banner_anchors(
    palaces: &[&DoorFrame],
    castle: Option<&DoorFrame>,
    gates: &[(Mat4, [f64; 6])],
    centre: [f64; 2],
) -> Vec<Anchor> {
    let mut out = Vec::new();
    let pair = |f: &DoorFrame, out: &mut Vec<Anchor>| {
        if let Some(two) = hall_banner_anchors(f) {
            if out.len() + 2 <= SEAT_BANNERS_MAX {
                out.extend(two);
            }
        }
    };
    for f in palaces {
        pair(f, &mut out);
    }
    if let Some(c) = castle {
        pair(c, &mut out);
    }
    for (m, b) in gates {
        if out.len() < SEAT_BANNERS_MAX {
            out.extend(gate_banner_anchor(m, b, centre));
        }
    }
    out
}

/// src/scenes/seatFestival.js FESTIVAL_BANNERS_MAX: how many more banners a Festival hangs in its town at most.
pub const FESTIVAL_BANNERS_MAX: usize = 6;
/// FESTIVAL_LANTERN_DROP_M, FESTIVAL_LANTERN_OUT_M: a Festival lantern hangs below its banner's top and out before it.
pub const FESTIVAL_LANTERN_DROP_M: f64 = 0.4;
pub const FESTIVAL_LANTERN_OUT_M: f64 = 0.6;

/// src/scenes/seatFestival.js festivalBannerAnchors: two banners beside each tavern's door (`taverns` the taverns' door frames,
/// None for a key the pixel has no frame for), in order, at most FESTIVAL_BANNERS_MAX.
pub fn festival_banner_anchors<'a, 'b: 'a>(
    taverns: impl IntoIterator<Item = Option<&'a DoorFrame<'b>>>,
) -> Vec<Anchor> {
    let mut out = Vec::new();
    for f in taverns {
        if let Some(two) = f.and_then(hall_banner_anchors) {
            if out.len() + 2 <= FESTIVAL_BANNERS_MAX {
                out.extend(two);
            }
        }
    }
    out
}

/// src/scenes/seatFestival.js festivalLanternsOf: one lantern before each banner the town flies, below its top and out before it.
pub fn festival_lanterns_of(anchors: &[Anchor]) -> Vec<[f64; 3]> {
    anchors
        .iter()
        .map(|a| {
            [
                a.top[0] + a.out[0] * FESTIVAL_LANTERN_OUT_M,
                a.top[1] - FESTIVAL_LANTERN_DROP_M,
                a.top[2] + a.out[2] * FESTIVAL_LANTERN_OUT_M,
            ]
        })
        .collect()
}

/// src/scenes/seatFestival.js festivalEnvironment: in a Festival town the streets' City music is the Tavern's; any other music
/// environment (src/systems/song/songManager.js MUSIC_ENV's values: "city", "tavern" ...) is kept.
pub fn festival_environment(environment: &str, festival: bool) -> &str {
    if festival && environment == "city" {
        "tavern"
    } else {
        environment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, z: f32) -> Banner {
        Anchor { top: [x as f64, 3.5, z as f64], right: [1.0, 0.0, 0.0], out: [0.0, 0.0, 1.0] }
            .banner(TexKey::new(0, 0, 0), 0.5)
    }

    #[test]
    fn phases_follow_the_hosts_formulas() {
        assert!((hall_banner_phase(27, 1) - (1.0 * 0.7 + 1.9)).abs() < 1e-12);
        assert!((seat_banner_phase(23, 2) - (1.0 * 0.9 + 3.4)).abs() < 1e-12);
    }

    #[test]
    fn the_cap_keeps_the_nearest_on_the_ground_plane() {
        let list: Vec<Banner> = (0..20).rev().map(|i| at(i as f32, 0.0)).collect();
        let kept = nearest_banners(list, [0.0, 100.0, 0.0]);
        assert_eq!(kept.len(), BANNERS_MAX);
        assert_eq!(kept[0].top, [0.0, 3.5, 0.0]);
        assert!(kept.iter().all(|b| b.top[0] < BANNERS_MAX as f32));
        assert_eq!(kept[0].phase, 0.5);
    }
}
