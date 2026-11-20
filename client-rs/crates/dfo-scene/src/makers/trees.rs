//! The capitals' trees' kit (`src/world/capitalTrees.js`, with `src/world/jungle/grahtOakMesh.js`'s bezier,
//! icosphere and blobJitter): faceted columns, bent tubes, leaf masses and the sprays' crossed cards.

use super::js::{cos, hypot, sin, PI};
use super::meshkit::{MeshBuilder, Tex, Uv, V3};
use super::paint::rng;

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V3) -> V3 {
    let l = hypot(&a);
    let l = if l == 0.0 { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// grahtRng (mulberry32), the trees' draw stream.
pub fn tree_rng(seed: u32) -> impl FnMut() -> f64 {
    rng(seed)
}

/// A draw within [a, b].
pub fn within(r: &mut impl FnMut() -> f64, ab: [f64; 2]) -> f64 {
    lerp(ab[0], ab[1], r())
}

/// A cubic Bezier's point at t.
pub fn bezier(path: &[V3; 4], t: f64) -> V3 {
    let [a, b, c, d] = path;
    let u = 1.0 - t;
    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    std::array::from_fn(|i| w0 * a[i] + w1 * b[i] + w2 * c[i] + w3 * d[i])
}

/// A quad facing away from `from`.
#[allow(clippy::too_many_arguments)]
pub fn facet(mb: &mut MeshBuilder, tex: Tex, a: V3, b: V3, c: V3, d: V3, from: V3, uv: Option<[Uv; 4]>) {
    let mut n = unit(add(cross(sub(b, a), sub(c, a)), cross(sub(c, a), sub(d, a))));
    let mid = scale(add(add(a, b), add(c, d)), 0.25);
    if dot(n, sub(mid, from)) < 0.0 {
        n = scale(n, -1.0);
    }
    match uv {
        Some(uv) => mb.quad_uv(tex, a, b, c, d, n, uv),
        None => mb.quad(tex, a, b, c, d, n),
    }
}

/// A triangle facing away from `from`.
pub fn facet3(mb: &mut MeshBuilder, tex: Tex, a: V3, b: V3, c: V3, from: V3) {
    let mut n = unit(cross(sub(b, a), sub(c, a)));
    if dot(n, sub(scale(add(add(a, b), c), 1.0 / 3.0), from)) < 0.0 {
        n = scale(n, -1.0);
    }
    mb.tri(tex, a, b, c, n);
}

/// column's options.
pub struct Column<'a> {
    pub sides: u32,
    pub flute: &'a dyn Fn(u32, f64) -> f64,
    pub twist: f64,
    pub axis: &'a dyn Fn(f64) -> [f64; 2],
    pub crown: f64,
}

/// A faceted column through `levels` ([y, r] up), each ring about `axis(y)`.
pub fn column(mb: &mut MeshBuilder, tex: Tex, levels: &[[f64; 2]], o: &Column) -> Vec<Vec<V3>> {
    let sides = o.sides;
    let rings: Vec<Vec<V3>> = levels
        .iter()
        .map(|&[y, r]| {
            let [ax, az] = (o.axis)(y);
            (0..sides)
                .map(|i| {
                    let a = (i as f64 / sides as f64) * PI * 2.0 + o.twist * y;
                    let rr = r * (o.flute)(i, y);
                    [ax + cos(a) * rr, y, az + sin(a) * rr]
                })
                .collect()
        })
        .collect();
    let s = sides as usize;
    for l in 0..rings.len().saturating_sub(1) {
        let y = (levels[l][0] + levels[l + 1][0]) / 2.0;
        let [ax, az] = (o.axis)(y);
        let from = [ax, y, az];
        for i in 0..s {
            let (a, b) = (rings[l][i], rings[l][(i + 1) % s]);
            let (c, d) = (rings[l + 1][(i + 1) % s], rings[l + 1][i]);
            facet(mb, tex, a, b, c, d, from, None);
        }
    }
    if o.crown > 0.0 {
        let top = levels[levels.len() - 1][0];
        let [ax, az] = (o.axis)(top);
        let tip = [ax, top + o.crown, az];
        let last = &rings[rings.len() - 1];
        for i in 0..s {
            facet3(mb, tex, last[i], last[(i + 1) % s], tip, [ax, top, az]);
        }
    }
    rings
}

/// tube's options.
#[derive(Clone, Copy)]
pub struct Tube {
    pub sides: u32,
    pub segs: u32,
    pub tip: f64,
}

/// A tube along a cubic Bezier from radius r0 to r1, its end closed in a point `tip` past it.
pub fn tube(mb: &mut MeshBuilder, tex: Tex, path: &[V3; 4], r0: f64, r1: f64, o: Tube) -> Vec<V3> {
    let (sides, segs) = (o.sides as usize, o.segs);
    struct Ring {
        c: V3,
        dir: V3,
        pts: Vec<V3>,
    }
    let mut rings = Vec::new();
    let mut e1: Option<V3> = None;
    for k in 0..=segs {
        let t = k as f64 / segs as f64;
        let p = bezier(path, t);
        let dir = unit(sub(bezier(path, 1f64.min(t + 0.01)), bezier(path, 0f64.max(t - 0.01))));
        let rf = e1.unwrap_or(if dir[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] });
        let e = unit(sub(rf, scale(dir, dot(rf, dir))));
        e1 = Some(e);
        let e2 = cross(dir, e);
        let r = lerp(r0, r1, t);
        let pts = (0..sides)
            .map(|i| {
                let a = (i as f64 / sides as f64) * PI * 2.0;
                add(p, add(scale(e, cos(a) * r), scale(e2, sin(a) * r)))
            })
            .collect();
        rings.push(Ring { c: p, dir, pts });
    }
    for k in 0..segs as usize {
        let (a, b) = (&rings[k], &rings[k + 1]);
        let from = scale(add(a.c, b.c), 0.5);
        for i in 0..sides {
            facet(mb, tex, a.pts[i], a.pts[(i + 1) % sides], b.pts[(i + 1) % sides], b.pts[i], from, None);
        }
    }
    let e = &rings[segs as usize];
    let end = add(e.c, scale(e.dir, o.tip));
    for i in 0..sides {
        facet3(mb, tex, e.pts[i], e.pts[(i + 1) % sides], end, sub(e.c, scale(e.dir, 1.0)));
    }
    rings.iter().map(|g| g.c).collect()
}

