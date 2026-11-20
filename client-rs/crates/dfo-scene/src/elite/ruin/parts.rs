//! The ruin's pieces laid into the writer (src/world/eliteGates/egRuin.js): a spire, the hanging things, the arches and piers, a column with its
//! capital or fixture or broken top, the entablature and its banner, the plinth and the band's statue, the band's things
//! among the columns, a plate's arch and a walkway's lamp.

use super::plan::{Arch, Col, ColKind};
use super::shapes::{
    at, beam, body, chain, dir_of, fbox, fbox_v, frame, gem, lathe, tube, BeamOpts, BoxV, Frame, LatheOpts, ID,
};
use super::writer::Writer;
use super::{
    atan2, clamp, cos, fixture_flame, fixture_r, form_of, fv, fxb, h01, hypot, js_round, k, kit_style, lerp, mb,
};
use super::{pow, sin, to_i32, to_u32, SpireShape, PI, SHAFT_AROUND, TAU, V3};

/// v in band `b` of the moulding, `t` of the way down it.
fn mv(b: [f64; 2], t: f64) -> f64 {
    lerp(b[0], b[1], clamp(t, 0.0, 1.0))
}

/// A spire's plan: its top centre, radius, length and its bend's bearing and reach.
#[derive(Clone, Copy, Debug)]
pub struct SpirePlan {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub len: f64,
    pub bend_a: f64,
    pub bend: f64,
}

fn shape(sides: usize, rings: usize, jitter: f64, tip: f64, step: f64, twist: f64, rec: u32) -> SpireShape {
    SpireShape { sides, rings, jitter, bend: 0.0, tip, step, twist, len: 1.0, sats: 0.0, rec }
}

struct Ring {
    cx: f64,
    cz: f64,
    y: f64,
    ring: Vec<V3>,
    outer: Vec<V3>,
}

/// ONE SPIRE in shape `sh`, hung from `foot`.
pub fn spire(w: &mut Writer, sh: &SpireShape, s: SpirePlan, foot: f64, seed: u32, j: i32, v_of: &dyn Fn(f64) -> f64) {
    let (rec, rr_n, n) = (sh.rec, sh.rings, sh.sides);
    let metric = rec != k::FOUND;
    let u = if metric {
        1f64.max(js_round((TAU * s.r) / 2.0))
    } else {
        1f64.max(js_round((TAU * s.r * 2.0) / 2f64.max(s.len * 1.4)))
    };
    let mut rings: Vec<Ring> = Vec::with_capacity(rr_n);
    for i in 0..rr_n {
        let t = i as f64 / (rr_n - 1) as f64;
        let bend = if s.bend != 0.0 && !s.bend.is_nan() { s.bend } else { sh.bend * s.len };
        let b = bend * t * t;
        let cx = s.x + cos(s.bend_a) * b;
        let cz = s.z + sin(s.bend_a) * b;
        let y = foot + 0.05 - s.len * t;
        let rr = s.r * (1.0 - (1.0 - sh.tip) * pow(t, 1.1));
        let tw = sh.twist * i as f64;
        let step =
            if i > 0 && i < rr_n - 1 { 1.0 + sh.step * (0.6 + 0.8 * h01(seed, j, 80 + i as i32, 0)) } else { 1.0 };
        let mut ring = Vec::with_capacity(n);
        for kk in 0..n {
            let a = (kk as f64 / n as f64) * TAU + j as f64 + tw;
            let r = rr * (1.0 + sh.jitter * (2.0 * h01(seed, j, i as i32, kk as i32) - 1.0));
            let dy = if i == rr_n - 1 && sh.tip < 0.5 {
                rr * 1.2 * (h01(seed, j, 50 + i as i32, kk as i32) - 0.5)
            } else {
                0.0
            };
            ring.push([cx + cos(a) * r, y + dy, cz + sin(a) * r]);
        }
        let outer = ring.iter().map(|p| [cx + (p[0] - cx) * step, p[1], cz + (p[2] - cz) * step]).collect();
        rings.push(Ring { cx, cz, y, ring, outer });
    }
    for i in 0..rr_n - 1 {
        let (a, b) = (&rings[i], &rings[i + 1]);
        let mid = [(a.cx + b.cx) / 2.0, (a.y + b.y) / 2.0, (a.cz + b.cz) / 2.0];
        let ledge = i + 1 < rr_n - 1 && sh.step > 0.0;
        for kk in 0..n {
            let k1 = (kk + 1) % n;
            let u0 = (kk as f64 / n as f64) * u;
            let u1 = ((kk as f64 + 1.0) / n as f64) * u;
            w.qa(rec, a.ring[kk], a.ring[k1], b.outer[k1], b.outer[kk], u0, v_of(a.y), u1, v_of(b.y), mid);
            if ledge {
                let vb = v_of(b.y);
                w.q4(
                    rec,
                    b.outer[kk],
                    b.outer[k1],
                    b.ring[k1],
                    b.ring[kk],
                    [u0, vb, u1, vb, u1, vb, u0, vb],
                    [0.0, -1.0, 0.0],
                );
            }
        }
    }
    let last = &rings[rr_n - 1];
    let flat = sh.tip >= 0.5;
    let tip = if flat {
        [last.cx, last.y - 0.02, last.cz]
    } else {
        [last.cx + s.r * sh.tip * 0.4, last.y - 0.6f64.max(s.r * (0.6 + 1.2 * sh.tip)), last.cz]
    };
    let hv = if metric { v_of(last.y) } else { fv::HAZE.max(v_of(last.y)) };
    let tv = if metric { v_of(tip[1]) } else { 0.98 };
    for kk in 0..n {
        let (a, b, m) = (kk as f64 / n as f64, (kk as f64 + 1.0) / n as f64, (kk as f64 + 0.5) / n as f64);
        w.t(rec, last.ring[kk], last.ring[(kk + 1) % n], tip, [a * u, hv, b * u, hv, m * u, tv], [0.0, -1.0, 0.0]);
    }
}

