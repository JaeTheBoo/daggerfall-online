//! src/world/superDungeon/sdOrreryModel.js: the orrery overhead - six brass rings nested about an axle over the hall's dial, each carrying
//! its Ending's medallion, and the Mantella soul-gem at the axle's foot: the meshes in their own frames and the
//! matrices that hang and turn them (mode A's decor: ticks, shiver, snap and the Concord's settle).

use super::hall_art::{atlas_uv, SD_HALL_ATLAS, SD_HALL_ATLAS_RECORD, SD_HALL_GEM_RECORD};
use super::look::SD_TICK_EASE_S;
use super::pixel_kit::rng;
use super::{cross, realm_to_dungeon, sub, Faces, Uv, SD_ORRERY, SD_REALM_BRASS_RECORD, SD_STONE_COUNT, V3};
use crate::makers::js::{cos, sin, PI};
use crate::mesh::ModelMesh;

/// SD_ORRERY_RINGS.
pub mod rings {
    pub const R0: f64 = 6.0;
    pub const DR: f64 = 1.2;
    pub const W: f64 = 0.35;
    pub const T: f64 = 0.12;
    pub const SEGS: usize = 48;
    pub const MEDALLION: f64 = 0.9;
    pub const PIN: f64 = 0.25;
    pub const HUB_Y: f64 = 12.5;
    pub const TILT0: f64 = 12.0;
    pub const TILT1: f64 = 40.0;
}
/// SD_ORRERY_HUB.
pub mod hub {
    pub const TOP: f64 = 18.0;
    pub const AXLE: f64 = 0.12;
    pub const GEM_Y: f64 = 7.0;
    pub const GEM_R: f64 = 0.32;
    pub const GEM_UP: f64 = 0.45;
    pub const GEM_DOWN: f64 = 0.6;
}
pub const SD_RING_TICK_S: f64 = 6.0;
pub const SD_RING_TICK_DEG: f64 = 7.5;
pub const SD_RING_SHIVER: f64 = 1.5;
pub const SD_RING_SHIVER_HZ: f64 = 1.8;
pub const SD_RING_SNAP_S: f64 = 0.8;
pub const SD_RING_CONCORD_S: f64 = 1.2;

/// ringRadius.
pub fn ring_radius(k: usize) -> f64 {
    rings::R0 + rings::DR * k as f64
}

/// A ring's hang: its tilt (radians), its tilt's axis bearing, and which way it ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hang {
    pub tilt: f64,
    pub axis: f64,
    pub dir: f64,
}

/// ringHang: the rings' hang for slot `s`, drawn from the slot.
pub fn ring_hang(s: u32) -> Vec<Hang> {
    // the JS multiplies in doubles, then `^` takes the product's low 32 bits (ToInt32)
    let p = (s as f64 * 2654435761.0).trunc().rem_euclid(4294967296.0) as u64 as u32;
    let mut r = rng(p ^ 0x0de1a7);
    (0..SD_STONE_COUNT)
        .map(|k| {
            let tilt = ((rings::TILT0 + (rings::TILT1 - rings::TILT0) * r()) * PI) / 180.0;
            let axis = r() * PI * 2.0;
            Hang { tilt, axis, dir: if k % 2 == 0 { 1.0 } else { -1.0 } }
        })
        .collect()
}

/// ringTicks: the decor's ticks at clock `t`.
pub fn ring_ticks(t: f64) -> f64 {
    let u = (t / SD_RING_TICK_S).floor();
    let e = ((t - u * SD_RING_TICK_S) / SD_TICK_EASE_S).clamp(0.0, 1.0);
    u + e * e * (3.0 - 2.0 * e)
}

fn ease(x: f64) -> f64 {
    let e = x.clamp(0.0, 1.0);
    e * e * (3.0 - 2.0 * e)
}

