//! The landmarks past the Bay, made (`src/world/lands/landPropMesh.js`): low-poly meshes every vertex of which is a
//! function of its kind's and variant's seed (the parasol, the spire, the Hist, the reeds, a vineyard's row, a grove's
//! tree). Flat-shaded, each face wound out, in three submeshes (body, crown, detail) at three LODs.

// the JS's own literals (6.283185307, 3.14159): the vertices round as its do
#![allow(clippy::approx_constant)]

use crate::makers::js::{cos, hypot, sin};
use crate::makers::meshkit::V3;
use crate::makers::trees::{bezier, blob_jitter, icosphere, tree_rng, within};

/// The kinds, in their index order (the sites' float).
pub const LAND_KINDS: [&str; 6] = ["parasol", "spire", "hist", "reeds", "vines", "grove"];
/// Each kind's variants, in LAND_KINDS' order.
pub const LAND_VARIANTS: [u32; 6] = [4, 5, 3, 3, 2, 3];
pub const LAND_LODS: u32 = 3;
/// How high over its foot (m, at scale 1) a landmark's solid is read for its feet and its bodies.
pub const LAND_CHEST: f64 = 2.0;
/// A vineyard row's length along x, -VINE_SPAN/2 to +VINE_SPAN/2.
pub const VINE_SPAN: f64 = 6.4;

const BODY: usize = 0;
const CROWN: usize = 1;
const DETAIL: usize = 2;
const TAU: f64 = 6.283185307;

/// One solid part: its axis, its radius up to LAND_CHEST and its height (what a body walks into).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandPart {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub h: f64,
}

