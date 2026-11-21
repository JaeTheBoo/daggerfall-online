//! THE SHAPES (src/world/eliteGates/egRuin.js, hall frame): a frame places a figure (its foot, its yaw, its scale); the lathe, the beam, the
//! tube, the box, the gem, the chain and the cornice, each into the writer.

use super::writer::Writer;
use super::{chb, k, mb, CORNICE};
use super::{cos, hypot, js_round, lerp, sin, Profile, TAU, V3};

/// A frame: origin (x, y, z), turned `yaw` (its +z toward (sin yaw, cos yaw)), scaled `k`.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub c: f64,
    pub s: f64,
    pub k: f64,
}

pub fn frame(x: f64, y: f64, z: f64, yaw: f64, k: f64) -> Frame {
    Frame { x, y, z, c: cos(yaw), s: sin(yaw), k }
}

pub const ID: Frame = Frame { x: 0.0, y: 0.0, z: 0.0, c: 1.0, s: 0.0, k: 1.0 };

/// A point of frame `f`'s, in the hall's.
pub fn at(f: &Frame, x: f64, y: f64, z: f64) -> V3 {
    [f.x + (x * f.c + z * f.s) * f.k, f.y + y * f.k, f.z + (-x * f.s + z * f.c) * f.k]
}

/// A direction of frame `f`'s, in the hall's.
pub fn dir_of(f: &Frame, x: f64, y: f64, z: f64) -> V3 {
    [x * f.c + z * f.s, y, -x * f.s + z * f.c]
}

/// The lathe's options: its first bearing, the record's wraps round it (0 its default), a height's v, a corner's jitter.
pub struct LatheOpts<'a> {
    pub a0: f64,
    pub wraps: f64,
    pub v_of: &'a dyn Fn(f64) -> f64,
    pub jit: Option<&'a dyn Fn(usize, usize) -> f64>,
}

pub fn v_down(y: f64) -> f64 {
    -y / 2.0
}

impl Default for LatheOpts<'_> {
    fn default() -> Self {
        LatheOpts { a0: 0.0, wraps: 0.0, v_of: &v_down, jit: None }
    }
}

/// LATHE: profile `[[r, y], ...]` turned about frame `f`'s upright through (cx, cy, cz) in `sides` steps.
#[allow(clippy::too_many_arguments)]
pub fn lathe(
    w: &mut Writer,
    rec: u32,
    f: &Frame,
    cx: f64,
    cy: f64,
    cz: f64,
    prof: &[[f64; 2]],
    sides: usize,
    o: LatheOpts,
) {
    let mut rmax: f64 = 0.0;
    for p in prof {
        if p[0] > rmax {
            rmax = p[0];
        }
    }
    let u = if o.wraps != 0.0 { o.wraps } else { 1f64.max(js_round((TAU * rmax * f.k) / 2.0)) };
    let n = prof.len();
    let vs: Vec<f64> = prof.iter().map(|p| (o.v_of)(p[1])).collect();
    let mut grid = Vec::with_capacity((sides + 1) * n);
    for kk in 0..=sides {
        let a = o.a0 + (kk as f64 / sides as f64) * TAU;
        let (ca, sa) = (cos(a), sin(a));
        for (j, p) in prof.iter().enumerate() {
            let r = p[0] * o.jit.map_or(1.0, |jf| jf(kk % sides, j));
            grid.push(at(f, cx + ca * r, cy + p[1], cz + sa * r));
        }
    }
    for kk in 0..sides {
        let am = o.a0 + ((kk as f64 + 0.5) / sides as f64) * TAU;
        let (ca, sa) = (cos(am), sin(am));
        let u0 = (kk as f64 / sides as f64) * u;
        let u1 = ((kk as f64 + 1.0) / sides as f64) * u;
        for j in 0..n.saturating_sub(1) {
            let (r0, y0, r1, y1) = (prof[j][0], prof[j][1], prof[j + 1][0], prof[j + 1][1]);
            if r0 <= 0.0 && r1 <= 0.0 {
                continue;
            }
            let ox = (y1 - y0) * ca;
            let oy = -(r1 - r0);
            let oz = (y1 - y0) * sa;
            let wx = ox * f.c + oz * f.s;
            let wz = -ox * f.s + oz * f.c;
            let (v0, v1) = (vs[j], vs[j + 1]);
            let a = grid[kk * n + j];
            let b = grid[(kk + 1) * n + j];
            let c = grid[(kk + 1) * n + j + 1];
            let d = grid[kk * n + j + 1];
            if r0 <= 0.0 {
                w.t(rec, a, c, d, [(u0 + u1) / 2.0, v0, u1, v1, u0, v1], [wx, oy, wz]);
            } else if r1 <= 0.0 {
                w.t(rec, a, b, c, [u0, v0, u1, v0, (u0 + u1) / 2.0, v1], [wx, oy, wz]);
            } else {
                w.q4(rec, a, b, c, d, [u0, v0, u1, v0, u1, v1, u0, v1], [wx, oy, wz]);
            }
        }
    }
}

