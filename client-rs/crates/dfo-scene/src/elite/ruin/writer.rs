//! THE WRITER (src/world/eliteGates/egRuin.js ruinWriter): a bucket a (band, record), every triangle flat-shaded and wound to face the way
//! asked, stored as the JS's Float32Arrays store it; a PIECE begun, laid, then judged against the hall's law and let go
//! whole when it breaks it - its runs kept as an occluder when asked.

use super::law::{on_floor, top_of, Law};
use super::V3;

/// One bucket: its band and record, its corners (f32, as the JS stores them).
#[derive(Clone, Debug, Default)]
pub struct Bucket {
    pub band: i32,
    pub rec: u32,
    pub p: Vec<f32>,
    pub n: Vec<f32>,
    pub uv: Vec<f32>,
}

impl Bucket {
    /// Its corners.
    pub fn v(&self) -> usize {
        self.p.len() / 3
    }
}

/// An occluder piece: its runs `(bucket key, first triangle, triangles)` and its box [x0, y0, z0, x1, y1, z1].
#[derive(Clone, Debug)]
pub struct Piece {
    pub runs: Vec<(i64, usize, usize)>,
    pub b: [f64; 6],
}

/// The writer.
#[derive(Debug, Default)]
pub struct Writer {
    /// Buckets in the order they were first written (the JS Map's); `buckets()` sorts them.
    pub(crate) b: Vec<(i64, Bucket)>,
    band: i32,
    marks: Option<Vec<(i64, usize)>>,
    lo: V3,
    hi: V3,
    pub pieces: Vec<Piece>,
    /// The record the bridges' and arches' walls wear (a Brink hall's the voussoirs').
    pub ashlar: u32,
}

impl Writer {
    pub fn new(ashlar: u32) -> Self {
        Writer { ashlar, ..Writer::default() }
    }

    fn bucket(&mut self, rec: u32) -> usize {
        let key = self.band as i64 * 1000 + rec as i64;
        let at = match self.b.iter().position(|(k, _)| *k == key) {
            Some(i) => i,
            None => {
                self.b.push((key, Bucket { band: self.band, rec, ..Bucket::default() }));
                self.b.len() - 1
            }
        };
        if let Some(m) = &mut self.marks {
            if !m.iter().any(|(k, _)| *k == key) {
                m.push((key, self.b[at].1.v()));
            }
        }
        at
    }

