//! The yards' face kit: `src/world/merchantYards/merchantYardModels.js` YARD_MESH_KIT. A flat-shaded face builder by
//! picture (a triangle's normal is cross(b - a, c - a), its outside), the shapes the yards are made of, and `assemble`
//! into the model shape under an archive. The port's shipyard and lighthouse build with the same kit.

use std::collections::BTreeMap;

use super::art::{self, rec};
use crate::makers::js::{cos, hypot, sin, PI};
use crate::mesh::{ModelMesh, SubMeshDraw};

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];

/// YARD_TILE_M: metres of a material one tile of its picture covers.
pub const TILE_M: f64 = 1.2;
/// YARD_SINK: how far a post, a wall or a footing is sunk below the ground.
pub const SINK: f64 = 0.3;
/// YARD_FLOOR_Y: the yard's own floor over the ground.
pub const FLOOR_Y: f64 = 0.025;
/// SIGN_BOARD: a signboard's width, height and thickness.
pub const SIGN_BOARD_W: f64 = 1.6;
pub const SIGN_BOARD_H: f64 = 0.7;
pub const SIGN_BOARD_T: f64 = 0.06;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// A unit vector; a zero one is divided by 1 (the JS's `|| 1`).
pub fn norm(a: V3) -> V3 {
    let h = hypot(&a);
    let l = if h == 0.0 || h.is_nan() { 1.0 } else { h };
    [a[0] / l, a[1] / l, a[2] / l]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[derive(Default)]
struct Group {
    p: Vec<f64>,
    n: Vec<f64>,
    uv: Vec<f64>,
    hung: Vec<bool>,
}

/// faces(): the triangles laid so far, by picture, and whether the ones laid now hang (a signboard's).
#[derive(Default)]
pub struct Faces {
    by_rec: BTreeMap<u32, Group>,
    hanging: bool,
}

impl Faces {
    pub fn new() -> Self {
        Self::default()
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let hanging = self.hanging;
        let g = self.by_rec.entry(rec).or_default();
        let n = norm(cross(sub(b, a), sub(c, a)));
        for (v, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend(v);
            g.n.extend(n);
            g.uv.extend(u);
        }
        g.hung.push(hanging);
    }
    /// a, b, c, d round the face (either way), `out` its outward normal.
    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, out: V3) {
        if dot(cross(sub(b, a), sub(c, a)), out) < 0.0 {
            self.tri(rec, a, d, c, ua, ud, uc);
            self.tri(rec, a, c, b, ua, uc, ub);
            return;
        }
        self.tri(rec, a, b, c, ua, ub, uc);
        self.tri(rec, a, c, d, ua, uc, ud);
    }
    /// The faces laid from here hang (drawn, met by rays, no body's) until it is said again.
    pub fn hang(&mut self, on: bool) {
        self.hanging = on;
    }
}

/// A yard's model and its `sight` mark a triangle (1 for a hung signboard's: a ray's, no body's).
#[derive(Clone, Debug, PartialEq)]
pub struct YardModel {
    pub mesh: ModelMesh,
    pub sight: Vec<u8>,
}

/// assemble: the faces gathered by picture, in record order, under `archive`.
pub fn assemble(f: &Faces, archive: u32) -> YardModel {
    let mut mesh = ModelMesh::default();
    let mut sight = Vec::new();
    let mut v = 0u32;
    for (&record, g) in &f.by_rec {
        let n = (g.p.len() / 3) as u32;
        mesh.positions.extend(g.p.iter().map(|&x| x as f32));
        mesh.normals.extend(g.n.iter().map(|&x| x as f32));
        mesh.uvs.extend(g.uv.iter().map(|&x| x as f32));
        mesh.indices.extend(v..v + n);
        sight.extend(g.hung.iter().map(|&h| h as u8));
        mesh.draws.push(SubMeshDraw { archive, record, start_index: v, index_count: n });
        v += n;
    }
    YardModel { mesh, sight }
}

/// uvOf: a point's picture place on a face looking along `n`, a tile every TILE_M; a side face's v runs down.
pub fn uv_of(p: V3, n: V3) -> Uv {
    if n[1].abs() > 0.7 {
        return [p[0] / TILE_M, p[2] / TILE_M];
    }
    if n[0].abs() > n[2].abs() {
        return [p[2] / TILE_M, -p[1] / TILE_M];
    }
    [p[0] / TILE_M, -p[1] / TILE_M]
}