/// The beam's options.
#[derive(Clone, Copy)]
pub struct BeamOpts {
    pub caps: bool,
    pub up: Option<V3>,
    pub u_s: f64,
    pub v0: f64,
    pub v1: f64,
}

impl Default for BeamOpts {
    fn default() -> Self {
        BeamOpts { caps: true, up: None, u_s: 0.5, v0: 0.0, v1: 0.0 }
    }
}

/// A beam worn in the fixture's body band (the iron's).
pub fn body(caps: bool) -> BeamOpts {
    BeamOpts { caps, v0: super::fxb::BODY[0], v1: super::fxb::BODY[1], ..BeamOpts::default() }
}

/// A BEAM: a box `bw` across and `bh` deep from point a to point b.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn beam(w: &mut Writer, rec: u32, a: V3, b: V3, bw: f64, bh: f64, o: BeamOpts) {
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let len = hypot(&[dx, dy, dz]);
    if !(len > 1e-6) {
        return;
    }
    let d = [dx / len, dy / len, dz / len];
    let u = o.up.unwrap_or(if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
    let mut sx = d[1] * u[2] - d[2] * u[1];
    let mut sy = d[2] * u[0] - d[0] * u[2];
    let mut sz = d[0] * u[1] - d[1] * u[0];
    let sl = hypot(&[sx, sy, sz]);
    let sl = if sl == 0.0 || sl.is_nan() { 1.0 } else { sl };
    sx /= sl;
    sy /= sl;
    sz /= sl;
    let ux = sy * d[2] - sz * d[1];
    let uy = sz * d[0] - sx * d[2];
    let uz = sx * d[1] - sy * d[0];
    let cc = |p: V3, i: f64, j: f64| -> V3 {
        [
            p[0] + (sx * i * bw) / 2.0 + (ux * j * bh) / 2.0,
            p[1] + (sy * i * bw) / 2.0 + (uy * j * bh) / 2.0,
            p[2] + (sz * i * bw) / 2.0 + (uz * j * bh) / 2.0,
        ]
    };
    const CORNERS: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
    let vv = o.v1 > o.v0;
    for kk in 0..4 {
        let [i0, j0] = CORNERS[kk];
        let [i1, j1] = CORNERS[(kk + 1) % 4];
        let side = if kk % 2 == 1 { bh } else { bw };
        let (pa, pb, pc, pd) = (cc(a, i0, j0), cc(a, i1, j1), cc(b, i1, j1), cc(b, i0, j0));
        if vv {
            w.qa(rec, pa, pb, pc, pd, 0.0, o.v0, side * o.u_s, o.v1, mid);
        } else {
            w.qa(rec, pa, pb, pc, pd, 0.0, 0.0, side * o.u_s, len * o.u_s, mid);
        }
    }
    if o.caps {
        for (p, s) in [(a, -1.0), (b, 1.0)] {
            let q: Vec<V3> = CORNERS.iter().map(|&[i, j]| cc(p, i, j)).collect();
            let away = [p[0] - d[0] * s, p[1] - d[1] * s, p[2] - d[2] * s];
            w.qa(rec, q[0], q[1], q[2], q[3], 0.0, 0.0, bw * o.u_s, bh * o.u_s, away);
        }
    }
}

