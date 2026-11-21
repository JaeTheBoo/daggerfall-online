//! The graht-oak's mesh law (src/world/jungle/grahtOakMesh.js), the half the host and the bodies read and that
//! dfo-scene's `jungle::graht` does not already hold: the per-LOD detail (GRAHT_DETAIL), the submeshes' order
//! (GRAHT_SUBS), the trunk's axis (trunkAxis) and the buttress's whole section (finSection's snake, inner edge and
//! thicknesses), and the trunk's radius on V8's Math.pow and Math.exp ([`trunk_radius`]: dfo-scene's
//! `graht_trunk_radius` runs libm's and can land an ulp off). The seed is dfo-scene's (`graht_seed`). The whole
//! skeleton (grahtSkeleton: limbs, forks, masses, lianas, roots, flutes) is [`graht_tree`], and the mesh (grahtOakMesh,
//! its builder, icosphere, blobPoint, blobJitter, mergedBlobs, leafUv and tube) is [`graht_oak_mesh`].

// the JS's own literals (6.283, 6.283185307, 3.1416): the draws round as its do
#![allow(clippy::approx_constant)]

use dfo_motor::camera::pow;
use dfo_motor::jsmath::{cos, exp, hypot2, hypot3, sin};
use dfo_scene::jungle::graht::{Fin, Trunk};

pub use dfo_scene::jungle::graht::GRAHT_VARIANTS;
/// The LODs every variant is made at.
pub const GRAHT_LODS: usize = 3;
/// A mesh's submeshes, in order: its bark, its leaves (the crown's masses) and its cards (cut by their alpha).
pub const GRAHT_SUBS: [&str; 3] = ["bark", "leaves", "cards"];
/// GRAHT_SHAPE.fins.thick: a buttress's thickness at the trunk and at its edge (m).
const FIN_THICK: [f64; 2] = [3.4, 0.9];

/// One LOD's detail: the trunk's sides, a limb's sides and segments, a mass's subdivisions, and what it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    pub trunk_sides: u32,
    pub limb_sides: u32,
    pub limb_segments: u32,
    pub blob_sub: u32,
    pub roots: bool,
    pub fins: bool,
    pub cards: u32,
    pub vines: bool,
    pub merged: bool,
    pub forks: bool,
}

/// GRAHT_DETAIL, by LOD.
pub const GRAHT_DETAIL: [Detail; GRAHT_LODS] = [
    Detail {
        trunk_sides: 16,
        limb_sides: 6,
        limb_segments: 6,
        blob_sub: 1,
        roots: true,
        fins: true,
        cards: 7,
        vines: true,
        merged: false,
        forks: true,
    },
    Detail {
        trunk_sides: 10,
        limb_sides: 5,
        limb_segments: 4,
        blob_sub: 0,
        roots: false,
        fins: true,
        cards: 2,
        vines: false,
        merged: false,
        forks: true,
    },
    Detail {
        trunk_sides: 6,
        limb_sides: 3,
        limb_segments: 1,
        blob_sub: 0,
        roots: false,
        fins: false,
        cards: 0,
        vines: false,
        merged: true,
        forks: false,
    },
];

/// trunkAxis: the trunk's axis at height y (its gentle lean, nothing at the ground).
pub fn trunk_axis(t: &Trunk, y: f64) -> [f64; 3] {
    let yy = y.max(0.0);
    [
        t.lean[0] * (sin(yy / t.lean_k[0] + t.lean_p[0]) - sin(t.lean_p[0])),
        y,
        t.lean[1] * (sin(yy / t.lean_k[1] + t.lean_p[1]) - sin(t.lean_p[1])),
    ]
}

/// finSection's whole answer at `u` (0 the foot, 1 the top on the trunk).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FinSection {
    /// the height and how far the edge stands from the trunk's axis
    pub y: f64,
    pub out: f64,
    /// how far the edge snakes sideways
    pub sn: f64,
    /// where the inner edge stands inside the trunk
    pub inner: f64,
    /// the half thickness at the trunk and at the edge
    pub ti: f64,
    pub to: f64,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// grahtTrunkRadius: the trunk's radius at height y, before its flutes (the column's taper and the ground's flare).
