//! `src/world/ketch/ketchKit.js`: the ketch's builders. Every shape is given in the deck's frame and laid in the
//! dungeon's (deckToDungeon: the realm's origin), on the gate's flat-shaded faces (gate::model::Faces), wound to the
//! side it should face, its texels a tile every KT_TILE_M. A `solid` shape also goes into the collider's soup (`hit`);
//! a shape with no record (`None`) is the collider's alone.

use super::art::{KT_ARCHIVE, KT_NET_M};
use crate::gate::model::Faces;
use crate::makers::js::{cos, sin};
use crate::makers::js::{hypot, round, PI};
use crate::makers::meshkit::Model;
use crate::ships::bench::{cross, dot, norm, sub, Uv, V3};

/// A texel tile, metres.
pub const KT_TILE_M: f64 = 2.0;
/// src/net/superDungeon/sdBrain.js SD_REALM_ORIGIN: the deck's frame's origin in the dungeon's (deckToDungeon is realmToDungeon).
pub const DECK_ORIGIN: V3 = [25.6, 0.0, 25.6];

/// `D`: a deck point in the dungeon's frame.
pub fn deck_to_dungeon(p: V3) -> V3 {
    [DECK_ORIGIN[0] + p[0], DECK_ORIGIN[1] + p[1], DECK_ORIGIN[2] + p[2]]
}

/// A box's faces in the order the JS lays them.
pub const BOX_FACES: [&str; 6] = ["top", "bottom", "px", "nx", "pz", "nz"];

/// box's options.
#[derive(Clone, Copy, Default)]
pub struct BoxOpts<'a> {
    pub skip: &'a [&'a str],
    pub inside: bool,
    pub solid: bool,
    /// A face's own record, by its name.
    pub recs: &'a [(&'a str, u32)],
    /// A skipped face is not the collider's either.
    pub hit_skip: bool,
}
/// prism's options.
#[derive(Clone, Copy)]
pub struct PrismOpts {
    pub top: bool,
    pub bottom: bool,
    pub solid: bool,
    pub top_rec: Option<u32>,
}
impl Default for PrismOpts {
    fn default() -> Self {
        Self { top: true, bottom: false, solid: false, top_rec: None }
    }
}
/// cyl's options.
#[derive(Clone, Copy)]
pub struct CylOpts {
    pub top: bool,
    pub bottom: bool,
    pub solid: bool,
    pub cap_rec: Option<u32>,
    pub wrap: bool,
    pub inside: bool,
}
impl Default for CylOpts {
    fn default() -> Self {
        Self { top: true, bottom: false, solid: false, cap_rec: None, wrap: false, inside: false }
    }
}
/// sector's (and disc's) options.
#[derive(Clone, Copy)]
pub struct SectorOpts {
    pub solid: bool,
    pub up: bool,
    pub face_uv: bool,
    pub rim: f64,
    pub rim_rec: Option<u32>,
    pub inner: bool,
    pub ends: bool,
}
impl Default for SectorOpts {
    fn default() -> Self {
        Self { solid: false, up: true, face_uv: false, rim: 0.0, rim_rec: None, inner: false, ends: false }
    }
}
/// rail's options.
#[derive(Clone, Copy)]
pub struct RailOpts {
    pub h: f64,
    pub pitch: f64,
    pub post: f64,
    pub solid: bool,
    pub net: f64,
    pub net_rec: Option<u32>,
    pub post_rec: Option<u32>,
    pub bar_rec: Option<u32>,
}
impl Default for RailOpts {
    fn default() -> Self {
        Self { h: 1.1, pitch: 2.0, post: 0.07, solid: true, net: 0.0, net_rec: None, post_rec: None, bar_rec: None }
    }
}
/// stairs' options.
#[derive(Clone, Copy)]
pub struct StairOpts {
    pub solid: bool,
    pub riser_rec: Option<u32>,
    pub soffit_rec: Option<u32>,
}
impl Default for StairOpts {
    fn default() -> Self {
        Self { solid: true, riser_rec: None, soffit_rec: None }
    }
}