/// hexa's options: the top face's picture, whether the foot is laid, and the uv law.
pub struct Hexa<'a> {
    pub top: Option<u32>,
    pub under: bool,
    pub uv: &'a dyn Fn(V3, V3) -> Uv,
}
pub const PLAIN: Hexa<'static> = Hexa { top: None, under: false, uv: &uv_of };
pub const UNDER: Hexa<'static> = Hexa { top: None, under: true, uv: &uv_of };
/// The plain uv law with `top` on the top face (and its foot when `under`).
pub fn topped(top: u32, under: bool) -> Hexa<'static> {
    Hexa { top: Some(top), under, uv: &uv_of }
}

/// hexa: a hexahedron from its eight corners (the foot's x0z0, x1z0, x1z1, x0z1, then the top's), each face outward.
pub fn hexa(f: &mut Faces, rec: u32, c: [V3; 8], o: &Hexa) {
    let [a0, b0, c0, d0, a1, b1, c1, d1] = c;
    let mid = c.iter().fold([0.0; 3], |m, p| [m[0] + p[0] / 8.0, m[1] + p[1] / 8.0, m[2] + p[2] / 8.0]);
    let mut face = |r: u32, p: V3, q: V3, s: V3, t: V3| {
        let fm =
            [(p[0] + q[0] + s[0] + t[0]) / 4.0, (p[1] + q[1] + s[1] + t[1]) / 4.0, (p[2] + q[2] + s[2] + t[2]) / 4.0];
        let out = norm(sub(fm, mid));
        let mut n = norm(cross(sub(q, p), sub(s, p)));
        if dot(n, out) < 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let uv = o.uv;
        f.quad(r, p, q, s, t, uv(p, n), uv(q, n), uv(s, n), uv(t, n), out);
    };
    face(rec, a0, b0, b1, a1);
    face(rec, b0, c0, c1, b1);
    face(rec, c0, d0, d1, c1);
    face(rec, d0, a0, a1, d1);
    face(o.top.unwrap_or(rec), a1, b1, c1, d1);
    if o.under {
        face(rec, a0, b0, c0, d0);
    }
}

/// box: an axis-aligned hexahedron.
#[allow(clippy::too_many_arguments)]
pub fn box_(f: &mut Faces, rec: u32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, o: &Hexa) {
    let c = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y0, z1],
        [x0, y0, z1],
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    hexa(f, rec, c, o);
}

/// A box from [x0, y0, z0, x1, y1, z1].
pub fn box6(f: &mut Faces, rec: u32, b: [f64; 6], o: &Hexa) {
    box_(f, rec, b[0], b[1], b[2], b[3], b[4], b[5], o);
}

/// post: a square timber of side `s` about (x, z), from the sunk foot to `h`, in `rec` (the JS's default: wood).
pub fn post(f: &mut Faces, x: f64, z: f64, h: f64, s: f64, rec: u32) {
    box_(f, rec, x - s / 2.0, -SINK, z - s / 2.0, x + s / 2.0, h, z + s / 2.0, &PLAIN);
}

/// A fence run's measures: the posts' height, the rails' heights, the most between posts, a post's side, a rail's
/// thickness and height, and whether the run's own end posts stand.
#[derive(Clone, Copy)]
pub struct Fence<'a> {
    pub h: f64,
    pub rails: &'a [f64],
    pub step: f64,
    pub s: f64,
    pub rail: [f64; 2],
    pub ends: bool,
}
impl<'a> Fence<'a> {
    pub fn new(h: f64, rails: &'a [f64]) -> Self {
        Fence { h, rails, step: 2.2, s: 0.16, rail: [0.08, 0.14], ends: true }
    }
}

/// fenceRun: posts from (x0, z0) to (x1, z1) along one axis, every `step` or less, and a rail at each height.
pub fn fence_run(f: &mut Faces, x0: f64, z0: f64, x1: f64, z1: f64, o: Fence) {
    let len = hypot(&[x1 - x0, z1 - z0]);
    let n = (len / o.step).ceil().max(1.0);
    let at = |k: f64| [x0 + ((x1 - x0) * k) / n, z0 + ((z1 - z0) * k) / n];
    let ni = n as i64;
    let (k0, k1) = if o.ends { (0, ni) } else { (1, ni - 1) };
    for k in k0..=k1 {
        let [x, z] = at(k as f64);
        post(f, x, z, o.h, o.s, rec::WOOD);
    }
    let along_x = (x1 - x0).abs() > (z1 - z0).abs();
    let [t, hh] = o.rail;
    for &y in o.rails {
        if along_x {
            box_(f, rec::WOOD, x0.min(x1), y - hh / 2.0, z0 - t / 2.0, x0.max(x1), y + hh / 2.0, z0 + t / 2.0, &UNDER);
        } else {
            box_(f, rec::WOOD, x0 - t / 2.0, y - hh / 2.0, z0.min(z1), x0 + t / 2.0, y + hh / 2.0, z0.max(z1), &UNDER);
        }
    }
}