/// An icosphere's unit vertices and faces, subdivided `n` times, its faces wound outward.
pub fn icosphere(n: u32) -> (Vec<V3>, Vec<[usize; 3]>) {
    let norm = |a: V3| {
        let l = hypot(&a);
        [a[0] / l, a[1] / l, a[2] / l]
    };
    let t = (1.0 + 5f64.sqrt()) / 2.0;
    let mut v: Vec<V3> = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .into_iter()
    .map(norm)
    .collect();
    let mut f: Vec<[usize; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..n {
        let mut mid = std::collections::HashMap::new();
        let mut nf = Vec::new();
        let mut m = |a: usize, b: usize, v: &mut Vec<V3>| {
            let key = (a.min(b), a.max(b));
            *mid.entry(key).or_insert_with(|| {
                let p = [(v[a][0] + v[b][0]) / 2.0, (v[a][1] + v[b][1]) / 2.0, (v[a][2] + v[b][2]) / 2.0];
                v.push(norm(p));
                v.len() - 1
            })
        };
        for &[a, b, c] in &f {
            let ab = m(a, b, &mut v);
            let bc = m(b, c, &mut v);
            let ca = m(c, a, &mut v);
            nf.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        f = nf;
    }
    let f = f
        .into_iter()
        .map(|[a, b, c]| {
            let cr = cross(sub(v[b], v[a]), sub(v[c], v[a]));
            if dot(cr, v[a]) >= 0.0 {
                [a, b, c]
            } else {
                [a, c, b]
            }
        })
        .collect();
    (v, f)
}

/// A vertex's push for a mass, in [-1, 1].
pub fn blob_jitter(seed: u32, i: u32) -> f64 {
    let mut h = (seed ^ (i.wrapping_add(1)).wrapping_mul(0x27d4eb2d)).wrapping_mul(0x165667b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85ebca77);
    (h ^ (h >> 13)) as f64 / 2147483648.0 - 1.0
}

/// A leaf mass: its middle, radius and law (mass's `point`).
#[derive(Clone, Copy)]
pub struct Mass {
    pub c: V3,
    pub r: f64,
    pub squash: f64,
    pub under: f64,
    pub push: f64,
    pub seed: u32,
}

impl Mass {
    pub fn point(&self, d: V3, j: f64) -> V3 {
        let k = 1.0 + self.push * j;
        let y = if d[1] < 0.0 { d[1] * self.under } else { d[1] };
        [self.c[0] + d[0] * self.r * k, self.c[1] + y * self.r * self.squash * k, self.c[2] + d[2] * self.r * k]
    }
}

/// A faceted leaf mass at c: an icosphere `detail` times subdivided, its corners pushed by their seed.
pub fn mass(mb: &mut MeshBuilder, tex: Tex, m: Mass, detail: u32) -> Mass {
    let (v, f) = icosphere(detail);
    let pts: Vec<V3> = v.iter().enumerate().map(|(i, &d)| m.point(d, blob_jitter(m.seed, i as u32))).collect();
    for [i, j, k] in f {
        facet3(mb, tex, pts[i], pts[j], pts[k], m.c);
    }
    m
}

/// Whether a spray's four corners may hang.
pub type Keep = dyn Fn(&[V3; 4]) -> bool;

/// cards' options.
pub struct Cards<'a> {
    pub n: u32,
    pub size: [f64; 2],
    pub aspect: f64,
    pub elev: [f64; 2],
    pub hang: f64,
    pub base: f64,
    pub u: [f64; 2],
    pub seed: u32,
    pub crossed: bool,
    pub keep: Option<&'a Keep>,
}

impl Default for Cards<'_> {
    fn default() -> Self {
        Cards {
            n: 0,
            size: [1.0, 1.0],
            aspect: 1.0,
            elev: [-1.05, 0.35],
            hang: 0.35,
            base: 0.28,
            u: [0.0, 1.0],
            seed: 0,
            crossed: false,
            keep: None,
        }
    }
}