/// A kind's variant at a LOD: three vertices a face, `subs` ([first vertex, vertex count] a submesh: body, crown,
/// detail), and its measures at scale 1.
#[derive(Clone, Debug)]
pub struct LandMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub subs: [[u32; 2]; 3],
    pub top: f64,
    pub reach: f64,
    pub stalk: f64,
    pub foot: f64,
    pub parts: Vec<LandPart>,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn norm(a: V3) -> V3 {
    let l = hypot(&a);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// A draw as a u32 seed: `(r() * 4294967296) >>> 0`.
fn seed_of(r: &mut impl FnMut() -> f64) -> u32 {
    (r() * 4294967296.0) as u32
}

/// A variant's seed: its kind's and its own.
pub fn land_seed(kind: usize, variant: u32) -> u32 {
    0x4c414e44 ^ ((kind as u32) + 1).wrapping_mul(0x85ebca6b) ^ (variant + 1).wrapping_mul(0x9e3779b1)
}

type Uv = [f64; 2];

#[derive(Default)]
struct Sub {
    p: Vec<f64>,
    n: Vec<f64>,
    uv: Vec<f64>,
}

struct Span {
    x: f64,
    z: f64,
    from: [usize; 3],
    to: [usize; 3],
}

/// A growing flat-shaded mesh.
#[derive(Default)]
struct M {
    subs: [Sub; 3],
    parts: Vec<Span>,
}

impl M {
    #[allow(clippy::too_many_arguments)]
    fn tri(&mut self, s: usize, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let (mut nx, mut ny, mut nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
        let l = hypot(&[nx, ny, nz]);
        if l.is_nan() || l <= 1e-9 {
            return; // a degenerate face draws nothing
        }
        nx /= l;
        ny /= l;
        nz /= l;
        let m = &mut self.subs[s];
        m.p.extend([a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]]);
        m.n.extend([nx, ny, nz, nx, ny, nz, nx, ny, nz]);
        m.uv.extend([ua[0], ua[1], ub[0], ub[1], uc[0], uc[1]]);
    }
    /// A face wound to face along `out` whichever way round it was handed.
    #[allow(clippy::too_many_arguments)]
    fn tri_out(&mut self, s: usize, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv, out: V3) {
        if dot(cross(sub3(b, a), sub3(c, a)), out) >= 0.0 {
            self.tri(s, a, b, c, ua, ub, uc);
        } else {
            self.tri(s, a, c, b, ua, uc, ub);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn quad_out(&mut self, s: usize, q: [V3; 4], u: [Uv; 4], out: V3) {
        self.tri_out(s, q[0], q[1], q[2], u[0], u[1], u[2], out);
        self.tri_out(s, q[0], q[2], q[3], u[0], u[2], u[3], out);
    }
    fn mark(&self) -> [usize; 3] {
        std::array::from_fn(|i| self.subs[i].p.len() / 3)
    }
    /// Closes a solid part about the axis (x, z) begun at `from`.
    fn part(&mut self, x: f64, z: f64, from: [usize; 3]) {
        let to = self.mark();
        self.parts.push(Span { x, z, from, to });
    }

    /// The three submeshes end to end, the foot and each part's radius and height read off the f64 vertices.
    fn finish(self, top: f64, reach: f64, stalk: f64) -> LandMesh {
        let mut positions = Vec::new();
        let mut normals = Vec::new();
        let mut uvs = Vec::new();
        let mut subs = [[0u32; 2]; 3];
        let mut at = 0u32;
        for (i, s) in self.subs.iter().enumerate() {
            let n = (s.p.len() / 3) as u32;
            positions.extend(s.p.iter().map(|&v| v as f32));
            normals.extend(s.n.iter().map(|&v| v as f32));
            uvs.extend(s.uv.iter().map(|&v| v as f32));
            subs[i] = [at, n];
            at += n;
        }
        let mut foot = 0f64;
        for si in [BODY, CROWN] {
            for v in self.subs[si].p.chunks_exact(3) {
                if v[1] <= LAND_CHEST {
                    foot = foot.max(hypot(&[v[0], v[2]]));
                }
            }
        }
        let parts = self
            .parts
            .iter()
            .map(|q| {
                let (mut r, mut h) = (0f64, 0f64);
                for si in [BODY, CROWN, DETAIL] {
                    let p = &self.subs[si].p;
                    for v in p[q.from[si] * 3..q.to[si] * 3].chunks_exact(3) {
                        h = h.max(v[1]);
                        if si != DETAIL && v[1] <= LAND_CHEST {
                            r = r.max(hypot(&[v[0] - q.x, v[2] - q.z]));
                        }
                    }
                }
                LandPart { x: q.x, z: q.z, r, h }
            })
            .collect();
        LandMesh { positions, normals, uvs, subs, top, reach, stalk, foot, parts }
    }
}

/// One ring of a swept solid: its height, radius and centre (x, z).
#[derive(Clone, Copy)]
struct Ring {
    y: f64,
    r: f64,
    c: [f64; 2],
}
fn ring(y: f64, r: f64, c: [f64; 2]) -> Ring {
    Ring { y, r, c }
}

struct SweepOpts<'a> {
    jit: Option<&'a dyn Fn(usize, usize) -> f64>,
    crown: Option<usize>,
    up: f64,
    cap_s: Option<usize>,
    open: bool,
    u_scale: f64,
    v_scale: f64,
    twist: f64,
}
impl Default for SweepOpts<'_> {
    fn default() -> Self {
        SweepOpts { jit: None, crown: None, up: 0.62, cap_s: None, open: false, u_scale: 2.0, v_scale: 4.0, twist: 0.0 }
    }
}

/// A ring-swept solid along an upright axis, `sides` round each ring, capped at its top unless `open`.
fn sweep(m: &mut M, s: usize, rings: &[Ring], sides: usize, o: SweepOpts) {
    let pts: Vec<Vec<V3>> = rings
        .iter()
        .enumerate()
        .map(|(k, rg)| {
            (0..=sides)
                .map(|i| {
                    let a = (i as f64 / sides as f64) * TAU + o.twist * rg.y;
                    let j = o.jit.map_or(0.0, |f| f(k, i % sides));
                    let r = rg.r * (1.0 + j);
                    [rg.c[0] + cos(a) * r, rg.y, rg.c[1] + sin(a) * r]
                })
                .collect()
        })
        .collect();
    for k in 0..rings.len().saturating_sub(1) {
        let (a_row, b_row) = (&pts[k], &pts[k + 1]);
        let (v0, v1) = (rings[k].y / o.v_scale, rings[k + 1].y / o.v_scale);
        let (ca, cb) = (rings[k].c, rings[k + 1].c);
        for i in 0..sides {
            let u0 = (i as f64 / sides as f64) * o.u_scale;
            let u1 = ((i + 1) as f64 / sides as f64) * o.u_scale;
            let (a, b, c, d) = (a_row[i], b_row[i], b_row[i + 1], a_row[i + 1]);
            let mid = [(a[0] + c[0]) / 2.0 - (ca[0] + cb[0]) / 2.0, 0.0, (a[2] + c[2]) / 2.0 - (ca[1] + cb[1]) / 2.0];
            let n = cross(sub3(b, a), sub3(c, a));
            let l = hypot(&n);
            let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
            let outward = if dot(n, mid) >= 0.0 { 1.0 } else { -1.0 };
            let ny = (n[1] / l) * outward;
            let sub = match o.crown {
                Some(cr) if ny > o.up => cr,
                _ => s,
            };
            m.quad_out(sub, [a, b, c, d], [[u0, v0], [u0, v1], [u1, v1], [u1, v0]], mid);
        }
    }
    if !o.open {
        let t_row = &pts[pts.len() - 1];
        let top = rings[rings.len() - 1];
        let cy = top.y + top.r * 0.12;
        let apex = [top.c[0], cy, top.c[1]];
        let cap_s = o.cap_s.unwrap_or(s);
        for i in 0..sides {
            let (p, q) = (t_row[i], t_row[i + 1]);
            m.tri_out(
                cap_s,
                p,
                q,
                apex,
                [p[0] / 4.0, p[2] / 4.0],
                [q[0] / 4.0, q[2] / 4.0],
                [apex[0] / 4.0, apex[2] / 4.0],
                [0.0, 1.0, 0.0],
            );
        }
    }
}

/// A tube along a cubic path: `sides` round, `segs` along, radius r0 to r1, capped.
#[allow(clippy::too_many_arguments)]
fn tube(m: &mut M, s: usize, path: &[V3; 4], r0: f64, r1: f64, sides: usize, segs: usize) {
    struct TRing {
        pts: Vec<V3>,
        v: f64,
        c: V3,
    }
    let mut rings: Vec<TRing> = Vec::new();
    let mut len = 0.0;
    let mut last: Option<V3> = None;
    for k in 0..=segs {
        let tt = k as f64 / segs as f64;
        let p = bezier(path, tt);
        let q = bezier(path, (tt + 0.01).min(1.0));
        let q0 = bezier(path, (tt - 0.01).max(0.0));
        let dir = norm(sub3(q, q0));
        let side = if dir[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let e1 = norm(cross(dir, side));
        let e2 = cross(e1, dir);
        let r = lerp(r0, r1, tt);
        if let Some(l) = last {
            len += hypot(&[p[0] - l[0], p[1] - l[1], p[2] - l[2]]);
        }
        last = Some(p);
        let pts = (0..=sides)
            .map(|i| {
                let a = (i as f64 / sides as f64) * TAU;
                let (ca, sa) = (cos(a), sin(a));
                [
                    p[0] + (e1[0] * ca + e2[0] * sa) * r,
                    p[1] + (e1[1] * ca + e2[1] * sa) * r,
                    p[2] + (e1[2] * ca + e2[2] * sa) * r,
                ]
            })
            .collect();
        rings.push(TRing { pts, v: len / 6.0, c: p });
    }
    for k in 0..segs {
        let (ra, rb) = (&rings[k], &rings[k + 1]);
        for i in 0..sides {
            let (a, b, c, d) = (ra.pts[i], rb.pts[i], rb.pts[i + 1], ra.pts[i + 1]);
            let mid = [(a[0] + c[0]) / 2.0 - ra.c[0], (a[1] + c[1]) / 2.0 - ra.c[1], (a[2] + c[2]) / 2.0 - ra.c[2]];
            let (u0, u1) = (i as f64 / sides as f64, (i + 1) as f64 / sides as f64);
            m.quad_out(s, [a, b, c, d], [[u0, ra.v], [u0, rb.v], [u1, rb.v], [u1, ra.v]], mid);
        }
    }
    let e = &rings[segs];
    let end = bezier(path, 1.0);
    let out = sub3(bezier(path, 1.0), bezier(path, 0.97));
    for i in 0..sides {
        let (p, q) = (e.pts[i], e.pts[i + 1]);
        m.tri_out(s, p, q, end, [0.0, e.v], [0.1, e.v], [0.05, e.v + 0.1], out);
    }
}

/// A mass of an icosphere (`sub` times subdivided) at `c`, radius `r`, its height `squash` of it, its underside
/// flattened by `under`, its vertices pushed by its seed; uv by the plane each face looks along (`uv_m` metres).
#[allow(clippy::too_many_arguments)]
fn blob(m: &mut M, s: usize, c: V3, r: f64, squash: f64, under: f64, seed: u32, sub: u32, uv_m: f64) {
    let (v, f) = icosphere(sub);
    let pts: Vec<V3> = v
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let k = 1.0 + 0.16 * blob_jitter(seed, i as u32);
            let y = if d[1] < 0.0 { d[1] * under } else { d[1] };
            [c[0] + d[0] * r * k, c[1] + y * r * squash * k, c[2] + d[2] * r * k]
        })
        .collect();
    for [i, j, k] in f {
        let (a, b, cc) = (pts[i], pts[j], pts[k]);
        let n = cross(sub3(b, a), sub3(cc, a));
        let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
        let uv = |p: V3| -> Uv {
            if ay >= ax && ay >= az {
                [p[0] / uv_m, p[2] / uv_m]
            } else if ax >= az {
                [p[2] / uv_m, p[1] / uv_m]
            } else {
                [p[0] / uv_m, p[1] / uv_m]
            }
        };
        m.tri(s, a, b, cc, uv(a), uv(b), uv(cc));
    }
}