const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];

/// planeUv: a quad's corners on the tile, across its plane (a floor across x and z, a wall along it and up y).
fn plane_uv(pts: [V3; 4], want: Option<V3>) -> [Uv; 4] {
    let n = match want {
        Some(w) => norm(w),
        None => norm(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0]))),
    };
    let flat = n[1].abs() > 0.7;
    let ax = if flat { [1.0, 0.0, 0.0] } else { norm([-n[2], 0.0, n[0]]) };
    let ay = if flat { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
    pts.map(|p| [dot(p, ax) / KT_TILE_M, dot(p, ay) / KT_TILE_M])
}

/// `ketchKit`: the faces and, when kept, the collider's soup.
#[derive(Clone, Debug, Default)]
pub struct Kit {
    pub f: Faces,
    pub hit: Option<Vec<f64>>,
}

impl Kit {
    /// A kit; `hit` keeps the collider's soup.
    pub fn new(hit: bool) -> Self {
        Self { f: Faces::new(), hit: hit.then(Vec::new) }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tri(
        &mut self,
        rec: Option<u32>,
        a: V3,
        b: V3,
        c: V3,
        ua: Uv,
        ub: Uv,
        uc: Uv,
        want: Option<V3>,
        solid: bool,
    ) {
        let (pa, pb, pc) = (deck_to_dungeon(a), deck_to_dungeon(b), deck_to_dungeon(c));
        let n = cross(sub(pb, pa), sub(pc, pa));
        if let Some(rec) = rec {
            if want.is_some_and(|w| dot(n, w) < 0.0) {
                self.f.tri(rec, pa, pc, pb, ua, uc, ub);
            } else {
                self.f.tri(rec, pa, pb, pc, ua, ub, uc);
            }
        }
        if let (true, Some(hit)) = (solid, self.hit.as_mut()) {
            hit.extend(pa.iter().chain(&pb).chain(&pc));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn quad(
        &mut self,
        rec: Option<u32>,
        a: V3,
        b: V3,
        c: V3,
        d: V3,
        want: Option<V3>,
        uv: Option<[Uv; 4]>,
        solid: bool,
    ) {
        let u = uv.unwrap_or_else(|| plane_uv([a, b, c, d], want));
        self.tri(rec, a, b, c, u[0], u[1], u[2], want, solid);
        self.tri(rec, a, c, d, u[0], u[2], u[3], want, solid);
    }

    /// quad2: a quad seen from both sides (its back never the collider's).
    #[allow(clippy::too_many_arguments)]
    pub fn quad2(&mut self, rec: Option<u32>, a: V3, b: V3, c: V3, d: V3, want: V3, uv: Option<[Uv; 4]>, solid: bool) {
        self.quad(rec, a, b, c, d, Some(want), uv, solid);
        self.quad(rec, a, b, c, d, Some([-want[0], -want[1], -want[2]]), uv, false);
    }

    /// `box`: an axis-aligned box, its faces out (or `inside`).
    #[allow(clippy::too_many_arguments)]
    pub fn cuboid(&mut self, rec: Option<u32>, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, o: BoxOpts) {
        let s = if o.inside { -1.0 } else { 1.0 };
        let faces: [(&str, [V3; 5]); 6] = [
            ("top", [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], [0.0, s, 0.0]]),
            ("bottom", [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0.0, -s, 0.0]]),
            ("px", [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [s, 0.0, 0.0]]),
            ("nx", [[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [-s, 0.0, 0.0]]),
            ("pz", [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, s]]),
            ("nz", [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0], [0.0, 0.0, -s]]),
        ];
        for (k, q) in faces {
            let off = o.skip.contains(&k);
            if off && (o.hit_skip || !o.solid) {
                continue;
            }
            let r = if off { None } else { o.recs.iter().find(|(n, _)| *n == k).map(|&(_, r)| r).or(rec) };
            self.quad(r, q[0], q[1], q[2], q[3], Some(q[4]), None, o.solid);
        }
    }