/// One hanging thing at (x, z) under the skirt's foot `yf` (`top` its anchor).
#[allow(clippy::too_many_arguments)]
pub fn hang_one(w: &mut Writer, kind: &str, a: f64, x: f64, z: f64, top: V3, yf: f64, rf: f64, seed: u32, i: i32) {
    let bv = |h: f64| move |y: f64| lerp(fxb::BODY[0], fxb::BODY[1], y / h);
    if kind == "chandelier" {
        let r = clamp(rf * 0.12, 1.2, 2.4);
        let drop = 4.0 + 3.0 * h01(seed, 62, i, 0);
        let hub = [x, yf - drop, z];
        for kk in 0..3 {
            let b = (kk as f64 / 3.0) * TAU;
            beam(w, k::FIXTURE, [x + cos(b) * r * 0.7, yf + 0.1, z + sin(b) * r * 0.7], hub, 0.07, 0.07, body(false));
        }
        beam(w, k::FIXTURE, [x, yf + 0.1, z], [x, hub[1] - 1.6, z], 0.12, 0.12, body(true));
        for (rr2, dy) in [(r, -0.9), (r * 0.6, -1.5)] {
            let pts: Vec<V3> = (0..12)
                .map(|kk| {
                    let t = (kk as f64 / 12.0) * TAU;
                    [x + cos(t) * rr2, hub[1] + dy, z + sin(t) * rr2]
                })
                .collect();
            for kk in 0..12 {
                beam(w, k::FIXTURE, pts[kk], pts[(kk + 1) % 12], 0.09, 0.07, body(false));
            }
            for kk in (0..12).step_by(2) {
                beam(w, k::FIXTURE, [x, hub[1], z], pts[kk], 0.05, 0.05, body(false));
                let vf = bv(0.17);
                let cup = [[0.0, 0.0], [0.05, 0.02], [0.11, 0.16], [0.09, 0.17], [0.0, 0.1]];
                let lo = LatheOpts { v_of: &vf, ..LatheOpts::default() };
                lathe(w, k::FIXTURE, &ID, pts[kk][0], pts[kk][1], pts[kk][2], &cup, 5, lo);
            }
        }
    } else if kind == "cage" {
        let end = chain(w, top, 3 + (3.0 * h01(seed, 63, i, 0)).floor() as usize, 0.4);
        let cy = end - 0.85;
        let r = 0.42;
        grille(w, &frame(x, cy - 0.75, z, 0.0, 1.0), &[[r, 0.0], [r, 1.5]], 6);
        let v1 = bv(0.34);
        let lid = [[r + 0.04, 0.0], [r + 0.04, 0.06], [0.08, 0.32], [0.0, 0.34]];
        lathe(w, k::FIXTURE, &ID, x, cy + 0.75, z, &lid, 6, LatheOpts { v_of: &v1, ..LatheOpts::default() });
        let v2 = bv(0.06);
        let floor = [[0.0, 0.0], [r + 0.04, 0.0], [r + 0.04, 0.06], [0.0, 0.06]];
        lathe(w, k::FIXTURE, &ID, x, cy - 0.81, z, &floor, 6, LatheOpts { v_of: &v2, ..LatheOpts::default() });
        beam(w, k::FIXTURE, [x, cy + 1.09, z], [x, end + 0.02, z], 0.05, 0.05, body(false));
        gem(w, k::CRYSTAL, &ID, x, cy, z, 0.24, 1.8);
    } else if kind == "shards" {
        let r = 0.5 + 0.5 * h01(seed, 64, i, 0);
        let plan = SpirePlan { x, z, r, len: 7.0 + 6.0 * h01(seed, 65, i, 0), bend_a: a, bend: 0.4 };
        spire(w, &shape(4, 3, 0.12, 0.02, 0.0, 0.4, k::CRYSTAL), plan, yf + 0.3, seed, 90 + i, &|yy| yy / 2.0);
    } else {
        let l = clamp(rf * 0.9, 3.0, 9.0);
        let b = a + PI / 2.0;
        let p0 = [x - cos(b) * l, yf - 1.5, z - sin(b) * l];
        let p1 = [x, yf - 2.4 - 1.5 * h01(seed, 66, i, 0), z];
        let p2 = [x + cos(b) * l * 0.8, yf - 0.6 - 2.5 * h01(seed, 67, i, 0), z + sin(b) * l * 0.8];
        for (p, q) in [(p0, p1), (p1, p2)] {
            beam(w, k::FIXTURE, p, q, 0.36, 0.08, body(true));
            beam(w, k::FIXTURE, [p[0], p[1] - 0.25, p[2]], [q[0], q[1] - 0.25, q[2]], 0.1, 0.42, body(false));
            beam(w, k::FIXTURE, [p[0], p[1] - 0.5, p[2]], [q[0], q[1] - 0.5, q[2]], 0.36, 0.08, body(true));
        }
        chain(w, [p2[0], p2[1] - 0.55, p2[2]], 4 + (4.0 * h01(seed, 68, i, 0)).floor() as usize, 0.45);
    }
}

/// egArchRise: how far an arch of span `w` rises from its springing.
pub fn arch_rise(style: &str, w: f64) -> f64 {
    if style == "round" {
        return w / 2.0;
    }
    if style == "squat" {
        return w / 4.0;
    }
    let r = (if style == "lancet" { 1.3 } else { 1.0 }) * w;
    (r * r - pow(r - w / 2.0, 2.0)).sqrt()
}

/// An arch's intrados at t: `[s, h, ns, nh]`.
fn arch_at(style: &str, w: f64, t: f64) -> [f64; 4] {
    let hw = w / 2.0;
    if style == "round" {
        let a = PI * (1.0 - t);
        return [cos(a) * hw, sin(a) * hw, cos(a), sin(a)];
    }
    if style == "squat" {
        let rise = w / 4.0;
        let r = (hw * hw + rise * rise) / (2.0 * rise);
        let c = rise - r;
        let a = lerp(atan2(-c, -hw), atan2(-c, hw), t);
        return [cos(a) * r, c + sin(a) * r, cos(a), sin(a)];
    }
    let r = (if style == "lancet" { 1.3 } else { 1.0 }) * w;
    let off = r - hw;
    if t <= 0.5 {
        let a = lerp(PI, libm::acos(-off / r), t * 2.0);
        return [off + cos(a) * r, sin(a) * r, cos(a), sin(a)];
    }
    let a = lerp(libm::acos(off / r), 0.0, (t - 0.5) * 2.0);
    [-off + cos(a) * r, sin(a) * r, cos(a), sin(a)]
}

/// AN ARCH of voussoirs in frame `f`; `fill` the spandrels' top, or None.
#[allow(clippy::too_many_arguments)]
pub fn arch_ring(
    w: &mut Writer,
    f: &Frame,
    style: &str,
    aw: f64,
    ys: f64,
    th: f64,
    ring: f64,
    blocks: usize,
    fill: Option<f64>,
) {
    let pts: Vec<[f64; 4]> = (0..=blocks)
        .map(|kk| {
            let [s, h, ns, nh] = arch_at(style, aw, kk as f64 / blocks as f64);
            [s, ys + h, ns, nh]
        })
        .collect();
    let p = |s: f64, y: f64, t: f64| at(f, s, y, t);
    let rv = ring / 2.0;
    let mut ua = 0.0;
    for kk in 0..blocks {
        let [as_, ah, an, anh] = pts[kk];
        let [bs, bh, bn, bnh] = pts[kk + 1];
        let ub = ua + hypot(&[bs - as_, bh - ah]) / 2.0;
        let ea = [as_ + an * ring, ah + anh * ring];
        let eb = [bs + bn * ring, bh + bnh * ring];
        for t in [-th / 2.0, th / 2.0] {
            let o = dir_of(f, 0.0, 0.0, t);
            let uv = [ua, 0.0, ub, 0.0, ub, rv, ua, rv];
            w.q4(k::VOUSSOIR, p(as_, ah, t), p(bs, bh, t), p(eb[0], eb[1], t), p(ea[0], ea[1], t), uv, o);
        }
        let si = dir_of(f, -(an + bn), -(anh + bnh), 0.0);
        let sv = (th / 4.0).min(0.5);
        let (h2, uv) = (th / 2.0, [ua, 0.0, ub, 0.0, ub, sv, ua, sv]);
        w.q4(k::VOUSSOIR, p(as_, ah, -h2), p(bs, bh, -h2), p(bs, bh, h2), p(as_, ah, h2), uv, si);
        if let Some(fill) = fill {
            for t in [-th / 2.0, th / 2.0] {
                let o = dir_of(f, 0.0, 0.0, t);
                let ash = w.ashlar;
                let uv = [
                    ea[0] / 2.0,
                    ea[1] / 2.0,
                    eb[0] / 2.0,
                    eb[1] / 2.0,
                    eb[0] / 2.0,
                    fill / 2.0,
                    ea[0] / 2.0,
                    fill / 2.0,
                ];
                w.q4(ash, p(ea[0], ea[1], t), p(eb[0], eb[1], t), p(eb[0], fill, t), p(ea[0], fill, t), uv, o);
            }
        } else {
            let ob = dir_of(f, an + bn, anh + bnh, 0.0);
            let uv = [ua, rv, ub, rv, ub, rv + th / 4.0, ua, rv + th / 4.0];
            w.q4(
                k::VOUSSOIR,
                p(ea[0], ea[1], -h2),
                p(eb[0], eb[1], -h2),
                p(eb[0], eb[1], h2),
                p(ea[0], ea[1], h2),
                uv,
                ob,
            );
        }
        ua = ub;
    }
}