/// A card at `at`, along `tg` and up `up`, `w` x `h` metres, its picture's rect [u0, v0, u1, v1].
#[allow(clippy::too_many_arguments)]
fn card(m: &mut M, s: usize, at: V3, tg: V3, up: V3, w: f64, h: f64, rect: [f64; 4]) {
    let p = |x: f64, y: f64| -> V3 { std::array::from_fn(|i| at[i] + tg[i] * x * w + up[i] * y * h) };
    let [u0, v0, u1, v1] = rect;
    m.tri(s, p(-0.5, 0.0), p(0.5, 0.0), p(0.5, 1.0), [u0, v0], [u1, v0], [u1, v1]);
    m.tri(s, p(-0.5, 0.0), p(0.5, 1.0), p(-0.5, 1.0), [u0, v0], [u1, v1], [u0, v1]);
}

// ─── the parasol ───

/// What a stalk reports: its top and its reach.
struct Took {
    top: f64,
    reach: f64,
}

/// One emperor parasol at (ox, oz): its stalk `h` high and `r0` at its foot, its cap `big_r` across.
#[allow(clippy::too_many_arguments)]
fn parasol_one(
    m: &mut M,
    r: &mut impl FnMut() -> f64,
    lod: usize,
    ox: f64,
    oz: f64,
    h: f64,
    r0: f64,
    big_r: f64,
) -> Took {
    let sides = [9, 7, 5][lod];
    let cap_seg = [14, 10, 6][lod];
    let lean = [lerp(-0.12, 0.12, r()) * h, lerp(-0.12, 0.12, r()) * h];
    let at = |t: f64| [ox + lean[0] * t * t, oz + lean[1] * t * t];
    let ys: Vec<f64> =
        if lod == 2 { vec![-0.6, h * 0.5, h] } else { vec![-0.6, 0.0, h * 0.12, h * 0.35, h * 0.6, h * 0.82, h] };
    let rings: Vec<Ring> = ys
        .iter()
        .map(|&y| {
            let t = y.max(0.0) / h;
            let rr = r0 * (0.55 + 0.45 * libm::exp(-t * 5.0)) * (1.0 + 0.12 * sin(t * 3.14159));
            ring(y, rr, at(t))
        })
        .collect();
    sweep(m, BODY, &rings, sides, SweepOpts { open: true, u_scale: 1.0, v_scale: 3.0, ..Default::default() });
    let top = at(1.0);
    let cap_h = big_r * lerp(0.2, 0.3, r());
    let rim_y = h - big_r * 0.08;
    let n_r = if lod == 2 { 2 } else { 3 };
    let mut rows: Vec<Vec<V3>> = Vec::new();
    for k in 0..=n_r {
        let t = k as f64 / n_r as f64;
        let rr = big_r * (1.0 - t * t * 0.94 - if k == n_r { 0.06 } else { 0.0 });
        let y = rim_y + cap_h * (1.0 - libm::pow(1.0 - t, 2.2));
        rows.push(
            (0..=cap_seg)
                .map(|i| {
                    let a = (i as f64 / cap_seg as f64) * TAU;
                    let wob = 1.0 + 0.05 * sin(a * 3.0 + big_r);
                    [top[0] + cos(a) * rr * wob, y, top[1] + sin(a) * rr * wob]
                })
                .collect(),
        );
    }
    let uv6 = |p: V3| [p[0] / 6.0, p[2] / 6.0];
    for k in 0..n_r {
        for i in 0..cap_seg {
            let (a, b, c, d) = (rows[k][i], rows[k + 1][i], rows[k + 1][i + 1], rows[k][i + 1]);
            m.quad_out(CROWN, [a, b, c, d], [uv6(a), uv6(b), uv6(c), uv6(d)], [0.0, 1.0, 0.0]);
        }
    }
    let apex = [top[0], rim_y + cap_h * 1.02, top[1]];
    let last = &rows[n_r];
    for i in 0..cap_seg {
        m.tri_out(CROWN, last[i], last[i + 1], apex, uv6(last[i]), uv6(last[i + 1]), uv6(apex), [0.0, 1.0, 0.0]);
    }
    // the gills: from the rim in to the stalk, facing down
    let gill = [top[0], h - 0.15, top[1]];
    let rim = &rows[0];
    let cs = cap_seg as f64;
    for i in 0..cap_seg {
        let fi = i as f64;
        m.tri_out(
            DETAIL,
            rim[i],
            rim[i + 1],
            gill,
            [(fi / cs) * 4.0, 0.0],
            [((fi + 1.0) / cs) * 4.0, 0.0],
            [((fi + 0.5) / cs) * 4.0, 1.0],
            [0.0, -1.0, 0.0],
        );
    }
    Took { top: h + cap_h, reach: hypot(&lean) + big_r }
}