/// A mass's sprays: `n` cards (crossed pairs where `crossed`) hung off its surface, each whole or not at all.
pub fn cards(mb: &mut MeshBuilder, tex: Tex, m: &Mass, o: &Cards) -> u32 {
    let mut r = tree_rng(m.seed ^ 0x5bd1e995 ^ o.seed);
    let mut hung = 0;
    for _ in 0..o.n {
        let az = r() * PI * 2.0;
        let el = within(&mut r, o.elev);
        let s = within(&mut r, o.size);
        let tilt = (r() - 0.5) * 0.6;
        let d = [cos(az) * cos(el), sin(el), sin(az) * cos(el)];
        let at = m.point(d, 0.6);
        let out = unit([d[0], d[1] - o.hang, d[2]]);
        let t0 = [-sin(az), tilt, cos(az)];
        let tg = unit(sub(t0, scale(out, dot(t0, out))));
        let c0 = sub(at, scale(out, s * o.base));
        let sides: Vec<V3> = if o.crossed { vec![tg, unit(cross(out, tg))] } else { vec![tg] };
        let spray: Vec<(V3, [V3; 4])> = sides
            .into_iter()
            .map(|side| {
                let p = |x: f64, y: f64| add(c0, add(scale(side, x * s * o.aspect), scale(out, y * s)));
                (side, [p(-0.5, 0.0), p(0.5, 0.0), p(0.5, 1.0), p(-0.5, 1.0)])
            })
            .collect();
        if o.keep.is_some_and(|k| !spray.iter().all(|(_, c)| k(c))) {
            continue;
        }
        for (side, c) in spray {
            let uv = [[o.u[0], 0.0], [o.u[1], 0.0], [o.u[1], 1.0], [o.u[0], 1.0]];
            mb.sheet(tex, c[0], c[1], c[2], c[3], unit(cross(side, out)), uv);
            hung += 1;
        }
    }
    hung
}