    /// `prism`: an upright prism over a footprint `pts` (x, z), its walls tiled along their run.
    pub fn prism(&mut self, rec: Option<u32>, pts: &[[f64; 2]], y0: f64, y1: f64, o: PrismOpts) {
        let n = pts.len();
        let cx = pts.iter().fold(0.0, |t, p| t + p[0]) / n as f64;
        let cz = pts.iter().fold(0.0, |t, p| t + p[1]) / n as f64;
        let mut run = 0.0;
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            let l = hypot(&[q[0] - p[0], q[1] - p[1]]);
            let out = [(p[0] + q[0]) / 2.0 - cx, 0.0, (p[1] + q[1]) / 2.0 - cz];
            let uv = [
                [run / KT_TILE_M, y0 / KT_TILE_M],
                [(run + l) / KT_TILE_M, y0 / KT_TILE_M],
                [(run + l) / KT_TILE_M, y1 / KT_TILE_M],
                [run / KT_TILE_M, y1 / KT_TILE_M],
            ];
            let (a, b, c, d) = ([p[0], y0, p[1]], [q[0], y0, q[1]], [q[0], y1, q[1]], [p[0], y1, p[1]]);
            self.quad(rec, a, b, c, d, Some(out), Some(uv), o.solid);
            run += l;
        }
        if o.top {
            self.fan(o.top_rec.or(rec), pts, y1, UP, o.solid);
        }
        if o.bottom {
            self.fan(rec, pts, y0, DOWN, o.solid);
        }
    }

    /// `fan`: a flat polygon at height `y`, fanned from its first corner.
    pub fn fan(&mut self, rec: Option<u32>, pts: &[[f64; 2]], y: f64, want: V3, solid: bool) {
        let uv = |p: [f64; 2]| [p[0] / KT_TILE_M, p[1] / KT_TILE_M];
        for i in 1..pts.len().saturating_sub(1) {
            let (a, b, c) = (pts[0], pts[i], pts[i + 1]);
            self.tri(rec, [a[0], y, a[1]], [b[0], y, b[1]], [c[0], y, c[1]], uv(a), uv(b), uv(c), Some(want), solid);
        }
    }

    /// `cyl`: an upright cylinder of `n` sides about (cx, cz).
    #[allow(clippy::too_many_arguments)]
    pub fn cyl(&mut self, rec: Option<u32>, cx: f64, cz: f64, r: f64, y0: f64, y1: f64, n: u32, o: CylOpts) {
        let circ = 2.0 * PI * r;
        let s = if o.inside { -1.0 } else { 1.0 };
        let nf = n as f64;
        for k in 0..n {
            let kf = k as f64;
            let (a0, a1) = ((kf / nf) * PI * 2.0, ((kf + 1.0) / nf) * PI * 2.0);
            let p = [cx + sin(a0) * r, cz + cos(a0) * r];
            let q = [cx + sin(a1) * r, cz + cos(a1) * r];
            let u0 = if o.wrap { kf / nf } else { ((a0 / (PI * 2.0)) * circ) / KT_TILE_M };
            let u1 = if o.wrap { (kf + 1.0) / nf } else { ((a1 / (PI * 2.0)) * circ) / KT_TILE_M };
            let want = [s * sin((a0 + a1) / 2.0), 0.0, s * cos((a0 + a1) / 2.0)];
            let uv = [[u0, y0 / KT_TILE_M], [u1, y0 / KT_TILE_M], [u1, y1 / KT_TILE_M], [u0, y1 / KT_TILE_M]];
            let (a, b, c, d) = ([p[0], y0, p[1]], [q[0], y0, q[1]], [q[0], y1, q[1]], [p[0], y1, p[1]]);
            self.quad(rec, a, b, c, d, Some(want), Some(uv), o.solid);
        }
        let cap = |up| SectorOpts { solid: o.solid, up, face_uv: true, ..SectorOpts::default() };
        if o.top {
            self.disc(o.cap_rec.or(rec), cx, cz, r, y1, n, cap(true));
        }
        if o.bottom {
            self.disc(o.cap_rec.or(rec), cx, cz, r, y0, n, cap(false));
        }
    }

    /// `disc`: a whole sector (solid, up and faceUv read from `o`).
    #[allow(clippy::too_many_arguments)]
    pub fn disc(&mut self, rec: Option<u32>, cx: f64, cz: f64, r: f64, y: f64, n: u32, o: SectorOpts) {
        let o = SectorOpts { solid: o.solid, up: o.up, face_uv: o.face_uv, ..SectorOpts::default() };
        self.sector(rec, cx, cz, 0.0, r, 0.0, PI * 2.0, y, n, o);
    }

    /// `sector`: a flat ring sector (a fan when `r0` is 0) at height `y`, with a rim hung under its outer (and, `inner`,
    /// its inner) edge and, `ends`, its two ends.
    #[allow(clippy::too_many_arguments)]
    pub fn sector(
        &mut self,
        rec: Option<u32>,
        cx: f64,
        cz: f64,
        r0: f64,
        r1: f64,
        a0: f64,
        a1: f64,
        y: f64,
        n: u32,
        o: SectorOpts,
    ) {
        let at = |r: f64, a: f64| [cx + sin(a) * r, cz + cos(a) * r];
        let uv = |p: [f64; 2]| -> Uv {
            if o.face_uv {
                [0.5 + (p[0] - cx) / (2.0 * r1), 0.5 + (p[1] - cz) / (2.0 * r1)]
            } else {
                [p[0] / KT_TILE_M, p[1] / KT_TILE_M]
            }
        };
        let want = if o.up { UP } else { DOWN };
        let rim_rec = o.rim_rec.or(rec);
        let nf = n as f64;
        for k in 0..n {
            let kf = k as f64;
            let b0 = a0 + ((a1 - a0) * kf) / nf;
            let b1 = a0 + ((a1 - a0) * (kf + 1.0)) / nf;
            let (o0, o1) = (at(r1, b0), at(r1, b1));
            if r0 > 0.0 {
                let (i0, i1) = (at(r0, b0), at(r0, b1));
                let uvs = [uv(i0), uv(o0), uv(o1), uv(i1)];
                self.quad(
                    rec,
                    [i0[0], y, i0[1]],
                    [o0[0], y, o0[1]],
                    [o1[0], y, o1[1]],
                    [i1[0], y, i1[1]],
                    Some(want),
                    Some(uvs),
                    o.solid,
                );
                if o.inner && o.rim > 0.0 {
                    let face = [cx - (i0[0] + i1[0]) / 2.0, 0.0, cz - (i0[1] + i1[1]) / 2.0];
                    self.quad(
                        rim_rec,
                        [i0[0], y - o.rim, i0[1]],
                        [i1[0], y - o.rim, i1[1]],
                        [i1[0], y, i1[1]],
                        [i0[0], y, i0[1]],
                        Some(face),
                        None,
                        o.solid,
                    );
                }
            } else {
                let c = [cx, cz];
                self.tri(
                    rec,
                    [cx, y, cz],
                    [o0[0], y, o0[1]],
                    [o1[0], y, o1[1]],
                    uv(c),
                    uv(o0),
                    uv(o1),
                    Some(want),
                    o.solid,
                );
            }
            if o.rim > 0.0 {
                let face = [(o0[0] + o1[0]) / 2.0 - cx, 0.0, (o0[1] + o1[1]) / 2.0 - cz];
                self.quad(
                    rim_rec,
                    [o0[0], y - o.rim, o0[1]],
                    [o1[0], y - o.rim, o1[1]],
                    [o1[0], y, o1[1]],
                    [o0[0], y, o0[1]],
                    Some(face),
                    None,
                    o.solid,
                );
            }
        }
        if o.ends && o.rim > 0.0 {
            for a in [a0, a1] {
                let (i, p) = (at(r0, a), at(r1, a));
                let side = if a == a0 { [-cos(a), 0.0, sin(a)] } else { [cos(a), 0.0, -sin(a)] };
                self.quad(
                    rim_rec,
                    [i[0], y - o.rim, i[1]],
                    [p[0], y - o.rim, p[1]],
                    [p[0], y, p[1]],
                    [i[0], y, i[1]],
                    Some(side),
                    None,
                    o.solid,
                );
            }
        }
    }

    /// `pipe`: an `n`-sided tube from `a` to `b`, capped at both ends when asked.
    #[allow(clippy::too_many_arguments)]
    pub fn pipe(&mut self, rec: Option<u32>, a: V3, b: V3, r: f64, n: u32, solid: bool, caps: bool) {
        let ax = norm(sub(b, a));
        let up = if ax[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] };
        let s1 = norm(cross(ax, up));
        let s2 = norm(cross(ax, s1));
        let l = hypot(&[b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
        let nf = n as f64;
        let at = |p: V3, k: u32| {
            let t = (k as f64 / nf) * PI * 2.0;
            let (c, s) = (cos(t) * r, sin(t) * r);
            [p[0] + s1[0] * c + s2[0] * s, p[1] + s1[1] * c + s2[1] * s, p[2] + s1[2] * c + s2[2] * s]
        };
        for k in 0..n {
            let kf = k as f64;
            let t = ((kf + 0.5) / nf) * PI * 2.0;
            let out =
                [s1[0] * cos(t) + s2[0] * sin(t), s1[1] * cos(t) + s2[1] * sin(t), s1[2] * cos(t) + s2[2] * sin(t)];
            let uv =
                [[kf / nf, 0.0], [(kf + 1.0) / nf, 0.0], [(kf + 1.0) / nf, l / KT_TILE_M], [kf / nf, l / KT_TILE_M]];
            self.quad(rec, at(a, k), at(a, k + 1), at(b, k + 1), at(b, k), Some(out), Some(uv), solid);
        }
        if caps {
            for (p, w) in [(a, [-ax[0], -ax[1], -ax[2]]), (b, ax)] {
                for k in 0..n {
                    self.tri(rec, p, at(p, k), at(p, k + 1), [0.5, 0.5], [0.0, 0.0], [1.0, 0.0], Some(w), solid);
                }
            }
        }
    }

    /// `cone`: an `n`-sided cone from its base about `a` to its point `b`, its base closed.
    pub fn cone(&mut self, rec: Option<u32>, a: V3, b: V3, r: f64, n: u32) {
        let ax = norm(sub(b, a));
        let up = if ax[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] };
        let s1 = norm(cross(ax, up));
        let s2 = norm(cross(ax, s1));
        let nf = n as f64;
        let at = |k: u32| {
            let t = (k as f64 / nf) * PI * 2.0;
            [
                a[0] + (s1[0] * cos(t) + s2[0] * sin(t)) * r,
                a[1] + (s1[1] * cos(t) + s2[1] * sin(t)) * r,
                a[2] + (s1[2] * cos(t) + s2[2] * sin(t)) * r,
            ]
        };
        for k in 0..n {
            let kf = k as f64;
            let (p, q) = (at(k), at(k + 1));
            let mid = [
                (p[0] + q[0] + b[0]) / 3.0 - a[0],
                (p[1] + q[1] + b[1]) / 3.0 - a[1],
                (p[2] + q[2] + b[2]) / 3.0 - a[2],
            ];
            self.tri(rec, p, q, b, [kf / nf, 0.0], [(kf + 1.0) / nf, 0.0], [(kf + 0.5) / nf, 1.0], Some(mid), false);
            let back = [-ax[0], -ax[1], -ax[2]];
            self.tri(rec, a, q, p, [0.5, 0.5], [0.0, 0.0], [1.0, 0.0], Some(back), false);
        }
    }

    /// `rail`: posts every `pitch` along a run of points at height `y`, a top and a middle bar, the collider's wall
    /// (when `solid`), and a net up to `net` over it.
    pub fn rail(&mut self, pts: &[[f64; 2]], y: f64, o: RailOpts) {
        for i in 0..pts.len().saturating_sub(1) {
            let (p, q) = (pts[i], pts[i + 1]);
            let l = hypot(&[q[0] - p[0], q[1] - p[1]]);
            let (ux, uz) = ((q[0] - p[0]) / l, (q[1] - p[1]) / l);
            let (nx, nz) = (-uz, ux);
            let m = f64::max(1.0, round(l / o.pitch)) as u32;
            for k in 0..=m {
                if k == m && i + 2 < pts.len() {
                    continue;
                }
                let x = p[0] + (ux * (l * k as f64)) / m as f64;
                let z = p[1] + (uz * (l * k as f64)) / m as f64;
                let skip = BoxOpts { skip: &["bottom"], ..BoxOpts::default() };
                self.cuboid(o.post_rec, x - o.post, x + o.post, y, y + o.h, z - o.post, z + o.post, skip);
            }
            let bar = |kit: &mut Self, yy: f64, t: f64| {
                let a = [p[0] + nx * t, yy - t, p[1] + nz * t];
                let b = [q[0] + nx * t, yy - t, q[1] + nz * t];
                let c = [q[0] - nx * t, yy - t, q[1] - nz * t];
                let d = [p[0] - nx * t, yy - t, p[1] - nz * t];
                let up = |v: V3| [v[0], v[1] + 2.0 * t, v[2]];
                kit.quad(o.bar_rec, up(a), up(b), up(c), up(d), Some(UP), None, false);
                kit.quad(o.bar_rec, a, b, up(b), up(a), Some([nx, 0.0, nz]), None, false);
                kit.quad(o.bar_rec, d, c, up(c), up(d), Some([-nx, 0.0, -nz]), None, false);
                kit.quad(o.bar_rec, a, b, c, d, Some(DOWN), None, false);
            };
            bar(self, y + o.h, 0.06);
            bar(self, y + o.h * 0.5, 0.035);
            let (pa, qa) = ([p[0], y, p[1]], [q[0], y, q[1]]);
            if o.solid {
                let (qb, pb) = ([q[0], y + o.h, q[1]], [p[0], y + o.h, p[1]]);
                self.quad(None, pa, qa, qb, pb, Some([nx, 0.0, nz]), None, true);
            }
            if o.net > 0.0 {
                let uv = [
                    [0.0, 0.0],
                    [l / KT_NET_M, 0.0],
                    [l / KT_NET_M, (o.net - o.h) / KT_NET_M],
                    [0.0, (o.net - o.h) / KT_NET_M],
                ];
                let (ph, qh, qn, pn) =
                    ([p[0], y + o.h, p[1]], [q[0], y + o.h, q[1]], [q[0], y + o.net, q[1]], [p[0], y + o.net, p[1]]);
                self.quad2(o.net_rec, ph, qh, qn, pn, [nx, 0.0, nz], Some(uv), false);
                self.quad(None, pa, qa, qn, pn, Some([nx, 0.0, nz]), None, true);
            }
        }
    }

    /// `slabWithHoles`: a flat slab at `y` over [x0, x1] x [z0, z1] less each hole `[x0, x1, z0, z1]`, in strips.
    #[allow(clippy::too_many_arguments)]
    pub fn slab_with_holes(
        &mut self,
        rec: Option<u32>,
        x0: f64,
        x1: f64,
        z0: f64,
        z1: f64,
        y: f64,
        holes: &[[f64; 4]],
        want: V3,
        solid: bool,
    ) {
        let mut zs: Vec<f64> = Vec::new();
        for z in [z0, z1].into_iter().chain(holes.iter().flat_map(|h| [h[2], h[3]])) {
            if !zs.contains(&z) {
                zs.push(z);
            }
        }
        zs.retain(|&z| z >= z0 && z <= z1);
        dfo_js::sort_by(&mut zs, |a, b| a - b);
        for j in 0..zs.len().saturating_sub(1) {
            let (za, zb) = (zs[j], zs[j + 1]);
            let zm = (za + zb) / 2.0;
            let mut cuts: Vec<[f64; 2]> =
                holes.iter().filter(|h| zm > h[2] && zm < h[3]).map(|h| [x0.max(h[0]), x1.min(h[1])]).collect();
            dfo_js::sort_by(&mut cuts, |a, b| a[0] - b[0]);
            let mut x = x0;
            for [c0, c1] in cuts {
                if c0 > x {
                    self.quad(rec, [x, y, za], [c0, y, za], [c0, y, zb], [x, y, zb], Some(want), None, solid);
                }
                x = x.max(c1);
            }
            if x < x1 {
                self.quad(rec, [x, y, za], [x1, y, za], [x1, y, zb], [x, y, zb], Some(want), None, solid);
            }
        }
    }

    /// `stairs`: `n` steps from (z0, y0) to (z1, y1) across [x0, x1], their risers, and under them (when `solid`)
    /// the collider's ramp and the soffit.
    #[allow(clippy::too_many_arguments)]
    pub fn stairs(
        &mut self,
        rec: Option<u32>,
        x0: f64,
        x1: f64,
        z0: f64,
        z1: f64,
        y0: f64,
        y1: f64,
        n: u32,
        o: StairOpts,
    ) {
        let (dz, dy) = ((z1 - z0) / n as f64, (y1 - y0) / n as f64);
        let s = if dy > 0.0 { 1.0 } else { -1.0 };
        for k in 0..n {
            let za = z0 + dz * k as f64;
            let zb = za + dz;
            let yt = y0 + dy * (k + 1) as f64;
            self.quad(rec, [x0, yt, za], [x1, yt, za], [x1, yt, zb], [x0, yt, zb], Some(UP), None, false);
            let face = [0.0, 0.0, if s < 0.0 { -1.0 } else { 1.0 }];
            let (a, b, c, d) = ([x0, yt - dy, za], [x1, yt - dy, za], [x1, yt, za], [x0, yt, za]);
            self.quad(o.riser_rec.or(rec), a, b, c, d, Some(face), None, false);
        }
        if o.solid {
            let (a, b, c, d) = ([x0, y0, z0], [x1, y0, z0], [x1, y1, z1], [x0, y1, z1]);
            self.quad(None, a, b, c, d, Some(UP), None, true);
            self.quad(o.soffit_rec.or(o.riser_rec).or(rec), a, b, c, d, Some(DOWN), None, false);
        }
    }
}

/// packKetchFaces: the faces packed by record under `archive` (KT_ARCHIVE unless named).
pub fn pack_ketch_faces(f: &Faces, archive: u32) -> Model {
    f.pack(|rec| [archive, rec]).0
}
/// packKetchFaces under KT_ARCHIVE.
pub fn pack_ketch(f: &Faces) -> Model {
    pack_ketch_faces(f, KT_ARCHIVE)
}
/// packKetchHit: the collider's soup kept 32-bit; its indices run 0..n (16-bit under 65536 corners in the JS).
pub fn pack_ketch_hit(hit: &[f64]) -> Vec<f32> {
    hit.iter().map(|&v| v as f32).collect()
}
