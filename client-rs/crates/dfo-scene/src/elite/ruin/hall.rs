//! A HALL'S RUIN (src/world/eliteGates/egRuin.js hallRuin, buildEgRuinParts, egRuinBudget): the foundations and cornices under every disc,
//! the bridges and cornices under every band and lane, the lamps, the arches, the column rings, the statues, the
//! entablatures and the band's things - each a piece judged against the hall's law as it is laid - packed into one model
//! in the dungeon's frame with its occluders.

use super::law::{on_floor, ruin_law, Floor, Law};
use super::parts::{
    along_frame, among_thing, arch_ring, arch_rise, banner, column, entablature, hang_one, pier, plate_arch, plinth,
    spire, statue, walk_lamp, SpirePlan,
};
use super::plan::{band_at, ruin_columns, Col, ColKind};
use super::shapes::{cornice_run, cornice_spikes, fbox, frame, BoxV, PathPt};
use super::spec::{isle_disc, tube_band, wall_band, wall_foot, Disc, Spec};
use super::writer::Writer;
use super::{
    atan2, band_of_hall, clamp, cornice_profile, cos, form_of, fv, h01, hall_seed, hypot, js_round, k, kit_style,
};
use super::{
    lean_profile, lerp, sin, Profile, CORNICE, EG_BRINK_HALLS, EG_LAMP_PITCH, PI, RUIN, SD_ISLAND_SIDES, SD_LIP,
};
use super::{SD_REALM_ORIGIN, TAU, V3};
use crate::mesh::{ModelMesh, SubMeshDraw};
use crate::sd::island::{hang_plan, HangIsland, HangPlan, SD_HANG_FOOT, SD_HANG_SKIRT, SD_HANG_TOP};

/// A hall as the ruin takes it: its spec, its niche boxes (egNicheBoxes' `b`, dungeon frame) and, for a Brink hall, its
/// route's progress at a point (egRouteAlongAt; `y` None in plan) and its length (egRouteLen when the spec has a route).
pub struct HallIn<'a> {
    pub spec: &'a Spec,
    pub niches: Vec<[f64; 6]>,
    pub along: Option<&'a dyn Fn(f64, Option<f64>, f64) -> f64>,
    pub route_len: Option<f64>,
}

/// An occluder: its box (dungeon frame) and its runs `[subMesh, startIndex, primitiveCount]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder {
    pub b: [f64; 6],
    pub r: Vec<[usize; 3]>,
}

/// One hall's ruin: its model (dungeon frame, a sub-mesh a (band, record), each under its band's archive), its
/// occluders and its bounding sphere `[x, y, z, r]`.
#[derive(Clone, Debug)]
pub struct RuinPart {
    pub h: f64,
    pub x0: f64,
    pub model: ModelMesh,
    pub occluders: Vec<Occluder>,
    pub sphere: [f64; 4],
}

/// A kind of piece's tally: its triangles and the pieces kept, cut by the law, and over the budget.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    pub tris: usize,
    pub kept: usize,
    pub cut: usize,
    pub over: usize,
}