/// A pod on its stalk: a thinner stalk, a bulb.
#[allow(clippy::too_many_arguments)]
fn pod_one(m: &mut M, r: &mut impl FnMut() -> f64, lod: usize, ox: f64, oz: f64, h: f64, r0: f64, big_r: f64) -> Took {
    let sides = [8, 6, 5][lod];
    let lean = [lerp(-0.15, 0.15, r()) * h, lerp(-0.15, 0.15, r()) * h];
    let at = |t: f64| [ox + lean[0] * t * t, oz + lean[1] * t * t];
    let ys: Vec<f64> = if lod == 2 { vec![-0.5, h] } else { vec![-0.5, 0.0, h * 0.3, h * 0.65, h] };
    let rings: Vec<Ring> = ys
        .iter()
        .map(|&y| ring(y, r0 * (0.7 + 0.3 * libm::exp((-y.max(0.0) / h) * 4.0)), at(y.max(0.0) / h)))
        .collect();
    sweep(m, BODY, &rings, sides, SweepOpts { open: true, u_scale: 1.0, v_scale: 3.0, ..Default::default() });
    let top = at(1.0);
    let squash = lerp(0.85, 1.05, r());
    let seed = seed_of(r);
    blob(m, CROWN, [top[0], h + big_r * 0.55, top[1]], big_r, squash, 0.7, seed, if lod == 0 { 1 } else { 0 }, 4.0);
    Took { top: h + big_r * 1.6, reach: hypot(&lean) + big_r * 1.1 }
}

fn parasol_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(0, variant));
    let r = &mut r;
    let mut m = M::default();
    let (mut top, mut reach) = (0f64, 0f64);
    let stalk;
    let take = |top: &mut f64, reach: &mut f64, o: Took| {
        *top = top.max(o.top);
        *reach = reach.max(o.reach);
    };
    if variant == 0 {
        let h = within(r, [11.5, 15.0]);
        let r0 = within(r, [1.0, 1.3]);
        let big = within(r, [5.5, 7.5]);
        let from = m.mark();
        take(&mut top, &mut reach, parasol_one(&mut m, r, lod, 0.0, 0.0, h, r0, big));
        m.part(0.0, 0.0, from);
        stalk = r0;
    } else if variant == 1 {
        let h = within(r, [9.0, 12.0]);
        let r0 = within(r, [1.0, 1.25]);
        let big = within(r, [5.5, 7.0]);
        let from = m.mark();
        take(&mut top, &mut reach, parasol_one(&mut m, r, lod, 0.0, 0.0, h, r0, big));
        m.part(0.0, 0.0, from);
        let n = if lod == 2 { 1 } else { 2 };
        for k in 0..n {
            let a = r() * 6.283 + k as f64 * 2.6;
            let d = within(r, [2.6, 3.6]);
            let s = within(r, [0.5, 0.72]);
            let (x, z) = (cos(a) * d, sin(a) * d);
            let big = within(r, [4.0, 5.5]) * s * 1.2;
            let from = m.mark();
            take(&mut top, &mut reach, parasol_one(&mut m, r, lod, x, z, h * s, r0 * s * 1.1, big));
            m.part(x, z, from);
        }
        stalk = r0;
    } else if variant == 2 {
        let h = within(r, [6.0, 8.5]);
        let r0 = within(r, [0.45, 0.6]);
        let big = within(r, [2.2, 3.0]);
        let from = m.mark();
        take(&mut top, &mut reach, pod_one(&mut m, r, lod, 0.0, 0.0, h, r0, big));
        m.part(0.0, 0.0, from);
        stalk = r0;
    } else {
        // xylaria: spikes from one foot, leaning out, their top quarter the crown's - the cluster one body
        let n = [8, 6, 4][lod];
        let sides = [5, 4, 3][lod];
        let from = m.mark();
        for k in 0..n {
            let a = (k as f64 / n as f64) * 6.283 + r() * 0.6;
            let d = if k != 0 { within(r, [0.4, 1.4]) } else { 0.0 };
            let h = within(r, [2.2, 5.5]) * if k != 0 { 0.8 } else { 1.15 };
            let base = [cos(a) * d, sin(a) * d];
            let tip = [base[0] + cos(a) * h * 0.22, base[1] + sin(a) * h * 0.22];
            let r0 = within(r, [0.22, 0.38]) * if k != 0 { 1.0 } else { 1.3 };
            let rg = |t: f64| {
                ring(
                    -0.3 + (h + 0.3) * t,
                    r0 * (1.0 - t * 0.92),
                    [lerp(base[0], tip[0], t * t), lerp(base[1], tip[1], t * t)],
                )
            };
            let o = || SweepOpts { u_scale: 1.0, v_scale: 2.0, ..Default::default() };
            sweep(&mut m, BODY, &[rg(0.0), rg(0.4), rg(0.72)], sides, SweepOpts { open: true, ..o() });
            sweep(&mut m, CROWN, &[rg(0.72), rg(0.9)], sides, SweepOpts { cap_s: Some(CROWN), ..o() });
            top = top.max(h);
            reach = reach.max(d + h * 0.25);
        }
        m.part(0.0, 0.0, from);
        stalk = 0.6;
    }
    m.finish(top, reach, stalk)
}

// ─── the spire ───

