//! src/world/superDungeon/sdStepsModel.js: the Unmoored Steps, made. Each step a bevelled box in its own frame (its top's centre the origin),
//! one atlas a kind; the riser's rack; the Beat's dissolve; the Drift's pendulums; the Crumble's chunks and grit; the
//! waystones, the vane, the checkpoints B and C and the breath's streaks. Their collider triangles and box edges too.

use super::hall_art::{atlas_uv, SD_HALL_ATLAS, SD_HALL_ATLAS_RECORD, SD_HALL_GLOW_RECORD};
use super::pixel_kit::BAYER4;
use super::steps_art::{
    crumble_cracks, Cell, StepAtlas, SD_PARTS_ATLAS, SD_RISER_ATLAS, SD_STEPS_ATLAS, SD_STEPS_RECORD, SD_STEP_BEVEL,
    SD_STEP_LINE,
};
use super::steps_law::{
    gust_at, Course, Kind, SD_BEAT_SIZE, SD_CRUMBLE_SIZE, SD_DRIFT_SIZE, SD_GUST_EVERY, SD_GUST_FOR, SD_GUST_WARN,
    SD_RISER_H, SD_STEP_THICK,
};
use super::{cross, norm, realm_island, realm_to_dungeon, Faces, IslandOpts, Uv, V3};
use super::{SD_ISLAND_SIDES, SD_REALM_FLOOR_RECORD};
use crate::makers::js::{cos, round, sin, PI};
use crate::mesh::{js_hypot, ModelMesh};

/// SD_STEP_KINDS: the kinds, in the order their meshes are made.
pub const SD_STEP_KINDS: [Kind; 4] = [Kind::Drift, Kind::Beat, Kind::Riser, Kind::Crumble];

/// A step's box, its own frame: across (w), along (d), how far below its top (h).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepBox {
    pub w: f64,
    pub d: f64,
    pub h: f64,
}

/// stepBox.
pub fn step_box(kind: Kind) -> StepBox {
    let size = match kind {
        Kind::Drift => SD_DRIFT_SIZE,
        Kind::Crumble => SD_CRUMBLE_SIZE,
        _ => SD_BEAT_SIZE,
    };
    StepBox { w: size.w, d: size.d, h: if kind == Kind::Riser { SD_RISER_H + SD_STEP_THICK } else { SD_STEP_THICK } }
}

/// SD_STEP_WEAR: each kind's atlas record.
pub fn step_wear(kind: Kind) -> u32 {
    match kind {
        Kind::Drift => SD_STEPS_RECORD.drift,
        Kind::Beat => SD_STEPS_RECORD.beat[0],
        Kind::Riser => SD_STEPS_RECORD.riser,
        Kind::Crumble => SD_STEPS_RECORD.crumble[0],
    }
}

fn corners(b: StepBox) -> [V3; 8] {
    let (x, z, h) = (b.w / 2.0, b.d / 2.0, b.h);
    [[-x, 0.0, -z], [x, 0.0, -z], [x, 0.0, z], [-x, 0.0, z], [-x, -h, -z], [x, -h, -z], [x, -h, z], [-x, -h, z]]
}
const TOP: [usize; 4] = [0, 3, 2, 1];
const UNDER: [usize; 4] = [4, 5, 6, 7];
const SIDES: [[usize; 4]; 4] = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];

/// cellUv: an atlas cell's corners in uv, a quarter texel in.
fn cell_uv(w: i64, h: i64, c: Cell) -> [f64; 4] {
    let (w, h) = (w as f64, h as f64);
    let c = c.map(|v| v as f64);
    [(c[0] + 0.25) / w, (c[1] + 0.25) / h, (c[0] + c[2] - 0.25) / w, (c[1] + c[3] - 0.25) / h]
}
fn atlas_cell(a: &StepAtlas, c: Cell) -> [f64; 4] {
    cell_uv(a.w, a.h, c)
}
fn parts_cell(c: Cell) -> [f64; 4] {
    cell_uv(SD_PARTS_ATLAS.w, SD_PARTS_ATLAS.h, c)
}