/// floor: the yard's own floor over x0..x1, z0..z1 at FLOOR_Y.
pub fn floor(f: &mut Faces, rec: u32, x0: f64, z0: f64, x1: f64, z1: f64) {
    let p = |x: f64, z: f64| [x, FLOOR_Y, z];
    let u = |x: f64, z: f64| [x / TILE_M, z / TILE_M];
    f.quad(
        rec,
        p(x0, z0),
        p(x1, z0),
        p(x1, z1),
        p(x0, z1),
        u(x0, z0),
        u(x1, z0),
        u(x1, z1),
        u(x0, z1),
        [0.0, 1.0, 0.0],
    );
}

/// A lean-to's measures: its span, its back and front heights, its front posts' x, its stall walls' x and height
/// and how far forward they reach (None: z1 - 0.6).
pub struct LeanTo<'a> {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub back_h: f64,
    pub front_h: f64,
    pub posts: &'a [f64],
    pub stalls: &'a [f64],
    pub stall_h: f64,
    pub stall_to: Option<f64>,
}

/// leanTo: a back wall of boards, side walls to the roof's slope, front posts, stall walls and a shingled roof.
pub fn lean_to(f: &mut Faces, o: &LeanTo) {
    let (x0, x1, z0, z1) = (o.x0, o.x1, o.z0, o.z1);
    let w = 0.15;
    let slope = |z: f64| o.back_h + ((o.front_h - o.back_h) * (z - z0)) / (z1 - z0);
    box_(f, rec::PLANK, x0, -SINK, z0, x1, o.back_h, z0 + w, &PLAIN);
    for (a, b) in [(x0, x0 + w), (x1 - w, x1)] {
        hexa(
            f,
            rec::PLANK,
            [
                [a, -SINK, z0 + w],
                [b, -SINK, z0 + w],
                [b, -SINK, z1],
                [a, -SINK, z1],
                [a, slope(z0 + w), z0 + w],
                [b, slope(z0 + w), z0 + w],
                [b, slope(z1), z1],
                [a, slope(z1), z1],
            ],
            &PLAIN,
        );
    }
    for &x in o.posts {
        post(f, x, z1 - 0.1, slope(z1 - 0.1), 0.18, rec::WOOD);
    }
    let stall_to = o.stall_to.unwrap_or(z1 - 0.6);
    for &x in o.stalls {
        box_(f, rec::PLANK, x - 0.04, 0.0, z0 + w, x + 0.04, o.stall_h, stall_to, &PLAIN);
    }
    let (ov, t, zb, zf) = (0.3, 0.12, z0 - 0.2, z1 + 0.35);
    let yb = slope(zb) + 0.12;
    let yf = slope(zf) + 0.12;
    let roof_uv = move |p: V3, n: V3| if n[1] > 0.7 { [p[0] / TILE_M, (p[2] - zb) / TILE_M] } else { uv_of(p, n) };
    hexa(
        f,
        rec::PLANK,
        [
            [x0 - ov, yb - t, zb],
            [x1 + ov, yb - t, zb],
            [x1 + ov, yf - t, zf],
            [x0 - ov, yf - t, zf],
            [x0 - ov, yb, zb],
            [x1 + ov, yb, zb],
            [x1 + ov, yf, zf],
            [x0 - ov, yf, zf],
        ],
        &Hexa { top: Some(rec::SHINGLE), under: true, uv: &roof_uv },
    );
}

/// signboard: a board hung square to the front at (x, y_mid, z), the yard's picture both faces (each reads the right
/// way round from its side), plain wooden edges, two iron rods up to `hang_to`. It hangs: no body's.
pub fn signboard(f: &mut Faces, rec: u32, x: f64, y_mid: f64, z: f64, hang_to: f64) {
    f.hang(true);
    let (w, h, t) = (SIGN_BOARD_W, SIGN_BOARD_H, SIGN_BOARD_T);
    let (x0, x1) = (x - w / 2.0, x + w / 2.0);
    let (y0, y1) = (y_mid - h / 2.0, y_mid + h / 2.0);
    let (z0, z1) = (z - t / 2.0, z + t / 2.0);
    let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    // The world is left-handed: from the street (looking along -z) the picture's left edge is at x1.
    f.quad(rec, [x1, y1, z1], [x0, y1, z1], [x0, y0, z1], [x1, y0, z1], uv[0], uv[1], uv[2], uv[3], [0.0, 0.0, 1.0]);
    f.quad(rec, [x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0], uv[0], uv[1], uv[2], uv[3], [0.0, 0.0, -1.0]);
    let (e, g) = ([0.0, 0.0], [0.1, 1.0]);
    let wd = rec::WOOD;
    f.quad(wd, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0.0, 1.0, 0.0]);
    f.quad(wd, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], e, g, g, e, [0.0, -1.0, 0.0]);
    f.quad(wd, [x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], e, g, g, e, [-1.0, 0.0, 0.0]);
    f.quad(wd, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], e, g, g, e, [1.0, 0.0, 0.0]);
    for rx in [x0 + 0.12, x1 - 0.12] {
        box_(f, rec::IRON, rx - 0.015, y1, z - 0.015, rx + 0.015, hang_to, z + 0.015, &PLAIN);
    }
    f.hang(false);
}