pub fn trunk_radius(t: &Trunk, y: f64) -> f64 {
    let yy = y.max(0.0);
    if yy >= t.crown_from {
        return lerp(t.r_crown, t.r_top, 1f64.min((yy - t.crown_from) / (t.leader_top - t.crown_from)));
    }
    t.r_crown + (t.r0 - t.r_crown) * pow(1.0 - yy / t.crown_from, 1.4) + t.flare * exp(-yy / t.flare_h)
}

/// finSection: a buttress's cross-section at `u`.
pub fn fin_section_full(t: &Trunk, f: &Fin, u: f64) -> FinSection {
    let y = -3.0 + (f.rise + 3.0) * u;
    let r0 = trunk_radius(t, y);
    let out = r0 + (f.reach - r0) * pow(1.0 - u, 1.7);
    let sn = f.snake * sin(std::f64::consts::PI * 1f64.min((1.0 - u) * 1.2));
    let ti = lerp(FIN_THICK[0], FIN_THICK[0] * 0.55, u) / 2.0;
    FinSection { y, out, sn, inner: r0 * 0.62, ti, to: lerp(FIN_THICK[1], ti * 1.6, u) / 2.0 }
}

// ─── the whole skeleton and the mesh (grahtOakMesh.js grahtSkeleton, grahtOakMesh and its builders) ───

type V3 = [f64; 3];
const TAU_JS: f64 = 6.283185307;

/// GRAHT_SHAPE's numbers the mesh reads past the section's: a mass's flat underside and corner push, the cards'
/// size, a liana's width and a root's radius.
const BLOB_UNDER: f64 = 0.62;
const BLOB_JITTER: f64 = 0.14;
const CARD_SIZE: [f64; 2] = [9.0, 14.0];
const VINE_WIDTH: f64 = 1.7;
const ROOT_R: f64 = 1.15;

/// A buttress whole: its section's law and the surface root past its foot (its reach and its turn off the line).
#[derive(Clone, Copy, Debug)]
pub struct FinWhole {
    pub fin: Fin,
    pub root: f64,
    pub root_turn: f64,
}

/// A limb's fork: its path, its radius at its root and its tip, and where along the limb it leaves.
#[derive(Clone, Debug)]
pub struct Fork {
    pub path: [V3; 4],
    pub r0: f64,
    pub r1: f64,
    pub at: f64,
}

/// A limb: its path off the trunk, its radii, its heading and length, and its two forks.
#[derive(Clone, Debug)]
pub struct Limb {
    pub path: [V3; 4],
    pub r0: f64,
    pub r1: f64,
    pub az: f64,
    pub len: f64,
    pub forks: Vec<Fork>,
}

/// A crown's mass: its middle, radius, squash, its limb (-1 the leader's) and its own seed.
#[derive(Clone, Copy, Debug)]
pub struct Blob {
    pub c: V3,
    pub r: f64,
    pub squash: f64,
    pub limb: i32,
    pub seed: u32,
}

/// A liana: where it hangs from, how long it is and its turn.
#[derive(Clone, Copy, Debug)]
pub struct Vine {
    pub top: V3,
    pub length: f64,
    pub turn: f64,
}

/// grahtSkeleton whole: the trunk (with its twist, flutes and sink), the buttresses, limbs, masses and lianas.
#[derive(Clone, Debug)]
pub struct GrahtTree {
    pub trunk: Trunk,
    pub sink: f64,
    pub twist: f64,
    pub flutes: f64,
    pub flute_phase: f64,
    pub fins: Vec<FinWhole>,
    pub limbs: Vec<Limb>,
    pub blobs: Vec<Blob>,
    pub vines: Vec<Vine>,
    pub height: f64,
    pub crown_r: f64,
}

/// grahtRng: mulberry32 on the variant's seed.
pub fn graht_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_add(0x6d2b79f5);
        let mut t = s;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

fn within(r: &mut impl FnMut() -> f64, ab: [f64; 2]) -> f64 {
    lerp(ab[0], ab[1], r())
}

/// `Math.round` (half up).
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// bezier: a cubic's point at t.
pub fn bezier(path: &[V3; 4], t: f64) -> V3 {
    let [a, b, c, d] = path;
    let u = 1.0 - t;
    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    std::array::from_fn(|i| w0 * a[i] + w1 * b[i] + w2 * c[i] + w3 * d[i])
}