/// ringPose: ring k's [spin, tilt] at clock `t`, the fray's share, the snap's age and the Concord's age.
pub fn ring_pose(k: usize, hang: &[Hang], t: f64, fray: f64, snap_age: f64, concord_age: f64) -> [f64; 2] {
    let h = hang[k];
    let mut spin = h.dir * ring_ticks(t) * ((SD_RING_TICK_DEG * PI) / 180.0);
    if (0.0..SD_RING_SNAP_S).contains(&snap_age) {
        spin -= ease(snap_age / SD_RING_SNAP_S) * PI * 2.0;
    }
    let mut tilt = h.tilt;
    if fray > 0.75 {
        tilt += ((SD_RING_SHIVER * PI) / 180.0) * sin(PI * 2.0 * SD_RING_SHIVER_HZ * t + k as f64 * 1.7);
    }
    if concord_age >= 0.0 {
        tilt *= 1.0 - ease(concord_age / SD_RING_CONCORD_S);
    }
    [spin, tilt]
}

fn hub_pos() -> V3 {
    realm_to_dungeon(SD_ORRERY.x, 0.0, SD_ORRERY.z)
}

/// ringMatrix: T(hub) R_tilt(about its axis) R_y(spin), column-major, the dungeon's frame.
pub fn ring_matrix(k: usize, hang: &[Hang], pose: [f64; 2]) -> [f32; 16] {
    let [spin, tilt] = pose;
    let a = hang[k].axis;
    let (ax, az, c, s) = (cos(a), sin(a), cos(tilt), sin(tilt));
    let cc = 1.0 - c;
    let (t00, t01, t02) = (c + ax * ax * cc, -az * s, ax * az * cc);
    let (t10, t11, t12) = (az * s, c, -ax * s);
    let (t20, t21, t22) = (az * ax * cc, ax * s, c + az * az * cc);
    let (cy, sy) = (cos(spin), sin(spin));
    let h = hub_pos();
    [
        t00 * cy - t02 * sy,
        t10 * cy - t12 * sy,
        t20 * cy - t22 * sy,
        0.0,
        t01,
        t11,
        t21,
        0.0,
        t00 * sy + t02 * cy,
        t10 * sy + t12 * cy,
        t20 * sy + t22 * cy,
        0.0,
        h[0],
        h[1] + rings::HUB_Y,
        h[2],
        1.0,
    ]
    .map(|v| v as f32)
}