/// cells: a quad split into nu x nv cells (bilinear), each kept where `keep(iu, iv)` says.
#[allow(clippy::too_many_arguments)]
fn cells(f: &mut Faces, rec: u32, p: [V3; 4], uvs: [Uv; 4], nu: i64, nv: i64, keep: Option<&dyn Fn(i64, i64) -> bool>) {
    let at = |s: f64, t: f64| -> V3 {
        std::array::from_fn(|k| {
            p[0][k] * (1.0 - s) * (1.0 - t) + p[1][k] * s * (1.0 - t) + p[2][k] * s * t + p[3][k] * (1.0 - s) * t
        })
    };
    let uv = |s: f64, t: f64| -> Uv {
        std::array::from_fn(|k| {
            uvs[0][k] * (1.0 - s) * (1.0 - t)
                + uvs[1][k] * s * (1.0 - t)
                + uvs[2][k] * s * t
                + uvs[3][k] * (1.0 - s) * t
        })
    };
    for iv in 0..nv {
        for iu in 0..nu {
            if let Some(k) = keep {
                if !k(iu, iv) {
                    continue;
                }
            }
            let (s0, s1) = (iu as f64 / nu as f64, (iu + 1) as f64 / nu as f64);
            let (t0, t1) = (iv as f64 / nv as f64, (iv + 1) as f64 / nv as f64);
            f.quad(rec, at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1), uv(s0, t0), uv(s1, t0), uv(s1, t1), uv(s0, t1));
        }
    }
}

/// bevelledBox: the top inset by the chamfer, the chamfer, the gold line, the side, the foot's chamfer, the underside.
fn bevelled_box(
    f: &mut Faces,
    rec: u32,
    a: &StepAtlas,
    b: StepBox,
    z0: f64,
    cell: f64,
    keep: Option<&dyn Fn(i64, i64, i64) -> bool>,
) {
    let bv = SD_STEP_BEVEL;
    let (x, zf, zn) = (b.w / 2.0, b.d / 2.0, -b.d / 2.0 + z0);
    let ring = |y: f64, i: f64| -> [V3; 4] {
        [[-x + i, y, zn + i], [x - i, y, zn + i], [x - i, y, zf - i], [-x + i, y, zf - i]]
    };
    let l = [ring(0.0, bv), ring(-bv, 0.0), ring(-bv - SD_STEP_LINE, 0.0), ring(-b.h + bv, 0.0), ring(-b.h, bv)];
    let (t, u) = (atlas_cell(a, a.top), atlas_cell(a, a.under));
    let n = |len: f64| if cell > 0.0 { (round(len / cell) as i64).max(1) } else { 1 };
    let mut face: i64 = 0;
    let t0 = l[0];
    let top_keep = keep.map(|k| move |iu: i64, iv: i64| k(0, iv, iu));
    cells(
        f,
        rec,
        [t0[0], t0[3], t0[2], t0[1]],
        [[t[0], t[1]], [t[0], t[3]], [t[2], t[3]], [t[2], t[1]]],
        n(zf - zn),
        n(b.w),
        top_keep.as_ref().map(|k| k as &dyn Fn(i64, i64) -> bool),
    );
    face += 1;
    let band = |f: &mut Faces, up: [V3; 4], lo: [V3; 4], c: Cell, face: &mut i64| {
        let c = atlas_cell(a, c);
        for (i, j) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let hu = js_hypot(&[up[j][0] - up[i][0], up[j][2] - up[i][2]]);
            let len = if hu == 0.0 || hu.is_nan() { js_hypot(&[lo[j][0] - lo[i][0], lo[j][2] - lo[i][2]]) } else { hu };
            let fk = *face;
            *face += 1;
            let kf = keep.map(|k| move |iu: i64, iv: i64| k(fk, iu, iv));
            cells(
                f,
                rec,
                [up[i], up[j], lo[j], lo[i]],
                [[c[0], c[1]], [c[2], c[1]], [c[2], c[3]], [c[0], c[3]]],
                n(len),
                n((up[i][1] - lo[i][1]).abs() + 0.001),
                kf.as_ref().map(|k| k as &dyn Fn(i64, i64) -> bool),
            );
        }
    };
    band(f, l[0], l[1], a.bevel, &mut face);
    band(f, l[1], l[2], a.line, &mut face);
    band(f, l[2], l[3], a.side, &mut face);
    band(f, l[3], l[4], a.bevel, &mut face);
    let lu = l[4];
    let fk = face;
    let kf = keep.map(|k| move |iu: i64, iv: i64| k(fk, iu, iv));
    cells(
        f,
        rec,
        lu,
        [[u[0], u[1]], [u[2], u[1]], [u[2], u[3]], [u[0], u[3]]],
        n(b.w),
        n(zf - zn),
        kf.as_ref().map(|k| k as &dyn Fn(i64, i64) -> bool),
    );
}