/// grahtSkeleton: every number a variant's meshes are made from, drawn once from its seed.
pub fn graht_tree(variant: usize) -> GrahtTree {
    let mut rr = graht_rng(dfo_scene::jungle::graht::graht_seed(variant));
    let r = &mut rr;
    let r0 = within(r, [8.6, 10.2]);
    let r_crown = within(r, [4.8, 5.8]);
    let crown_from = within(r, [74.0, 88.0]);
    let leader_top = within(r, [140.0, 158.0]);
    let lean = [3.5 * (r() * 2.0 - 1.0), 3.5 * (r() * 2.0 - 1.0)];
    let lean_k = [lerp(55.0, 90.0, r()), lerp(55.0, 90.0, r())];
    let lean_p = [r() * 6.283, r() * 6.283];
    let twist = lerp(-0.004, 0.004, r());
    let flutes = js_round(lerp(5.0, 8.0, r()));
    let flute_phase = r() * 6.283;
    let trunk =
        Trunk { r0, r_crown, r_top: 1.6, crown_from, leader_top, flare: 3.2, flare_h: 9.0, lean, lean_k, lean_p };
    let n_fins = js_round(within(r, [6.0, 8.0])) as usize;
    let fin0 = r() * 6.283;
    let mut fins = Vec::new();
    for k in 0..n_fins {
        let angle = fin0 + (k as f64 + (r() - 0.5) * 0.55) * (TAU_JS / n_fins as f64);
        let reach = within(r, [20.0, 24.5]);
        let rise = within(r, [20.0, 32.0]);
        let snake = 3.0 * (r() * 2.0 - 1.0);
        let root = within(r, [5.0, 11.0]);
        let root_turn = (r() - 0.5) * 0.9;
        fins.push(FinWhole { fin: Fin { angle, reach, rise, snake }, root, root_turn });
    }
    let n_limbs = js_round(within(r, [7.0, 8.0])) as usize;
    let limb0 = r() * 6.283;
    let span = leader_top - crown_from;
    let (mut limbs, mut blobs, mut vines) = (Vec::new(), Vec::new(), Vec::new());
    let blob_at = |r: &mut dyn FnMut() -> f64, blobs: &mut Vec<Blob>, c: V3, limb: i32, scale_r: f64| {
        let rad = lerp(16.0, 24.0, r()) * scale_r;
        let squash = lerp(0.42, 0.52, r());
        let seed = (r() * 4294967296.0) as u64 as u32;
        blobs.push(Blob { c, r: rad, squash, limb, seed });
    };
    for k in 0..n_limbs {
        let at = lerp(0.0, 0.62, (k as f64 + r() * 0.8) / n_limbs as f64);
        let y0 = crown_from + at * span;
        let az = limb0 + (k as f64 + (r() - 0.5) * 0.6) * (TAU_JS / n_limbs as f64) * 2.618;
        let len = within(r, [50.0, 70.0]) * (1.0 - 0.35 * at);
        let rise = within(r, [0.28, 0.5]);
        let base = trunk_axis(&trunk, y0);
        let h = [cos(az), 0.0, sin(az)];
        let p0 = [base[0], y0, base[2]];
        let p1 = [p0[0] + h[0] * len * 0.38, y0 + len * rise * 0.5, p0[2] + h[2] * len * 0.38];
        let p2 = [p0[0] + h[0] * len * 0.78, y0 + len * rise * 0.86, p0[2] + h[2] * len * 0.78];
        let p3 = [p0[0] + h[0] * len, y0 + len * rise, p0[2] + h[2] * len];
        let mut limb = Limb { path: [p0, p1, p2, p3], r0: within(r, [2.4, 3.1]), r1: 0.7, az, len, forks: Vec::new() };
        for t in [0.5, 0.82] {
            let ft = t + (r() - 0.5) * 0.08;
            let side = if r() < 0.5 { -1.0 } else { 1.0 };
            let faz = az + side * within(r, [0.55, 0.95]);
            let flen = len * within(r, [0.36, 0.5]);
            let frise = within(r, [0.3, 0.6]);
            let q0 = bezier(&limb.path, ft);
            let fh = [cos(faz), 0.0, sin(faz)];
            let q3 = [q0[0] + fh[0] * flen, q0[1] + flen * frise, q0[2] + fh[2] * flen];
            let q1 = [q0[0] + fh[0] * flen * 0.4, q0[1] + flen * frise * 0.25, q0[2] + fh[2] * flen * 0.4];
            let q2 = [q0[0] + fh[0] * flen * 0.75, q0[1] + flen * frise * 0.7, q0[2] + fh[2] * flen * 0.75];
            limb.forks.push(Fork { path: [q0, q1, q2, q3], r0: limb.r0 * lerp(0.82, 0.62, ft), r1: 0.5, at: ft });
        }
        let tip = limb.path[3];
        for i in 0..2 {
            let a = r() * 6.283;
            let d = lerp(3.0, 11.0, r());
            let c = [tip[0] + cos(a) * d, tip[1] + lerp(1.0, 6.0, r()), tip[2] + sin(a) * d];
            blob_at(r, &mut blobs, c, k as i32, if i != 0 { 0.88 } else { 1.08 });
        }
        let mid = bezier(&limb.path, lerp(0.42, 0.6, r()));
        let c = [mid[0], mid[1] + lerp(6.0, 11.0, r()), mid[2]];
        blob_at(r, &mut blobs, c, k as i32, 0.85);
        for f in &limb.forks {
            let e = f.path[3];
            for i in 0..2 {
                let a = r() * 6.283;
                let d = lerp(2.0, 9.0, r());
                let c = [e[0] + cos(a) * d, e[1] + lerp(1.0, 6.0, r()), e[2] + sin(a) * d];
                blob_at(r, &mut blobs, c, k as i32, if i != 0 { 0.8 } else { 0.96 });
            }
        }
        for _ in 0..2 {
            let p = bezier(&limb.path, lerp(0.3, 0.92, r()));
            let length = within(r, [14.0, 36.0]);
            vines.push(Vine { top: [p[0], p[1] - limb.r0 * 0.5, p[2]], length, turn: r() * 3.1416 });
        }
        limbs.push(limb);
    }
    let top = trunk_axis(&trunk, leader_top);
    for i in 0..3 {
        let a = r() * 6.283 + i as f64 * 2.09;
        let d = lerp(5.0, 12.0, r());
        let c = [top[0] + cos(a) * d, leader_top + lerp(2.0, 10.0, r()), top[2] + sin(a) * d];
        let rad = within(r, [16.0, 24.0]) * 1.05;
        let squash = within(r, [0.42, 0.52]);
        let seed = (r() * 4294967296.0) as u64 as u32;
        blobs.push(Blob { c, r: rad, squash, limb: -1, seed });
    }
    let (mut height, mut crown_r) = (0f64, 0f64);
    for b in &blobs {
        height = height.max(b.c[1] + b.r * b.squash);
        crown_r = crown_r.max(hypot2(b.c[0], b.c[2]) + b.r);
    }
    GrahtTree { trunk, sink: 9.0, twist, flutes, flute_phase, fins, limbs, blobs, vines, height, crown_r }
}