/// hubMatrix: over the dial's centre, turned `spin` about its axle.
pub fn hub_matrix(spin: f64) -> [f32; 16] {
    let (c, s) = (cos(spin), sin(spin));
    let h = hub_pos();
    let mut out = [0f64; 16];
    out[0] = c;
    out[2] = -s;
    out[5] = 1.0;
    out[8] = s;
    out[10] = c;
    out[12] = h[0];
    out[13] = h[1];
    out[14] = h[2];
    out[15] = 1.0;
    out.map(|v| v as f32)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[allow(clippy::too_many_arguments)]
fn quad(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, u: [Uv; 4], want: V3) {
    if dot(cross(sub(b, a), sub(c, a)), want) >= 0.0 {
        f.quad(rec, a, b, c, d, u[0], u[1], u[2], u[3]);
    } else {
        f.quad(rec, d, c, b, a, u[3], u[2], u[1], u[0]);
    }
}

#[allow(clippy::too_many_arguments)]
fn tri(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv, want: V3) {
    if dot(cross(sub(b, a), sub(c, a)), want) >= 0.0 {
        f.tri(rec, a, b, c, ua, ub, uc);
    } else {
        f.tri(rec, c, b, a, uc, ub, ua);
    }
}

/// buildOrbitRing: ring k in its own frame (its plane x-z): band, medallion on +x, two pins on its z axis.
pub fn build_orbit_ring(k: usize, segs: usize) -> ModelMesh {
    let mut f = Faces::new();
    let rad = ring_radius(k);
    let (a, b, h) = (rad - rings::W / 2.0, rad + rings::W / 2.0, rings::T / 2.0);
    let rec = SD_REALM_BRASS_RECORD;
    let p = |r: f64, th: f64, y: f64| [r * cos(th), y, r * sin(th)];
    let sf = segs as f64;
    for s in 0..segs {
        let s = s as f64;
        let (t0, t1) = ((s / sf) * PI * 2.0, ((s + 1.0) / sf) * PI * 2.0);
        let (u0, u1) = ((s / sf) * rad, ((s + 1.0) / sf) * rad);
        let mid = (t0 + t1) / 2.0;
        let out = [cos(mid), 0.0, sin(mid)];
        let w17 = [[u0, 0.0], [u0, 0.17], [u1, 0.17], [u1, 0.0]];
        let w06 = [[u0, 0.0], [u0, 0.06], [u1, 0.06], [u1, 0.0]];
        quad(&mut f, rec, p(a, t0, h), p(b, t0, h), p(b, t1, h), p(a, t1, h), w17, [0.0, 1.0, 0.0]);
        quad(&mut f, rec, p(a, t0, -h), p(b, t0, -h), p(b, t1, -h), p(a, t1, -h), w17, [0.0, -1.0, 0.0]);
        quad(&mut f, rec, p(b, t0, -h), p(b, t0, h), p(b, t1, h), p(b, t1, -h), w06, out);
        quad(&mut f, rec, p(a, t0, -h), p(a, t0, h), p(a, t1, h), p(a, t1, -h), w06, [-out[0], 0.0, -out[2]]);
    }
    let cell = SD_HALL_ATLAS.emblem[k];
    let m = rings::MEDALLION / 2.0;
    for side in [1.0, -1.0] {
        let y = side * (h + 0.01);
        let c = [rad, y, 0.0];
        for s in 0..16 {
            let s = s as f64;
            let (t0, t1) = ((s / 16.0) * PI * 2.0, ((s + 1.0) / 16.0) * PI * 2.0);
            let pa = [rad + m * cos(t0), y, m * sin(t0)];
            let pb = [rad + m * cos(t1), y, m * sin(t1)];
            let uv = |t: f64| atlas_uv(cell, 0.5 - 0.5 * side * sin(t), 0.5 + 0.5 * cos(t));
            tri(&mut f, SD_HALL_ATLAS_RECORD, c, pa, pb, atlas_uv(cell, 0.5, 0.5), uv(t0), uv(t1), [0.0, side, 0.0]);
        }
    }
    for s in 0..16 {
        let s = s as f64;
        let (t0, t1) = ((s / 16.0) * PI * 2.0, ((s + 1.0) / 16.0) * PI * 2.0);
        let (y0, y1) = (-h - 0.01, h + 0.01);
        let aa = |t: f64, y: f64| [rad + m * cos(t), y, m * sin(t)];
        quad(
            &mut f,
            rec,
            aa(t0, y0),
            aa(t0, y1),
            aa(t1, y1),
            aa(t1, y0),
            [[0.0, 0.0], [0.0, 0.07], [0.1, 0.07], [0.1, 0.0]],
            [cos((t0 + t1) / 2.0), 0.0, sin((t0 + t1) / 2.0)],
        );
    }
    for sz in [1.0, -1.0] {
        let (z0, z1, w) = (sz * b, sz * (b + rings::PIN), 0.06);
        let u = [[0.0, 0.0], [0.0, 0.1], [0.1, 0.1], [0.1, 0.0]];
        quad(&mut f, rec, [-w, w, z0], [w, w, z0], [w, w, z1], [-w, w, z1], u, [0.0, 1.0, 0.0]);
        quad(&mut f, rec, [-w, -w, z0], [w, -w, z0], [w, -w, z1], [-w, -w, z1], u, [0.0, -1.0, 0.0]);
        quad(&mut f, rec, [w, -w, z0], [w, w, z0], [w, w, z1], [w, -w, z1], u, [1.0, 0.0, 0.0]);
        quad(&mut f, rec, [-w, -w, z0], [-w, w, z0], [-w, w, z1], [-w, -w, z1], u, [-1.0, 0.0, 0.0]);
        quad(&mut f, rec, [-w, -w, z1], [w, -w, z1], [w, w, z1], [-w, w, z1], u, [0.0, 0.0, sz]);
    }
    f.pack()
}

/// buildOrreryHub: the axle, its collar and the soul-gem (in the gem's count-0 record), its own frame.
pub fn build_orrery_hub() -> ModelMesh {
    let mut f = Faces::new();
    let rec = SD_REALM_BRASS_RECORD;
    let g0 = hub::GEM_Y + hub::GEM_UP;
    let p = |r: f64, th: f64, y: f64| [r * sin(th), y, r * cos(th)];
    for s in 0..8 {
        let s = s as f64;
        let (t0, t1) = ((s / 8.0) * PI * 2.0, ((s + 1.0) / 8.0) * PI * 2.0);
        let mid = (t0 + t1) / 2.0;
        let out = [sin(mid), 0.0, cos(mid)];
        let ax = hub::AXLE;
        quad(
            &mut f,
            rec,
            p(ax, t0, g0),
            p(ax, t0, hub::TOP),
            p(ax, t1, hub::TOP),
            p(ax, t1, g0),
            [[s / 8.0, 0.0], [s / 8.0, 5.0], [(s + 1.0) / 8.0, 5.0], [(s + 1.0) / 8.0, 0.0]],
            out,
        );
        quad(
            &mut f,
            rec,
            p(0.2, t0, g0 - 0.05),
            p(0.2, t0, g0 + 0.12),
            p(0.2, t1, g0 + 0.12),
            p(0.2, t1, g0 - 0.05),
            [[0.0, 0.0], [0.0, 0.08], [0.1, 0.08], [0.1, 0.0]],
            out,
        );
        tri(
            &mut f,
            rec,
            [0.0, g0 - 0.05, 0.0],
            p(0.2, t0, g0 - 0.05),
            p(0.2, t1, g0 - 0.05),
            [0.0, 0.0],
            [0.1, 0.0],
            [0.1, 0.1],
            [0.0, -1.0, 0.0],
        );
        quad(
            &mut f,
            rec,
            p(ax, t0, g0 + 0.12),
            p(0.2, t0, g0 + 0.12),
            p(0.2, t1, g0 + 0.12),
            p(ax, t1, g0 + 0.12),
            [[0.0, 0.0], [0.0, 0.05], [0.1, 0.05], [0.1, 0.0]],
            [0.0, 1.0, 0.0],
        );
    }
    let gem = SD_HALL_GEM_RECORD;
    let top = [0.0, hub::GEM_Y + hub::GEM_UP, 0.0];
    let bot = [0.0, hub::GEM_Y - hub::GEM_DOWN, 0.0];
    for s in 0..6 {
        let s = s as f64;
        let (t0, t1) = ((s / 6.0) * PI * 2.0, ((s + 1.0) / 6.0) * PI * 2.0);
        let mid = (t0 + t1) / 2.0;
        let (a, b) = (p(hub::GEM_R, t0, hub::GEM_Y), p(hub::GEM_R, t1, hub::GEM_Y));
        tri(&mut f, gem, top, a, b, [0.5, 1.0], [0.0, 0.5], [1.0, 0.5], [sin(mid), 0.6, cos(mid)]);
        tri(&mut f, gem, bot, a, b, [0.5, 0.0], [0.0, 0.5], [1.0, 0.5], [sin(mid), -0.5, cos(mid)]);
    }
    f.pack()
}

/// gemCentre: the gem's centre, the dungeon's frame.
pub fn gem_centre() -> V3 {
    realm_to_dungeon(SD_ORRERY.x, hub::GEM_Y, SD_ORRERY.z)
}