/// SD_RACK: a riser's eleven brass teeth.
pub struct Rack {
    pub n: usize,
    pub w: f64,
    pub h: f64,
    pub out: f64,
    pub pitch: f64,
    pub from: f64,
}
pub const SD_RACK: Rack = Rack { n: 11, w: 0.9, h: 0.12, out: 0.05, pitch: 0.19, from: 0.1 };

fn rack(f: &mut Faces, rec: u32, a: &StepAtlas, d: f64) {
    let (z1, z0) = (-d / 2.0 + SD_RACK.out, -d / 2.0);
    let c = atlas_cell(a, a.bevel);
    let x = SD_RACK.w / 2.0;
    let uv = [[c[0], c[1]], [c[2], c[1]], [c[2], c[3]], [c[0], c[3]]];
    for k in 0..SD_RACK.n {
        let y = -SD_RISER_H + SD_RACK.from + k as f64 * SD_RACK.pitch;
        let (hb, hf) = (SD_RACK.h / 2.0, SD_RACK.h / 4.0);
        let (bl, br, tl, tr) = ([-x, y - hb, z1], [x, y - hb, z1], [-x, y + hb, z1], [x, y + hb, z1]);
        let (fl, fr, gl, gr) = ([-x, y - hf, z0], [x, y - hf, z0], [-x, y + hf, z0], [x, y + hf, z0]);
        for q in [[gl, gr, fr, fl], [tl, tr, gr, gl], [fl, fr, br, bl], [gr, tr, br, fr], [fl, bl, tl, gl]] {
            f.quad(rec, q[0], q[1], q[2], q[3], uv[0], uv[1], uv[2], uv[3]);
        }
    }
}

/// buildStepModel: one step of `kind`, one sub-mesh, its kind's atlas.
pub fn build_step_model(kind: Kind) -> ModelMesh {
    let mut f = Faces::new();
    let (b, rec) = (step_box(kind), step_wear(kind));
    if kind == Kind::Riser {
        bevelled_box(&mut f, rec, &SD_RISER_ATLAS, b, SD_RACK.out, 0.0, None);
        rack(&mut f, rec, &SD_RISER_ATLAS, b.d);
    } else {
        bevelled_box(&mut f, rec, &SD_STEPS_ATLAS, b, 0.0, 0.0, None);
    }
    f.pack()
}

/// SD_BEAT_DISSOLVE: the share of 16 cells each stage keeps, and a cell's side (m).
pub const SD_BEAT_DISSOLVE_KEEP: [u8; 4] = [12, 8, 4, 2];
pub const SD_BEAT_DISSOLVE_CELL: f64 = 0.135;

/// buildBeatDissolve: a Beat step keeping `keep` of every 16 of its cells.
pub fn build_beat_dissolve(keep: u8) -> ModelMesh {
    let mut f = Faces::new();
    let k =
        |face: i64, iu: i64, iv: i64| BAYER4[((((iv + face * 3) & 3) << 2) | ((iu + face * 5) & 3)) as usize] < keep;
    bevelled_box(
        &mut f,
        step_wear(Kind::Beat),
        &SD_STEPS_ATLAS,
        step_box(Kind::Beat),
        0.0,
        SD_BEAT_DISSOLVE_CELL,
        Some(&k),
    );
    f.pack()
}

/// stepTris: one step's collider triangles, its own frame (positions as f32, indices).
pub fn step_tris(kind: Kind) -> (Vec<f32>, Vec<u32>) {
    let c = corners(step_box(kind));
    let positions = c.iter().flatten().map(|&v| v as f32).collect();
    let mut indices = Vec::new();
    for q in [TOP, UNDER, SIDES[0], SIDES[1], SIDES[2], SIDES[3]] {
        indices.extend([q[0], q[1], q[2], q[0], q[2], q[3]].map(|i| i as u32));
    }
    (positions, indices)
}

/// stepEdges: the law's box's twelve edges.
pub fn step_edges(kind: Kind) -> Vec<[V3; 2]> {
    let c = corners(step_box(kind));
    [[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7]]
        .iter()
        .map(|&[a, b]| [c[a], c[b]])
        .collect()
}