fn spire_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(1, variant));
    let r = &mut r;
    let mut m = M::default();
    let jit_seed = seed_of(r);
    let jit = |amp: f64| move |k: usize, i: usize| amp * blob_jitter(jit_seed.wrapping_add(k as u32 * 131), i as u32);
    let (top, mut reach, foot);
    if variant == 0 || variant == 1 {
        // a pillar (an obelisk's taper) or a hoodoo (a waist under its caprock)
        let h = if variant == 0 { within(r, [8.0, 13.0]) } else { within(r, [6.5, 10.0]) };
        let rb = within(r, [1.7, 2.5]);
        let rt = if variant == 0 { rb * within(r, [0.45, 0.6]) } else { rb * within(r, [0.55, 0.7]) };
        let sides = [8, 6, 5][lod];
        let n = [9, 5, 2][lod];
        let lean = [lerp(-0.08, 0.08, r()) * h, lerp(-0.08, 0.08, r()) * h];
        let rings: Vec<Ring> = (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                let y = -1.0 + (h + 1.0) * t;
                let waist = if variant == 1 { 1.0 - 0.28 * sin(t * 3.14159) } else { 1.0 };
                ring(y, lerp(rb, rt, t) * waist, [lean[0] * t, lean[1] * t])
            })
            .collect();
        let column = m.mark();
        let j = jit(if lod == 2 { 0.08 } else { 0.16 });
        let o = SweepOpts {
            jit: Some(&j),
            crown: Some(CROWN),
            up: 0.82,
            cap_s: Some(CROWN),
            v_scale: 3.0,
            u_scale: 2.0,
            ..Default::default()
        };
        sweep(&mut m, BODY, &rings, sides, o);
        let mut t = h;
        reach = rb * 1.2;
        foot = rb;
        if variant == 1 {
            // the caprock: a wider, harder slab on the column's top
            let ct = [lean[0], lean[1]];
            let cr = rt * within(r, [1.7, 2.2]);
            let ch = within(r, [0.9, 1.5]);
            let j = jit(0.12);
            let caps = [ring(h - 0.2, cr * 0.92, ct), ring(h + ch * 0.55, cr, ct), ring(h + ch, cr * 0.86, ct)];
            let o = SweepOpts { jit: Some(&j), cap_s: Some(CROWN), v_scale: 2.0, ..Default::default() };
            sweep(&mut m, CROWN, &caps, sides, o);
            t = h + ch;
            reach = reach.max(cr * 1.15);
        }
        m.part(0.0, 0.0, column);
        top = t;
    } else if variant == 2 {
        // a crag: a broad lump of rock and its two smaller ones, sunk a third into the ground; its tops the crown's
        let big = within(r, [4.5, 6.5]);
        let sub = [2, 1, 0][lod];
        let lump = |m: &mut M, c: V3, rr: f64, sq: f64, seed: u32| {
            let (v, f) = icosphere(sub);
            let pts: Vec<V3> = v
                .iter()
                .enumerate()
                .map(|(i, d)| {
                    let k = 1.0 + 0.28 * blob_jitter(seed, i as u32) * if lod == 2 { 0.6 } else { 1.0 };
                    [c[0] + d[0] * rr * k, c[1] + d[1] * rr * sq * k, c[2] + d[2] * rr * k]
                })
                .collect();
            for [i, j, k] in f {
                let (a, b, cc) = (pts[i], pts[j], pts[k]);
                let n = cross(sub3(b, a), sub3(cc, a));
                let l = hypot(&n);
                let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
                let uv = |p: V3| [(p[0] + p[2]) / 6.0, p[1] / 4.0];
                m.tri(if n[1] / l > 0.6 { CROWN } else { BODY }, a, b, cc, uv(a), uv(b), uv(cc));
            }
        };
        let sq = within(r, [0.85, 1.25]);
        let from = m.mark();
        let seed = seed_of(r);
        lump(&mut m, [0.0, big * sq * 0.35, 0.0], big, sq, seed);
        m.part(0.0, 0.0, from);
        reach = 0.0;
        if lod < 2 {
            for _ in 0..2 {
                let a = r() * 6.283;
                let d = big * within(r, [0.8, 1.1]);
                let rr = big * within(r, [0.35, 0.55]);
                let (x, z) = (cos(a) * d, sin(a) * d);
                let from = m.mark();
                let sq = within(r, [0.7, 1.1]);
                let seed = seed_of(r);
                lump(&mut m, [x, rr * 0.3, z], rr, sq, seed);
                m.part(x, z, from);
                reach = reach.max(d + rr);
            }
        }
        top = big * sq * 1.35 * 1.28;
        reach = reach.max(big * 1.28);
        foot = big * 0.9;
    } else if variant == 3 {
        // a standing stone: a slab, tapering to a rounded top, leaning a little
        let h = within(r, [2.8, 4.4]);
        let w = within(r, [1.0, 1.4]);
        let d = within(r, [0.45, 0.6]);
        let lean = lerp(-0.12, 0.12, r());
        let n = [4, 3, 1][lod];
        let stone = m.mark();
        struct Prof {
            y: f64,
            w: f64,
            d: f64,
            x: f64,
        }
        let prof: Vec<Prof> = (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                let y = -0.6 + (h + 0.6) * t;
                let s = 1.0 - 0.35 * t * t;
                Prof { y, w: w * s, d: d * (1.0 - 0.2 * t), x: lean * y }
            })
            .collect();
        let corners = |p: &Prof| -> [V3; 4] {
            [
                [p.x - p.w / 2.0, p.y, -p.d / 2.0],
                [p.x + p.w / 2.0, p.y, -p.d / 2.0],
                [p.x + p.w / 2.0, p.y, p.d / 2.0],
                [p.x - p.w / 2.0, p.y, p.d / 2.0],
            ]
        };
        for k in 0..n {
            let (pa, pb) = (&prof[k], &prof[k + 1]);
            let (ca, cb) = (corners(pa), corners(pb));
            for i in 0..4 {
                let j = (i + 1) % 4;
                let mid = [(ca[i][0] + ca[j][0]) / 2.0 - pa.x, 0.0, (ca[i][2] + ca[j][2]) / 2.0];
                let (fi, fj) = (i as f64 / 2.0, (i + 1) as f64 / 2.0);
                let uv = [[fi, pa.y / 2.0], [fi, pb.y / 2.0], [fj, pb.y / 2.0], [fj, pa.y / 2.0]];
                m.quad_out(BODY, [ca[i], cb[i], cb[j], ca[j]], uv, mid);
            }
        }
        let tp = &prof[n];
        let tc = corners(tp);
        let apex = [tp.x, tp.y + tp.w * 0.25, 0.0];
        for i in 0..4 {
            m.tri_out(CROWN, tc[i], tc[(i + 1) % 4], apex, [0.0, 0.0], [1.0, 0.0], [0.5, 0.5], [0.0, 1.0, 0.0]);
        }
        m.part(0.0, 0.0, stone);
        top = h + w * 0.25;
        reach = w;
        foot = w * 0.6;
    } else {
        // a termite mound: a ridged cone with a few lumps
        let h = within(r, [2.4, 4.0]);
        let rb = within(r, [1.3, 1.9]);
        let sides = [9, 7, 5][lod];
        let n = [5, 3, 1][lod];
        let rings: Vec<Ring> = (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                ring(-0.5 + (h + 0.5) * t, rb * (1.0 - t * 0.82), [0.0, 0.0])
            })
            .collect();
        let from = m.mark();
        let j = jit(0.2);
        let o = SweepOpts {
            jit: Some(&j),
            crown: Some(CROWN),
            up: 0.75,
            cap_s: Some(CROWN),
            v_scale: 2.0,
            u_scale: 1.0,
            ..Default::default()
        };
        sweep(&mut m, BODY, &rings, sides, o);
        if lod < 2 {
            for _ in 0..3 {
                let a = r() * 6.283;
                let d = rb * 0.55;
                let y = h * within(r, [0.25, 0.55]);
                let rr = rb * within(r, [0.35, 0.5]);
                let seed = seed_of(r);
                blob(&mut m, BODY, [cos(a) * d, y, sin(a) * d], rr, 1.1, 0.8, seed, 0, 3.0);
            }
        }
        m.part(0.0, 0.0, from);
        top = h + 0.3;
        reach = rb * 1.2;
        foot = rb;
    }
    m.finish(top, reach, foot)
}