/// A PIER in frame `f` from `y_top` down to about `y_foot`, its foot broken to a jagged point.
#[allow(clippy::too_many_arguments)]
pub fn pier(w: &mut Writer, f: &Frame, s0: f64, s1: f64, th: f64, y_top: f64, y_foot: f64, seed: u32, key: i32) {
    let p = |s: f64, y: f64, t: f64| at(f, s, y, t);
    let c = at(f, (s0 + s1) / 2.0, (y_top + y_foot) / 2.0, 0.0);
    let q = [[s0, -th / 2.0], [s1, -th / 2.0], [s1, th / 2.0], [s0, th / 2.0]];
    let feet: Vec<f64> = (0..4).map(|kk| y_foot + 2.5 * h01(seed, key, kk, 0)).collect();
    let ash = w.ashlar;
    for kk in 0..4 {
        let [a0, b0] = q[kk];
        let [a1, b1] = q[(kk + 1) % 4];
        let k1 = (kk + 1) % 4;
        let len = hypot(&[a1 - a0, b1 - b0]);
        let (pa, pb, pc, pd) = (p(a0, y_top, b0), p(a1, y_top, b1), p(a1, feet[k1], b1), p(a0, feet[kk], b0));
        w.qa(ash, pa, pb, pc, pd, 0.0, y_top / 2.0, len / 2.0, feet[kk].min(feet[k1]) / 2.0, c);
    }
    let tip = p((s0 + s1) / 2.0 + 0.2 * (h01(seed, key, 9, 0) - 0.5), y_foot - 2.5 - 2.0 * h01(seed, key, 8, 0), 0.1);
    for kk in 0..4 {
        let [a0, b0] = q[kk];
        let [a1, b1] = q[(kk + 1) % 4];
        let pa = p(a0, feet[kk], b0);
        let pb = p(a1, feet[(kk + 1) % 4], b1);
        let m = [(pa[0] + pb[0]) / 2.0 - c[0], -0.5, (pa[2] + pb[2]) / 2.0 - c[2]];
        w.t(k::FOUND, pa, pb, tip, [0.0, fv::DEEP[0], 0.5, fv::DEEP[0], 0.25, fv::HAZE], m);
    }
}

/// The frame standing at (x, z) whose x runs along (ux, uz).
pub fn along_frame(x: f64, y: f64, z: f64, ux: f64, uz: f64) -> Frame {
    Frame { x, y, z, c: ux, s: -uz, k: 1.0 }
}

/// A column: its torn block and plinth, its shaft, and its capital, fixture or broken top.
pub fn column(w: &mut Writer, c: &Col, lite: bool) {
    let f = form_of(c.band);
    let r = c.rad;
    let sides = f.col_sides;
    let style = kit_style(c.band);
    let wraps = SHAFT_AROUND[c.band.clamp(0, 3) as usize];
    let (base, top, floor) = (c.foot, c.top, c.floor);
    let v_of = move |yy: f64| (yy - floor) / 2.0;
    let a0 = if c.band == 3 { PI / 6.0 } else { 0.0 };
    let len = 2.5 + 2.5 * h01(to_u32(c.foot * 977.0), 3, 0, 0);
    let blk = SpirePlan { x: c.x, z: c.z, r: r * 1.9, len, bend_a: c.a, bend: 0.2 };
    let block_v = |yy: f64| lerp(fv::RUBBLE[0], fv::DEEP[1], clamp((base - yy) / 6.0, 0.0, 1.0));
    let sseed = to_u32(c.x * 131.0 + c.z * 71.0);
    spire(w, &shape(5, 3, 0.2, 0.15, 0.1, 0.0, k::FOUND), blk, base - 0.55, sseed, 7, &block_v);
    let bf = frame(c.x, base - 0.55, c.z, c.a, 1.0);
    let rb = r * 1.35;
    fbox(w, k::VOUSSOIR, &bf, -rb, 0.0, -rb, rb, 0.55, rb, "", 0.5, BoxV::Down);
    let cove = |yy: f64| mv(mb::COVE, 1.0 - yy / 0.36);
    let plinth = [[r * 1.24, 0.0], [r * 1.2, 0.2], [r, 0.36]];
    lathe(w, k::MOULDING, &ID, c.x, base, c.z, &plinth, sides, LatheOpts { a0, v_of: &cove, ..LatheOpts::default() });
    let y_top = top - if c.kind == ColKind::Whole { 0.85 } else { 0.0 };
    let rt = r * f.col_taper;
    let mid = lerp(r, rt, 0.4);
    let prof = [[r, base + 0.36], [mid, lerp(base + 0.36, y_top, 0.45)], [rt, y_top]];
    lathe(w, k::SHAFT, &ID, c.x, 0.0, c.z, &prof, sides, LatheOpts { a0, wraps, v_of: &v_of, jit: None });
    match c.kind {
        ColKind::Whole => capital(w, c, style.capital, rt, y_top, sides, a0),
        ColKind::Lamp => {
            let vt = move |yy: f64| v_of(y_top + yy);
            let cap = [[rt, 0.0], [rt * 0.98, 0.04], [0.0, 0.05]];
            lathe(w, k::SHAFT, &ID, c.x, y_top, c.z, &cap, sides, LatheOpts { a0, wraps, v_of: &vt, jit: None });
            fixture(w, c.x, c.z, c.a, c.flame.unwrap_or([c.x, y_top, c.z]), c.fk, style.fixture, y_top + 0.05, lite);
        }
        _ => break_top(w, c, rt, y_top, sides, a0, wraps, &v_of),
    }
}

/// A broken column's top: the last drum knocked askew and its break jagged.
#[allow(clippy::too_many_arguments)]
fn break_top(w: &mut Writer, c: &Col, r: f64, y: f64, sides: usize, a0: f64, wraps: f64, v_of: &dyn Fn(f64) -> f64) {
    let s = to_u32(c.x * 53.0 + c.z * 97.0);
    let h = 0.5 + 0.5 * h01(s, 1, 0, 0);
    let ox = 0.08 * (h01(s, 2, 0, 0) - 0.5);
    let oz = 0.08 * (h01(s, 3, 0, 0) - 0.5);
    let (mut ring, mut top) = (Vec::new(), Vec::new());
    for kk in 0..sides {
        let a = a0 + (kk as f64 / sides as f64) * TAU;
        let jr = 1.0 - 0.04 * h01(s, 4, kk as i32, 0);
        ring.push([c.x + ox + cos(a) * r * jr, y + 0.02, c.z + oz + sin(a) * r * jr]);
        let ty = y + h * (0.3 + 0.7 * h01(s, 5, kk as i32, 0));
        top.push([c.x + ox + cos(a) * r * jr * 0.97, ty, c.z + oz + sin(a) * r * jr * 0.97]);
    }
    let ctr = [c.x + ox, y + h * (0.4 + 0.5 * h01(s, 6, 0, 0)), c.z + oz];
    let mid = [c.x, y + h / 2.0, c.z];
    for kk in 0..sides {
        let k1 = (kk + 1) % sides;
        let u0 = (kk as f64 / sides as f64) * wraps;
        let u1 = ((kk as f64 + 1.0) / sides as f64) * wraps;
        w.qa(k::SHAFT, ring[kk], ring[k1], top[k1], top[kk], u0, v_of(y), u1, v_of(y + h), mid);
        let vh = v_of(y + h);
        w.t(k::SHAFT, top[kk], top[k1], ctr, [u0, vh, u1, vh, (u0 + u1) / 2.0, vh + 0.1], [0.0, 1.0, 0.0]);
    }
}