/// buttress's options.
#[derive(Clone, Copy)]
pub struct Buttress {
    pub x: f64,
    pub z: f64,
    pub angle: f64,
    pub inner: f64,
    pub reach: f64,
    pub top: f64,
    pub sink: f64,
    pub thick: [f64; 2],
    pub snake: f64,
    pub steps: u32,
}

/// A buttress root at `angle` from (x, z): a fin from `inner` out to `reach`, its top falling from `top` on the trunk to
/// `sink` under the ground, `thick` across at its two ends, winding `snake` off its line. Answers its foot [x, z].
pub fn buttress(mb: &mut MeshBuilder, tex: Tex, o: &Buttress) -> [f64; 2] {
    let rad = [cos(o.angle), 0.0, sin(o.angle)];
    let tan = [-sin(o.angle), 0.0, cos(o.angle)];
    let top_at = |s: f64| o.top * libm::pow(1.0 - s, 1.6) - o.sink * s;
    struct Sec {
        lo: [V3; 2],
        hi: [V3; 2],
        d: f64,
    }
    let sec: Vec<Sec> = (0..=o.steps)
        .map(|k| {
            let s = k as f64 / o.steps as f64;
            let d = lerp(o.inner, o.reach, s);
            let t = lerp(o.thick[0], o.thick[1], s) / 2.0;
            let sn = o.snake * sin(PI * (s * 1.15).min(1.0));
            let p = |side: f64, y: f64| {
                [o.x + rad[0] * d + tan[0] * (side * t + sn), y, o.z + rad[2] * d + tan[2] * (side * t + sn)]
            };
            let hy = (-o.sink).max(top_at(s));
            Sec { lo: [p(-1.0, -o.sink), p(1.0, -o.sink)], hi: [p(-1.0, hy), p(1.0, hy)], d }
        })
        .collect();
    for w in sec.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for side in [0, 1] {
            let off = if side == 1 { -50.0 } else { 50.0 };
            let from = [
                o.x + (rad[0] * (a.d + b.d)) / 2.0 + tan[0] * off,
                0.0,
                o.z + (rad[2] * (a.d + b.d)) / 2.0 + tan[2] * off,
            ];
            facet(mb, tex, a.lo[side], b.lo[side], b.hi[side], a.hi[side], from, None);
        }
        let from = [o.x + (rad[0] * (a.d + b.d)) / 2.0, -1e3, o.z + (rad[2] * (a.d + b.d)) / 2.0];
        facet(mb, tex, a.hi[0], b.hi[0], b.hi[1], a.hi[1], from, None);
    }
    [o.x + rad[0] * o.reach, o.z + rad[2] * o.reach]
}

/// A liana hung from `top`: two crossed strips `width` across and `length` long, turned `turn`, its picture's columns
/// `u` repeated down it every `per` metres.
#[allow(clippy::too_many_arguments)]
pub fn liana(mb: &mut MeshBuilder, tex: Tex, top: V3, length: f64, width: f64, turn: f64, u: [f64; 2], per: f64) {
    let rep = length / per;
    for a in [turn, turn + PI / 2.0] {
        let (dx, dz) = ((cos(a) * width) / 2.0, (sin(a) * width) / 2.0);
        let b = [top[0], top[1] - length, top[2]];
        mb.sheet(
            tex,
            [b[0] - dx, b[1], b[2] - dz],
            [b[0] + dx, b[1], b[2] + dz],
            [top[0] + dx, top[1], top[2] + dz],
            [top[0] - dx, top[1], top[2] - dz],
            unit([-dz, 0.0, dx]),
            [[u[0], 0.0], [u[1], 0.0], [u[1], rep], [u[0], rep]],
        );
    }
}