/// A TUBE of `sides` sides from point a (radius r0) to point b (r1); `v1` None runs v0 + len * vS.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn tube(w: &mut Writer, rec: u32, a: V3, b: V3, r0: f64, r1: f64, sides: usize, v0: f64, v1: Option<f64>) {
    let (v_s, caps) = (0.5, true);
    let (dx, dy, dz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let len = hypot(&[dx, dy, dz]);
    if !(len > 1e-6) {
        return;
    }
    let d = [dx / len, dy / len, dz / len];
    let u = if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let mut sx = d[1] * u[2] - d[2] * u[1];
    let mut sy = d[2] * u[0] - d[0] * u[2];
    let mut sz = d[0] * u[1] - d[1] * u[0];
    let sl = hypot(&[sx, sy, sz]);
    sx /= sl;
    sy /= sl;
    sz /= sl;
    let tx = sy * d[2] - sz * d[1];
    let ty = sz * d[0] - sx * d[2];
    let tz = sx * d[1] - sy * d[0];
    let ring = |p: V3, r: f64, kk: usize| -> V3 {
        let t = (kk as f64 / sides as f64) * TAU;
        let (c, q) = (cos(t) * r, sin(t) * r);
        [p[0] + sx * c + tx * q, p[1] + sy * c + ty * q, p[2] + sz * c + tz * q]
    };
    let n = sides as f64;
    for kk in 0..sides {
        let t = ((kk as f64 + 0.5) / n) * TAU;
        let o = [sx * cos(t) + tx * sin(t), sy * cos(t) + ty * sin(t), sz * cos(t) + tz * sin(t)];
        let ve = v1.unwrap_or(v0 + len * v_s);
        let (ka, kb) = (kk as f64 / n, (kk as f64 + 1.0) / n);
        w.q4(
            rec,
            ring(a, r0, kk),
            ring(a, r0, kk + 1),
            ring(b, r1, kk + 1),
            ring(b, r1, kk),
            [ka, v0, kb, v0, kb, ve, ka, ve],
            o,
        );
        if caps {
            w.t(rec, a, ring(a, r0, kk), ring(a, r0, kk + 1), [0.5, v0, 0.0, v0, 1.0, v0], [-d[0], -d[1], -d[2]]);
            w.t(rec, b, ring(b, r1, kk), ring(b, r1, kk + 1), [0.5, v0, 0.0, v0, 1.0, v0], d);
        }
    }
}

/// A box's v: 'up' (the height in the hall over 2 m a repeat), 'down' from its top, or a band [v0, v1] top to foot.
#[derive(Clone, Copy, Debug)]
pub enum BoxV {
    Up,
    Down,
    Band(f64, f64),
}

