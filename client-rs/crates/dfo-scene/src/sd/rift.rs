//! sdRiftModel.js: the Rift, built: a brass astrolabe on its edge in the hall, at the ring's own size, in its own frame
//! (x across its face, y up, its front facing -z, its foot the origin). The crater, plinth and claws (static), the
//! outer gear, the hour-ring, the studs, the iris, the shards, and the Return (whole, in parts, its hand and its plate).

use super::hall_art::SD_HALL_GLOW_RECORD;
use super::rift_art::{rift_cell, SD_RIFT_ATLAS_SIZE, SD_RIFT_RECORD};
use super::{cross, sub, Faces, Uv, V3};
use super::{SD_REALM_ARCHIVE, SD_REALM_BRASS_RECORD, SD_REALM_COBBLE_RECORD, SD_REALM_EDGE_RECORD};
use crate::makers::js::{atan2, cos, sin, PI};
use crate::mesh::{js_hypot, ModelMesh, SubMeshDraw};

/// SD_RIFT_PARTS: the parts' proportions in the ring's radius.
pub struct RiftParts {
    pub gear0: f64,
    pub gear1: f64,
    pub tooth1: f64,
    pub gear_z: f64,
    pub tooth_z: f64,
    pub teeth: usize,
    pub ring0: f64,
    pub ring1: f64,
    pub ring_z: f64,
    pub ring_gap_deg: f64,
    pub iris1: f64,
    pub iris_z: f64,
    pub window: f64,
    pub plinth: f64,
    pub plinth_h: f64,
    pub crater0: f64,
    pub crater1: f64,
    pub slabs: usize,
    pub hover: f64,
    pub stud_r: f64,
    pub stud_deg: f64,
    pub stud: f64,
    pub shard_orbit: f64,
}
pub const SD_RIFT_PARTS: RiftParts = RiftParts {
    gear0: 0.86,
    gear1: 0.93,
    tooth1: 0.995,
    gear_z: 0.045,
    tooth_z: 0.035,
    teeth: 36,
    ring0: 0.69,
    ring1: 0.835,
    ring_z: 0.06,
    ring_gap_deg: 1.6,
    iris1: 0.8,
    iris_z: 0.012,
    window: 0.86,
    plinth: 0.36,
    plinth_h: 0.12,
    crater0: 0.38,
    crater1: 0.9,
    slabs: 12,
    hover: 0.06,
    stud_r: 0.812,
    stud_deg: 9.0,
    stud: 0.018,
    shard_orbit: 1.04,
};