/// bar: a bar of square section `s` from `a` to `b`, wearing a parts cell.
fn bar(f: &mut Faces, rec: u32, a: V3, b: V3, s: f64, cell: Cell) {
    let c = parts_cell(cell);
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l = js_hypot(&d);
    let t = d.map(|v| v / l);
    let up = if t[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let n1 = norm(cross(t, up));
    let n2 = cross(n1, t);
    let off = |p: V3, u: f64, v: f64| -> V3 { std::array::from_fn(|k| p[k] + ((n1[k] * u + n2[k] * v) * s) / 2.0) };
    let ring = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    for k in 0..4 {
        let ([u0, v0], [u1, v1]) = (ring[k], ring[(k + 1) % 4]);
        f.quad(
            rec,
            off(a, u0, v0),
            off(b, u0, v0),
            off(b, u1, v1),
            off(a, u1, v1),
            [c[0], c[1]],
            [c[0], c[3]],
            [c[2], c[3]],
            [c[2], c[1]],
        );
    }
}

/// SD_PENDULUM: the Drift's pendulum.
pub struct Pendulum {
    pub len: f64,
    pub into: f64,
    pub rod: f64,
    pub foot: f64,
    pub head: f64,
    pub eye: f64,
    pub gear: f64,
    pub teeth: usize,
    pub gear_d: f64,
}
pub const SD_PENDULUM: Pendulum =
    Pendulum { len: 18.0, into: 0.41, rod: 0.07, foot: 2.15, head: 2.15, eye: 1.3, gear: 1.4, teeth: 16, gear_d: 0.2 };

/// pendulumAngle: the lean at a sideways offset `dx`.
pub fn pendulum_angle(dx: f64) -> f64 {
    libm::asin((dx / SD_PENDULUM.len).clamp(-1.0, 1.0))
}

/// buildPendulum: one pendulum, its pivot the origin; `teeth` false for the lite tier.
pub fn build_pendulum(teeth: bool) -> ModelMesh {
    let mut f = Faces::new();
    let p = &SD_PENDULUM;
    let rec = SD_STEPS_RECORD.parts;
    let a = &SD_PARTS_ATLAS;
    let n = p.teeth * 2;
    let (root, hub, z0, z1) = (p.gear * 0.86, p.gear * 0.22, -p.gear_d / 2.0, p.gear_d / 2.0);
    let (g, r) = (parts_cell(a.gear), parts_cell(a.rim));
    let gu = |x: f64, y: f64| -> Uv {
        [g[0] + (g[2] - g[0]) * (0.5 + x / (2.0 * p.gear)), g[1] + (g[3] - g[1]) * (0.5 + y / (2.0 * p.gear))]
    };
    let pt = |a: f64, rr: f64, z: f64| -> V3 { [cos(a) * rr, sin(a) * rr, z] };
    let q = |a: f64, rr: f64| gu(cos(a) * rr, sin(a) * rr);
    let rim_uv = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
    for i in 0..n {
        let (a0, a1) = ((i as f64 / n as f64) * PI * 2.0, ((i + 1) as f64 / n as f64) * PI * 2.0);
        let odd = i % 2 == 1;
        let rr = if teeth && odd { root } else { p.gear };
        f.quad(
            rec,
            pt(a0, hub, z0),
            pt(a1, hub, z0),
            pt(a1, rr, z0),
            pt(a0, rr, z0),
            q(a0, hub),
            q(a1, hub),
            q(a1, rr),
            q(a0, rr),
        );
        f.quad(
            rec,
            pt(a0, rr, z1),
            pt(a1, rr, z1),
            pt(a1, hub, z1),
            pt(a0, hub, z1),
            q(a0, rr),
            q(a1, rr),
            q(a1, hub),
            q(a0, hub),
        );
        f.quad(
            rec,
            pt(a0, rr, z0),
            pt(a1, rr, z0),
            pt(a1, rr, z1),
            pt(a0, rr, z1),
            rim_uv[0],
            rim_uv[1],
            rim_uv[2],
            rim_uv[3],
        );
        let b = ((i + 1) as f64 / n as f64) * PI * 2.0;
        let (r0, r1) = if odd { (root, p.gear) } else { (p.gear, root) };
        if teeth {
            f.quad(
                rec,
                pt(b, r0, z0),
                pt(b, r1, z0),
                pt(b, r1, z1),
                pt(b, r0, z1),
                rim_uv[0],
                rim_uv[1],
                rim_uv[2],
                rim_uv[3],
            );
        }
    }
    let y = -p.len - p.into;
    for s in [-1.0, 1.0] {
        bar(&mut f, rec, [s * p.head, 0.0, 0.0], [s * p.foot, y, 0.0], p.rod, a.rod);
        bar(&mut f, rec, [s * p.eye, y, 0.0], [s * p.foot, y, 0.0], p.rod, a.rod);
    }
    bar(&mut f, rec, [-p.head, 0.0, 0.0], [p.head, 0.0, 0.0], p.rod, a.rod);
    f.pack()
}

/// A Crumble chunk: its mesh about `at` (the step's own frame) and its outline on the top (x, z).
#[derive(Clone, Debug)]
pub struct Chunk {
    pub model: ModelMesh,
    pub at: V3,
    pub poly: Vec<[f64; 2]>,
}

/// A chunk's outline as the JS lists it: a run of one crack, the box's corners, a run of the other.
type Region = (Vec<[f64; 2]>, Vec<[f64; 2]>, Vec<[f64; 2]>);

/// buildCrumbleChunks: the Crumble's box split along its two main cracks into 4 (or 2, the lite tier).
pub fn build_crumble_chunks(n: usize) -> Vec<Chunk> {
    let cr = crumble_cracks();
    let (at, across, along) = (cr.at, &cr.across, &cr.along);
    let (w, d, h) = (SD_CRUMBLE_SIZE.w / 2.0, SD_CRUMBLE_SIZE.d / 2.0, SD_STEP_THICK);
    let k = across.iter().position(|p| p[0] == at[0] && p[1] == at[1]).expect("at on across");
    let j = along.iter().position(|p| p[0] == at[0] && p[1] == at[1]).expect("at on along");
    let rev = |v: &[[f64; 2]]| v.iter().rev().copied().collect::<Vec<_>>();
    let (x_neg, x_pos) = (rev(&across[..=k]), across[k..].to_vec());
    let (z_neg, z_pos) = (rev(&along[..=j]), along[j..].to_vec());
    let regions: Vec<Region> = if n == 2 {
        vec![
            (x_neg.clone(), vec![[-w, d], [w, d]], x_pos.clone()),
            (x_pos.clone(), vec![[w, -d], [-w, -d]], x_neg.clone()),
        ]
    } else {
        vec![
            (z_pos.clone(), vec![[w, d]], x_pos.clone()),
            (x_neg.clone(), vec![[-w, d]], z_pos.clone()),
            (z_neg.clone(), vec![[-w, -d]], x_neg.clone()),
            (x_pos.clone(), vec![[w, -d]], z_neg.clone()),
        ]
    };
    let rec = SD_STEPS_RECORD.crumble[3];
    let a = &SD_STEPS_ATLAS;
    let (t, s, u) = (atlas_cell(a, a.top), atlas_cell(a, a.side), atlas_cell(a, a.under));
    let (tw, td) = (SD_CRUMBLE_SIZE.w - 2.0 * SD_STEP_BEVEL, SD_CRUMBLE_SIZE.d - 2.0 * SD_STEP_BEVEL);
    let cl = |v: f64| v.clamp(0.0, 1.0);
    let top_uv =
        |x: f64, z: f64| -> Uv { [t[0] + (t[2] - t[0]) * cl(x / tw + 0.5), t[1] + (t[3] - t[1]) * cl(z / td + 0.5)] };
    regions
        .into_iter()
        .map(|(ra, rc, rb)| {
            let mut poly: Vec<[f64; 2]> = ra.iter().chain(rc.iter()).copied().collect();
            poly.extend(rb.iter().skip(1).rev().copied());
            let mut area = 0.0;
            for i in 0..poly.len() {
                let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                area += p[0] * q[1] - q[0] * p[1];
            }
            if area > 0.0 {
                poly.reverse();
            }
            let (mut cx, mut cz) = (0.0, 0.0);
            for p in &poly {
                cx += p[0];
                cz += p[1];
            }
            cx /= poly.len() as f64;
            cz /= poly.len() as f64;
            let mid = [cx, -h / 2.0, cz];
            let o = |x: f64, y: f64, z: f64| -> V3 { [x - mid[0], y - mid[1], z - mid[2]] };
            let mut f = Faces::new();
            for [pi, qi, ri] in ear_clip(&poly) {
                let (p, q, r) = (poly[pi], poly[qi], poly[ri]);
                f.tri(
                    rec,
                    o(p[0], 0.0, p[1]),
                    o(q[0], 0.0, q[1]),
                    o(r[0], 0.0, r[1]),
                    top_uv(p[0], p[1]),
                    top_uv(q[0], q[1]),
                    top_uv(r[0], r[1]),
                );
                f.tri(
                    rec,
                    o(r[0], -h, r[1]),
                    o(q[0], -h, q[1]),
                    o(p[0], -h, p[1]),
                    [u[0], u[1]],
                    [u[2], u[1]],
                    [u[2], u[3]],
                );
            }
            for i in 0..poly.len() {
                let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
                let outer = (p[0].abs() == w && q[0].abs() == w && p[0] == q[0])
                    || (p[1].abs() == d && q[1].abs() == d && p[1] == q[1]);
                let c = if outer { s } else { u };
                f.quad(
                    rec,
                    o(q[0], 0.0, q[1]),
                    o(p[0], 0.0, p[1]),
                    o(p[0], -h, p[1]),
                    o(q[0], -h, q[1]),
                    [c[0], c[1]],
                    [c[2], c[1]],
                    [c[2], c[3]],
                    [c[0], c[3]],
                );
            }
            Chunk { model: f.pack(), at: mid, poly }
        })
        .collect()
}

/// earClip: a simple polygon wound clockwise in (x, z) cut into triangles (indices into `poly`), wound the same way.
fn ear_clip(poly: &[[f64; 2]]) -> Vec<[usize; 3]> {
    let cw =
        |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < 0.0;
    let inside = |p, a, b, c| cw(a, b, p) && cw(b, c, p) && cw(c, a, p);
    let mut v: Vec<usize> = (0..poly.len()).collect();
    let mut out = Vec::new();
    let mut guard = 0;
    while v.len() > 3 && guard < 256 {
        for i in 0..v.len() {
            let (a, b, c) = (v[(i + v.len() - 1) % v.len()], v[i], v[(i + 1) % v.len()]);
            if !cw(poly[a], poly[b], poly[c])
                || v.iter().any(|&p| p != a && p != b && p != c && inside(poly[p], poly[a], poly[b], poly[c]))
            {
                continue;
            }
            out.push([a, b, c]);
            v.remove(i);
            break;
        }
        guard += 1;
    }
    out.push([v[0], v[1], v[2]]);
    out
}

/// SD_GRIT: the grit a shaking Crumble pours.
pub struct Grit {
    pub n: f64,
    pub period: f64,
    pub depth: f64,
    pub speed: f64,
    pub speck: f64,
    pub half: f64,
}
pub const SD_GRIT: Grit = Grit { n: 42.0, period: 0.5, depth: 3.2, speed: 2.4, speck: 0.05, half: 1.0 };

/// The JS's `Math.imul(s, 1664525) + 1013904223 >>> 0` die.
fn lcg(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    }
}

