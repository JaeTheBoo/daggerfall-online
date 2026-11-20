//! The yards' face kit (`src/world/merchantYards/merchantYardModels.js` YARD_MESH_KIT): flat-shaded faces by picture,
//! each wound outward, the hexahedron, box, post, fence run, floor, signboard and drum the port's places are built of,
//! and `assemble` into one model under an archive (the yards' own lean-to and wheel stay with merchantYardModels.js).

use crate::makers::js::{cos, hypot, sin, PI};
use crate::makers::meshkit::{Model, Sub, Uv, V3};
use std::collections::BTreeMap;

/// Metres of a material one tile of its picture covers.
pub const YARD_TILE_M: f64 = 1.2;
/// How far a post, a wall or a footing is sunk below the ground.
pub const YARD_SINK: f64 = 0.3;
/// The ground's own floor stands this far over the ground.
pub const YARD_FLOOR_Y: f64 = 0.025;
/// A signboard: its width, height and thickness.
pub const SIGN_W: f64 = 1.6;
pub const SIGN_H: f64 = 0.7;
pub const SIGN_T: f64 = 0.06;

/// merchantYardArt.js YARD_REC: the yards' material records the kit's defaults wear.
pub const REC_WOOD: u32 = 0;
pub const REC_IRON: u32 = 7;

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: V3) -> V3 {
    let l = hypot(&a);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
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

/// faces(): triangles by picture record; a triangle's normal is cross(b - a, c - a), its outside.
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
        let g = self.by_rec.entry(rec).or_default();
        let n = norm(cross(sub(b, a), sub(c, a)));
        for (v, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend_from_slice(&v);
            g.n.extend_from_slice(&n);
            g.uv.extend_from_slice(&u);
        }
        g.hung.push(self.hanging);
    }

    /// a, b, c, d round the face (either way), `out` its outward normal; uvs beside them.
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

    /// The faces laid from here, until said again, hang (a signboard's: drawn, met by rays, no body's).
    pub fn hang(&mut self, on: bool) {
        self.hanging = on;
    }
}

/// The picture's place for a point on a face looking along `n`, a tile every YARD_TILE_M.
pub fn uv_of(p: V3, n: V3) -> Uv {
    let t = YARD_TILE_M;
    if n[1].abs() > 0.7 {
        return [p[0] / t, p[2] / t];
    }
    if n[0].abs() > n[2].abs() {
        [p[2] / t, -p[1] / t]
    } else {
        [p[0] / t, -p[1] / t]
    }
}

/// hexa's options: the top's picture, whether its foot is laid, and its uv law.
#[derive(Clone, Copy, Default)]
pub struct Hexa<'a> {
    pub top: Option<u32>,
    pub under: bool,
    pub uv: Option<&'a dyn Fn(V3, V3) -> Uv>,
}

impl Hexa<'_> {
    pub const UNDER: Hexa<'static> = Hexa { top: None, under: true, uv: None };
    pub fn top(rec: u32) -> Hexa<'static> {
        Hexa { top: Some(rec), under: false, uv: None }
    }
    pub fn top_under(rec: u32) -> Hexa<'static> {
        Hexa { top: Some(rec), under: true, uv: None }
    }
}