/// trunkSurface: the trunk's surface radius at (y, angle), its flutes and ridges over its radius.
pub fn trunk_surface(g: &GrahtTree, y: f64, a: f64) -> f64 {
    trunk_radius(&g.trunk, y)
        * (1.0
            + 0.05 * sin(g.flutes * a + g.flute_phase + y * 0.03)
            + 0.025 * sin(3.0 * a - y * 0.05 + g.flute_phase * 2.0))
}

fn norm(a: V3) -> V3 {
    let l = hypot3(a[0], a[1], a[2]);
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

/// icosphere: unit vertices and faces subdivided `n` times, wound outward.
pub fn icosphere(n: u32) -> (Vec<V3>, Vec<[usize; 3]>) {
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
        let mut mid: std::collections::HashMap<(usize, usize), usize> = std::collections::HashMap::new();
        let mut nf = Vec::new();
        let mut m = |a: usize, b: usize, v: &mut Vec<V3>| {
            let key = (a.min(b), a.max(b));
            *mid.entry(key).or_insert_with(|| {
                let p = norm([(v[a][0] + v[b][0]) / 2.0, (v[a][1] + v[b][1]) / 2.0, (v[a][2] + v[b][2]) / 2.0]);
                v.push(p);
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
        .map(
            |[a, b, c]| if dot(cross(sub3(v[b], v[a]), sub3(v[c], v[a])), v[a]) >= 0.0 { [a, b, c] } else { [a, c, b] },
        )
        .collect();
    (v, f)
}

/// blobPoint: a mass's vertex, the unit direction `d` pushed by its own `j`, its underside flattened.
pub fn blob_point(b: &Blob, d: V3, j: f64) -> V3 {
    let k = 1.0 + BLOB_JITTER * j;
    let y = if d[1] < 0.0 { d[1] * BLOB_UNDER } else { d[1] };
    [b.c[0] + d[0] * b.r * k, b.c[1] + y * b.r * b.squash * k, b.c[2] + d[2] * b.r * k]
}

/// blobJitter: a vertex's push for a mass, in [-1, 1].
pub fn blob_jitter(seed: u32, i: usize) -> f64 {
    let mut h = (seed ^ (i as u32 + 1).wrapping_mul(0x27d4eb2d)).wrapping_mul(0x165667b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85ebca77);
    f64::from(h ^ (h >> 13)) / 2147483648.0 - 1.0
}

/// mergedBlobs: LOD 2's one mass a limb, their middle and reach, in the limbs' first-met order.
fn merged_blobs(g: &GrahtTree) -> Vec<Blob> {
    let mut groups: Vec<(i32, Vec<&Blob>)> = Vec::new();
    for b in &g.blobs {
        match groups.iter_mut().find(|(l, _)| *l == b.limb) {
            Some((_, list)) => list.push(b),
            None => groups.push((b.limb, vec![b])),
        }
    }
    groups
        .into_iter()
        .map(|(limb, list)| {
            let n = list.len() as f64;
            let mut c = [0.0; 3];
            for b in &list {
                for i in 0..3 {
                    c[i] += b.c[i] / n;
                }
            }
            let (mut reach, mut squash) = (0f64, 0.0);
            for b in &list {
                reach = reach.max(hypot2(b.c[0] - c[0], b.c[2] - c[2]) + b.r * 0.8);
                squash += b.squash / n;
            }
            Blob { c, r: reach, squash: squash * 0.75, limb, seed: list[0].seed }
        })
        .collect()
}

/// The builder: three vertices a face in three submeshes (bark, leaves, cards).
#[derive(Default)]
struct Builder {
    subs: [(Vec<f64>, Vec<f64>, Vec<f64>); 3],
}

type Uv = [f64; 2];

impl Builder {
    fn tri(&mut self, s: usize, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let (u, v) = (sub3(b, a), sub3(c, a));
        let n = cross(u, v);
        let l = hypot3(n[0], n[1], n[2]);
        if !(l > 1e-9) {
            return;
        }
        let n = [n[0] / l, n[1] / l, n[2] / l];
        let m = &mut self.subs[s];
        m.0.extend(a.iter().chain(&b).chain(&c));
        m.1.extend(n.iter().chain(&n).chain(&n));
        m.2.extend(ua.iter().chain(&ub).chain(&uc));
    }
    #[allow(clippy::too_many_arguments)]
    fn quad(&mut self, s: usize, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv) {
        self.tri(s, a, b, c, ua, ub, uc);
        self.tri(s, a, c, d, ua, uc, ud);
    }
    #[allow(clippy::too_many_arguments)]
    fn quad_out(&mut self, s: usize, p: [V3; 4], u: [Uv; 4], out: V3) {
        let [a, b, c, d] = p;
        if dot(cross(sub3(b, a), sub3(c, a)), out) >= 0.0 {
            self.quad(s, a, b, c, d, u[0], u[1], u[2], u[3]);
        } else {
            self.quad(s, a, d, c, b, u[0], u[3], u[2], u[1]);
        }
    }

    /// tube: `sides` round a cubic path, radius r0 to r1, `segs` segments, capped at its end (12 m a picture).
    #[allow(clippy::too_many_arguments)]
    fn tube(&mut self, s: usize, path: &[V3; 4], r0: f64, r1: f64, sides: u32, segs: u32) {
        let mut rings: Vec<(Vec<V3>, f64, V3)> = Vec::new();
        let (mut len, mut last): (f64, Option<V3>) = (0.0, None);
        for k in 0..=segs {
            let tt = f64::from(k) / f64::from(segs);
            let p = bezier(path, tt);
            let q = bezier(path, 1f64.min(tt + 0.01));
            let q0 = bezier(path, 0f64.max(tt - 0.01));
            let dir = norm(sub3(q, q0));
            let side = if dir[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            let e1 = norm(cross(dir, side));
            let e2 = cross(e1, dir);
            let r = lerp(r0, r1, tt);
            if let Some(l) = last {
                len += hypot3(p[0] - l[0], p[1] - l[1], p[2] - l[2]);
            }
            last = Some(p);
            let pts = (0..=sides)
                .map(|i| {
                    let a = f64::from(i) / f64::from(sides) * TAU_JS;
                    let (ca, sa) = (cos(a), sin(a));
                    std::array::from_fn(|j| p[j] + (e1[j] * ca + e2[j] * sa) * r)
                })
                .collect();
            rings.push((pts, len / 12.0, p));
        }
        for k in 0..segs as usize {
            let (ap, av, ac) = &rings[k];
            let (bp, bv, _) = &rings[k + 1];
            for i in 0..sides as usize {
                let (u0, u1) = (i as f64 / f64::from(sides), (i + 1) as f64 / f64::from(sides));
                let (a, b, c, d) = (ap[i], bp[i], bp[i + 1], ap[i + 1]);
                let cr = cross(sub3(b, a), sub3(c, a));
                let mid = [(a[0] + c[0]) / 2.0 - ac[0], (a[1] + c[1]) / 2.0 - ac[1], (a[2] + c[2]) / 2.0 - ac[2]];
                if dot(cr, mid) >= 0.0 {
                    self.quad(s, a, b, c, d, [u0, *av], [u0, *bv], [u1, *bv], [u1, *av]);
                } else {
                    self.quad(s, a, d, c, b, [u0, *av], [u1, *av], [u1, *bv], [u0, *bv]);
                }
            }
        }
        let (ep, ev, _) = &rings[segs as usize];
        let end = bezier(path, 1.0);
        for i in 0..sides as usize {
            let (a, b) = (ep[i], ep[i + 1]);
            let cr = cross(sub3(b, a), sub3(end, a));
            let out = sub3(bezier(path, 1.0), bezier(path, 0.98));
            if dot(cr, out) >= 0.0 {
                self.tri(s, a, b, end, [0.0, *ev], [0.1, *ev], [0.05, ev + 0.1]);
            } else {
                self.tri(s, a, end, b, [0.0, *ev], [0.05, ev + 0.1], [0.1, *ev]);
            }
        }
    }
}

/// leafUv: a leaf face's uv, its points on the plane its normal faces most (16 m a picture).
fn leaf_uv(a: V3, b: V3, c: V3, p: V3) -> Uv {
    let n = cross(sub3(b, a), sub3(c, a));
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    let k = 1.0 / 16.0;
    if ay >= ax && ay >= az {
        [p[0] * k, p[2] * k]
    } else if ax >= az {
        [p[2] * k, p[1] * k]
    } else {
        [p[0] * k, p[1] * k]
    }
}

/// grahtOakMesh's answer: f32 positions, normals and uvs (three vertices a face), and each submesh's [first vertex,
/// count] in GRAHT_SUBS' order.
#[derive(Clone, Debug)]
pub struct GrahtMesh {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub subs: [[u32; 2]; 3],
}

/// grahtOakMesh: a variant at a LOD - the trunk, buttresses and roots, limbs and forks in bark; the crown's masses in
/// leaves; the leaf cards and lianas in cards.
pub fn graht_oak_mesh(variant: usize, lod: usize) -> GrahtMesh {
    let g = graht_tree(variant);
    let d = GRAHT_DETAIL[lod];
    let t = &g.trunk;
    let mut m = Builder::default();
    let (bark, leaves, cards) = (0, 1, 2);
    let heights: Vec<f64> = match lod {
        0 => vec![
            -g.sink,
            0.0,
            2.5,
            6.0,
            11.0,
            18.0,
            27.0,
            38.0,
            52.0,
            66.0,
            t.crown_from,
            lerp(t.crown_from, t.leader_top, 0.35),
            lerp(t.crown_from, t.leader_top, 0.7),
            t.leader_top,
        ],
        1 => vec![-g.sink, 0.0, 6.0, 16.0, 34.0, t.crown_from, lerp(t.crown_from, t.leader_top, 0.5), t.leader_top],
        _ => vec![-g.sink, 8.0, t.crown_from, t.leader_top],
    };
    let n = d.trunk_sides as usize;
    let ring = |y: f64| -> Vec<V3> {
        let ax = trunk_axis(t, y);
        (0..=n)
            .map(|i| {
                let a = i as f64 / n as f64 * TAU_JS + g.twist * y;
                let rr = trunk_surface(&g, y, a);
                [ax[0] + cos(a) * rr, y, ax[2] + sin(a) * rr]
            })
            .collect()
    };
    let mut prev = ring(heights[0]);
    for j in 1..heights.len() {
        let cur = ring(heights[j]);
        let (v0, v1) = (heights[j - 1] / 18.0, heights[j] / 18.0);
        for i in 0..n {
            let (u0, u1) = (i as f64 / n as f64 * 4.0, (i + 1) as f64 / n as f64 * 4.0);
            let a = (i as f64 + 0.5) / n as f64 * TAU_JS + g.twist * heights[j];
            m.quad_out(
                bark,
                [prev[i], cur[i], cur[i + 1], prev[i + 1]],
                [[u0, v0], [u0, v1], [u1, v1], [u1, v0]],
                [cos(a), 0.0, sin(a)],
            );
        }
        prev = cur;
    }
    let top_ax = trunk_axis(t, t.leader_top);
    let tip = [top_ax[0], t.leader_top + 6.0, top_ax[2]];
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64, (i + 1) as f64 / n as f64);
        m.tri(bark, prev[i], tip, prev[i + 1], [a, 0.0], [a, 0.5], [b, 0.0]);
    }
    if d.fins {
        let steps = if lod == 0 { 7 } else { 3 };
        for fw in &g.fins {
            let f = &fw.fin;
            let rad = [cos(f.angle), 0.0, sin(f.angle)];
            let tan = [-sin(f.angle), 0.0, cos(f.angle)];
            // each section: inner left, outer left, outer right, inner right, its height and edge
            let sec: Vec<([V3; 4], f64, f64)> = (0..=steps)
                .map(|s| {
                    let fs = fin_section_full(t, f, f64::from(s) / f64::from(steps));
                    let ax = trunk_axis(t, fs.y);
                    let at = |dd: f64, side: f64, half: f64| {
                        let w = side * half + ((dd - fs.inner) / 1f64.max(fs.out - fs.inner)) * fs.sn;
                        [ax[0] + rad[0] * dd + tan[0] * w, fs.y, ax[2] + rad[2] * dd + tan[2] * w]
                    };
                    (
                        [
                            at(fs.inner, -1.0, fs.ti),
                            at(fs.out, -1.0, fs.to),
                            at(fs.out, 1.0, fs.to),
                            at(fs.inner, 1.0, fs.ti),
                        ],
                        fs.y,
                        fs.out,
                    )
                })
                .collect();
            for s in 0..steps as usize {
                let ((a, ay, aout), (b, by, bout)) = (sec[s], sec[s + 1]);
                let (v0, v1, uo0, uo1) = (ay / 18.0, by / 18.0, aout / 18.0, bout / 18.0);
                let nt = [-tan[0], 0.0, -tan[2]];
                let fuv = [[0.0, v0], [uo0, v0], [uo1, v1], [0.0, v1]];
                m.quad_out(bark, [a[0], a[1], b[1], b[0]], fuv, nt);
                m.quad_out(bark, [a[3], a[2], b[2], b[3]], fuv, tan);
                m.quad_out(
                    bark,
                    [a[1], a[2], b[2], b[1]],
                    [[0.0, v0], [0.2, v0], [0.2, v1], [0.0, v1]],
                    [rad[0], 0.3, rad[2]],
                );
            }
            if d.roots {
                let foot = sec[0].0;
                let (a0, a1) = (f.angle, f.angle + fw.root_turn);
                let s0 = [(foot[1][0] + foot[2][0]) / 2.0, 0.15, (foot[1][2] + foot[2][2]) / 2.0];
                let path = [
                    s0,
                    [s0[0] + cos(a0) * fw.root * 0.4, 0.4, s0[2] + sin(a0) * fw.root * 0.4],
                    [s0[0] + cos(a1) * fw.root * 0.75, 0.25, s0[2] + sin(a1) * fw.root * 0.75],
                    [s0[0] + cos(a1) * fw.root, -0.6, s0[2] + sin(a1) * fw.root],
                ];
                m.tube(bark, &path, ROOT_R, 0.35, 5, 4);
            }
        }
    }
    for l in &g.limbs {
        m.tube(bark, &l.path, l.r0, l.r1, d.limb_sides, d.limb_segments);
        if d.forks {
            for f in &l.forks {
                m.tube(bark, &f.path, f.r0, f.r1, d.limb_sides, 1.max(d.limb_segments >> 1));
            }
        }
    }
    let blobs = if d.merged { merged_blobs(&g) } else { g.blobs.clone() };
    let (sv, sf) = icosphere(d.blob_sub);
    for b in &blobs {
        let pts: Vec<V3> = sv.iter().enumerate().map(|(i, &dd)| blob_point(b, dd, blob_jitter(b.seed, i))).collect();
        for &[i, j, k] in &sf {
            let (a, bb, c) = (pts[i], pts[j], pts[k]);
            m.tri(leaves, a, bb, c, leaf_uv(a, bb, c, a), leaf_uv(a, bb, c, bb), leaf_uv(a, bb, c, c));
        }
        if d.cards > 0 {
            let mut r = graht_rng(b.seed ^ 0x5bd1e995);
            for _ in 0..d.cards {
                let az = r() * 6.283;
                let el = lerp(-1.05, 0.35, r());
                let dd = [cos(az) * cos(el), sin(el), sin(az) * cos(el)];
                let s = lerp(CARD_SIZE[0], CARD_SIZE[1], r());
                let at = blob_point(b, dd, 0.6);
                let tg = norm([-sin(az), (r() - 0.5) * 0.6, cos(az)]);
                let out = norm([dd[0], dd[1] - 0.35, dd[2]]);
                let c0: V3 = std::array::from_fn(|i| at[i] - out[i] * s * 0.25);
                let p = |x: f64, y: f64| -> V3 { std::array::from_fn(|i| c0[i] + tg[i] * x * s + out[i] * y * s) };
                m.quad(
                    cards,
                    p(-0.5, 0.0),
                    p(0.5, 0.0),
                    p(0.5, 1.0),
                    p(-0.5, 1.0),
                    [0.0, 0.0],
                    [0.5, 0.0],
                    [0.5, 1.0],
                    [0.0, 1.0],
                );
            }
        }
    }
    if d.vines {
        for v in &g.vines {
            let w = VINE_WIDTH / 2.0;
            let rep = v.length / 9.0;
            for a in [v.turn, v.turn + std::f64::consts::PI / 2.0] {
                let (dx, dz) = (cos(a) * w, sin(a) * w);
                let t0 = v.top;
                let b0 = [v.top[0], v.top[1] - v.length, v.top[2]];
                m.quad(
                    cards,
                    [b0[0] - dx, b0[1], b0[2] - dz],
                    [b0[0] + dx, b0[1], b0[2] + dz],
                    [t0[0] + dx, t0[1], t0[2] + dz],
                    [t0[0] - dx, t0[1], t0[2] - dz],
                    [0.5, 0.0],
                    [0.75, 0.0],
                    [0.75, rep],
                    [0.5, rep],
                );
            }
        }
    }
    let mut out = GrahtMesh { positions: Vec::new(), normals: Vec::new(), uvs: Vec::new(), subs: [[0; 2]; 3] };
    let mut at = 0u32;
    for (i, (p, nn, uv)) in m.subs.iter().enumerate() {
        let count = (p.len() / 3) as u32;
        out.positions.extend(p.iter().map(|&x| x as f32));
        out.normals.extend(nn.iter().map(|&x| x as f32));
        out.uvs.extend(uv.iter().map(|&x| x as f32));
        out.subs[i] = [at, count];
        at += count;
    }
    out
}