/// buildGritModel: specks in a column under the Crumble.
pub fn build_grit_model(seed: u32) -> ModelMesh {
    let mut f = Faces::new();
    let rec = SD_STEPS_RECORD.parts;
    let c = parts_cell(SD_PARTS_ATLAS.grit);
    let mut rnd = lcg(seed);
    let g = &SD_GRIT;
    let per = round(g.n / ((g.depth + g.period) / g.period)) as usize;
    let mut lay = Vec::new();
    for _ in 0..per {
        let x = (rnd() * 2.0 - 1.0) * g.half;
        let dy = rnd() * g.period;
        let z = (rnd() * 2.0 - 1.0) * g.half;
        lay.push([x, dy, z]);
    }
    let uv = [[c[0], c[1]], [c[2], c[1]], [(c[0] + c[2]) / 2.0, c[3]]];
    let mut y0 = -SD_STEP_THICK + g.period;
    while y0 > -SD_STEP_THICK - g.depth {
        for &[x, dy, z] in &lay {
            let (e, y) = (g.speck, y0 - dy);
            let p = [[x, y + e, z], [x - e, y - e, z - e], [x + e, y - e, z - e], [x, y - e, z + e]];
            for [a, b, d] in [[0, 2, 1], [0, 3, 2], [0, 1, 3], [1, 2, 3]] {
                f.tri(rec, p[a], p[b], p[d], uv[0], uv[1], uv[2]);
            }
        }
        y0 -= g.period;
    }
    f.pack()
}