// ─── the Hist ───

fn hist_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(2, variant));
    let r = &mut r;
    let mut m = M::default();
    let crown_from = within(r, [11.0, 15.0]);
    let r0 = within(r, [2.6, 3.4]);
    let sides = [12, 8, 5][lod];
    // the trunk: a gnarled column, bulging and twisting, its lean a slow spiral
    let turn = r() * 6.283;
    let sway = within(r, [1.0, 2.0]);
    let axis =
        |y: f64| [cos(turn + y * 0.09) * sway * (y / crown_from), sin(turn + y * 0.09) * sway * (y / crown_from)];
    let ys: Vec<f64> = if lod == 2 {
        vec![-2.0, crown_from * 0.5, crown_from + 2.0]
    } else {
        vec![-2.0, 0.0, 1.5, 4.0, 7.0, 10.0, crown_from, crown_from + 2.5]
    };
    let rings: Vec<Ring> = ys
        .iter()
        .map(|&y| {
            let t = y.max(0.0) / crown_from;
            ring(y, r0 * (0.72 + 0.6 * libm::exp(-t * 4.0) + 0.12 * sin(t * 9.0 + turn)), axis(y.max(0.0)))
        })
        .collect();
    let seed = seed_of(r);
    let amp = if lod == 2 { 0.05 } else { 0.12 };
    let j = move |k: usize, i: usize| amp * blob_jitter(seed.wrapping_add(k as u32 * 97), i as u32);
    let from = m.mark();
    let o =
        SweepOpts { jit: Some(&j), twist: 0.05, v_scale: 6.0, u_scale: 2.0, cap_s: Some(BODY), ..Default::default() };
    sweep(&mut m, BODY, &rings, sides, o);
    m.part(0.0, 0.0, from);
    // the root flares: tubes from the trunk's foot out and down into the mud
    let n_roots = [7, 5, 0][lod];
    for k in 0..n_roots {
        let a = (k as f64 / n_roots as f64) * 6.283 + r() * 0.5;
        let reach_r = within(r, [6.0, 9.0]);
        let y0 = within(r, [2.5, 5.0]);
        let c = axis(y0);
        let p0 = [c[0] + cos(a) * r0 * 0.6, y0, c[1] + sin(a) * r0 * 0.6];
        let p3 = [cos(a) * reach_r, -1.2, sin(a) * reach_r];
        let path = [p0, [p0[0] + cos(a) * 2.5, y0 * 0.8, p0[2] + sin(a) * 2.5], [p3[0] * 0.75, 0.6, p3[2] * 0.75], p3];
        let r0t = within(r, [0.9, 1.3]);
        tube(&mut m, BODY, &path, r0t, 0.35, if lod == 0 { 6 } else { 4 }, if lod == 0 { 4 } else { 2 });
    }
    // the limbs and the crown's masses; the moss hung under them
    let n_limbs = [6, 5, 4][lod];
    let top = axis(crown_from);
    let mut height = crown_from;
    let mut reach = r0;
    for k in 0..n_limbs {
        let a = (k as f64 / n_limbs as f64) * 6.283 + r() * 0.7;
        let len = within(r, [9.0, 14.0]);
        let rise = within(r, [0.25, 0.55]);
        let p0 = [top[0], crown_from - within(r, [0.0, 3.0]), top[1]];
        let p3 = [p0[0] + cos(a) * len, p0[1] + len * rise, p0[2] + sin(a) * len];
        let path = [
            p0,
            [p0[0] + cos(a) * len * 0.35, p0[1] + len * rise * 0.6, p0[2] + sin(a) * len * 0.35],
            [p0[0] + cos(a) * len * 0.7, p0[1] + len * rise * 0.95, p0[2] + sin(a) * len * 0.7],
            p3,
        ];
        let r0l = within(r, [1.1, 1.5]);
        tube(&mut m, BODY, &path, r0l, 0.45, [6, 5, 3][lod], [4, 2, 1][lod]);
        let n_b = if lod == 2 { 1 } else { 2 };
        for i in 0..n_b {
            let big = within(r, [5.5, 8.0]) * if i != 0 { 0.8 } else { 1.0 };
            let cx = p3[0] + (r() - 0.5) * 4.0;
            let cy = p3[1] + within(r, [1.0, 3.0]);
            let cz = p3[2] + (r() - 0.5) * 4.0;
            let c = [cx, cy, cz];
            let squash = within(r, [0.45, 0.6]);
            let seed = seed_of(r);
            blob(&mut m, CROWN, c, big, squash, 0.55, seed, if lod == 0 { 1 } else { 0 }, 6.0);
            height = height.max(c[1] + big * 0.6);
            reach = reach.max(hypot(&[c[0], c[2]]) + big);
            if lod == 0 {
                for _ in 0..3 {
                    let aa = r() * 6.283;
                    let d = big * within(r, [0.3, 0.8]);
                    let at = [c[0] + cos(aa) * d, c[1] - big * 0.35 - within(r, [2.0, 5.0]), c[2] + sin(aa) * d];
                    let tg = [cos(aa + 1.57), 0.0, sin(aa + 1.57)];
                    let w = within(r, [1.6, 2.4]);
                    let h = within(r, [3.0, 5.5]);
                    card(&mut m, DETAIL, at, tg, [0.0, 1.0, 0.0], w, h, [0.0, 0.0, 0.5, 1.0]);
                }
            }
        }
    }
    m.finish(height, reach, r0 * 0.9)
}