/// One hall's budget.
#[derive(Clone, Debug)]
pub struct HallBudget {
    pub h: f64,
    pub kind: String,
    pub tris: usize,
    pub draws: usize,
    pub kinds: Vec<(&'static str, Tally)>,
}

struct Ctx {
    w: Writer,
    law: Law,
    cap: usize,
    was0: usize,
    tally: Option<Vec<(&'static str, Tally)>>,
}

impl Ctx {
    /// A piece laid and judged; an `optional` one let go where it would carry the hall past its budget.
    fn lay(&mut self, band: i32, occ: bool, what: &'static str, optional: bool, f: impl FnOnce(&mut Writer)) -> bool {
        let was = self.w.triangles();
        self.w.band(band);
        self.w.begin();
        f(&mut self.w);
        let over = optional && self.w.triangles() - self.was0 > self.cap;
        if over {
            self.w.drop_piece();
        }
        let kept = !over && self.w.commit(&self.law, occ);
        if let Some(t) = &mut self.tally {
            let tris = self.w.triangles();
            let i = match t.iter().position(|(k, _)| *k == what) {
                Some(i) => i,
                None => {
                    t.push((what, Tally::default()));
                    t.len() - 1
                }
            };
            let e = &mut t[i].1;
            e.tris = (e.tris as i64 + tris as i64 - was as i64) as usize;
            if kept {
                e.kept += 1;
            } else if over {
                e.over += 1;
            } else {
                e.cut += 1;
            }
        }
        kept
    }
}

fn rim_sides(r: f64) -> usize {
    if r <= 3.5 {
        SD_ISLAND_SIDES / 3
    } else if r < 7.0 {
        SD_ISLAND_SIDES / 2
    } else {
        SD_ISLAND_SIDES
    }
}

/// A disc's rim as a cornice's path, each corner mitred out by the half-angle's secant.
fn rim_path(d: &Disc) -> Vec<PathPt> {
    let n = rim_sides(d.r);
    let m = 1.0 / cos(PI / n as f64);
    (0..n)
        .map(|kk| {
            let a = (kk as f64 / n as f64) * TAU;
            PathPt { x: d.x + cos(a) * d.r, y: d.y.unwrap_or(0.0), z: d.z + sin(a) * d.r, nx: cos(a), nz: sin(a), m }
        })
        .collect()
}

/// Disc `d`'s foundations, each part a piece the law judges.
fn foundation(ctx: &mut Ctx, d: &Disc, band: i32, seed: u32, lite: bool) {
    let f = form_of(band);
    let style = kit_style(band);
    let y0 = d.y.unwrap_or(0.0) - SD_LIP;
    let n = rim_sides(d.r);
    let rec = k::FOUND;
    let big = d.r >= 10.0;
    let nc = 1.max(if lite { 2 } else { f.course_n }.min(((d.r * 0.42) / f.course_step).floor() as usize));
    let per_of = |rows: f64, h: f64, r: f64| 1f64.max(js_round((TAU * r) / ((fv::W * h) / rows)));
    let ring_at = |r: f64, y: f64, jit_r: f64, jit_y: f64, key: i32| -> Vec<V3> {
        (0..n)
            .map(|kk| {
                let a = (kk as f64 / n as f64) * TAU;
                let jr = if jit_r != 0.0 { 1.0 + jit_r * (2.0 * h01(seed, key, kk as i32, 0) - 1.0) } else { 1.0 };
                let jy = if jit_y != 0.0 { jit_y * (2.0 * h01(seed, key + 50, kk as i32, 0) - 1.0) } else { 0.0 };
                [d.x + cos(a) * r * jr, y + jy, d.z + sin(a) * r * jr]
            })
            .collect()
    };
    let centre = |y: f64| [d.x, y, d.z];
    let wall = |w: &mut Writer, a: &[V3], b: &[V3], va: f64, vb: f64, mid: V3, per: f64| {
        for kk in 0..n {
            let k1 = (kk + 1) % n;
            w.qa(
                rec,
                a[kk],
                a[k1],
                b[k1],
                b[kk],
                (kk as f64 / n as f64) * per,
                va,
                ((k1_f(kk)) / n as f64) * per,
                vb,
                mid,
            );
        }
    };
    let mut r = d.r - 0.002;
    let mut y = y0;
    let mut r_foot = 0.0;
    let skirt = (if big { 2.2 } else { 1.4 }) + 0.6 * h01(seed, 12, 0, 0);
    let hh = fv::H;
    ctx.lay(band, false, "foundation", false, |w| {
        let a = ring_at(r, y, 0.0, 0.0, 0);
        let mut bk = ring_at(r, y - RUIN.slab, 0.0, 0.0, 0);
        wall(
            w,
            &a,
            &bk,
            fv::SLAB[0],
            fv::SLAB[1],
            centre(y - 0.3),
            per_of((fv::SLAB[1] - fv::SLAB[0]) * hh, RUIN.slab, r),
        );
        y -= RUIN.slab;
        for c in 0..nc {
            let r1 = r - f.course_step * (0.85 + 0.3 * h01(seed, 11, c as i32, 0));
            let j = if c < 2 { 0.0 } else { 0.02 * c as f64 };
            let per = per_of(8.0, f.course_h, r1);
            let cv0 = fv::COURSE[0] + (c.min(4) as f64) * fv::ROW;
            let cv1 = fv::COURSE[1].min(cv0 + fv::ROW);
            let lv = if c > 0 { cv0 - 2.0 / hh } else { fv::SLAB[1] - 1.0 / hh };
            let top = ring_at(r1, y, j, 0.0, 100 + c as i32);
            let bottom = ring_at(r1, y - f.course_h, j * 1.5, if c + 1 >= nc { 0.12 } else { 0.0 }, 200 + c as i32);
            for kk in 0..n {
                let k1 = (kk + 1) % n;
                let (u0, u1) = ((kk as f64 / n as f64) * per, (k1_f(kk) / n as f64) * per);
                let l1 = lv + 1.5 / hh;
                w.q4(rec, bk[kk], bk[k1], top[k1], top[kk], [u0, lv, u1, lv, u1, l1, u0, l1], [0.0, -1.0, 0.0]);
            }
            wall(w, &top, &bottom, cv0, cv1, centre(y - f.course_h / 2.0), per);
            bk = bottom;
            r = r1;
            y -= f.course_h;
        }
        r_foot = r * 0.9;
        let foot = ring_at(r_foot, y - skirt, 0.06, 0.45, 300);
        let per = per_of((fv::RUBBLE[1] - fv::RUBBLE[0]) * hh, skirt, r);
        for kk in 0..n {
            let k1 = (kk + 1) % n;
            let (u0, u1) = ((kk as f64 / n as f64) * per, (k1_f(kk) / n as f64) * per);
            w.qa(
                rec,
                bk[kk],
                bk[k1],
                foot[k1],
                foot[kk],
                u0,
                fv::RUBBLE[0],
                u1,
                fv::RUBBLE[1],
                centre(y - skirt / 2.0),
            );
            let rv = fv::RUBBLE[1];
            w.t(rec, centre(y - skirt + 0.02), foot[kk], foot[k1], [0.5, rv, u0, rv, u1, rv], [0.0, -1.0, 0.0]);
        }
    });
    if r_foot == 0.0 {
        return;
    }
    let yf = y - skirt;
    let ns = if lite { 1 } else { clamp(js_round(d.r / 4.0) + 2.0, 3.0, 6.0) as usize };
    let plan = hang_plan(
        &HangIsland {
            stage: "steps",
            x: d.x,
            z: d.z,
            y: yf - SD_HANG_TOP + SD_HANG_SKIRT,
            r: r_foot / SD_HANG_FOOT,
            seed: seed ^ 0x51ee,
            spires: ns,
            chains: 0,
            gears: 0,
        },
        lite,
    );
    let l0 = plan.l0 * f.spire.len;
    let crystal = f.spire.rec == k::CRYSTAL;
    let v_of =
        move |yy: f64| if crystal { yy / 2.0 } else { lerp(fv::DEEP[0], fv::DEEP[1], clamp((yf - yy) / l0, 0.0, 1.0)) };
    let mut sh = f.spire;
    if d.r <= 3.5 {
        sh.rings = 4.max(sh.rings.saturating_sub(2));
    }
    for (j, s) in plan.spires.iter().enumerate() {
        let sp = SpirePlan { x: s.x, z: s.z, r: s.big_r, len: s.len * f.spire.len, bend_a: s.bend_a, bend: s.bend };
        ctx.lay(band, false, "foundation", false, |w| spire(w, &sh, sp, yf, seed, j as i32, &v_of));
    }
    let sats = if lite || d.r <= 3.5 { 0 } else { js_round(f.spire.sats * 2f64.min(d.r / 8.0)) as i32 };
    for j in 0..sats {
        let a = h01(seed, 13, j, 0) * TAU;
        let rr = r_foot * (0.45 + 0.42 * h01(seed, 14, j, 0));
        let rad = 0.35f64.max(r_foot * (0.06 + 0.07 * h01(seed, 15, j, 0)));
        let sp = SpirePlan {
            x: d.x + cos(a) * rr,
            z: d.z + sin(a) * rr,
            r: rad,
            len: l0 * (0.2 + 0.35 * h01(seed, 16, j, 0)),
            bend_a: a,
            bend: 0.0,
        };
        ctx.lay(band, false, "foundation", false, |w| spire(w, &f.spire, sp, yf, seed, 40 + j, &v_of));
    }
    if !lite && (d.role == "court" || d.role == "isle") {
        hanging(ctx, band, style.hanging, d, yf, r_foot, &plan, seed);
    }
}

fn k1_f(kk: usize) -> f64 {
    kk as f64 + 1.0
}

/// UNDER A COURT, the band's hanging thing, between the outer spires.
#[allow(clippy::too_many_arguments)]
fn hanging(ctx: &mut Ctx, band: i32, kind: &str, d: &Disc, yf: f64, rf: f64, plan: &HangPlan, seed: u32) {
    let outer = &plan.spires[1.min(plan.spires.len())..];
    let n = match kind {
        "chandelier" => 1,
        "cage" => 3,
        _ => 2,
    };
    for i in 0..n {
        let base = if outer.is_empty() {
            0.0
        } else {
            let o = &outer[i % outer.len()];
            atan2(o.z - d.z, o.x - d.x) + PI / 2f64.max(outer.len() as f64)
        };
        let a = base + i as f64 * 2.1 + 0.4 * h01(seed, 60, i as i32, 0);
        let rr = rf * (0.62 + 0.18 * h01(seed, 61, i as i32, 0));
        let x = d.x + cos(a) * rr;
        let z = d.z + sin(a) * rr;
        let top = [x, yf + 0.1, z];
        ctx.lay(band, false, "foundation", false, |w| hang_one(w, kind, a, x, z, top, yf, rf, seed, i as i32));
    }
}

/// A run under a way: from (ax, az) to (bx, bz), half-width `hw`, its deck's foot `yd`, its deck's top.
#[derive(Clone, Copy, Debug)]
struct Run {
    ax: f64,
    az: f64,
    bx: f64,
    bz: f64,
    hw: f64,
    yd: f64,
    top: Option<f64>,
}

/// A WAY'S BRIDGE: each bay an arch springing from piers that fall into the void; the run cut first where the law keeps
/// a box under its deck (`cut`).
fn bridge(ctx: &mut Ctx, band: i32, seed: u32, run: Run, lite: bool, cut: bool) {
    if cut {
        for r in bridge_runs(&ctx.law, run) {
            bridge(ctx, band, seed, r, lite, false);
        }
        return;
    }
    let Run { ax, az, bx, bz, hw, yd, .. } = run;
    let l = hypot(&[bx - ax, bz - az]);
    if l < 2.0 {
        return;
    }
    let (ux, uz) = ((bx - ax) / l, (bz - az) / l);
    let style = kit_style(band).arch;
    let th = 2.0 * hw - 0.1;
    let nb = 1f64
        .max(js_round(l / if lite { RUIN.bay_lite } else { lerp(RUIN.bay[0], RUIN.bay[1], h01(seed, 70, 0, 0)) }))
        as usize;
    let bay = l / nb as f64;
    let pw = 1.1f64.min(bay * 0.16);
    let fall = lerp(RUIN.fall[0], RUIN.fall[1], h01(seed, 71, 0, 0));
    let pt = |s: f64| [ax + ux * s, az + uz * s];
    for i in 0..nb {
        let s0 = i as f64 * bay;
        let s1 = (i as f64 + 1.0) * bay;
        let span = bay - pw;
        let rise = arch_rise(style, span);
        let ys = yd - 0.25 - rise - 0.45;
        let [mx, mz] = pt((s0 + s1) / 2.0);
        ctx.lay(band, false, "bridge", false, |w| {
            let blocks = if style == "squat" { 7 } else { 11 };
            arch_ring(w, &along_frame(mx, 0.0, mz, ux, uz), style, span, ys, th, 0.45, blocks, Some(yd));
            let ends: &[f64] = if i == 0 { &[s0, s1] } else { &[s1] };
            for &ps in ends {
                let [px, pz] = pt(ps);
                let foot = ys - fall * (0.8 + 0.4 * h01(seed, 72, i as i32, 0));
                let key = 700 + i as i32 * 7 + i32::from(ps == s0);
                pier(w, &along_frame(px, 0.0, pz, ux, uz), -pw / 2.0, pw / 2.0, th + 0.1, yd, foot, seed, key);
            }
        });
    }
}

/// A bridge's run cut where a box the law keeps stands under its deck.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn bridge_runs(law: &Law, run: Run) -> Vec<Run> {
    let Run { ax, az, bx, bz, hw, yd, .. } = run;
    let l = hypot(&[bx - ax, bz - az]);
    let top = run.top.unwrap_or(yd);
    if !(l >= 2.0) {
        return vec![];
    }
    let (ux, uz) = ((bx - ax) / l, (bz - az) / l);
    let n = 2.max((l / 0.25).ceil() as usize);
    let w = hw + 0.15;
    const PAD: f64 = 0.7;
    let deep = yd - RUIN.fall[1] - 4.0;
    let boxes: Vec<&[f64; 6]> = law.boxes.iter().filter(|b| b[1] < top - 1e-3 && b[4] > deep).collect();
    let discs: Vec<&[f64; 6]> = law.rings.iter().filter(|q| q[2] == 0.0 && q[4] < top - 1e-3 && q[5] > deep).collect();
    if boxes.is_empty() && discs.is_empty() {
        return vec![run];
    }
    let ok: Vec<bool> = (0..=n)
        .map(|i| {
            let s = (i as f64 / n as f64) * l;
            let (x, z) = (ax + ux * s, az + uz * s);
            let ex = uz.abs() * w + ux.abs() * PAD;
            let ez = ux.abs() * w + uz.abs() * PAD;
            !boxes.iter().any(|b| x + ex > b[0] && x - ex < b[3] && z + ez > b[2] && z - ez < b[5])
                && !discs.iter().any(|q| hypot(&[x - q[0], z - q[1]]) < q[3] + w + PAD)
        })
        .collect();
    if ok.iter().all(|&v| v) {
        return vec![run];
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i <= n {
        if !ok[i] {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < n && ok[j + 1] {
            j += 1;
        }
        let s0 = (i as f64 / n as f64) * l;
        let s1 = (j as f64 / n as f64) * l;
        if s1 - s0 >= 2.0 {
            out.push(Run { ax: ax + ux * s0, az: az + uz * s0, bx: ax + ux * s1, bz: az + uz * s1, ..run });
        }
        i = j + 1;
    }
    out
}

/// Does a cornice under a floor's edge at height `y` meet anything at (x, z)?
fn cornice_hit(law: &Law, me: Option<usize>, x: f64, z: f64, y: f64) -> bool {
    for (fi, f) in law.floors.iter().enumerate() {
        if Some(fi) != me && on_floor(f, x, z) {
            return true;
        }
    }
    for b in &law.boxes {
        if x > b[0] && x < b[3] && z > b[2] && z < b[5] && b[1] < y && b[4] > y - 1.0 {
            return true;
        }
    }
    for &[cx, cz, r0, r1, y0, y1] in &law.rings {
        let d = hypot(&[x - cx, z - cz]);
        if d > r0 && d < r1 && y0 < y && y1 > y - 1.0 {
            return true;
        }
    }
    false
}

/// A band's or lane's two long edges as cornice paths, each cut where another floor stands over its reach.
#[allow(clippy::too_many_arguments)]
fn edge_runs(law: &Law, ax: f64, az: f64, bx: f64, bz: f64, hw: f64, y: f64, me: Option<usize>) -> Vec<Vec<PathPt>> {
    let (dx, dz) = (bx - ax, bz - az);
    let l = hypot(&[dx, dz]);
    let (ux, uz) = (dx / l, dz / l);
    let mut out = Vec::new();
    for side in [-1.0, 1.0] {
        let (nx, nz) = (-uz * side, ux * side);
        let n = 2.max((l / 0.5).ceil() as usize);
        let ok: Vec<bool> = (0..=n)
            .map(|i| {
                let s = (i as f64 / n as f64) * l;
                let ex = ax + ux * s + nx * hw;
                let ez = az + uz * s + nz * hw;
                !(cornice_hit(law, me, ex - nx * 0.05, ez - nz * 0.05, y)
                    || cornice_hit(law, me, ex + nx * 0.18, ez + nz * 0.18, y)
                    || cornice_hit(law, me, ex + nx * CORNICE.reach, ez + nz * CORNICE.reach, y))
            })
            .collect();
        let mut i = 0;
        while i <= n {
            if !ok[i] {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < n && ok[j + 1] {
                j += 1;
            }
            let s0 = (i as f64 / n as f64) * l;
            let s1 = (j as f64 / n as f64) * l;
            if s1 - s0 >= 1.0 {
                let p = |s: f64| PathPt { x: ax + ux * s + nx * hw, y, z: az + uz * s + nz * hw, nx, nz, m: 1.0 };
                out.push(vec![p(s0), p(s1)]);
            }
            i = j + 1;
        }
    }
    out
}

/// A disc's rim cut where another floor stands over the cornice's reach: its runs, and whether each is the whole ring.
fn rim_runs(law: &Law, d: &Disc, me: Option<usize>) -> Vec<(Vec<PathPt>, bool)> {
    let p = rim_path(d);
    let n = p.len();
    let y = d.y.unwrap_or(0.0);
    let ok: Vec<bool> = (0..n)
        .map(|kk| {
            let (a, q) = (&p[kk], &p[(kk + 1) % n]);
            let (mx, mz) = ((a.x + q.x) / 2.0, (a.z + q.z) / 2.0);
            let (nx, nz) = ((a.nx + q.nx) / 2.0, (a.nz + q.nz) / 2.0);
            ![0.0, 0.1, 0.25, CORNICE.reach].iter().any(|&o| {
                cornice_hit(law, me, mx + nx * o, mz + nz * o, y)
                    || cornice_hit(law, me, a.x + a.nx * o, a.z + a.nz * o, y)
                    || cornice_hit(law, me, q.x + q.nx * o, q.z + q.nz * o, y)
            })
        })
        .collect();
    if ok.iter().all(|&v| v) {
        return vec![(p, true)];
    }
    if !ok.iter().any(|&v| v) {
        return vec![];
    }
    let start = ok.iter().position(|&v| !v).unwrap();
    let mut runs = Vec::new();
    let mut cur: Option<Vec<PathPt>> = None;
    for i in 1..=n {
        let kk = (start + i) % n;
        if ok[kk] {
            let c = cur.get_or_insert_with(|| vec![p[kk]]);
            c.push(p[(kk + 1) % n]);
        } else if let Some(c) = cur.take() {
            runs.push((c, false));
        }
    }
    if let Some(c) = cur {
        runs.push((c, false));
    }
    runs
}

/// Every piece of hall `hin.spec`'s ruin into `ctx.w`.
fn hall_ruin(ctx: &mut Ctx, hin: &HallIn, lite: bool) {
    let spec = hin.spec;
    let seed = hall_seed(spec);
    let plan = ruin_columns(hin, &ctx.law, lite);
    let corn = |kind: &str| -> Profile {
        let p = cornice_profile(kind);
        if lite {
            lean_profile(&p)
        } else {
            p
        }
    };
    for (i, d) in spec.discs.iter().enumerate() {
        if isle_disc(spec, d) {
            continue;
        }
        let me = ctx.law.floors.iter().position(|f| f.t == 'd' && f.i == i);
        let band = band_at(hin, seed, d.x, Some(d.y.unwrap_or(0.0)), d.z, i as i32);
        let ds = seed ^ ((i as u32).wrapping_add(1)).wrapping_mul(0x7fffffed);
        let kind = kit_style(band).cornice;
        foundation(ctx, d, band, ds, lite);
        let runs = rim_runs(&ctx.law, d, me);
        let pr = corn(kind);
        for (path, closed) in runs {
            ctx.lay(band, false, "cornice", false, |w| {
                cornice_run(w, k::MOULDING, &path, &pr, closed, true);
                if kind == "straps" {
                    cornice_spikes(w, &path, closed);
                }
            });
        }
    }
    for (i, b) in spec.bands.iter().enumerate() {
        if wall_band(spec, b) || tube_band(b) {
            continue;
        }
        let me = ctx
            .law
            .floors
            .iter()
            .position(|f: &Floor| f.t == 'b' && f.x0 == b.x - b.half_w && f.z0 == b.z0 && f.z1 == b.z1);
        let y = b.y.unwrap_or(0.0);
        let band = band_at(hin, seed, b.x, Some(y), (b.z0 + b.z1) / 2.0, 100 + i as i32);
        let q = if b.role == "cave" {
            spec.caves.iter().find(|c| b.z0 >= c.z0 - 0.01 && b.z1 <= c.z1 + 0.01 && !super::spec::truthy(&c.open))
        } else {
            None
        };
        let bs = seed ^ ((i as u32).wrapping_add(1)).wrapping_mul(7919);
        let (mut z0, mut z1) = (b.z0, b.z1);
        for d in &spec.discs {
            if (d.x - b.x).abs() >= d.r {
                continue;
            }
            let half = (d.r * d.r - super::pow(b.x - d.x, 2.0)).sqrt();
            if d.z <= b.z0 + 1.0 && d.z + half > z0 {
                z0 = b.z1.min(d.z + half);
            }
            if d.z >= b.z1 - 1.0 && d.z - half < z1 {
                z1 = b.z0.max(d.z - half);
            }
        }
        if z1 - z0 < 1.5 {
            continue;
        }
        if let Some(q) = q {
            let yd = q.y.min(q.y_b.unwrap_or(q.y)) - wall_foot(q) - 0.05;
            let hw = b.half_w + 0.65;
            let run = Run { ax: b.x, az: z0, bx: b.x, bz: z1, hw, yd: yd - 0.6, top: Some(yd + 0.04) };
            for r in bridge_runs(&ctx.law, run) {
                ctx.lay(band, false, "bridge", false, |w| {
                    let ash = w.ashlar;
                    fbox(
                        w,
                        ash,
                        &frame(b.x, 0.0, 0.0, 0.0, 1.0),
                        -hw,
                        yd - 0.6,
                        r.az,
                        hw,
                        yd + 0.04,
                        r.bz,
                        "top",
                        0.5,
                        BoxV::Down,
                    );
                });
                bridge(ctx, band, bs, r, lite, false);
            }
            continue;
        }
        let run = Run { ax: b.x, az: z0, bx: b.x, bz: z1, hw: b.half_w - 0.02, yd: y - 0.92, top: None };
        bridge(ctx, band, bs, run, lite, true);
        let kind = kit_style(band).cornice;
        let pr = corn(kind);
        for path in edge_runs(&ctx.law, b.x, b.z0, b.x, b.z1, b.half_w, y, me) {
            ctx.lay(band, false, "cornice", false, |w| {
                cornice_run(w, k::MOULDING, &path, &pr, false, true);
                if kind == "straps" {
                    cornice_spikes(w, &path, false);
                }
            });
        }
    }
    for (i, l) in spec.lanes.iter().enumerate() {
        let me = ctx
            .law
            .floors
            .iter()
            .position(|f| f.t == 'l' && f.ax == l.ax && f.az == l.az && f.bx == l.bx && f.bz == l.bz);
        let y = l.y.unwrap_or(0.0);
        let band = band_at(hin, seed, (l.ax + l.bx) / 2.0, Some(y), (l.az + l.bz) / 2.0, 200 + i as i32);
        let len = hypot(&[l.bx - l.ax, l.bz - l.az]);
        let (ux, uz) = ((l.bx - l.ax) / len, (l.bz - l.az) / len);
        let (mut s0, mut s1) = (0.0f64, len);
        for d in &spec.discs {
            let (px, pz) = (d.x - l.ax, d.z - l.az);
            let s = px * ux + pz * uz;
            let t = -px * uz + pz * ux;
            if t.abs() >= d.r {
                continue;
            }
            let half = (d.r * d.r - t * t).sqrt();
            if s < len / 2.0 {
                s0 = s0.max(s + half);
            } else {
                s1 = s1.min(s - half);
            }
        }
        if s1 - s0 > 1.5 {
            let run = Run {
                ax: l.ax + ux * s0,
                az: l.az + uz * s0,
                bx: l.ax + ux * s1,
                bz: l.az + uz * s1,
                hw: l.hw - 0.02,
                yd: y - 0.92,
                top: None,
            };
            bridge(ctx, band, seed ^ ((i as u32).wrapping_add(1)).wrapping_mul(104729), run, lite, true);
        }
        let kind = kit_style(band).cornice;
        let pr = corn(kind);
        for path in edge_runs(&ctx.law, l.ax, l.az, l.bx, l.bz, l.hw, y, me) {
            ctx.lay(band, false, "cornice", false, |w| {
                cornice_run(w, k::MOULDING, &path, &pr, false, true);
                if kind == "straps" {
                    cornice_spikes(w, &path, false);
                }
            });
        }
    }
    for c in plan.cols.iter().filter(|c| c.kind == ColKind::Lamp) {
        ctx.lay(c.band, true, "lamp", false, |w| column(w, c, lite));
    }
    if let Some(walk) = &spec.walk {
        let mut z = walk.z0 + 8.0;
        while z < walk.z1 {
            for s in [-1.0, 1.0] {
                let band = band_at(hin, seed, walk.x, None, z, 6000 + js_round(z) as i32);
                let ls = seed
                    ^ ((js_round(z * 10.0) as i32).wrapping_add(1) as u32).wrapping_mul(if s > 0.0 { 17 } else { 23 });
                ctx.lay(band, true, "lamp", false, |w| walk_lamp(w, s * (walk.half_w + 0.3), z, s, band, lite, ls));
            }
            z += EG_LAMP_PITCH;
        }
    }
    for q in &plan.arches {
        ctx.lay(q.band, true, "arch", true, |w| plate_arch(w, q, seed ^ q.key as u32));
    }
    let mut stood: Vec<bool> = plan.cols.iter().map(|c| c.kind == ColKind::Lamp).collect();
    for (ci, c) in plan.cols.iter().enumerate() {
        if c.kind == ColKind::Lamp {
            continue;
        }
        if c.kind != ColKind::Statue {
            if ctx.lay(c.band, true, "column", true, |w| column(w, c, lite)) {
                stood[ci] = true;
            }
            continue;
        }
        let yaw = atan2(c.cx - c.x, c.cz - c.z);
        let top = c.floor + 0.35 + 0.5 * h01(seed, 30, c.slot, 0);
        let kf = form_of(c.band).statue / 3.6;
        let ps = seed ^ (c.slot.wrapping_add(1) as u32).wrapping_mul(31);
        let kept = ctx.lay(c.band, true, "statue", true, |w| {
            plinth(w, c.x, c.z, yaw, c.foot + 8.0, top, ps);
            statue(w, &frame(c.x, top, c.z, yaw, kf), kit_style(c.band).statue);
        });
        if kept {
            stood[ci] = true;
        }
    }
    // the entablatures from each whole column toward its neighbour on the ring
    let mut by_disc: Vec<(String, Vec<usize>)> = Vec::new();
    for (ci, c) in plan.cols.iter().enumerate() {
        if !stood[ci] {
            continue;
        }
        let key = format!("{}:{:.2}", c.d, c.ring);
        match by_disc.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(ci),
            None => by_disc.push((key, vec![ci])),
        }
    }
    let ring_angle = |c: &Col| ((atan2(c.z - c.cz, c.x - c.cx) % TAU) + TAU) % TAU;
    for (_, mut ring) in by_disc {
        ring.sort_by(|&p, &q| {
            let (a, b) = (ring_angle(&plan.cols[p]), ring_angle(&plan.cols[q]));
            a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
        });
        let n = ring.len();
        for j in 0..n {
            let c = &plan.cols[ring[j]];
            if c.kind != ColKind::Whole || n < 2 {
                continue;
            }
            let nb = [ring[(j + 1) % n], ring[(j + n - 1) % n]]
                .into_iter()
                .find(|&q| q != ring[j] && hypot(&[plan.cols[q].x - c.x, plan.cols[q].z - c.z]) <= 11.0);
            let Some(nb) = nb else { continue };
            let nbc = &plan.cols[nb];
            let l = hypot(&[nbc.x - c.x, nbc.z - c.z]);
            let share = if nbc.kind == ColKind::Whole {
                1.0
            } else {
                (4.6 / l).min((if nbc.kind == ColKind::Statue { 0.4 } else { 0.42 }) + 0.22 * h01(seed, 31, c.slot, 0))
            };
            let es = seed ^ (c.slot.wrapping_add(1) as u32).wrapping_mul(977);
            let bh = 3.4 + 1.8 * h01(seed, 32, c.slot, 0);
            ctx.lay(c.band, true, "entablature", true, |w| {
                let line = entablature(w, c, nbc, share, es);
                if !lite && line.len > 2.2 {
                    banner(w, &line, 0.5, 1.5f64.min(line.len - 1.0), bh);
                }
            });
        }
    }
    for m in &plan.among {
        if let Some(kind) = kit_style(m.band).among {
            ctx.lay(m.band, true, "among", true, |w| among_thing(w, m.x, m.z, m.floor, kind, lite));
        }
    }
}

/// packRuin: the writer's buckets packed in the dungeon's frame, each sub-mesh under its band's archive; its occluders.
fn pack_ruin(w: &Writer, ox: f64, oz: f64) -> (ModelMesh, Vec<Occluder>) {
    let bs = w.buckets();
    let mut m = ModelMesh::default();
    let mut first: Vec<(i64, usize, usize)> = Vec::new();
    let mut v = 0usize;
    for (key, g) in &bs {
        first.push((*key, m.draws.len(), v));
        let n = g.v();
        for i in 0..n {
            m.positions.push((g.p[i * 3] as f64 + ox) as f32);
            m.positions.push(g.p[i * 3 + 1]);
            m.positions.push((g.p[i * 3 + 2] as f64 + oz) as f32);
        }
        m.normals.extend_from_slice(&g.n);
        m.uvs.extend_from_slice(&g.uv);
        m.indices.extend((v..v + n).map(|i| i as u32));
        m.draws.push(SubMeshDraw {
            archive: super::super::band_archive(g.band),
            record: g.rec,
            start_index: v as u32,
            index_count: n as u32,
        });
        v += n;
    }
    let occ = w
        .pieces
        .iter()
        .map(|p| Occluder {
            b: [p.b[0] + ox, p.b[1], p.b[2] + oz, p.b[3] + ox, p.b[4], p.b[5] + oz],
            r: p.runs
                .iter()
                .map(|&(key, tri, n)| {
                    let &(_, sub, fv0) = first.iter().find(|f| f.0 == key).unwrap();
                    [sub, fv0 + tri * 3, n]
                })
                .collect(),
        })
        .collect();
    (m, occ)
}

/// sphereOf: a model's bounding sphere `[x, y, z, r]` (its box's).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn sphere_of(p: &[f32]) -> [f64; 4] {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in p.chunks_exact(3) {
        for kk in 0..3 {
            let v = c[kk] as f64;
            if v < lo[kk] {
                lo[kk] = v;
            }
            if v > hi[kk] {
                hi[kk] = v;
            }
        }
    }
    if !(lo[0] <= hi[0]) {
        return [0.0; 4];
    }
    [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
        hypot(&[hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]) / 2.0,
    ]
}

fn run_hall(hin: &HallIn, lite: bool, tally: bool) -> Ctx {
    let spec = hin.spec;
    let ashlar = if EG_BRINK_HALLS.contains(&spec.h) { k::VOUSSOIR } else { k::ASHLAR };
    let mut w = Writer::new(ashlar);
    w.band(band_of_hall(spec.h));
    let law = ruin_law(spec, &hin.niches);
    let mut ctx =
        Ctx { w, law, cap: if lite { RUIN.tris_lite } else { RUIN.tris }, was0: 0, tally: tally.then(Vec::new) };
    ctx.was0 = ctx.w.triangles();
    hall_ruin(&mut ctx, hin, lite);
    ctx
}

/// buildEgRuinParts' one hall: its ruin in the dungeon's frame.
pub fn build_ruin_part(hin: &HallIn, lite: bool) -> RuinPart {
    let spec = hin.spec;
    let ctx = run_hall(hin, lite, false);
    let (model, occluders) = pack_ruin(&ctx.w, SD_REALM_ORIGIN[0] + spec.x0, SD_REALM_ORIGIN[2]);
    let sphere = sphere_of(&model.positions);
    RuinPart { h: spec.h, x0: spec.x0, model, occluders, sphere }
}

/// egRuinBudget's one hall: its triangles, draws and tally by kind of piece.
pub fn ruin_budget(hin: &HallIn, lite: bool) -> HallBudget {
    let ctx = run_hall(hin, lite, true);
    HallBudget {
        h: hin.spec.h,
        kind: hin.spec.kind.clone(),
        tris: ctx.w.triangles(),
        draws: ctx.w.buckets().len(),
        kinds: ctx.tally.unwrap_or_default(),
    }
}