/// A BOX in frame `f` from (x0, y0, z0) to (x1, y1, z1); `skip` the faces left off by name.
#[allow(clippy::too_many_arguments)]
pub fn fbox(
    w: &mut Writer,
    rec: u32,
    f: &Frame,
    x0: f64,
    y0: f64,
    z0: f64,
    x1: f64,
    y1: f64,
    z1: f64,
    skip: &str,
    u_s: f64,
    v: BoxV,
) {
    let p = |x: f64, y: f64, z: f64| at(f, x, y, z);
    let c = at(f, (x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
    let k = f.k;
    let (wy0, wy1) = (f.y + y0 * k, f.y + y1 * k);
    let (vt, vb) = match v {
        BoxV::Band(a, b) => (a, b),
        BoxV::Up => (wy1 * u_s, wy0 * u_s),
        BoxV::Down => (0.0, (y1 - y0) * k * u_s),
    };
    let sides: [(&str, [V3; 4], f64); 4] = [
        ("nz", [p(x0, y1, z0), p(x1, y1, z0), p(x1, y0, z0), p(x0, y0, z0)], x1 - x0),
        ("pz", [p(x0, y1, z1), p(x1, y1, z1), p(x1, y0, z1), p(x0, y0, z1)], x1 - x0),
        ("nx", [p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1), p(x0, y0, z0)], z1 - z0),
        ("px", [p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1), p(x1, y0, z0)], z1 - z0),
    ];
    for (name, q, wd) in sides {
        if !skip.contains(name) {
            w.qa(rec, q[0], q[1], q[2], q[3], 0.0, vt, wd * u_s * k, vb, c);
        }
    }
    let planar = match v {
        BoxV::Band(a, b) => Some([a, a + (b - a) * 0.5]),
        _ => None,
    };
    for (name, y) in [("top", y1), ("bottom", y0)] {
        if skip.contains(name) {
            continue;
        }
        let q = [p(x0, y, z0), p(x1, y, z0), p(x1, y, z1), p(x0, y, z1)];
        if let Some(pl) = planar {
            w.qa(rec, q[0], q[1], q[2], q[3], 0.0, pl[0], (x1 - x0) * u_s * k, pl[1], c);
        } else {
            w.qa(rec, q[0], q[1], q[2], q[3], 0.0, 0.0, (x1 - x0) * u_s * k, (z1 - z0) * u_s * k, c);
        }
    }
}

/// fbox at its defaults (no skip, 0.5 a metre) with `v`.
#[allow(clippy::too_many_arguments)]
pub fn fbox_v(w: &mut Writer, rec: u32, f: &Frame, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, v: BoxV) {
    fbox(w, rec, f, x0, y0, z0, x1, y1, z1, "", 0.5, v);
}

/// An OCTAHEDRON: radius r at (x, y, z) of frame `f`, `tall` its height's share.
#[allow(clippy::too_many_arguments)]
pub fn gem(w: &mut Writer, rec: u32, f: &Frame, x: f64, y: f64, z: f64, r: f64, tall: f64) {
    let c = at(f, x, y, z);
    let top = at(f, x, y + r * tall, z);
    let bot = at(f, x, y - r * tall, z);
    let rim: Vec<V3> =
        (0..4).map(|kk| at(f, x + cos((kk as f64 / 4.0) * TAU) * r, y, z + sin((kk as f64 / 4.0) * TAU) * r)).collect();
    for kk in 0..4 {
        let (a, b) = (rim[kk], rim[(kk + 1) % 4]);
        for (t, is_top) in [(top, true), (bot, false)] {
            let m = [
                (a[0] + b[0] + t[0]) / 3.0 - c[0],
                (a[1] + b[1] + t[1]) / 3.0 - c[1],
                (a[2] + b[2] + t[2]) / 3.0 - c[2],
            ];
            w.t(rec, a, b, t, [0.0, 0.5, 0.5, 0.5, 0.25, if is_top { 0.0 } else { 1.0 }], m);
        }
    }
}