// ─── the reeds ───

fn reeds_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(3, variant));
    let r = &mut r;
    let mut m = M::default();
    let n = match variant {
        1 => [7, 4, 3][lod],
        2 => [10, 6, 3][lod],
        _ => [16, 8, 4][lod],
    };
    let tall = match variant {
        1 => [2.8, 4.2],
        2 => [0.9, 1.5],
        _ => [1.8, 2.9],
    };
    let (mut top, mut reach) = (0f64, 0f64);
    for k in 0..n {
        let a = r() * 6.283;
        let d = within(r, [0.0, if variant == 1 { 0.9 } else { 1.3 }]);
        let h = within(r, tall);
        let lean = within(r, [0.05, 0.22]);
        let at = [cos(a) * d, -0.2, sin(a) * d];
        let up = norm([cos(a) * lean, 1.0, sin(a) * lean]);
        let tg = [-sin(a), 0.0, cos(a)];
        if variant == 1 {
            // a cane: its stalk the body's, its leaves the detail's cards arching off it
            let along = |f: f64| [at[0] + up[0] * h * f, at[1] + up[1] * h * f, at[2] + up[2] * h * f];
            let tip = [at[0] + up[0] * h, at[1] + up[1] * h, at[2] + up[2] * h];
            tube(&mut m, BODY, &[at, along(0.33), along(0.66), tip], 0.06, 0.035, if lod == 0 { 4 } else { 3 }, 1);
            let leaves = [3, 2, 1][lod];
            for i in 0..leaves {
                let t = 0.45 + i as f64 * 0.18;
                let ang = a + i as f64 * 2.1;
                let base = along(t);
                let out = norm([cos(ang), 0.55, sin(ang)]);
                let lh = within(r, [1.1, 1.6]);
                card(&mut m, DETAIL, base, [-sin(ang), 0.0, cos(ang)], out, 0.5, lh, [0.5, 0.0, 0.75, 1.0]);
            }
        } else {
            // a reed: a blade, its head on one in three
            let w = if variant == 2 { 0.3 } else { within(r, [0.28, 0.42]) };
            let rect = if variant == 2 {
                [0.25, 0.0, 0.5, 0.6]
            } else if k % 3 == 0 {
                [0.0, 0.0, 0.25, 1.0]
            } else {
                [0.25, 0.0, 0.5, 1.0]
            };
            card(&mut m, DETAIL, at, tg, up, w, h, rect);
        }
        top = top.max(h);
        reach = reach.max(d + 0.5);
    }
    m.finish(top, reach, 0.0)
}

// ─── the vines ───

fn vines_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(4, variant));
    let r = &mut r;
    let mut m = M::default();
    let l = VINE_SPAN / 2.0;
    // the posts at the row's ends, a wire between
    let posts: &[f64] = if lod == 2 { &[-l] } else { &[-l, l] };
    for &x in posts {
        let rings = [ring(-0.4, 0.07, [x, 0.0]), ring(1.85, 0.06, [x, 0.0])];
        let o = SweepOpts { u_scale: 1.0, v_scale: 2.0, ..Default::default() };
        sweep(&mut m, BODY, &rings, if lod == 0 { 5 } else { 4 }, o);
    }
    // the foliage: a hedge along the wire, its top and sides lumpy
    let seg = [8, 4, 2][lod];
    let seed = seed_of(r);
    let lump = |i: usize, s: u32| 1.0 + 0.22 * blob_jitter(seed.wrapping_add(s), i as u32);
    let sec: Vec<[V3; 6]> = (0..=seg)
        .map(|i| {
            let x = -l + (2.0 * l * i as f64) / seg as f64;
            let w = 0.48 * lump(i, 1);
            let t = 1.55 + 0.28 * lump(i, 2);
            [
                [x, 0.42, -w * 0.7],
                [x, t * 0.62, -w],
                [x, t, -w * 0.45],
                [x, t, w * 0.45],
                [x, t * 0.62, w],
                [x, 0.42, w * 0.7],
            ]
        })
        .collect();
    for i in 0..seg {
        for f in 0..5 {
            let (a, b, c, d) = (sec[i][f], sec[i + 1][f], sec[i + 1][f + 1], sec[i][f + 1]);
            let out = [
                0.0,
                if f == 2 { 1.0 } else { 0.2 },
                if f < 2 {
                    -1.0
                } else if f > 2 {
                    1.0
                } else {
                    0.0
                },
            ];
            let lift = f as f64 * 0.3;
            let uv = |p: V3| [p[0] / 2.0, p[1] / 2.0 + lift];
            m.quad_out(CROWN, [a, b, c, d], [uv(a), uv(b), uv(c), uv(d)], out);
        }
    }
    // the hanging leaves and grapes: cards along both sides (LOD 0)
    if lod == 0 {
        for i in 0..6 {
            for side in [-1.0, 1.0] {
                let x = -l + (i as f64 + 0.5) * ((2.0 * l) / 6.0) + (r() - 0.5) * 0.4;
                card(
                    &mut m,
                    DETAIL,
                    [x, 0.25, side * 0.55],
                    [1.0, 0.0, 0.0],
                    [0.0, 1.0, side * 0.15],
                    0.9,
                    1.0,
                    [0.0, 0.0, 1.0, 1.0],
                );
            }
        }
    }
    m.finish(2.0, l * 1.05, 0.0)
}