    /// One triangle as wound ((b - a) x (c - a) its face); a degenerate one is let go.
    #[allow(clippy::needless_range_loop, clippy::neg_cmp_op_on_partial_ord)]
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, uv: [f64; 6]) {
        let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let (wx, wy, wz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
        let mut nx = uy * wz - uz * wy;
        let mut ny = uz * wx - ux * wz;
        let mut nz = ux * wy - uy * wx;
        let l = (nx * nx + ny * ny + nz * nz).sqrt();
        if !(l > 1e-10) {
            return;
        }
        nx /= l;
        ny /= l;
        nz /= l;
        let i = self.bucket(rec);
        let g = &mut self.b[i].1;
        for p in [a, b, c] {
            g.p.extend(p.iter().map(|&v| v as f32));
            g.n.extend([nx as f32, ny as f32, nz as f32]);
        }
        g.uv.extend(uv.iter().map(|&v| v as f32));
        if self.marks.is_some() {
            for p in [a, b, c] {
                for k in 0..3 {
                    if p[k] < self.lo[k] {
                        self.lo[k] = p[k];
                    }
                    if p[k] > self.hi[k] {
                        self.hi[k] = p[k];
                    }
                }
            }
        }
    }

    /// A triangle of points facing `o` (a direction).
    pub fn t(&mut self, rec: u32, a: V3, b: V3, c: V3, uv: [f64; 6], o: V3) {
        let n0 = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        let n1 = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        let n2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let [ua, va, ub, vb, uc, vc] = uv;
        if n0 * o[0] + n1 * o[1] + n2 * o[2] >= 0.0 {
            self.tri(rec, a, b, c, [ua, va, ub, vb, uc, vc]);
        } else {
            self.tri(rec, a, c, b, [ua, va, uc, vc, ub, vb]);
        }
    }

    /// A quad a-b-c-d facing `o`, its corners' uvs as given.
    #[allow(clippy::too_many_arguments)]
    pub fn q4(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, uv: [f64; 8], o: V3) {
        let n0 = (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]);
        let n1 = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        let n2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let [ua, va, ub, vb, uc, vc, ud, vd] = uv;
        if n0 * o[0] + n1 * o[1] + n2 * o[2] >= 0.0 {
            self.tri(rec, a, b, c, [ua, va, ub, vb, uc, vc]);
            self.tri(rec, a, c, d, [ua, va, uc, vc, ud, vd]);
        } else {
            self.tri(rec, a, d, c, [ua, va, ud, vd, uc, vc]);
            self.tri(rec, a, c, b, [ua, va, uc, vc, ub, vb]);
        }
    }

    /// A quad facing away from point `p`, a rectangle of uv (u0, v0) at a to (u1, v1) at c.
    #[allow(clippy::too_many_arguments)]
    pub fn qa(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, u0: f64, v0: f64, u1: f64, v1: f64, p: V3) {
        let m = [(a[0] + c[0]) / 2.0 - p[0], (a[1] + c[1]) / 2.0 - p[1], (a[2] + c[2]) / 2.0 - p[2]];
        self.q4(rec, a, b, c, d, [u0, v0, u1, v0, u1, v1, u0, v1], m);
    }

    /// Lay pieces in band `b`'s archive from here.
    pub fn band(&mut self, b: i32) {
        self.band = b;
    }

    /// A piece begun.
    pub fn begin(&mut self) {
        self.marks = Some(Vec::new());
        self.lo = [f64::INFINITY; 3];
        self.hi = [f64::NEG_INFINITY; 3];
    }

    fn undo(&mut self, m: &[(i64, usize)]) {
        for &(key, v) in m {
            if let Some((_, g)) = self.b.iter_mut().find(|(k, _)| *k == key) {
                g.p.truncate(v * 3);
                g.n.truncate(v * 3);
                g.uv.truncate(v * 2);
            }
        }
    }

    /// The piece let go whole (over the hall's budget).
    pub fn drop_piece(&mut self) {
        if let Some(m) = self.marks.take() {
            self.undo(&m);
        }
    }

    /// The piece judged against `law` - kept, or let go whole (answers which); `occ` keeps its runs an occluder.
    pub fn commit(&mut self, law: &Law, occ: bool) -> bool {
        let Some(m) = self.marks.take() else { return false };
        if self.breaks(law, &m) {
            self.undo(&m);
            return false;
        }
        if occ {
            let mut runs = Vec::new();
            for &(key, v) in &m {
                let g = &self.b.iter().find(|(k, _)| *k == key).unwrap().1;
                let n = (g.v() - v) / 3;
                if n > 0 {
                    runs.push((key, v / 3, n));
                }
            }
            if !runs.is_empty() {
                let (lo, hi) = (self.lo, self.hi);
                self.pieces.push(Piece { runs, b: [lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]] });
            }
        }
        true
    }

    /// Every bucket with corners, (band, record) ascending.
    pub fn buckets(&self) -> Vec<(i64, &Bucket)> {
        let mut out: Vec<(i64, &Bucket)> = self.b.iter().filter(|(_, g)| g.v() > 0).map(|(k, g)| (*k, g)).collect();
        out.sort_by_key(|(k, _)| *k);
        out
    }

    /// Its triangles.
    pub fn triangles(&self) -> usize {
        self.b.iter().map(|(_, g)| g.v() / 3).sum()
    }

    /// Does the piece (its buckets' runs since `m`) break the law?
    fn breaks(&self, law: &Law, m: &[(i64, usize)]) -> bool {
        let (lo, hi) = (self.lo, self.hi);
        let f: Vec<_> = law
            .floors
            .iter()
            .filter(|f| {
                hi[1] > f.top + 1e-3 && f.b[0] <= hi[0] && f.b[2] >= lo[0] && f.b[1] <= hi[2] && f.b[3] >= lo[2]
            })
            .collect();
        let x: Vec<_> = law
            .boxes
            .iter()
            .filter(|b| b[0] < hi[0] && b[3] > lo[0] && b[1] < hi[1] && b[4] > lo[1] && b[2] < hi[2] && b[5] > lo[2])
            .collect();
        let r: Vec<_> = law
            .rings
            .iter()
            .filter(|&&[cx, cz, r0, r1, y0, y1]| {
                if !(y0 < hi[1] && y1 > lo[1]) {
                    return false;
                }
                let nx = (lo[0] - cx).max(0.0).max(cx - hi[0]);
                let nz = (lo[2] - cz).max(0.0).max(cz - hi[2]);
                let fx = (lo[0] - cx).abs().max((hi[0] - cx).abs());
                let fz = (lo[2] - cz).abs().max((hi[2] - cz).abs());
                nx * nx + nz * nz < r1 * r1 && fx * fx + fz * fz > r0 * r0
            })
            .collect();
        if f.is_empty() && x.is_empty() && r.is_empty() {
            return false;
        }
        let mut c: Vec<[f64; 6]> = Vec::new();
        for q in &f {
            c.push([q.b[0], q.top + 1e-3, q.b[1], q.b[2], f64::INFINITY, q.b[3]]);
        }
        for b in &x {
            c.push(**b);
        }
        for q in &r {
            c.push([q[0] - q[3], q[4], q[1] - q[3], q[0] + q[3], q[5], q[1] + q[3]]);
        }
        let bad = |x0: f64, y0: f64, z0: f64| -> bool {
            for q in &f {
                if y0 > top_of(q, x0, z0) + 1e-3 && on_floor(q, x0, z0) {
                    return true;
                }
            }
            for b in &x {
                if x0 > b[0] && x0 < b[3] && y0 > b[1] && y0 < b[4] && z0 > b[2] && z0 < b[5] {
                    return true;
                }
            }
            for &&[cx, cz, r0, r1, ya, yb] in &r {
                if y0 <= ya || y0 >= yb {
                    continue;
                }
                let (dx, dz) = (x0 - cx, z0 - cz);
                let d2 = dx * dx + dz * dz;
                if d2 > r0 * r0 && d2 < r1 * r1 {
                    return true;
                }
            }
            false
        };
        for &(key, v0) in m {
            let g = &self.b.iter().find(|(k, _)| *k == key).unwrap().1;
            let p = &g.p;
            let mut v = v0;
            while v < g.v() {
                let i = v * 3;
                let q = |j: usize| p[i + j] as f64;
                let (ax, ay, az, bx, by, bz, cx, cy, cz) = (q(0), q(1), q(2), q(3), q(4), q(5), q(6), q(7), q(8));
                v += 3;
                let (mut tx0, mut tx1, mut ty0, mut ty1, mut tz0, mut tz1) = (ax, ax, ay, ay, az, az);
                if bx < tx0 {
                    tx0 = bx;
                } else if bx > tx1 {
                    tx1 = bx;
                }
                if cx < tx0 {
                    tx0 = cx;
                } else if cx > tx1 {
                    tx1 = cx;
                }
                if by < ty0 {
                    ty0 = by;
                } else if by > ty1 {
                    ty1 = by;
                }
                if cy < ty0 {
                    ty0 = cy;
                } else if cy > ty1 {
                    ty1 = cy;
                }
                if bz < tz0 {
                    tz0 = bz;
                } else if bz > tz1 {
                    tz1 = bz;
                }
                if cz < tz0 {
                    tz0 = cz;
                } else if cz > tz1 {
                    tz1 = cz;
                }
                let near = c
                    .iter()
                    .any(|k| k[0] <= tx1 && k[3] >= tx0 && k[2] <= tz1 && k[5] >= tz0 && k[1] < ty1 && k[4] > ty0);
                if !near {
                    continue;
                }
                if bad(ax, ay, az)
                    || bad(bx, by, bz)
                    || bad(cx, cy, cz)
                    || bad((ax + bx) / 2.0, (ay + by) / 2.0, (az + bz) / 2.0)
                    || bad((bx + cx) / 2.0, (by + cy) / 2.0, (bz + cz) / 2.0)
                    || bad((ax + cx) / 2.0, (ay + cy) / 2.0, (az + cz) / 2.0)
                    || bad((ax + bx + cx) / 3.0, (ay + by + cy) / 3.0, (az + bz + cz) / 3.0)
                {
                    return true;
                }
            }
        }
        false
    }
}