/// sdWaystonesOf: a waystone's foot beside each checkpoint (the realm's frame).
pub fn sd_waystones_of(course: &Course) -> Vec<V3> {
    course.checkpoints.iter().map(|c| [c.x - 1.9, c.y, c.z + 0.4]).collect()
}

/// SD_WAYSTONE.
pub struct Waystone {
    pub base: f64,
    pub base_h: f64,
    pub shaft: f64,
    pub top: f64,
    pub h: f64,
    pub cap: f64,
}
pub const SD_WAYSTONE: Waystone = Waystone { base: 0.5, base_h: 0.12, shaft: 0.3, top: 0.24, h: 0.85, cap: 0.18 };

/// buildWaystoneModel: a plinth, a tapering shaft with the rune, a brass cap.
pub fn build_waystone_model() -> ModelMesh {
    let mut f = Faces::new();
    let w = &SD_WAYSTONE;
    let rec = SD_STEPS_RECORD.parts;
    let p = &SD_PARTS_ATLAS;
    let boxed = |f: &mut Faces, hw0: f64, hw1: f64, y0: f64, y1: f64, cell: Cell, ends: bool| {
        let c = parts_cell(cell);
        let r0 = [[-hw0, y0, -hw0], [hw0, y0, -hw0], [hw0, y0, hw0], [-hw0, y0, hw0]];
        let r1 = [[-hw1, y1, -hw1], [hw1, y1, -hw1], [hw1, y1, hw1], [-hw1, y1, hw1]];
        for (i, j) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            f.quad(rec, r1[i], r1[j], r0[j], r0[i], [c[0], c[3]], [c[2], c[3]], [c[2], c[1]], [c[0], c[1]]);
        }
        if ends {
            f.quad(rec, r1[0], r1[3], r1[2], r1[1], [c[0], c[1]], [c[0], c[3]], [c[2], c[3]], [c[2], c[1]]);
        }
    };
    boxed(&mut f, w.base / 2.0, w.base / 2.0, 0.0, w.base_h, p.stone, true);
    boxed(&mut f, w.shaft / 2.0, w.top / 2.0, w.base_h, w.base_h + w.h, p.rune, false);
    let c = parts_cell(p.cap);
    let y0 = w.base_h + w.h;
    let s = w.top / 2.0 + 0.03;
    let apex = [0.0, y0 + w.cap, 0.0];
    let r = [[-s, y0, -s], [s, y0, -s], [s, y0, s], [-s, y0, s]];
    for (i, j) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        f.tri(rec, r[j], r[i], apex, [c[2], c[1]], [c[0], c[1]], [(c[0] + c[2]) / 2.0, c[3]]);
    }
    f.pack()
}