/// wheel: a wheel of `spokes` spokes, radius `r`, its middle at `c`, its axle along z, leant `lean` back (its top
/// toward -z): an iron tyre, a wooden felloe, the spokes and a hub, all `half` thick each side of its plane.
pub fn wheel(f: &mut Faces, c: V3, r: f64, lean: f64, spokes: u32, half: f64) {
    let (cl, sl) = (cos(lean), sin(lean));
    let p = |u: f64, v: f64, w: f64| [c[0] + u, c[1] + v * cl + w * sl, c[2] - v * sl + w * cl];
    let ring = |f: &mut Faces, rec: u32, r0: f64, r1: f64, n: u32| {
        for k in 0..n {
            let a = (k as f64 / n as f64) * PI * 2.0;
            let b = ((k + 1) as f64 / n as f64) * PI * 2.0;
            let pts = |rr: f64, ang: f64, x: f64| p(cos(ang) * rr, sin(ang) * rr, x);
            hexa(
                f,
                rec,
                [
                    pts(r0, a, -half),
                    pts(r1, a, -half),
                    pts(r1, b, -half),
                    pts(r0, b, -half),
                    pts(r0, a, half),
                    pts(r1, a, half),
                    pts(r1, b, half),
                    pts(r0, b, half),
                ],
                &PLAIN,
            );
        }
    };
    ring(f, rec::IRON, r - 0.04, r, 16);
    ring(f, rec::WOOD, r - 0.12, r - 0.04, 16);
    ring(f, rec::IRON, 0.04, 0.12, 8);
    for k in 0..spokes {
        let a = (k as f64 / spokes as f64) * PI * 2.0;
        let s = 0.025;
        let along = [cos(a), sin(a)];
        let across = [-sin(a), cos(a)];
        let at = |rr: f64, w: f64, x: f64| p(along[0] * rr + across[0] * w, along[1] * rr + across[1] * w, x);
        let hh = half / 2.0;
        hexa(
            f,
            rec::WOOD,
            [
                at(0.12, -s, -hh),
                at(r - 0.12, -s, -hh),
                at(r - 0.12, s, -hh),
                at(0.12, s, -hh),
                at(0.12, -s, hh),
                at(r - 0.12, -s, hh),
                at(r - 0.12, s, hh),
                at(0.12, s, hh),
            ],
            &PLAIN,
        );
    }
}

/// drum: a prism about y at (x, z), `sides` faces from radius r0 at y0 to r1 at y1, its top capped in `top`.
#[allow(clippy::too_many_arguments)]
pub fn drum(f: &mut Faces, rec: u32, x: f64, z: f64, sides: u32, r0: f64, r1: f64, y0: f64, y1: f64, top: u32) {
    let n = sides as f64;
    for k in 0..sides {
        let a = (k as f64 / n) * PI * 2.0;
        let b = ((k + 1) as f64 / n) * PI * 2.0;
        let p = |r: f64, ang: f64, y: f64| [x + cos(ang) * r, y, z + sin(ang) * r];
        let out = [cos((a + b) / 2.0), 0.0, sin((a + b) / 2.0)];
        let v = (y1 - y0) / TILE_M;
        let u = ((r0 + r1) * PI) / n / TILE_M;
        f.quad(
            rec,
            p(r0, a, y0),
            p(r0, b, y0),
            p(r1, b, y1),
            p(r1, a, y1),
            [0.0, v],
            [u, v],
            [u, 0.0],
            [0.0, 0.0],
            out,
        );
        if r1 > 0.0 {
            f.tri(
                top,
                [x, y1, z],
                p(r1, b, y1),
                p(r1, a, y1),
                [0.5, 0.5],
                [0.5 + cos(b) * 0.4, 0.5 + sin(b) * 0.4],
                [0.5 + cos(a) * 0.4, 0.5 + sin(a) * 0.4],
            );
        }
    }
}

/// The yards' own archive, for `assemble` under the yards' pictures.
pub const YARD_ARCHIVE: u32 = art::ARCHIVE;