/// A CHAIN of `n` links from `a` straight down. Answers its foot's height.
pub fn chain(w: &mut Writer, a: V3, n: usize, link: f64) -> f64 {
    let lw = link * 0.58;
    let th = link * 0.13;
    let pitch = link - 2.0 * th;
    let (ho, vo) = (lw / 2.0, link / 2.0);
    for i in 0..n {
        let cy = a[1] - th - i as f64 * pitch - link / 2.0;
        let e = if i % 2 == 1 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let nrm = if i % 2 == 1 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
        let p = |s: f64, y: f64, d: f64| -> V3 { [a[0] + e[0] * s + nrm[0] * d, cy + y, a[2] + e[2] * s + nrm[2] * d] };
        let out = [[-ho, -vo], [ho, -vo], [ho, vo], [-ho, vo]];
        let inn = [[-ho + th, -vo + th], [ho - th, -vo + th], [ho - th, vo - th], [-ho + th, vo - th]];
        let hd = th / 2.0;
        for kk in 0..4 {
            let k1 = (kk + 1) % 4;
            let (o0, o1, i0, i1) = (out[kk], out[k1], inn[kk], inn[k1]);
            for d in [-hd, hd] {
                let nd = [nrm[0] * d, 0.0, nrm[2] * d];
                let fa = chb::FACES;
                w.q4(
                    k::CHAIN,
                    p(o0[0], o0[1], d),
                    p(o1[0], o1[1], d),
                    p(i1[0], i1[1], d),
                    p(i0[0], i0[1], d),
                    [0.0, fa[0], 1.0, fa[0], 1.0, fa[1], 0.0, fa[1]],
                    nd,
                );
            }
            let mo = [(e[0] * (o0[0] + o1[0])) / 2.0, (o0[1] + o1[1]) / 2.0, (e[2] * (o0[0] + o1[0])) / 2.0];
            let (ou, iu) = (chb::OUTER, chb::INNER);
            w.q4(
                k::CHAIN,
                p(o0[0], o0[1], -hd),
                p(o1[0], o1[1], -hd),
                p(o1[0], o1[1], hd),
                p(o0[0], o0[1], hd),
                [0.0, ou[0], 1.0, ou[0], 1.0, ou[1], 0.0, ou[1]],
                mo,
            );
            w.q4(
                k::CHAIN,
                p(i0[0], i0[1], -hd),
                p(i1[0], i1[1], -hd),
                p(i1[0], i1[1], hd),
                p(i0[0], i0[1], hd),
                [0.0, iu[0], 1.0, iu[0], 1.0, iu[1], 0.0, iu[1]],
                [-mo[0], -mo[1], -mo[2]],
            );
        }
    }
    a[1] - n as f64 * pitch - 2.0 * th
}

/// A cornice path's corner: at the floor's top, its way out and its miter.
#[derive(Clone, Copy, Debug)]
pub struct PathPt {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub nx: f64,
    pub nz: f64,
    pub m: f64,
}