/// riftCentreY: the ring's centre over its foot.
pub fn rift_centre_y(size: f64) -> f64 {
    size / 2.0 + SD_RIFT_PARTS.hover * (size / 2.0)
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[allow(clippy::too_many_arguments)]
fn quad(f: &mut Faces, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, want: V3) {
    if dot(cross(sub(b, a), sub(c, a)), want) >= 0.0 {
        f.quad(rec, a, b, c, d, ua, ub, uc, ud);
    } else {
        f.quad(rec, d, c, b, a, ud, uc, ub, ua);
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

/// sdRiftModel.js cell: an atlas cell's uv at (s, t), t down its rows.
fn cell(name: &str, s: f64, t: f64) -> Uv {
    let c = rift_cell(name).map(|v| v as f64);
    let size = SD_RIFT_ATLAS_SIZE as f64;
    [(c[0] + s * c[2]) / size, (c[1] + t * c[3]) / size]
}

fn ring_pt(r: f64, a: f64, z: f64) -> V3 {
    [sin(a) * r, cos(a) * r, z]
}
const FRONT: V3 = [0.0, 0.0, -1.0];
const BACK: V3 = [0.0, 0.0, 1.0];
fn out2(a: f64) -> V3 {
    [sin(a), cos(a), 0.0]
}

/// annulus: an annular piece of the ring's plane; `uv_of(face, s, t)` with face true for its two faces, false its rims.
#[allow(clippy::too_many_arguments)]
fn annulus(
    f: &mut Faces,
    rec: u32,
    r0: f64,
    r1: f64,
    a0: f64,
    a1: f64,
    z0: f64,
    segs: usize,
    uv_of: &dyn Fn(bool, f64, f64) -> Uv,
) {
    for k in 0..segs {
        let (kf, sg) = (k as f64, segs as f64);
        let (b0, b1) = (a0 + ((a1 - a0) * kf) / sg, a0 + ((a1 - a0) * (kf + 1.0)) / sg);
        let (s0, s1) = (kf / sg, (kf + 1.0) / sg);
        for (z, want) in [(-z0, FRONT), (z0, BACK)] {
            quad(
                f,
                rec,
                ring_pt(r0, b0, z),
                ring_pt(r0, b1, z),
                ring_pt(r1, b1, z),
                ring_pt(r1, b0, z),
                uv_of(true, s0, 0.0),
                uv_of(true, s1, 0.0),
                uv_of(true, s1, 1.0),
                uv_of(true, s0, 1.0),
                want,
            );
        }
        let bm = (b0 + b1) / 2.0;
        for (r, want) in [(r1, out2(bm)), (r0, out2(bm).map(|v| -v))] {
            quad(
                f,
                rec,
                ring_pt(r, b0, -z0),
                ring_pt(r, b1, -z0),
                ring_pt(r, b1, z0),
                ring_pt(r, b0, z0),
                uv_of(false, s0, 0.0),
                uv_of(false, s1, 0.0),
                uv_of(false, s1, 1.0),
                uv_of(false, s0, 1.0),
                want,
            );
        }
    }
    let e = [uv_of(false, 0.0, 0.0), uv_of(false, 0.2, 0.0), uv_of(false, 0.2, 1.0), uv_of(false, 0.0, 1.0)];
    for (a, side) in [(a0, -1.0), (a1, 1.0)] {
        let n = [cos(a) * side, -sin(a) * side, 0.0];
        quad(
            f,
            rec,
            ring_pt(r0, a, -z0),
            ring_pt(r1, a, -z0),
            ring_pt(r1, a, z0),
            ring_pt(r0, a, z0),
            e[0],
            e[1],
            e[2],
            e[3],
            n,
        );
    }
}

fn brass_uv(face: bool, s: f64, t: f64) -> Uv {
    cell(if face { "brass" } else { "brassDark" }, s, t)
}

/// buildRiftGear: the outer gear, its band and 36 square-cut teeth.
pub fn build_rift_gear(size: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (r, p, rec) = (size / 2.0, &SD_RIFT_PARTS, SD_RIFT_RECORD.lit);
    annulus(&mut f, rec, p.gear0 * r, p.gear1 * r, 0.0, PI * 2.0, p.gear_z * r, p.teeth * 2, &brass_uv);
    let pitch = (PI * 2.0) / p.teeth as f64;
    for k in 0..p.teeth {
        let kf = k as f64;
        annulus(
            &mut f,
            rec,
            p.gear1 * r - 0.005 * r,
            p.tooth1 * r,
            kf * pitch + pitch * 0.25,
            kf * pitch + pitch * 0.75,
            p.tooth_z * r,
            1,
            &brass_uv,
        );
    }
    f.pack()
}

/// buildHourRing: twelve blocks, block i at i hours, wearing numeral i.
pub fn build_hour_ring(size: f64) -> ModelMesh {
    let mut f = Faces::new();
    let (r, p, rec) = (size / 2.0, &SD_RIFT_PARTS, SD_RIFT_RECORD.lit);
    let gap = (p.ring_gap_deg * PI) / 180.0;
    for i in 0..12 {
        let mid = (i as f64 * PI) / 6.0;
        let (a0, a1) = (mid - PI / 12.0 + gap / 2.0, mid + PI / 12.0 - gap / 2.0);
        let name = format!("n{i}");
        let uv = |face: bool, s: f64, t: f64| if face { cell(&name, s, t) } else { cell("brassDark", s, t) };
        annulus(&mut f, rec, p.ring0 * r, p.ring1 * r, a0, a1, p.ring_z * r, 4, &uv);
    }
    f.pack()
}

pub const SD_RIFT_STUDS: usize = 24;

/// buildRiftStuds: two studs a block, `lit` alight, then `ember` going, the rest dark brass.
pub fn build_rift_studs(size: f64, lit: usize, ember: usize) -> ModelMesh {
    let mut f = Faces::new();
    let (r, p) = (size / 2.0, &SD_RIFT_PARTS);
    let (w, z0, st) = (p.stud * r, p.ring_z * r, (p.stud_deg * PI) / 180.0);
    for k in 0..SD_RIFT_STUDS {
        let i = (k >> 1) as f64;
        let a = (i * PI) / 6.0 + if k & 1 == 1 { st } else { -st };
        let rec = if k < lit {
            SD_REALM_EDGE_RECORD
        } else if k < lit + ember {
            SD_HALL_GLOW_RECORD.fray
        } else {
            SD_REALM_BRASS_RECORD
        };
        let c = ring_pt(p.stud_r * r, a, 0.0);
        let (u, v) = ([cos(a), -sin(a), 0.0], out2(a));
        let cc = |s: f64, t: f64, z: f64| -> V3 { [c[0] + u[0] * s + v[0] * t, c[1] + u[1] * s + v[1] * t, z] };
        for side in [-1.0, 1.0] {
            let (zf, zb, want) = (side * (z0 + w * 0.6), side * z0, [0.0, 0.0, side]);
            quad(
                &mut f,
                rec,
                cc(-w, -w, zf),
                cc(w, -w, zf),
                cc(w, w, zf),
                cc(-w, w, zf),
                [0.0, 0.0],
                [1.0, 0.0],
                [1.0, 1.0],
                [0.0, 1.0],
                want,
            );
            for (pp, q, n) in [
                ([-w, -w], [w, -w], [-v[0], -v[1], 0.0]),
                ([w, -w], [w, w], u),
                ([w, w], [-w, w], v),
                ([-w, w], [-w, -w], [-u[0], -u[1], 0.0]),
            ] {
                quad(
                    &mut f,
                    rec,
                    cc(pp[0], pp[1], zb),
                    cc(q[0], q[1], zb),
                    cc(q[0], q[1], zf),
                    cc(pp[0], pp[1], zf),
                    [0.0, 0.0],
                    [1.0, 0.0],
                    [1.0, 0.3],
                    [0.0, 0.3],
                    n,
                );
            }
        }
    }
    f.pack()
}

pub const SD_IRIS_LEAVES: usize = 8;
const IRIS_ARC: usize = 6;

/// irisPositions: the iris's leaves at `aperture` (0 shut, 1 wide): positions and normals, the same count at every one.
pub fn iris_positions(size: f64, aperture: f64) -> (Vec<f32>, Vec<f32>) {
    let (r, p) = (size / 2.0, &SD_RIFT_PARTS);
    let a = aperture.clamp(0.0, 1.0);
    let (ro, rv) = (p.iris1 * r, a * (p.iris1 * r) * 0.97);
    let twist = (1.0 - a) * (PI / 5.0);
    let span = (PI * 2.0) / SD_IRIS_LEAVES as f64;
    let over = span * 0.18;
    let (mut pos, mut nrm) = (Vec::new(), Vec::new());
    for k in 0..SD_IRIS_LEAVES {
        let a0 = k as f64 * span + twist;
        let a1 = a0 + span + over;
        let (p0, p1) = (ring_pt(rv, a0, 0.0), ring_pt(rv, a0 + span, 0.0));
        let e = sub(p1, p0);
        let el = js_hypot(&[e[0], e[1]]);
        let el = if el == 0.0 { 1.0 } else { el };
        let ext = (over * ro * 0.5).min((ro - rv).max(0.0));
        let p2 = [p1[0] + (e[0] / el) * ext, p1[1] + (e[1] / el) * ext, 0.0];
        let rim: Vec<V3> =
            (0..=IRIS_ARC).map(|j| ring_pt(ro, a1 - ((a1 - a0) * j as f64) / IRIS_ARC as f64, 0.0)).collect();
        let mut poly = vec![p0, p1, p2];
        poly.extend(rim.iter().copied());
        let c = rim[IRIS_ARC >> 1];
        for side in [-1.0, 1.0] {
            let z = side * (p.iris_z * r + k as f64 * 0.0012 * r);
            let n = [0.0, 0.0, side];
            for j in 0..poly.len() {
                let q = poly[(j + 1) % poly.len()];
                let t = [[c[0], c[1], z], [poly[j][0], poly[j][1], z], [q[0], q[1], z]];
                let order = if dot(cross(sub(t[1], t[0]), sub(t[2], t[0])), n) < 0.0 { [0, 2, 1] } else { [0, 1, 2] };
                for o in order {
                    pos.extend(t[o].map(|v| v as f32));
                    nrm.extend(n.map(|v| v as f32));
                }
            }
        }
    }
    (pos, nrm)
}

/// irisModel: the iris's mesh at `aperture`, its uvs the leaf cell.
pub fn iris_model(size: f64, aperture: f64) -> ModelMesh {
    let (positions, normals) = iris_positions(size, aperture);
    let r = size / 2.0;
    let n = positions.len() / 3;
    let per = n / SD_IRIS_LEAVES;
    let span = (PI * 2.0) / SD_IRIS_LEAVES as f64;
    let twist = (1.0 - aperture.clamp(0.0, 1.0)) * (PI / 5.0);
    let mut uvs = Vec::with_capacity(n * 2);
    for i in 0..n {
        let k = (i / per) as f64;
        let (x, y) = (positions[i * 3] as f64, positions[i * 3 + 1] as f64);
        let mut a = atan2(x, y) - (k * span + twist);
        a -= (a / (PI * 2.0) + 0.25).floor() * PI * 2.0;
        let c =
            cell("leaf", (a / (span * 1.18)).clamp(0.0, 1.0), (js_hypot(&[x, y]) / (SD_RIFT_PARTS.iris1 * r)).min(1.0));
        uvs.extend([c[0] as f32, c[1] as f32]);
    }
    let indices = (0..n as u32).collect();
    ModelMesh {
        positions,
        normals,
        uvs,
        indices,
        draws: vec![SubMeshDraw {
            archive: SD_REALM_ARCHIVE,
            record: SD_RIFT_RECORD.lit,
            start_index: 0,
            index_count: n as u32,
        }],
    }
}

/// buildRiftShard: shard k of three, a span of the gear's band about its own middle.
pub fn build_rift_shard(size: f64, k: usize) -> ModelMesh {
    let mut f = Faces::new();
    let (r, p) = (size / 2.0, &SD_RIFT_PARTS);
    let span = 0.5 + 0.12 * k as f64;
    annulus(&mut f, SD_RIFT_RECORD.lit, p.gear0 * r, p.gear1 * r, -span / 2.0, span / 2.0, p.gear_z * r, 4, &brass_uv);
    let mut m = f.pack();
    let mid = ((p.gear0 + p.gear1) / 2.0) * r;
    for y in m.positions.iter_mut().skip(1).step_by(3) {
        *y = (*y as f64 - mid) as f32;
    }
    m
}

/// buildRiftStatic: the crater (the hall's floor, `floor` its (archive, record), the realm's cobbles by default), the
/// plinth and the claws.
pub fn build_rift_static(size: f64, floor: Option<(u32, u32)>) -> ModelMesh {
    let mut f = Faces::new();
    let (r, p, cy) = (size / 2.0, &SD_RIFT_PARTS, rift_centre_y(size));
    let up = [0.0, 1.0, 0.0];
    let fl = floor.unwrap_or((SD_REALM_ARCHIVE, SD_REALM_COBBLE_RECORD));
    // The JS's -1: the slabs' record, sorted first and put to the floor's own after packing; record 0 is free here.
    const FLOOR: u32 = 0;
    let tile = 2.0;
    let n = p.slabs;
    let gap = (2.4 * PI) / 180.0;
    let (r0, r1) = (p.crater0 * r, p.crater1 * r);
    let lit = SD_RIFT_RECORD.lit;
    for k in 0..n {
        let (kf, nf) = (k as f64, n as f64);
        let (a0, a1) = ((kf / nf) * PI * 2.0 + gap / 2.0, ((kf + 1.0) / nf) * PI * 2.0 - gap / 2.0);
        let lift = 0.028 * size * (0.6 + 0.4 * (((k * 7) % 5) as f64 / 4.0));
        let sink = -0.006 * size;
        let p0 = |r: f64, a: f64, y: f64| -> V3 { [sin(a) * r, y, cos(a) * r] };
        let (i0, i1, o1, o0) = (p0(r0, a0, sink), p0(r0, a1, sink), p0(r1, a1, lift), p0(r1, a0, lift * 0.7));
        let uv = |q: V3| -> Uv { [q[0] / tile, q[2] / tile] };
        quad(&mut f, FLOOR, i0, i1, o1, o0, uv(i0), uv(i1), uv(o1), uv(o0), up);
        let (g1, g0, am) = ([o1[0], 0.0, o1[2]], [o0[0], 0.0, o0[2]], (a0 + a1) / 2.0);
        quad(&mut f, FLOOR, g0, g1, o1, o0, [0.0, 0.0], [1.0, 0.0], [1.0, 0.1], [0.0, 0.1], [sin(am), 0.0, cos(am)]);
        let b0 = ((kf + 1.0) / nf) * PI * 2.0;
        let w = 0.012 * size;
        let s = |r: f64, side: f64, y: f64| -> V3 { [sin(b0) * r + cos(b0) * side, y, cos(b0) * r - sin(b0) * side] };
        quad(
            &mut f,
            SD_REALM_BRASS_RECORD,
            s(r0, -w, sink + 0.004),
            s(r0, w, sink + 0.004),
            s(r1, w, lift * 0.85),
            s(r1, -w, lift * 0.85),
            [0.0, 0.0],
            [0.2, 0.0],
            [0.2, 1.0],
            [0.0, 1.0],
            up,
        );
    }
    let (pr, ph) = (p.plinth * r, p.plinth_h * r);
    let oct = |j: f64| (j / 8.0) * PI * 2.0 + PI / 8.0;
    let pp = |r: f64, ang: f64, y: f64| -> V3 { [sin(ang) * r, y, cos(ang) * r] };
    for j in 0..8 {
        let (a, b) = (oct(j as f64), oct(j as f64 + 1.0));
        tri(
            &mut f,
            lit,
            [0.0, ph, 0.0],
            pp(pr, a, ph),
            pp(pr, b, ph),
            cell("plinth", 0.5, 0.5),
            cell("plinth", 0.0, 1.0),
            cell("plinth", 1.0, 1.0),
            up,
        );
        let am = (a + b) / 2.0;
        quad(
            &mut f,
            lit,
            pp(pr, a, -0.05),
            pp(pr, b, -0.05),
            pp(pr, b, ph),
            pp(pr, a, ph),
            cell("plinth", 0.0, 0.0),
            cell("plinth", 1.0, 0.0),
            cell("plinth", 1.0, 0.3),
            cell("plinth", 0.0, 0.3),
            [sin(am), 0.0, cos(am)],
        );
    }
    let bd = [
        cell("brassDark", 0.0, 0.0),
        cell("brassDark", 1.0, 0.0),
        cell("brassDark", 1.0, 1.0),
        cell("brassDark", 0.0, 1.0),
    ];
    for j in 0..16 {
        let a = (j as f64 / 16.0) * PI * 2.0;
        let c = [sin(a) * pr, 0.0, cos(a) * pr];
        let (u, v) = ([cos(a), 0.0, -sin(a)], [sin(a), 0.0, cos(a)]);
        let (t, w) = (0.05 * r, 0.045 * r);
        let cc = |s: f64, o: f64, y: f64| -> V3 { [c[0] + u[0] * s + v[0] * o, y, c[2] + u[2] * s + v[2] * o] };
        quad(&mut f, lit, cc(-w, 0.0, ph), cc(w, 0.0, ph), cc(w, t, ph), cc(-w, t, ph), bd[0], bd[1], bd[2], bd[3], up);
        quad(&mut f, lit, cc(-w, t, 0.0), cc(w, t, 0.0), cc(w, t, ph), cc(-w, t, ph), bd[0], bd[1], bd[2], bd[3], v);
        for s in [-1.0, 1.0] {
            quad(
                &mut f,
                lit,
                cc(s * w, 0.0, 0.0),
                cc(s * w, t, 0.0),
                cc(s * w, t, ph),
                cc(s * w, 0.0, ph),
                bd[0],
                bd[1],
                bd[2],
                bd[3],
                u.map(|x| x * s),
            );
        }
    }
    for side in [-1.0, 1.0] {
        let grip = ((142.0 * PI) / 180.0) * side;
        let rim = p.tooth1 * r + 0.02 * r;
        let path: [V3; 4] = [
            [side * pr * 0.7, ph, 0.0],
            [side * 0.62 * r, ph + 0.22 * r, 0.0],
            [sin(grip) * rim, cy + cos(grip) * rim, 0.0],
            [sin(grip) * (p.gear0 * r), cy + cos(grip) * (p.gear0 * r) + 0.02 * r, 0.0],
        ];
        let widths = [0.11 * r, 0.085 * r, 0.06 * r, 0.035 * r];
        let depth = 0.075 * r;
        for s in 0..path.len() - 1 {
            let (a, b) = (path[s], path[s + 1]);
            let d = sub(b, a);
            let l = js_hypot(&[d[0], d[1]]);
            let l = if l == 0.0 { 1.0 } else { l };
            let nrm = [-d[1] / l, d[0] / l, 0.0];
            let (wa, wb) = (widths[s] / 2.0, widths[s + 1] / 2.0);
            let at = |q: V3, w: f64, z: f64| -> V3 { [q[0] + nrm[0] * w, q[1] + nrm[1] * w, z] };
            let (v0, v1) = (s as f64 / 3.0, (s as f64 + 1.0) / 3.0);
            for (z, want) in [(-depth, FRONT), (depth, BACK)] {
                quad(
                    &mut f,
                    lit,
                    at(a, -wa, z),
                    at(a, wa, z),
                    at(b, wb, z),
                    at(b, -wb, z),
                    cell("claw", 0.0, v0),
                    cell("claw", 1.0, v0),
                    cell("claw", 1.0, v1),
                    cell("claw", 0.0, v1),
                    want,
                );
            }
            for sgn in [-1.0, 1.0] {
                quad(
                    &mut f,
                    lit,
                    at(a, sgn * wa, -depth),
                    at(b, sgn * wb, -depth),
                    at(b, sgn * wb, depth),
                    at(a, sgn * wa, depth),
                    cell("claw", 0.0, v0),
                    cell("claw", 0.0, v1),
                    cell("claw", 0.3, v1),
                    cell("claw", 0.3, v0),
                    nrm.map(|x| x * sgn),
                );
            }
        }
    }
    let mut m = f.pack();
    for d in &mut m.draws {
        if d.record == FLOOR {
            d.archive = fl.0;
            d.record = fl.1;
        }
    }
    m
}

/// SD_RETURN_ARCH.
pub struct ReturnArch {
    pub jamb: f64,
    pub depth: f64,
    pub segs: usize,
    pub spring: f64,
}
pub const SD_RETURN_ARCH: ReturnArch = ReturnArch { jamb: 0.16, depth: 0.22, segs: 8, spring: 0.62 };

/// SD_RETURN_PARTS, in order.
pub const SD_RETURN_PARTS: [&str; 5] = ["jambL", "jambR", "archL", "archR", "key"];
const JAMB_L: usize = 0;
const JAMB_R: usize = 1;
const ARCH_L: usize = 2;
const ARCH_R: usize = 3;
const KEY: usize = 4;

/// buildReturnModel: the Return whole, `w` x `h`.
pub fn build_return_model(w: f64, h: f64) -> ModelMesh {
    let mut f = [Faces::new()];
    emit_return(w, h, &mut f, |_| 0);
    f[0].pack()
}

/// buildReturnParts: the Return in its parts, by SD_RETURN_PARTS' order.
pub fn build_return_parts(w: f64, h: f64) -> [ModelMesh; 5] {
    let mut fs: [Faces; 5] = Default::default();
    emit_return(w, h, &mut fs, |i| i);
    fs.map(|f| f.pack())
}

/// returnSpringAt: where each half of the lancet turns.
pub fn return_spring_at(w: f64, h: f64) -> [f64; 2] {
    [w / 2.0, h * SD_RETURN_ARCH.spring]
}

/// emitReturn: every face of the Return, each into the Faces its part maps to.
fn emit_return(w: f64, h: f64, fs: &mut [Faces], into: impl Fn(usize) -> usize) {
    let a = &SD_RETURN_ARCH;
    let (hw, spring, d, rec) = (w / 2.0, h * a.spring, a.depth, SD_RIFT_RECORD.lit);
    let lancet = |hwx: f64, top: f64| {
        let mut pts: Vec<[f64; 2]> = Vec::new();
        for j in 0..=a.segs {
            let t = j as f64 / a.segs as f64;
            pts.push([
                -hwx + hwx * sin((t * PI) / 2.0),
                spring + (top - spring) * libm::pow(1.0 - cos((t * PI) / 2.0), 0.9),
            ]);
        }
        for j in (0..a.segs).rev() {
            let p = pts[j];
            pts.push([-p[0], p[1]]);
        }
        pts
    };
    let (in_pts, out_pts) = (lancet(hw - a.jamb, h - a.jamb * 1.2), lancet(hw, h));
    let mut inner = vec![[-(hw - a.jamb), 0.0]];
    inner.extend(in_pts);
    inner.push([hw - a.jamb, 0.0]);
    let mut outer = vec![[-hw, 0.0]];
    outer.extend(out_pts);
    outer.push([hw, 0.0]);
    let last = inner.len() - 2;
    let span = (inner.len() - 1) as f64;
    for j in 0..inner.len() - 1 {
        let (pa, pb, pc, pe) = (inner[j], inner[j + 1], outer[j + 1], outer[j]);
        let f = &mut fs[into(if j == 0 {
            JAMB_L
        } else if j == last {
            JAMB_R
        } else if j <= a.segs {
            ARCH_L
        } else {
            ARCH_R
        })];
        let band = if j % 3 == 0 { "silver" } else { "pale" };
        let (s0, s1) = (j as f64 / span, (j as f64 + 1.0) / span);
        for (z, want) in [(-d, FRONT), (d, BACK)] {
            quad(
                f,
                rec,
                [pa[0], pa[1], z],
                [pb[0], pb[1], z],
                [pc[0], pc[1], z],
                [pe[0], pe[1], z],
                cell(band, s0, 0.0),
                cell(band, s1, 0.0),
                cell(band, s1, 1.0),
                cell(band, s0, 1.0),
                want,
            );
        }
        let pale = [cell("pale", s0, 0.0), cell("pale", s1, 0.0), cell("pale", s1, 0.4), cell("pale", s0, 0.4)];
        let n = [pb[1] - pa[1], -(pb[0] - pa[0]), 0.0];
        quad(
            f,
            rec,
            [pa[0], pa[1], -d],
            [pb[0], pb[1], -d],
            [pb[0], pb[1], d],
            [pa[0], pa[1], d],
            pale[0],
            pale[1],
            pale[2],
            pale[3],
            n.map(|x| -x),
        );
        let no = [pc[1] - pe[1], -(pc[0] - pe[0]), 0.0];
        quad(
            f,
            rec,
            [pe[0], pe[1], -d],
            [pc[0], pc[1], -d],
            [pc[0], pc[1], d],
            [pe[0], pe[1], d],
            pale[0],
            pale[1],
            pale[2],
            pale[3],
            no,
        );
    }
    let f = &mut fs[into(JAMB_L)];
    let sh = 0.08;
    let (xl, xr, zn, zf) = (-hw - 0.05, hw + 0.05, -d - 0.05, d + 0.05);
    quad(
        f,
        rec,
        [xl, sh, zn],
        [xr, sh, zn],
        [xr, sh, zf],
        [xl, sh, zf],
        cell("pale", 0.0, 0.0),
        cell("pale", 1.0, 0.0),
        cell("pale", 1.0, 0.3),
        cell("pale", 0.0, 0.3),
        [0.0, 1.0, 0.0],
    );
    quad(
        f,
        rec,
        [xl, 0.0, zn],
        [xr, 0.0, zn],
        [xr, sh, zn],
        [xl, sh, zn],
        cell("pale", 0.0, 0.0),
        cell("pale", 1.0, 0.0),
        cell("pale", 1.0, 0.2),
        cell("pale", 0.0, 0.2),
        FRONT,
    );
    let f = &mut fs[into(KEY)];
    let (kc, kr) = ([0.0, h - a.jamb * 0.2, -d - 0.012], 0.13);
    for j in 0..12 {
        let (a0, a1) = ((j as f64 / 12.0) * PI * 2.0, ((j + 1) as f64 / 12.0) * PI * 2.0);
        tri(
            f,
            rec,
            kc,
            [kc[0] + sin(a0) * kr, kc[1] + cos(a0) * kr, kc[2]],
            [kc[0] + sin(a1) * kr, kc[1] + cos(a1) * kr, kc[2]],
            cell("dial", 0.5, 0.5),
            cell("dial", 0.5 + 0.5 * sin(a0), 0.5 + 0.5 * cos(a0)),
            cell("dial", 0.5 + 0.5 * sin(a1), 0.5 + 0.5 * cos(a1)),
            FRONT,
        );
    }
}

/// buildReturnHand: the keystone clock's hand, about the dial's centre.
pub fn build_return_hand() -> ModelMesh {
    let mut f = Faces::new();
    quad(
        &mut f,
        SD_RIFT_RECORD.lit,
        [-0.012, -0.015, 0.0],
        [0.012, -0.015, 0.0],
        [0.006, 0.11, 0.0],
        [-0.006, 0.11, 0.0],
        cell("silver", 0.0, 0.0),
        cell("silver", 1.0, 0.0),
        cell("silver", 1.0, 1.0),
        cell("silver", 0.0, 1.0),
        FRONT,
    );
    f.pack()
}

/// SD_RETURN_PLATE: the hand-plate's size, tilt and thickness.
pub struct ReturnPlate {
    pub w: f64,
    pub d: f64,
    pub tilt: f64,
    pub thick: f64,
}
pub const SD_RETURN_PLATE: ReturnPlate = ReturnPlate { w: 0.3, d: 0.22, tilt: 0.7, thick: 0.025 };

/// buildReturnPlate: the hand-plate on the Return's sill.
pub fn build_return_plate() -> ModelMesh {
    let mut f = Faces::new();
    let (p, a, rec) = (&SD_RETURN_PLATE, &SD_RETURN_ARCH, SD_RIFT_RECORD.lit);
    let hw = p.w / 2.0;
    let (z0, y0, c, s) = (-a.depth - 0.05, 0.08, cos(p.tilt), sin(p.tilt));
    let lo = |x: f64, k: f64| -> V3 { [x, y0 + k, z0] };
    let hi = |x: f64, k: f64| -> V3 { [x, y0 + k + p.d * s, z0 + p.d * c] };
    quad(
        &mut f,
        rec,
        lo(-hw, p.thick),
        lo(hw, p.thick),
        hi(hw, p.thick),
        hi(-hw, p.thick),
        cell("hand", 0.0, 1.0),
        cell("hand", 1.0, 1.0),
        cell("hand", 1.0, 0.0),
        cell("hand", 0.0, 0.0),
        [0.0, c, -s],
    );
    let mut edge = |ea: &dyn Fn(f64) -> V3, eb: &dyn Fn(f64) -> V3, n: V3| {
        quad(
            &mut f,
            rec,
            ea(0.0),
            eb(0.0),
            eb(p.thick),
            ea(p.thick),
            cell("silver", 0.0, 0.9),
            cell("silver", 1.0, 0.9),
            cell("silver", 1.0, 1.0),
            cell("silver", 0.0, 1.0),
            n,
        );
    };
    edge(&|k| lo(-hw, k), &|k| lo(hw, k), FRONT);
    edge(&|k| lo(-hw, k), &|k| hi(-hw, k), [-1.0, 0.0, 0.0]);
    edge(&|k| lo(hw, k), &|k| hi(hw, k), [1.0, 0.0, 0.0]);
    f.pack()
}

/// returnDialAt: where the keystone's dial stands on a Return of height h.
pub fn return_dial_at(h: f64) -> V3 {
    [0.0, h - SD_RETURN_ARCH.jamb * 0.2, -SD_RETURN_ARCH.depth - 0.016]
}