/// A hexahedron from its eight corners (foot x0z0, x1z0, x1z1, x0z1, then the top's), each face outward.
pub fn hexa(f: &mut Faces, rec: u32, c: &[V3; 8], o: Hexa) {
    let [a0, b0, c0, d0, a1, b1, c1, d1] = *c;
    let mut mid = [0.0; 3];
    for p in c {
        mid = [mid[0] + p[0] / 8.0, mid[1] + p[1] / 8.0, mid[2] + p[2] / 8.0];
    }
    let uv = |p: V3, n: V3| o.uv.map_or_else(|| uv_of(p, n), |u| u(p, n));
    let mut face = |r: u32, p: V3, q: V3, s: V3, t: V3| {
        let fm =
            [(p[0] + q[0] + s[0] + t[0]) / 4.0, (p[1] + q[1] + s[1] + t[1]) / 4.0, (p[2] + q[2] + s[2] + t[2]) / 4.0];
        let out = norm(sub(fm, mid));
        let mut n = norm(cross(sub(q, p), sub(s, p)));
        if dot(n, out) < 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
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

/// An axis-aligned box.
#[allow(clippy::too_many_arguments)]
pub fn box_(f: &mut Faces, rec: u32, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, o: Hexa) {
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
    hexa(f, rec, &c, o);
}

/// A box from [x0, y0, z0, x1, y1, z1].
pub fn box6(f: &mut Faces, rec: u32, b: [f64; 6], o: Hexa) {
    box_(f, rec, b[0], b[1], b[2], b[3], b[4], b[5], o);
}

/// A post: a square of side `s` about (x, z), from the sunk foot to `h`.
pub fn post(f: &mut Faces, x: f64, z: f64, h: f64, s: f64, rec: u32) {
    box_(f, rec, x - s / 2.0, -YARD_SINK, z - s / 2.0, x + s / 2.0, h, z + s / 2.0, Hexa::default());
}

/// fenceRun's options.
#[derive(Clone, Debug)]
pub struct Fence {
    pub h: f64,
    pub rails: Vec<f64>,
    pub step: f64,
    pub s: f64,
    pub rail: [f64; 2],
    pub ends: bool,
}

impl Fence {
    pub fn new(h: f64, rails: &[f64]) -> Self {
        Fence { h, rails: rails.to_vec(), step: 2.2, s: 0.16, rail: [0.08, 0.14], ends: true }
    }
}

/// A fence run from (x0, z0) to (x1, z1) along one axis: posts at most `step` apart and a rail at each height.
pub fn fence_run(f: &mut Faces, x0: f64, z0: f64, x1: f64, z1: f64, o: &Fence) {
    let len = hypot(&[x1 - x0, z1 - z0]);
    let n = 1f64.max((len / o.step).ceil()) as i64;
    let at = |k: i64| [x0 + ((x1 - x0) * k as f64) / n as f64, z0 + ((z1 - z0) * k as f64) / n as f64];
    let (from, to) = if o.ends { (0, n) } else { (1, n - 1) };
    for k in from..=to {
        let [x, z] = at(k);
        post(f, x, z, o.h, o.s, REC_WOOD);
    }
    let along_x = (x1 - x0).abs() > (z1 - z0).abs();
    let [t, hh] = o.rail;
    for &y in &o.rails {
        if along_x {
            box_(
                f,
                REC_WOOD,
                x0.min(x1),
                y - hh / 2.0,
                z0 - t / 2.0,
                x0.max(x1),
                y + hh / 2.0,
                z0 + t / 2.0,
                Hexa::UNDER,
            );
        } else {
            box_(
                f,
                REC_WOOD,
                x0 - t / 2.0,
                y - hh / 2.0,
                z0.min(z1),
                x0 + t / 2.0,
                y + hh / 2.0,
                z0.max(z1),
                Hexa::UNDER,
            );
        }
    }
}

/// The ground's own floor over x0..x1, z0..z1 at YARD_FLOOR_Y.
pub fn floor(f: &mut Faces, rec: u32, x0: f64, z0: f64, x1: f64, z1: f64) {
    let y = YARD_FLOOR_Y;
    let p = |x: f64, z: f64| [x, y, z];
    let u = |x: f64, z: f64| [x / YARD_TILE_M, z / YARD_TILE_M];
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

/// A signboard hung square to the front at (x, yMid, z): both faces the picture, its edges wood, two iron rods to
/// `hang_to`. It hangs.
pub fn signboard(f: &mut Faces, rec: u32, x: f64, y_mid: f64, z: f64, hang_to: f64) {
    f.hang(true);
    let (x0, x1) = (x - SIGN_W / 2.0, x + SIGN_W / 2.0);
    let (y0, y1) = (y_mid - SIGN_H / 2.0, y_mid + SIGN_H / 2.0);
    let (z0, z1) = (z - SIGN_T / 2.0, z + SIGN_T / 2.0);
    let (a, b, c, d) = ([0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
    f.quad(rec, [x1, y1, z1], [x0, y1, z1], [x0, y0, z1], [x1, y0, z1], a, b, c, d, [0.0, 0.0, 1.0]);
    f.quad(rec, [x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0], a, b, c, d, [0.0, 0.0, -1.0]);
    let (e, g) = ([0.0, 0.0], [0.1, 1.0]);
    f.quad(REC_WOOD, [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], e, g, g, e, [0.0, 1.0, 0.0]);
    f.quad(REC_WOOD, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], e, g, g, e, [0.0, -1.0, 0.0]);
    f.quad(REC_WOOD, [x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], e, g, g, e, [-1.0, 0.0, 0.0]);
    f.quad(REC_WOOD, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], e, g, g, e, [1.0, 0.0, 0.0]);
    for rx in [x0 + 0.12, x1 - 0.12] {
        box_(f, REC_IRON, rx - 0.015, y1, z - 0.015, rx + 0.015, hang_to, z + 0.015, Hexa::default());
    }
    f.hang(false);
}

/// A prism about y at (x, z): `sides` faces from radius r0 at y0 to r1 at y1, its top capped in `top`.
#[allow(clippy::too_many_arguments)]
pub fn drum(f: &mut Faces, rec: u32, x: f64, z: f64, sides: u32, r0: f64, r1: f64, y0: f64, y1: f64, top: u32) {
    for k in 0..sides {
        let a = (k as f64 / sides as f64) * PI * 2.0;
        let b = ((k + 1) as f64 / sides as f64) * PI * 2.0;
        let p = |r: f64, ang: f64, y: f64| [x + cos(ang) * r, y, z + sin(ang) * r];
        let out = [cos((a + b) / 2.0), 0.0, sin((a + b) / 2.0)];
        let v = (y1 - y0) / YARD_TILE_M;
        let u = ((r0 + r1) * PI) / sides as f64 / YARD_TILE_M;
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

/// A built place: the model, and a mark a triangle - 1 for a hung signboard's (drawn and met by rays, no body's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    pub model: Model,
    pub sight: Vec<u8>,
}

/// The faces gathered by record (ascending) under `archive`; indices run in order.
pub fn assemble(f: &Faces, archive: u32) -> Built {
    let mut b = Built::default();
    let m = &mut b.model;
    let mut v = 0u32;
    for (&rec, g) in &f.by_rec {
        let n = (g.p.len() / 3) as u32;
        m.positions.extend(g.p.iter().map(|&x| x as f32));
        m.normals.extend(g.n.iter().map(|&x| x as f32));
        m.uvs.extend(g.uv.iter().map(|&x| x as f32));
        m.indices.extend(v..v + n);
        b.sight.extend(g.hung.iter().map(|&h| h as u8));
        m.sub_meshes.push(Sub { tex: [archive, rec], start_index: v, primitive_count: n / 3 });
        v += n;
    }
    b
}