/// A CORNICE along an edge (corniceRun).
pub fn cornice_run(w: &mut Writer, rec: u32, path: &[PathPt], pr: &Profile, closed: bool, ends: bool) {
    let (g, un) = (CORNICE.gap, CORNICE.under);
    let n = path.len();
    let segs = if closed { n } else { n - 1 };
    let prof = &pr.pts;
    let mut va = vec![0.0; prof.len()];
    let mut vb = vec![0.0; prof.len()];
    let mut j = 0;
    while j + 1 < prof.len() {
        let mut e = j;
        while e + 1 < prof.len() - 1 && pr.bands[e + 1] == pr.bands[j] {
            e += 1;
        }
        let band = mb::of(pr.bands[j]);
        let mut seg = Vec::new();
        let mut tot = 0.0;
        for q in j..=e {
            let l = hypot(&[prof[q + 1][0] - prof[q][0], prof[q + 1][1] - prof[q][1]]);
            seg.push(l);
            tot += l;
        }
        let mut acc = 0.0;
        for q in j..=e {
            va[q] = lerp(band[0], band[1], acc / tot);
            acc += seg[q - j];
            vb[q] = lerp(band[0], band[1], acc / tot);
        }
        j = e + 1;
    }
    let mut reach: f64 = 0.0;
    let mut mm: f64 = 1.0;
    for q in prof {
        reach = reach.max(q[0]);
    }
    for q in path {
        mm = mm.max(q.m);
    }
    let sc = 1f64.min((CORNICE.reach / mm - g - 1e-3) / reach);
    let pt = |p: &PathPt, j: usize| -> V3 {
        let o = (g + prof[j][0] * sc) * p.m;
        [p.x + p.nx * o, p.y - un + prof[j][1], p.z + p.nz * o]
    };
    let grid: Vec<Vec<V3>> = path.iter().map(|p| (0..prof.len()).map(|j| pt(p, j)).collect()).collect();
    let mut along = 0.0;
    for s in 0..segs {
        let (a, b) = (&path[s], &path[(s + 1) % n]);
        let l = hypot(&[b.x - a.x, b.z - a.z]);
        let (nx, nz) = ((a.nx + b.nx) / 2.0, (a.nz + b.nz) / 2.0);
        for j in 0..prof.len() - 1 {
            let du = prof[j + 1][0] - prof[j][0];
            let dv = prof[j + 1][1] - prof[j][1];
            let o = [-dv * nx, du, -dv * nz];
            let (ga, gb) = (&grid[s], &grid[(s + 1) % n]);
            w.q4(
                rec,
                ga[j],
                gb[j],
                gb[j + 1],
                ga[j + 1],
                [along / 2.0, va[j], (along + l) / 2.0, va[j], (along + l) / 2.0, vb[j], along / 2.0, vb[j]],
                o,
            );
        }
        along += l;
    }
    if closed || !ends {
        return;
    }
    for (p, q) in [(&path[0], &path[1]), (&path[n - 1], &path[n - 2])] {
        let (tx, tz) = (p.x - q.x, p.z - q.z);
        for j in 0..prof.len() - 1 {
            if (prof[j + 1][1] - prof[j][1]).abs() < 1e-6 {
                continue;
            }
            let (a, b) = (pt(p, j), pt(p, j + 1));
            let back = |y: f64| -> V3 { [p.x + p.nx * g * p.m, y, p.z + p.nz * g * p.m] };
            w.q4(
                rec,
                a,
                b,
                back(b[1]),
                back(a[1]),
                [prof[j][0] / 2.0, va[j], prof[j + 1][0] / 2.0, vb[j], 0.0, vb[j], 0.0, va[j]],
                [tx, 0.0, tz],
            );
        }
    }
}

/// The Wellhead's cornice spikes: iron points under its block, one each 1.2 m of `path`.
pub fn cornice_spikes(w: &mut Writer, path: &[PathPt], closed: bool) {
    let n = path.len();
    let segs = if closed { n } else { n - 1 };
    let g = CORNICE.gap;
    let mut carry = 0.6;
    for s in 0..segs {
        let (a, b) = (&path[s], &path[(s + 1) % n]);
        let l = hypot(&[b.x - a.x, b.z - a.z]);
        let mut t = carry;
        while t < l {
            let kk = t / l;
            let x = lerp(a.x, b.x, kk);
            let z = lerp(a.z, b.z, kk);
            let y = lerp(a.y, b.y, kk) - CORNICE.under - 0.55;
            let nx = lerp(a.nx, b.nx, kk);
            let nz = lerp(a.nz, b.nz, kk);
            let o = (g + 0.26) * a.m;
            let c = [x + nx * o, y, z + nz * o];
            let tip = [c[0], y - 0.32, c[2]];
            let q: Vec<V3> = [[0.07, 0.0], [0.0, 0.07], [-0.07, 0.0], [0.0, -0.07]]
                .iter()
                .map(|&[da, db]| [c[0] + da, y, c[2] + db])
                .collect();
            for i in 0..4 {
                let (pa, pb) = (q[i], q[(i + 1) % 4]);
                let m = [(pa[0] + pb[0]) / 2.0 - c[0], -0.1, (pa[2] + pb[2]) / 2.0 - c[2]];
                w.t(k::FIXTURE, pa, pb, tip, [0.0, 0.3, 0.1, 0.3, 0.05, 0.9], m);
            }
            carry = t + 1.2 - l;
            t += 1.2;
        }
        if carry >= l {
            carry -= l;
        }
    }
}