// ─── the grove ───

struct GroveShape {
    trunk: [f64; 2],
    r0: [f64; 2],
    limbs: usize,
    spread: f64,
    rise: [f64; 2],
    blob: [f64; 2],
    squash: f64,
}
const GROVE: [GroveShape; 3] = [
    // round: cherry
    GroveShape {
        trunk: [2.4, 3.4],
        r0: [0.32, 0.42],
        limbs: 5,
        spread: 3.6,
        rise: [0.55, 0.9],
        blob: [2.4, 3.2],
        squash: 0.82,
    },
    // tall: ginkgo, aspen
    GroveShape {
        trunk: [2.4, 3.2],
        r0: [0.28, 0.36],
        limbs: 5,
        spread: 1.7,
        rise: [1.6, 2.6],
        blob: [1.8, 2.4],
        squash: 1.35,
    },
    // spreading: maple
    GroveShape {
        trunk: [2.2, 3.0],
        r0: [0.38, 0.5],
        limbs: 6,
        spread: 5.2,
        rise: [0.3, 0.55],
        blob: [2.6, 3.4],
        squash: 0.62,
    },
];

fn grove_mesh(variant: u32, lod: usize) -> LandMesh {
    let mut r = tree_rng(land_seed(5, variant));
    let r = &mut r;
    let mut m = M::default();
    let shape = &GROVE[variant as usize];
    let t_h = within(r, shape.trunk);
    let r0 = within(r, shape.r0);
    let sides = [8, 6, 4][lod];
    let lean = [lerp(-0.25, 0.25, r()), lerp(-0.25, 0.25, r())];
    let from = m.mark();
    let rings = [ring(-0.5, r0 * 1.25, [0.0, 0.0]), ring(0.4, r0 * 1.1, [0.0, 0.0]), ring(t_h, r0 * 0.82, lean)];
    let o = SweepOpts { u_scale: 1.0, v_scale: 2.0, cap_s: Some(BODY), ..Default::default() };
    sweep(&mut m, BODY, &rings, sides, o);
    m.part(0.0, 0.0, from);
    let n_l = if lod == 2 { shape.limbs.saturating_sub(2).max(3) } else { shape.limbs };
    let mut top = t_h;
    let mut reach = r0;
    let sub = if lod == 0 { 1 } else { 0 };
    for k in 0..n_l {
        let a = (k as f64 / n_l as f64) * 6.283 + r() * 0.8;
        let len = shape.spread * within(r, [0.75, 1.15]);
        let rise = within(r, shape.rise) * len;
        let p0 = [lean[0], t_h - 0.3, lean[1]];
        let p3 = [p0[0] + cos(a) * len, p0[1] + rise, p0[2] + sin(a) * len];
        if lod < 2 {
            let path = [
                p0,
                [p0[0] + cos(a) * len * 0.3, p0[1] + rise * 0.55, p0[2] + sin(a) * len * 0.3],
                [p0[0] + cos(a) * len * 0.7, p0[1] + rise * 0.9, p0[2] + sin(a) * len * 0.7],
                p3,
            ];
            tube(&mut m, BODY, &path, r0 * 0.55, r0 * 0.2, if lod == 0 { 5 } else { 3 }, if lod == 0 { 3 } else { 1 });
        }
        let big = within(r, shape.blob);
        let c = [p3[0], p3[1] + big * 0.35, p3[2]];
        let seed = seed_of(r);
        blob(&mut m, CROWN, c, big, shape.squash, 0.7, seed, sub, 3.0);
        top = top.max(c[1] + big * shape.squash * 1.16);
        reach = reach.max(hypot(&[c[0], c[2]]) + big * 1.16);
        if lod == 0 {
            for _ in 0..3 {
                let aa = r() * 6.283;
                let el = lerp(-0.6, 0.5, r());
                let d = [cos(aa) * cos(el), sin(el), sin(aa) * cos(el)];
                let at = [c[0] + d[0] * big * 0.85, c[1] + d[1] * big * shape.squash * 0.85, c[2] + d[2] * big * 0.85];
                let w = within(r, [1.6, 2.4]);
                let h = within(r, [1.3, 2.0]);
                let tg = norm([-sin(aa), 0.0, cos(aa)]);
                card(&mut m, DETAIL, at, tg, norm([d[0], d[1] + 0.4, d[2]]), w, h, [0.0, 0.0, 1.0, 1.0]);
            }
        }
    }
    // the leader's own mass over the trunk
    let big = within(r, shape.blob) * 1.1;
    let c = [lean[0], t_h + shape.spread * within(r, shape.rise) * 0.9 + big * 0.4, lean[1]];
    let seed = seed_of(r);
    blob(&mut m, CROWN, c, big, shape.squash, 0.7, seed, sub, 3.0);
    top = top.max(c[1] + big * shape.squash * 1.16);
    m.finish(top, reach, r0 * 1.1)
}

/// A kind's variant at a LOD (`kind` an index into LAND_KINDS), or None for a kind or variant past the lists (the
/// JS throws for an unknown kind).
pub fn land_prop_mesh(kind: usize, variant: u32, lod: usize) -> Option<LandMesh> {
    if variant >= *LAND_VARIANTS.get(kind)? {
        return None;
    }
    let lod = lod.min(LAND_LODS as usize - 1);
    Some(match kind {
        0 => parasol_mesh(variant, lod),
        1 => spire_mesh(variant, lod),
        2 => hist_mesh(variant, lod),
        3 => reeds_mesh(variant, lod),
        4 => vines_mesh(variant, lod),
        5 => grove_mesh(variant, lod),
        _ => return None,
    })
}