/// sdVaneAt: the vane's foot on a course's third checkpoint.
pub fn sd_vane_at(course: &Course) -> V3 {
    let c = course.checkpoints[2];
    [c.x + 1.6, c.y, c.z + 1.4]
}

/// SD_VANE (its foot from `sd_vane_at`).
pub struct Vane {
    pub h: f64,
    pub swing: f64,
    pub back: f64,
    pub arm: f64,
    pub fin: f64,
    pub head: f64,
    pub post: f64,
}
pub const SD_VANE: Vane = Vane { h: 2.4, swing: 0.25, back: 0.8, arm: 1.0, fin: 0.7, head: 0.55, post: 0.09 };

/// vaneYawAt: the vane's yaw at realm second `t` (0 down the course, +z).
pub fn vane_yaw_at(t: f64) -> f64 {
    let n = ((t + SD_GUST_WARN) / SD_GUST_EVERY).floor();
    let u = t + SD_GUST_WARN - n * SD_GUST_EVERY;
    let span = SD_GUST_WARN + SD_GUST_FOR;
    let dir = if gust_at(n * SD_GUST_EVERY + SD_GUST_FOR / 2.0).0 > 0.0 { 1.0 } else { -1.0 };
    let k = if u < span { u / SD_VANE.swing } else { (u - span) / SD_VANE.back };
    let e = k.clamp(0.0, 1.0);
    let w = e * e * (3.0 - 2.0 * e);
    dir * (PI / 2.0) * if u < span { w } else { 1.0 - w }
}

/// src/net/superDungeon/sdMarks.js SD_ENDINGS' ids, in order (the hall atlas's emblems).
pub const SD_ENDING_IDS: [&str; 6] = ["daggerfall", "sentinel", "wayrest", "orsinium", "underking", "blades"];