/// A whole column's capital over its necking at `y`.
fn capital(w: &mut Writer, c: &Col, kind: &str, r: f64, y: f64, sides: usize, a0: f64) {
    let f = frame(c.x, y, c.z, atan2(c.cx - c.x, c.cz - c.z), 1.0);
    let vm = |yy: f64| mv(mb::ORNAMENT, 1.0 - yy / 0.5);
    let ab = BoxV::Band(mb::FILLET[0], mb::BAND[1]);
    let vb = |yy: f64| mv(mb::BAND, 1.0 - yy / 0.14);
    let neck = [[r, 0.0], [r * 1.06, 0.06], [r * 1.06, 0.12], [r, 0.14]];
    lathe(w, k::MOULDING, &ID, c.x, y, c.z, &neck, sides, LatheOpts { a0, v_of: &vb, ..LatheOpts::default() });
    let lo = || LatheOpts { a0, v_of: &vm, ..LatheOpts::default() };
    let y1 = y + 0.14;
    match kind {
        "scroll" => {
            lathe(
                w,
                k::MOULDING,
                &ID,
                c.x,
                y1,
                c.z,
                &[[r, 0.0], [r * 1.3, 0.16], [r * 1.38, 0.3], [r * 1.2, 0.38]],
                sides,
                lo(),
            );
            for sx in [-1.0, 1.0] {
                let (a, b) = (at(&f, sx * r * 1.22, 0.42, -r * 1.3), at(&f, sx * r * 1.22, 0.42, r * 1.3));
                tube(w, k::MOULDING, a, b, 0.21, 0.21, 8, mb::ORNAMENT[0], Some(mb::ORNAMENT[1]));
                let (a, b) = (at(&f, sx * r * 1.22, 0.42, -r * 1.36), at(&f, sx * r * 1.22, 0.42, r * 1.36));
                tube(w, k::MOULDING, a, b, 0.09, 0.09, 6, mb::BAND[0], Some(mb::BAND[1]));
            }
            fbox_v(w, k::MOULDING, &f, -r * 1.45, 0.62, -r * 1.45, r * 1.45, 0.85, r * 1.45, ab);
        }
        "skull" => {
            lathe(
                w,
                k::MOULDING,
                &ID,
                c.x,
                y1,
                c.z,
                &[[r * 0.95, 0.0], [r * 1.25, 0.12], [r * 1.3, 0.3], [r, 0.5]],
                sides,
                lo(),
            );
            for kk in 0..4 {
                let a = atan2(c.cz - c.z, c.cx - c.x) + (kk as f64 / 4.0) * TAU;
                let sx = c.x + cos(a) * r * 1.15;
                let sz = c.z + sin(a) * r * 1.15;
                let vs = move |yy: f64| (y + yy) / 2.0;
                let skull = [[0.0, 0.0], [0.16, 0.04], [0.2, 0.2], [0.17, 0.33], [0.0, 0.38]];
                lathe(w, k::STATUE, &ID, sx, y + 0.2, sz, &skull, 6, LatheOpts { v_of: &vs, ..LatheOpts::default() });
                let jaw = frame(sx, y + 0.12, sz, PI / 2.0 - a, 1.0);
                fbox_v(w, k::STATUE, &jaw, -0.11, 0.0, 0.0, 0.11, 0.13, 0.16, BoxV::Up);
            }
            fbox_v(w, k::MOULDING, &f, -r * 1.4, 0.62, -r * 1.4, r * 1.4, 0.85, r * 1.4, ab);
        }
        "crescent" => {
            lathe(
                w,
                k::MOULDING,
                &ID,
                c.x,
                y1,
                c.z,
                &[[r, 0.0], [r * 1.4, 0.3], [r * 1.42, 0.4], [r * 1.1, 0.48]],
                sides,
                lo(),
            );
            fbox_v(w, k::MOULDING, &f, -r * 1.3, 0.48, -r * 1.3, r * 1.3, 0.62, r * 1.3, ab);
            let mut pts: Vec<[f64; 2]> = Vec::new();
            for kk in 0..=8 {
                let t = (kk as f64 / 8.0) * PI;
                pts.push([cos(t) * 0.62, 0.62 + 0.25 + sin(t) * 0.55]);
            }
            for kk in (0..=8).rev() {
                let t = (kk as f64 / 8.0) * PI;
                pts.push([cos(t) * 0.42 + 0.0, 0.62 + 0.25 + sin(t) * 0.32 + 0.12]);
            }
            let pa = |p: [f64; 2], t: f64| at(&f, p[0], p[1], t);
            for kk in 0..8 {
                let (a, b, ib, ia) = (pts[kk], pts[kk + 1], pts[16 - kk - 1], pts[16 - kk]);
                let (u0, u1, b0, b1) = (kk as f64 / 8.0, (kk as f64 + 1.0) / 8.0, mb::BAND[0], mb::BAND[1]);
                let uv = [u0, b0, u1, b0, u1, b1, u0, b1];
                for t in [-0.06, 0.06] {
                    let o = dir_of(&f, 0.0, 0.0, t);
                    w.q4(k::MOULDING, pa(a, t), pa(b, t), pa(ib, t), pa(ia, t), uv, o);
                }
                let om = dir_of(&f, (a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 - 0.87, 0.0);
                let oi = dir_of(&f, -(ia[0] + ib[0]) / 2.0, -((ia[1] + ib[1]) / 2.0 - 0.87), 0.0);
                w.q4(k::MOULDING, pa(a, -0.06), pa(b, -0.06), pa(b, 0.06), pa(a, 0.06), uv, om);
                w.q4(k::MOULDING, pa(ia, -0.06), pa(ib, -0.06), pa(ib, 0.06), pa(ia, 0.06), uv, oi);
            }
        }
        _ => {
            lathe(w, k::MOULDING, &ID, c.x, y1, c.z, &[[r, 0.0], [r * 1.3, 0.2], [r * 1.3, 0.5]], sides, lo());
            fbox_v(w, k::MOULDING, &f, -r * 1.4, 0.5, -r * 1.4, r * 1.4, 0.85, r * 1.4, ab);
            for kk in 0..6 {
                let a = a0 + (kk as f64 / 6.0) * TAU;
                let b0 = [c.x + cos(a) * r * 1.3, y + 0.7, c.z + sin(a) * r * 1.3];
                let tip = [c.x + cos(a) * (r * 1.3 + 0.7), y + 1.15, c.z + sin(a) * (r * 1.3 + 0.7)];
                beam(w, k::FIXTURE, b0, tip, 0.12, 0.12, body(true));
            }
        }
    }
}

/// THE FLAME: one of the fixture record's cells of light on a crossed quad, both faces of each.
fn flame(w: &mut Writer, x: f64, y0: f64, z: f64, kf: f64, cell: f64) {
    let [qw, qh] = fxb::QUAD;
    let fw = (qw * kf) / 2.0;
    let h = qh * kf;
    let u0 = cell / fxb::CELLS;
    let u1 = (cell + 1.0) / fxb::CELLS;
    let [v0, v1] = fxb::FLAME;
    for (ax, az) in [(1.0, 0.0), (0.0, 1.0)] {
        let a = [x - ax * fw, y0 + h, z - az * fw];
        let b = [x + ax * fw, y0 + h, z + az * fw];
        let c = [b[0], y0, b[2]];
        let d = [a[0], y0, a[2]];
        for sg in [1.0, -1.0] {
            w.q4(k::FIXTURE, a, b, c, d, [u0, v0, u1, v0, u1, v1, u0, v1], [-az * sg, 0.0, ax * sg]);
        }
    }
}

/// A GRILLE: the fixture record's bars round a cage or a basket - a lathe's both faces.
fn grille(w: &mut Writer, f: &Frame, prof: &[[f64; 2]], sides: usize) {
    let [g0, g1] = fxb::GRILLE;
    let y0 = prof[0][1];
    let y1 = prof[prof.len() - 1][1];
    let dy = if y1 - y0 == 0.0 { 1.0 } else { y1 - y0 };
    let vf = |yy: f64| lerp(g1, g0, (yy - y0) / dy);
    lathe(w, k::FIXTURE, f, 0.0, 0.0, 0.0, prof, sides, LatheOpts { v_of: &vf, wraps: 1.0, ..LatheOpts::default() });
    let rev: Vec<[f64; 2]> = prof.iter().rev().copied().collect();
    lathe(w, k::FIXTURE, f, 0.0, 0.0, 0.0, &rev, sides, LatheOpts { v_of: &vf, wraps: 1.0, ..LatheOpts::default() });
}

/// THE LAMP'S FIXTURE on a column's top `y` at its size `kf`, its light at `fl`.
#[allow(clippy::too_many_arguments)]
pub fn fixture(w: &mut Writer, cx: f64, cz: f64, ca: f64, fl: V3, kf: f64, kind: &str, y: f64, lite: bool) {
    let f = frame(cx, y, cz, 0.0, kf);
    let sides = if lite { 5 } else { 7 };
    let [b0, b1] = fxb::BODY;
    let bodyv = |h: f64| move |yy: f64| lerp(b0, b1, clamp(yy / h, 0.0, 1.0));
    let rod = |w: &mut Writer, p: V3, q: V3, rw: f64| {
        beam(w, k::FIXTURE, at(&f, p[0], p[1], p[2]), at(&f, q[0], q[1], q[2]), rw * kf, rw * kf, body(true));
    };
    let cell_seed = (to_i32(js_round(cx * 31.0)) ^ to_i32(js_round(cz * 17.0))) as u32;
    let cell = (h01(cell_seed, 67, 0, 0) * fxb::CELLS).floor();
    let qh = fxb::QUAD[1] * kf;
    match kind {
        "tripod" => {
            for j in 0..3 {
                let a = (j as f64 / 3.0) * TAU + ca;
                rod(w, [cos(a) * 0.36, 0.0, sin(a) * 0.36], [cos(a) * 0.16, 0.55, sin(a) * 0.16], 0.06);
            }
            let vb = bodyv(0.34);
            let bowl = [[0.0, 0.0], [0.38, 0.12], [0.5, 0.34], [0.42, 0.34], [0.0, 0.18]];
            lathe(w, k::FIXTURE, &f, 0.0, 0.5, 0.0, &bowl, sides + 1, LatheOpts { v_of: &vb, ..LatheOpts::default() });
        }
        "lantern" => {
            let ox = (fl[0] - cx) / kf;
            let oz = (fl[2] - cz) / kf;
            let arm = fixture_flame("lantern") + 0.9;
            rod(w, [-ox * 0.08, 0.0, -oz * 0.08], [-ox * 0.08, arm + 0.1, -oz * 0.08], 0.12);
            rod(w, [-ox * 0.08, arm, -oz * 0.08], [ox, arm, oz], 0.1);
            rod(w, [-ox * 0.08, arm - 0.55, -oz * 0.08], [ox * 0.55, arm, oz * 0.55], 0.06);
            chain(w, at(&f, ox, arm - 0.05, oz), 1, 0.3 * kf);
            let cg = frame(fl[0], fl[1] - 0.55 * kf, fl[2], 0.0, kf);
            grille(w, &cg, &[[0.3, 0.0], [0.3, 1.1]], 6);
            let v1 = bodyv(0.22);
            let lid = [[0.34, 0.0], [0.34, 0.05], [0.06, 0.2], [0.0, 0.22]];
            lathe(w, k::FIXTURE, &cg, 0.0, 1.1, 0.0, &lid, 6, LatheOpts { v_of: &v1, ..LatheOpts::default() });
            let v2 = bodyv(0.06);
            let floor = [[0.0, 0.0], [0.34, 0.0], [0.34, 0.06], [0.0, 0.06]];
            lathe(w, k::FIXTURE, &cg, 0.0, -0.06, 0.0, &floor, 6, LatheOpts { v_of: &v2, ..LatheOpts::default() });
        }
        "moonlamp" => {
            let vb = bodyv(1.44);
            let post = [[0.14, 0.0], [0.07, 0.1], [0.05, 1.3], [0.12, 1.36], [0.2, 1.42], [0.16, 1.44]];
            lathe(w, k::FIXTURE, &f, 0.0, 0.0, 0.0, &post, sides, LatheOpts { v_of: &vb, ..LatheOpts::default() });
        }
        _ => {
            let vb = bodyv(0.95);
            let spike = [[0.16, 0.0], [0.08, 0.2], [0.05, 0.8], [0.04, 0.95]];
            lathe(
                w,
                k::FIXTURE,
                &f,
                0.0,
                0.0,
                0.0,
                &spike,
                4,
                LatheOpts { v_of: &vb, a0: PI / 4.0, ..LatheOpts::default() },
            );
            grille(w, &f, &[[0.12, 0.82], [0.3, 1.04], [0.46, 1.3]], 8);
        }
    }
    flame(w, fl[0], fl[1] - qh / 2.0, fl[2], kf, cell);
}

/// The architrave's foot line an entablature answers (the banners hang from it).
pub struct Line {
    pub a: V3,
    pub b: V3,
    pub y: f64,
    pub ux: f64,
    pub uz: f64,
    pub len: f64,
}

/// AN ENTABLATURE from whole column `c` toward `n` at the capitals' top, `share` of the way.
pub fn entablature(w: &mut Writer, c: &Col, n: &Col, share: f64, seed: u32) -> Line {
    let y = c.top;
    let (dx, dz) = (n.x - c.x, n.z - c.z);
    let l = hypot(&[dx, dz]);
    let (ux, uz) = (dx / l, dz / l);
    let len = l * share;
    let f = frame(c.x, y, c.z, atan2(ux, uz), 1.0);
    let wd = c.rad * 1.25;
    let broken = share < 0.99;
    let jag = |kk: u32| if broken { 0.35 * h01(seed, 81, kk as i32, 0) } else { 0.0 };
    let parts: [(u32, f64, f64, f64, f64, BoxV); 3] = [
        (k::VOUSSOIR, 0.0, 0.45, wd * 0.92, 0.5, BoxV::Down),
        (k::RELIEF, 0.45, 1.05, wd * 0.86, 1.0 / 0.6, BoxV::Band(0.0, 1.0)),
        (k::MOULDING, 1.05, 1.35, wd * 1.06, 0.5, BoxV::Band(mb::ORNAMENT[0], mb::ORNAMENT[1])),
    ];
    for (rec, y0, y1, hw, u_s, v) in parts {
        let z1 = len - jag(rec);
        let z0 = -c.rad * 0.6;
        fbox(w, rec, &f, -hw, y0, z0, hw, y1, z1, "bottom", u_s, v);
        let (pa, pb, pc, pd) = (at(&f, -hw, y0, z0), at(&f, hw, y0, z0), at(&f, hw, y0, z1), at(&f, -hw, y0, z1));
        w.qa(k::COFFER, pa, pb, pc, pd, 0.0, 0.0, hw, (z1 - z0) / 2.0, at(&f, 0.0, y0 + 1.0, z0));
    }
    Line { a: at(&f, 0.0, 0.0, (len * 0.2).min(0.6)), b: at(&f, 0.0, 0.0, len - 0.6), y, ux, uz, len }
}

/// A BANNER hanging still from an entablature.
pub fn banner(w: &mut Writer, line: &Line, t: f64, bw: f64, h: f64) {
    let cx = lerp(line.a[0], line.b[0], t);
    let cz = lerp(line.a[2], line.b[2], t);
    let y = line.y - 0.02;
    let (ux, uz) = (line.ux, line.uz);
    let a = [cx - (ux * bw) / 2.0, y, cz - (uz * bw) / 2.0];
    let b = [cx + (ux * bw) / 2.0, y, cz + (uz * bw) / 2.0];
    let c = [b[0], y - h, b[2]];
    let d = [a[0], y - h, a[2]];
    let (nx, nz) = (-uz, ux);
    let uv = [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    w.q4(k::BANNER, a, b, c, d, uv, [nx, 0.0, nz]);
    w.q4(k::BANNER, a, b, c, d, uv, [-nx, 0.0, -nz]);
    let (ra, rb) = ([a[0] - ux * 0.12, y - 0.04, a[2] - uz * 0.12], [b[0] + ux * 0.12, y - 0.04, b[2] + uz * 0.12]);
    beam(w, k::FIXTURE, ra, rb, 0.06, 0.06, body(true));
}

/// A broken plinth from `foot` to `top` at (x, z), turned `yaw`.
pub fn plinth(w: &mut Writer, x: f64, z: f64, yaw: f64, foot: f64, top: f64, seed: u32) {
    let f = frame(x, 0.0, z, yaw, 1.0);
    let s = 0.85;
    fbox_v(w, k::STATUE, &f, -s, top - 0.18, -s, s, top, s * 0.55 - 0.2 * h01(seed, 3, 0, 0), BoxV::Up);
    fbox(w, k::VOUSSOIR, &f, -s * 0.9, foot, -s * 0.9, s * 0.9, top - 0.18, s * 0.9, "bottom", 0.5, BoxV::Down);
    let plan = SpirePlan { x, z, r: 1.25, len: 4.0 + 3.0 * h01(seed, 4, 0, 0), bend_a: yaw, bend: 0.0 };
    spire(w, &shape(4, 3, 0.15, 0.2, 0.0, 0.3, k::FOUND), plan, foot, seed, 3, &|_| fv::DEEP[0]);
}

/// A figure's lathe tilted (the mourner's hood, the raven's body): eight sides, its points by `p(r, y, a)`.
fn tilted(w: &mut Writer, prof: &[[f64; 2]], c: V3, p: &dyn Fn(f64, f64, f64) -> V3) {
    for kk in 0..8 {
        let a0 = (kk as f64 / 8.0) * TAU;
        let a1 = ((kk as f64 + 1.0) / 8.0) * TAU;
        for j in 0..prof.len() - 1 {
            let pa = p(prof[j][0], prof[j][1], a0);
            let pb = p(prof[j][0], prof[j][1], a1);
            let pc = p(prof[j + 1][0], prof[j + 1][1], a1);
            let pd = p(prof[j + 1][0], prof[j + 1][1], a0);
            if prof[j][0] <= 0.0 {
                let o = [(pc[0] + pd[0]) / 2.0 - c[0], (pc[1] + pd[1]) / 2.0 - c[1], (pc[2] + pd[2]) / 2.0 - c[2]];
                w.t(k::STATUE, pa, pc, pd, [0.0, 0.0, 0.3, 0.3, 0.0, 0.3], o);
            } else if prof[j + 1][0] <= 0.0 {
                let o = [(pa[0] + pb[0]) / 2.0 - c[0], (pa[1] + pb[1]) / 2.0 - c[1], (pa[2] + pb[2]) / 2.0 - c[2]];
                w.t(k::STATUE, pa, pb, pc, [0.0, 0.0, 0.3, 0.0, 0.15, 0.3], o);
            } else {
                w.qa(k::STATUE, pa, pb, pc, pd, 0.0, 0.0, 0.3, 0.3, c);
            }
        }
    }
}

/// The band's figure standing in frame `f` (its feet at the origin, facing +z).
#[allow(clippy::approx_constant)]
pub fn statue(w: &mut Writer, f: &Frame, kind: &str) {
    let s = k::STATUE;
    let (fy, fk) = (f.y, f.k);
    let v = move |yy: f64| (fy + yy * fk) / 2.0;
    let p = |x: f64, y: f64, z: f64| at(f, x, y, z);
    let limb = |w: &mut Writer, a: V3, b: V3, lw: f64, lh: f64| {
        beam(w, s, p(a[0], a[1], a[2]), p(b[0], b[1], b[2]), lw * fk, lh * fk, BeamOpts::default());
    };
    let lv = || LatheOpts { v_of: &v, ..LatheOpts::default() };
    let lva = |a0: f64| LatheOpts { v_of: &v, a0, ..LatheOpts::default() };
    match kind {
        "battlemage" => {
            let robe = [
                [0.0, 0.0],
                [0.64, 0.0],
                [0.68, 0.32],
                [0.6, 0.9],
                [0.5, 1.6],
                [0.42, 2.05],
                [0.5, 2.28],
                [0.47, 2.42],
                [0.28, 2.56],
                [0.0, 2.58],
            ];
            lathe(w, s, f, 0.0, 0.0, 0.0, &robe, 10, lv());
            let head = [[0.0, 2.52], [0.2, 2.56], [0.26, 2.74], [0.25, 2.92], [0.16, 3.08], [0.0, 3.14]];
            lathe(w, s, f, 0.0, 0.0, 0.02, &head, 8, lv());
            let hood = [[0.0, 2.5], [0.3, 2.56], [0.33, 2.8], [0.27, 3.04], [0.12, 3.2], [0.0, 3.22]];
            lathe(w, s, f, 0.0, 0.0, -0.06, &hood, 8, lva(PI / 8.0));
            limb(w, [0.44, 2.3, 0.0], [0.6, 2.76, 0.1], 0.24, 0.24);
            limb(w, [0.6, 2.76, 0.1], [0.66, 3.28, 0.2], 0.2, 0.2);
            limb(w, [0.68, 0.9, 0.22], [0.7, 4.15, 0.22], 0.09, 0.09);
            gem(w, s, f, 0.7, 4.32, 0.22, 0.18, 1.5);
            limb(w, [-0.44, 2.3, 0.0], [-0.54, 1.8, 0.16], 0.24, 0.24);
            limb(w, [-0.54, 1.8, 0.16], [-0.3, 1.62, 0.4], 0.2, 0.2);
            fbox_v(w, s, f, -0.42, 1.52, 0.36, -0.12, 1.92, 0.5, BoxV::Up);
        }
        "mourner" => {
            let robe =
                [[0.0, 0.0], [0.72, 0.0], [0.74, 0.3], [0.6, 1.1], [0.5, 1.8], [0.47, 2.15], [0.3, 2.34], [0.0, 2.36]];
            lathe(w, s, f, 0.0, 0.0, 0.0, &robe, 10, lv());
            let g = frame(f.x, f.y, f.z, atan2(f.s, f.c), f.k);
            let tilt: f64 = 0.35;
            let hood = [[0.0, 0.0], [0.3, 0.04], [0.35, 0.3], [0.29, 0.55], [0.12, 0.72], [0.0, 0.75]];
            let base = [0.0, 2.2, 0.06];
            let c = at(&g, base[0], base[1] + 0.35, base[2] + 0.1);
            let pq = |r: f64, y: f64, a: f64| {
                let (lx, lz0) = (cos(a) * r, sin(a) * r);
                at(
                    &g,
                    base[0] + lx,
                    base[1] + y * cos(tilt) - lz0 * sin(tilt),
                    base[2] + lz0 * cos(tilt) + y * sin(tilt),
                )
            };
            tilted(w, &hood, c, &pq);
            limb(w, [0.42, 2.1, 0.04], [0.1, 1.55, 0.42], 0.26, 0.26);
            limb(w, [-0.42, 2.1, 0.04], [-0.1, 1.55, 0.42], 0.26, 0.26);
            fbox_v(w, s, f, -0.16, 1.42, 0.38, 0.16, 1.66, 0.58, BoxV::Up);
            fbox_v(w, s, f, -0.5, 0.0, -0.95, 0.5, 0.22, -0.4, BoxV::Up);
        }
        "raven" => {
            limb(w, [0.16, 0.0, 0.1], [0.16, 0.55, 0.05], 0.09, 0.09);
            limb(w, [-0.16, 0.0, 0.1], [-0.16, 0.55, 0.05], 0.09, 0.09);
            let tilt: f64 = 0.62;
            let bodyp = [[0.0, 0.0], [0.26, 0.12], [0.44, 0.45], [0.46, 0.82], [0.38, 1.15], [0.24, 1.4], [0.0, 1.5]];
            let pb = |r: f64, y: f64, a: f64| {
                let (lx, lz) = (cos(a) * r, sin(a) * r * 1.1);
                at(f, lx, 0.5 + y * cos(tilt) - lz * sin(tilt), -0.2 + lz * cos(tilt) + y * sin(tilt))
            };
            let bc = at(f, 0.0, 1.05, 0.2);
            tilted(w, &bodyp, bc, &pb);
            let head = [[0.0, 1.55], [0.2, 1.6], [0.26, 1.78], [0.2, 1.96], [0.0, 2.02]];
            lathe(w, s, f, 0.0, 0.0, 0.62, &head, 7, lv());
            limb(w, [0.0, 1.8, 0.82], [0.0, 1.66, 1.32], 0.14, 0.12);
            for sx in [-1.0, 1.0] {
                let a = p(sx * 0.42, 1.45, 0.25);
                let b = p(sx * 0.36, 0.55, -0.85);
                let c = p(sx * 0.48, 0.85, 0.2);
                let o = dir_of(f, sx, 0.0, 0.0);
                w.t(s, a, b, c, [0.0, 0.0, 0.6, 0.6, 0.1, 0.4], o);
                w.t(s, a, b, c, [0.0, 0.0, 0.6, 0.6, 0.1, 0.4], [-o[0], -o[1], -o[2]]);
            }
            fbox_v(w, s, f, -0.22, 0.32, -1.25, 0.22, 0.4, -0.45, BoxV::Up);
        }
        _ => {
            fbox_v(w, s, f, -0.4, 0.0, -0.18, -0.08, 1.3, 0.18, BoxV::Up);
            fbox_v(w, s, f, 0.08, 0.0, -0.18, 0.4, 1.3, 0.18, BoxV::Up);
            lathe(w, s, f, 0.0, 1.15, 0.0, &[[0.5, 0.0], [0.56, 0.4], [0.46, 0.5]], 6, lv());
            let chest = [[0.42, 0.0], [0.5, 0.5], [0.58, 0.9], [0.5, 1.02], [0.2, 1.08]];
            lathe(w, s, f, 0.0, 1.6, 0.0, &chest, 6, lva(PI / 6.0));
            for sx in [-1.0, 1.0] {
                let q = p(sx * 0.62, 2.48, 0.0);
                let pauldron = [[0.3, -0.12], [0.34, 0.06], [0.22, 0.22], [0.0, 0.26]];
                lathe(w, s, &frame(q[0], q[1], q[2], atan2(f.s, f.c), f.k), 0.0, 0.0, 0.0, &pauldron, 6, lv());
                limb(w, [sx * 0.62, 2.35, 0.05], [sx * 0.42, 1.95, 0.4], 0.24, 0.24);
                limb(w, [sx * 0.42, 1.95, 0.4], [sx * 0.1, 2.06, 0.62], 0.2, 0.2);
                limb(w, [sx * 0.14, 3.0, 0.02], [sx * 0.34, 3.36, -0.12], 0.1, 0.1);
                limb(w, [sx * 0.34, 3.36, -0.12], [sx * 0.24, 3.66, -0.4], 0.06, 0.06);
            }
            fbox_v(w, s, f, -0.17, 2.68, -0.18, 0.17, 3.08, 0.18, BoxV::Up);
            limb(w, [0.0, 0.02, 0.62], [0.0, 1.8, 0.62], 0.22, 0.06);
            limb(w, [-0.42, 1.82, 0.62], [0.42, 1.82, 0.62], 0.1, 0.1);
            limb(w, [0.0, 1.82, 0.62], [0.0, 2.22, 0.62], 0.07, 0.07);
            gem(w, s, f, 0.0, 2.3, 0.62, 0.08, 1.2);
        }
    }
}

/// THE PLACE'S THINGS: the band's among the columns.
pub fn among_thing(w: &mut Writer, mx: f64, mz: f64, floor: f64, kind: &str, lite: bool) {
    let s = (to_i32(js_round(mx * 37.0)) ^ to_i32(js_round(mz * 59.0))) as u32;
    let y = floor;
    match kind {
        "obelisk" => {
            let mut yy = y - 5.0 - 3.0 * h01(s, 1, 0, 0);
            let mut rr = 1.1 + 0.3 * h01(s, 2, 0, 0);
            let n = 5 + (3.0 * h01(s, 3, 0, 0)).floor() as usize;
            let y0 = yy;
            let plan = SpirePlan { x: mx, z: mz, r: rr * 1.1, len: 6.0, bend_a: 0.0, bend: 0.0 };
            let vf = |q: f64| lerp(fv::RUBBLE[1], fv::DEEP[1], clamp((y0 - q) / 6.0, 0.0, 1.0));
            spire(w, &shape(5, 3, 0.2, 0.15, 0.0, 0.2, k::FOUND), plan, yy, s, 1, &vf);
            for i in 0..n {
                let ii = i as i32;
                let hh = 0.9 + 0.9 * h01(s, 4, ii, 0);
                let ox = 0.15 * (h01(s, 5, ii, 0) - 0.5);
                let oz = 0.15 * (h01(s, 6, ii, 0) - 0.5);
                let yaw = h01(s, 7, ii, 0) * TAU;
                let poly: Vec<[f64; 2]> = (0..5)
                    .map(|kk| {
                        let a = yaw + (kk as f64 / 5.0) * TAU;
                        let r = rr * (0.8 + 0.3 * h01(s, 8 + ii, kk, 0));
                        [mx + ox + cos(a) * r, mz + oz + sin(a) * r]
                    })
                    .collect();
                let c = [mx + ox, yy + hh / 2.0, mz + oz];
                for kk in 0..5 {
                    let [a0, b0] = poly[kk];
                    let [a1, b1] = poly[(kk + 1) % 5];
                    let (pa, pb, pc, pd) = ([a0, yy + hh, b0], [a1, yy + hh, b1], [a1, yy, b1], [a0, yy, b0]);
                    w.qa(
                        k::STATUE,
                        pa,
                        pb,
                        pc,
                        pd,
                        0.0,
                        (yy + hh) / 2.0,
                        hypot(&[a1 - a0, b1 - b0]) / 2.0,
                        yy / 2.0,
                        c,
                    );
                }
                for kk in 1..4 {
                    let uv = [0.0, 0.0, 0.5, 0.0, 0.5, 0.5];
                    let pt = |j: usize, h: f64| [poly[j][0], h, poly[j][1]];
                    w.t(k::STATUE, pt(0, yy + hh), pt(kk, yy + hh), pt(kk + 1, yy + hh), uv, [0.0, 1.0, 0.0]);
                    w.t(k::STATUE, pt(0, yy), pt(kk, yy), pt(kk + 1, yy), uv, [0.0, -1.0, 0.0]);
                }
                yy += hh;
                rr *= 0.86;
            }
        }
        "thorns" => {
            let root = [mx, y - 9.0 - 5.0 * h01(s, 1, 0, 0), mz];
            let n = if lite { 4 } else { 7 };
            for i in 0..n {
                let a = h01(s, 2, i, 0) * TAU;
                let lean = 0.25 + 0.4 * h01(s, 3, i, 0);
                let len = 9.0 + 7.0 * h01(s, 4, i, 0);
                let kink = 0.45 + 0.2 * h01(s, 5, i, 0);
                let mid =
                    [root[0] + cos(a) * lean * len * kink, root[1] + len * kink, root[2] + sin(a) * lean * len * kink];
                let tip = [
                    mid[0] + cos(a + 0.5) * lean * 1.4 * len * (1.0 - kink),
                    root[1] + len,
                    mid[2] + sin(a + 0.5) * lean * 1.4 * len * (1.0 - kink),
                ];
                let r = 0.35 + 0.25 * h01(s, 6, i, 0);
                thorn(w, root, mid, tip, r);
            }
        }
        "pylon" => {
            let foot = y - 12.0 - 6.0 * h01(s, 1, 0, 0);
            let top = y + 5.0 + 3.0 * h01(s, 2, 0, 0);
            let yaw = h01(s, 3, 0, 0) * TAU;
            let f = frame(mx, 0.0, mz, yaw, 1.0);
            let legs = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
            for [i, j] in legs {
                let (a, b) = (at(&f, i * 0.9, foot, j * 0.9), at(&f, i * 0.35, top, j * 0.35));
                beam(w, k::FIXTURE, a, b, 0.18, 0.18, body(true));
            }
            let mut yy = y - 2.0;
            while yy < top - 1.0 {
                let t = (yy - foot) / (top - foot);
                let lw = lerp(0.9, 0.35, t);
                for kk in 0..4 {
                    let [i0, j0] = legs[kk];
                    let [i1, j1] = legs[(kk + 1) % 4];
                    let (a, b) = (at(&f, i0 * lw, yy, j0 * lw), at(&f, i1 * lw, yy, j1 * lw));
                    beam(w, k::FIXTURE, a, b, 0.1, 0.1, body(false));
                }
                yy += 2.6;
            }
            beam(w, k::FIXTURE, at(&f, 0.0, top, -0.4), at(&f, 0.0, top, 2.2), 0.22, 0.26, body(true));
            if !lite {
                chain(w, at(&f, 0.0, top - 0.15, 2.0), 6 + (5.0 * h01(s, 4, 0, 0)).floor() as usize, 0.48);
            }
        }
        _ => {}
    }
}

/// A thorn: two four-sided spans from its root to its kink and on to its point.
fn thorn(w: &mut Writer, root: V3, mid: V3, tip: V3, r: f64) {
    let ring = |p: V3, r: f64, q: V3, kk: f64| -> [V3; 4] {
        let (dx, dz) = (q[0] - p[0], q[2] - p[2]);
        let l = hypot(&[dx, dz]);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        let (sx, sz) = (-dz / l, dx / l);
        [
            [p[0] + sx * r, p[1], p[2] + sz * r],
            [p[0], p[1] + r * 0.2, p[2]],
            [p[0] - sx * r, p[1], p[2] - sz * r],
            [p[0], p[1] - r * 0.2 - kk, p[2]],
        ]
    };
    let a = ring(root, r, mid, 0.0);
    let b = ring(mid, r * 0.55, tip, 0.05);
    for kk in 0..4 {
        let k1 = (kk + 1) % 4;
        let (u0, u1) = (kk as f64 / 4.0, (kk as f64 + 1.0) / 4.0);
        let c0 = [(root[0] + mid[0]) / 2.0, (root[1] + mid[1]) / 2.0, (root[2] + mid[2]) / 2.0];
        w.qa(k::CRYSTAL, a[kk], a[k1], b[k1], b[kk], u0, root[1] / 2.0, u1, mid[1] / 2.0, c0);
        let c1 = [(mid[0] * 2.0 + tip[0]) / 3.0, (mid[1] * 2.0 + tip[1]) / 3.0, (mid[2] * 2.0 + tip[2]) / 3.0];
        let m = [
            (b[kk][0] + b[k1][0] + tip[0]) / 3.0 - c1[0],
            (b[kk][1] + b[k1][1] + tip[1]) / 3.0 - c1[1],
            (b[kk][2] + b[k1][2] + tip[2]) / 3.0 - c1[2],
        ];
        let uv = [u0, mid[1] / 2.0, u1, mid[1] / 2.0, (kk as f64 + 0.5) / 4.0, tip[1] / 2.0];
        w.t(k::CRYSTAL, b[kk], b[k1], tip, uv, m);
    }
}

/// A plate's freestanding arch.
pub fn plate_arch(w: &mut Writer, q: &Arch, seed: u32) {
    let style = kit_style(q.band).arch;
    let g = along_frame(q.x, 0.0, q.z, 0.0, 1.0);
    let (pw, th) = (0.7, 0.9);
    let top = q.h + 0.6;
    let ys = q.h - arch_rise(style, q.w);
    arch_ring(w, &g, style, q.w, ys, th, 0.5, if style == "squat" { 7 } else { 11 }, Some(top));
    for sg in [-1.0, 1.0] {
        let (s0, s1) = if sg > 0.0 { (q.w / 2.0, q.w / 2.0 + pw) } else { (-q.w / 2.0 - pw, -q.w / 2.0) };
        pier(w, &g, s0, s1, th + 0.12, top, q.foot, seed, 900 + i32::from(sg > 0.0));
    }
    let h = 0.5 + 0.6 * h01(seed, 91, 0, 0);
    let (hx, ht) = (q.w / 2.0 + pw, th / 2.0);
    fbox(w, k::MOULDING, &g, -hx - 0.1, top - 0.12, -ht - 0.12, hx + 0.1, top, ht + 0.12, "", 0.5, BoxV::Down);
    let ash = w.ashlar;
    let x1 = q.w / 2.0 + pw * (0.2 + 0.8 * h01(seed, 92, 0, 0)) - q.w * 0.3 * h01(seed, 93, 0, 0);
    fbox(w, ash, &g, -hx, top, -ht - 0.06, x1, top + h, ht + 0.06, "", 0.5, BoxV::Down);
}

/// A walkway's lamp on the band's fixture, carried on a bracket from a post out of the void beside the walk.
pub fn walk_lamp(w: &mut Writer, x: f64, z: f64, s: f64, band: i32, lite: bool, seed: u32) {
    let kind = kit_style(band).fixture;
    let kf = 0.8f64.min(0.26 / fixture_r(kind));
    let ly = super::EG_LAMP_H;
    let px = x + s * 0.8;
    let foot = h01(seed, 34, 0, 0);
    let vd = |yy: f64| -yy / 2.0;
    let lo = || LatheOpts { v_of: &vd, ..LatheOpts::default() };
    if kind == "lantern" {
        let base = ly - fixture_flame("lantern") * kf;
        let post = [[0.0, -10.0 - 3.0 * foot], [0.2, -9.5 - 3.0 * foot], [0.15, base - 0.05], [0.0, base]];
        lathe(w, k::SHAFT, &ID, px, 0.0, z, &post, 6, lo());
        fixture(w, px, z, 0.0, [x, ly, z], kf, kind, base, lite);
        return;
    }
    let base = ly - fixture_flame(kind) * kf;
    let post =
        [[0.0, -10.0 - 3.0 * foot], [0.2, -9.5 - 3.0 * foot], [0.15, base - 0.1], [0.18, base - 0.02], [0.0, base]];
    lathe(w, k::SHAFT, &ID, px, 0.0, z, &post, 6, lo());
    beam(w, k::FIXTURE, [px, base - 0.06, z], [x, base - 0.06, z], 0.1, 0.1, body(true));
    beam(w, k::FIXTURE, [px, base - 0.75, z], [lerp(px, x, 0.7), base - 0.08, z], 0.06, 0.06, body(true));
    fixture(w, x, z, 0.0, [x, ly, z], kf, kind, base, lite);
}