/// buildVaneModel: the vane, its fin wearing the Ending's sign (`ending` an SD_ENDINGS id; none: plain brass).
pub fn build_vane_model(ending: Option<&str>) -> ModelMesh {
    let mut f = Faces::new();
    let v = &SD_VANE;
    let rec = SD_STEPS_RECORD.parts;
    let p = &SD_PARTS_ATLAS;
    let i = ending.and_then(|e| SD_ENDING_IDS.iter().position(|&id| id == e));
    bar(&mut f, rec, [0.0, 0.0, 0.0], [0.0, v.h + 0.1, 0.0], v.post, p.rod);
    bar(&mut f, rec, [0.0, v.h, -v.arm], [0.0, v.h, v.arm], 0.06, p.rod);
    let q = parts_cell(p.vane);
    let (y, hw) = (v.h, v.head * 0.45);
    let (tip, lo, hi) = ([0.0, y, v.arm + v.head], [0.0, y - hw, v.arm], [0.0, y + hw, v.arm]);
    f.tri(rec, lo, hi, tip, [q[0], q[1]], [q[0], q[3]], [q[2], q[1]]);
    f.tri(rec, tip, hi, lo, [q[2], q[1]], [q[0], q[3]], [q[0], q[1]]);
    let (zf, zb, yl, yh) = (-v.arm, -v.arm + v.fin, y - v.fin * 0.45, y + v.fin * 0.55);
    let (fr, u0, u1, v0, v1) = match i {
        Some(i) => {
            let e = SD_HALL_ATLAS.emblem[i];
            let (a, b) = (atlas_uv(e, 0.0, 0.0), atlas_uv(e, 1.0, 1.0));
            (SD_HALL_ATLAS_RECORD, a[0], b[0], a[1], b[1])
        }
        None => (rec, q[0], q[2], q[1], q[3]),
    };
    f.quad(fr, [0.0, yl, zf], [0.0, yl, zb], [0.0, yh, zb], [0.0, yh, zf], [u1, v0], [u0, v0], [u0, v1], [u1, v1]);
    f.quad(fr, [0.0, yh, zf], [0.0, yh, zb], [0.0, yl, zb], [0.0, yl, zf], [u0, v1], [u1, v1], [u1, v0], [u0, v0]);
    f.pack()
}

/// buildChecksModel: every checkpoint past the first, an island at its height (the dungeon's frame).
pub fn build_checks_model(course: &Course) -> ModelMesh {
    let mut f = Faces::new();
    for c in course.checkpoints.iter().skip(1) {
        realm_island(&mut f, c.x, c.z, c.r, SD_REALM_FLOOR_RECORD, &IslandOpts { y: c.y, ..Default::default() });
    }
    f.pack()
}

/// checkFloorTris: their floors for the collider, a disc each (the dungeon's frame, f32).
pub fn check_floor_tris(course: &Course) -> Vec<f32> {
    let mut out: Vec<f64> = Vec::new();
    let sides = SD_ISLAND_SIDES as f64;
    for c in course.checkpoints.iter().skip(1) {
        for j in 0..SD_ISLAND_SIDES {
            let (a0, a1) = ((j as f64 / sides) * PI * 2.0, ((j + 1) as f64 / sides) * PI * 2.0);
            out.extend(realm_to_dungeon(c.x, c.y, c.z));
            out.extend(realm_to_dungeon(c.x + cos(a1) * c.r, c.y, c.z + sin(a1) * c.r));
            out.extend(realm_to_dungeon(c.x + cos(a0) * c.r, c.y, c.z + sin(a0) * c.r));
        }
    }
    out.into_iter().map(|v| v as f32).collect()
}

/// SD_BREATH: the breath's streaks.
pub struct Breath {
    pub n: usize,
    pub half_x: f64,
    pub sweep: f64,
    pub len: f64,
    pub thick: f64,
}
pub const SD_BREATH: Breath = Breath { n: 64, half_x: 10.0, sweep: 10.0, len: 1.4, thick: 0.04 };

/// buildBreathModel: the Warp's breath seen over a course's last span (the realm's frame).
pub fn build_breath_model(course: &Course) -> ModelMesh {
    let mut f = Faces::new();
    let c = course.checkpoints[2];
    let (z0, z1) = (c.z + c.r, course.end);
    let mut rnd = lcg(0x5db7);
    let rec = SD_HALL_GLOW_RECORD.brass;
    let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
    let mut both = |a: V3, b: V3, cc: V3, d: V3| {
        f.quad(rec, a, b, cc, d, uv[0], uv[1], uv[2], uv[3]);
        f.quad(rec, d, cc, b, a, uv[0], uv[1], uv[2], uv[3]);
    };
    for _ in 0..SD_BREATH.n {
        let x = c.x + (rnd() * 2.0 - 1.0) * SD_BREATH.half_x;
        let z = z0 + rnd() * (z1 - z0);
        let y = c.y * (1.0 - (z - z0) / (z1 - z0)) - 0.4 + rnd() * 2.6;
        let half = (SD_BREATH.len * (0.6 + 0.4 * rnd())) / 2.0;
        let (t, tail) = (SD_BREATH.thick, SD_BREATH.thick * 0.2);
        both([x - half, y - tail, z], [x - half, y + tail, z], [x + half, y + t, z], [x + half, y - t, z]);
        both([x - half, y, z + tail], [x - half, y, z - tail], [x + half, y, z - t], [x + half, y, z + t]);
    }
    f.pack()
}
