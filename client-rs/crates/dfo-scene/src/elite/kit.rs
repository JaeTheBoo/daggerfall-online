//! The Elite Gates' mesh kit: `src/world/eliteGates/meshKit.js` createMeshKit and meshKitBounds. Faces are worked in
//! 64-bit floats and kept in 32-bit buckets, one bucket a record; every face is flat-shaded and wound so
//! (b - a) x (c - a) looks the way its caller asked. The pack is one sub-mesh a record, lowest record first.

use std::collections::BTreeMap;

use crate::makers::js::{cos, hypot, sin, PI};
use crate::mesh::{ModelMesh, SubMeshDraw};

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];

/// The kit's default triangle and quad texture corners.
pub const TRI_UV: [Uv; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
pub const QUAD_UV: [Uv; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: V3) -> V3 {
    let l = hypot(&a);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Which way a face must look: a direction (`dir`), a point it looks away from, or anywhere (None).
#[derive(Clone, Copy, Debug)]
pub enum Out {
    Any,
    Dir(V3),
    From(V3),
}

#[derive(Default)]
struct Bucket {
    p: Vec<f32>,
    n: Vec<f32>,
    uv: Vec<f32>,
}

/// A baked mesh the kit copies faces from (`{ positions, normals, uvs, indices }`).
pub struct BakedMesh<'a> {
    pub positions: &'a [f64],
    pub normals: &'a [f64],
    pub uvs: &'a [f64],
    pub indices: &'a [u32],
}

/// createMeshKit: faces by record.
#[derive(Default)]
pub struct MeshKit {
    by_rec: BTreeMap<u32, Bucket>,
    verts: usize,
}

impl MeshKit {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn vertex_count(&self) -> usize {
        self.verts
    }

    pub fn triangle_count(&self) -> usize {
        self.verts / 3
    }

    /// The records the kit holds, lowest first.
    pub fn records(&self) -> Vec<u32> {
        self.by_rec.keys().copied().collect()
    }

    #[allow(clippy::too_many_arguments)]
    /// rawTri: one triangle wound as given, its normal (b - a) x (c - a).
    fn raw_tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let nn = unit(cross(sub(b, a), sub(c, a)));
        let g = self.by_rec.entry(rec).or_default();
        for (q, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend(q.map(|v| v as f32));
            g.n.extend(nn.map(|v| v as f32));
            g.uv.extend(u.map(|v| v as f32));
        }
        self.verts += 3;
    }

    fn facing(a: V3, b: V3, c: V3, out: Out) -> bool {
        let nn = cross(sub(b, a), sub(c, a));
        match out {
            Out::Any => true,
            Out::Dir(d) => dot(nn, d) >= 0.0,
            Out::From(p) => {
                let mid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
                dot(nn, sub(mid, p)) >= 0.0
            }
        }
    }

    /// One triangle wound to face `out`.
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, out: Out, uv: [Uv; 3]) -> &mut Self {
        if Self::facing(a, b, c, out) {
            self.raw_tri(rec, a, b, c, uv[0], uv[1], uv[2]);
        } else {
            self.raw_tri(rec, a, c, b, uv[0], uv[2], uv[1]);
        }
        self
    }

    /// One quad a-b-c-d (a convex ring), wound to face `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, out: Out, uv: [Uv; 4]) -> &mut Self {
        if Self::facing(a, b, c, out) {
            self.raw_tri(rec, a, b, c, uv[0], uv[1], uv[2]);
            self.raw_tri(rec, a, c, d, uv[0], uv[2], uv[3]);
        } else {
            self.raw_tri(rec, a, d, c, uv[0], uv[3], uv[2]);
            self.raw_tri(rec, a, c, b, uv[0], uv[2], uv[1]);
        }
        self
    }

    /// An axis-aligned box from `lo` to `hi`, every face out, `skip` the faces left off ("top", "bottom", "nx", "px",
    /// "nz", "pz"), `uv_scale` texels a metre (0.5 in the JS by default).
    pub fn cuboid(&mut self, rec: u32, lo: V3, hi: V3, skip: &[&str], uv_scale: f64) -> &mut Self {
        let ([x0, y0, z0], [x1, y1, z1], s) = (lo, hi, uv_scale);
        let u = |a: f64, b: f64| [[0.0, 0.0], [a * s, 0.0], [a * s, b * s], [0.0, b * s]];
        let faces: [(&str, [V3; 4], V3, [Uv; 4]); 6] = [
            ("top", [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0], u(x1 - x0, z1 - z0)),
            ("bottom", [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0.0, -1.0, 0.0], u(x1 - x0, z1 - z0)),
            ("nz", [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0.0, 0.0, -1.0], u(x1 - x0, y1 - y0)),
            ("pz", [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, 1.0], u(x1 - x0, y1 - y0)),
            ("nx", [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], [-1.0, 0.0, 0.0], u(z1 - z0, y1 - y0)),
            ("px", [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], [1.0, 0.0, 0.0], u(z1 - z0, y1 - y0)),
        ];
        for (name, q, out, uv) in faces {
            if !skip.contains(&name) {
                self.quad(rec, q[0], q[1], q[2], q[3], Out::Dir(out), uv);
            }
        }
        self
    }

    #[allow(clippy::too_many_arguments)]
    /// A polygon in the xz plane stood from `y0` to `y1`, its sides out, its caps fanned from its first point.
    pub fn prism(
        &mut self,
        rec: u32,
        poly: &[[f64; 2]],
        y0: f64,
        y1: f64,
        top: bool,
        bottom: bool,
        uv_scale: f64,
    ) -> &mut Self {
        let n = poly.len();
        let cx = poly.iter().fold(0.0, |a, p| a + p[0]) / n as f64;
        let cz = poly.iter().fold(0.0, |a, p| a + p[1]) / n as f64;
        let mut along = 0.0;
        for k in 0..n {
            let (p, q) = (poly[k], poly[(k + 1) % n]);
            let len = hypot(&[q[0] - p[0], q[1] - p[1]]);
            let out = [(p[0] + q[0]) / 2.0 - cx, 0.0, (p[1] + q[1]) / 2.0 - cz];
            let (u0, u1, v) = (along * uv_scale, (along + len) * uv_scale, (y1 - y0) * uv_scale);
            self.quad(
                rec,
                [p[0], y0, p[1]],
                [q[0], y0, q[1]],
                [q[0], y1, q[1]],
                [p[0], y1, p[1]],
                Out::Dir(out),
                [[u0, 0.0], [u1, 0.0], [u1, v], [u0, v]],
            );
            along += len;
        }
        let cap = |kit: &mut Self, y: f64, up: f64| {
            for k in 1..n.saturating_sub(1) {
                let (a, b, c) = (poly[0], poly[k], poly[k + 1]);
                kit.tri(
                    rec,
                    [a[0], y, a[1]],
                    [b[0], y, b[1]],
                    [c[0], y, c[1]],
                    Out::Dir([0.0, up, 0.0]),
                    [
                        [a[0] * uv_scale, a[1] * uv_scale],
                        [b[0] * uv_scale, b[1] * uv_scale],
                        [c[0] * uv_scale, c[1] * uv_scale],
                    ],
                );
            }
        };
        if top {
            cap(self, y1, 1.0);
        }
        if bottom {
            cap(self, y0, -1.0);
        }
        self
    }

    /// A closed 2D profile (u across, v up) carried from `a` to `b` (never vertical); `caps` closes both ends.
    pub fn extrude(&mut self, rec: u32, profile: &[[f64; 2]], a: V3, b: V3, caps: bool, uv_scale: f64) -> &mut Self {
        let d = unit(sub(b, a));
        let side = unit(cross(d, [0.0, 1.0, 0.0]));
        let up = cross(side, d);
        let len = hypot(&[b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
        let at = |o: V3, p: [f64; 2]| {
            [
                o[0] + side[0] * p[0] + up[0] * p[1],
                o[1] + side[1] * p[0] + up[1] * p[1],
                o[2] + side[2] * p[0] + up[2] * p[1],
            ]
        };
        let n = profile.len();
        let cu = profile.iter().fold(0.0, |s, p| s + p[0]) / n as f64;
        let cv = profile.iter().fold(0.0, |s, p| s + p[1]) / n as f64;
        for k in 0..n {
            let (p, q) = (profile[k], profile[(k + 1) % n]);
            let mid = [(p[0] + q[0]) / 2.0 - cu, (p[1] + q[1]) / 2.0 - cv];
            let out = [
                side[0] * mid[0] + up[0] * mid[1],
                side[1] * mid[0] + up[1] * mid[1],
                side[2] * mid[0] + up[2] * mid[1],
            ];
            let w = hypot(&[q[0] - p[0], q[1] - p[1]]);
            let uv = [[0.0, 0.0], [w * uv_scale, 0.0], [w * uv_scale, len * uv_scale], [0.0, len * uv_scale]];
            self.quad(rec, at(a, p), at(a, q), at(b, q), at(b, p), Out::Dir(out), uv);
        }
        if caps {
            for (o, s) in [(a, -1.0), (b, 1.0)] {
                for k in 1..n.saturating_sub(1) {
                    let out = Out::Dir([d[0] * s, d[1] * s, d[2] * s]);
                    self.tri(rec, at(o, profile[0]), at(o, profile[k]), at(o, profile[k + 1]), out, TRI_UV);
                }
            }
        }
        self
    }

    /// A profile of [r, y] (bottom to top) turned about the y axis through `centre` in `sides` steps from `a0` to `a1`
    /// (a whole turn in the JS by default), its faces out from the axis.
    #[allow(clippy::too_many_arguments)]
    pub fn lathe(
        &mut self,
        rec: u32,
        profile: &[[f64; 2]],
        sides: u32,
        centre: V3,
        a0: f64,
        a1: f64,
        uv_scale: f64,
    ) -> &mut Self {
        let sf = sides as f64;
        for k in 0..sides {
            let kf = k as f64;
            let t0 = a0 + ((a1 - a0) * kf) / sf;
            let t1 = a0 + ((a1 - a0) * (kf + 1.0)) / sf;
            let (c0, s0, c1, s1) = (cos(t0), sin(t0), cos(t1), sin(t1));
            for j in 0..profile.len().saturating_sub(1) {
                let ([r0, y0], [r1, y1]) = (profile[j], profile[j + 1]);
                let at = |r: f64, y: f64, c: f64, s: f64| [centre[0] + r * c, centre[1] + y, centre[2] + r * s];
                let (mid, mids) = (cos((t0 + t1) / 2.0), sin((t0 + t1) / 2.0));
                let (pa, pb, pc, pd) = (at(r0, y0, c0, s0), at(r0, y0, c1, s1), at(r1, y1, c1, s1), at(r1, y1, c0, s0));
                let rmax = r0.max(r1);
                if rmax <= 0.0 {
                    continue;
                }
                let u0 = (kf / sf) * PI * 2.0 * rmax * uv_scale;
                let u1 = ((kf + 1.0) / sf) * PI * 2.0 * rmax * uv_scale;
                let uv = [[u0, y0 * uv_scale], [u1, y0 * uv_scale], [u1, y1 * uv_scale], [u0, y1 * uv_scale]];
                let (nr, ny) = (y1 - y0, -(r1 - r0));
                // The profile's own outward normal (bottom to top, the solid on the axis's side).
                let out = Out::Dir([nr * mid, ny, nr * mids]);
                if r0 <= 0.0 {
                    self.tri(rec, pa, pc, pd, out, [uv[0], uv[2], uv[3]]);
                } else if r1 <= 0.0 {
                    self.tri(rec, pa, pb, pc, out, [uv[0], uv[1], uv[2]]);
                } else {
                    self.quad(rec, pa, pb, pc, pd, out, uv);
                }
            }
        }
        self
    }

    /// A closed 2D profile carried along polyline `path`, framed at each vertex by parallel transport (no twist);
    /// `closed` joins the last point to the first.
    pub fn sweep(&mut self, rec: u32, profile: &[[f64; 2]], path: &[V3], closed: bool, uv_scale: f64) -> &mut Self {
        let m = path.len();
        if m < 2 {
            return self;
        }
        let tangent = |i: usize| {
            if closed {
                unit(sub(path[(i + 1) % m], path[(i + m - 1) % m]))
            } else {
                unit(sub(path[(i + 1).min(m - 1)], path[i.saturating_sub(1)]))
            }
        };
        let t = tangent(0);
        let mut side = unit(if t[1].abs() > 0.95 { cross(t, [1.0, 0.0, 0.0]) } else { cross(t, [0.0, 1.0, 0.0]) });
        let mut rings: Vec<Vec<V3>> = Vec::with_capacity(m);
        for (i, at) in path.iter().enumerate() {
            let ti = tangent(i);
            // Carried, never re-picked.
            let k = dot(side, ti);
            side = unit(sub(side, [ti[0] * k, ti[1] * k, ti[2] * k]));
            let up = cross(side, ti);
            rings.push(
                profile
                    .iter()
                    .map(|p| {
                        [
                            at[0] + side[0] * p[0] + up[0] * p[1],
                            at[1] + side[1] * p[0] + up[1] * p[1],
                            at[2] + side[2] * p[0] + up[2] * p[1],
                        ]
                    })
                    .collect(),
            );
        }
        let segs = if closed { m } else { m - 1 };
        let mut along = 0.0;
        let pn = profile.len();
        for i in 0..segs {
            let (a, b) = (&rings[i], &rings[(i + 1) % m]);
            let (ca, cb) = (path[i], path[(i + 1) % m]);
            let len = hypot(&sub(cb, ca));
            let cm = [(ca[0] + cb[0]) / 2.0, (ca[1] + cb[1]) / 2.0, (ca[2] + cb[2]) / 2.0];
            for k in 0..pn {
                let k1 = (k + 1) % pn;
                let (u0, u1) = (k as f64 * uv_scale, (k as f64 + 1.0) * uv_scale);
                let (v0, v1) = (along * uv_scale, (along + len) * uv_scale);
                let uv = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
                self.quad(rec, a[k], a[k1], b[k1], b[k], Out::From(cm), uv);
            }
            along += len;
        }
        self
    }

    /// `count` triangles of a baked mesh from index `start`, each vertex moved by `at`, its own normals and UVs kept.
    pub fn mesh(&mut self, rec: u32, src: &BakedMesh, start: usize, count: usize, at: V3) -> &mut Self {
        let g = self.by_rec.entry(rec).or_default();
        for &v in &src.indices[start..start + count * 3] {
            let v = v as usize;
            for (k, o) in at.iter().enumerate() {
                g.p.push((src.positions[v * 3 + k] + o) as f32);
                g.n.push(src.normals[v * 3 + k] as f32);
            }
            g.uv.push(src.uvs[v * 2] as f32);
            g.uv.push(src.uvs[v * 2 + 1] as f32);
        }
        self.verts += count * 3;
        self
    }

    /// The pack: renderer.createMesh's model, a sub-mesh a record (lowest first) under `archive`.
    pub fn pack(&self, archive: u32) -> ModelMesh {
        let mut m = ModelMesh::default();
        for (&rec, g) in &self.by_rec {
            let start = (m.positions.len() / 3) as u32;
            let count = (g.p.len() / 3) as u32;
            m.positions.extend_from_slice(&g.p);
            m.normals.extend_from_slice(&g.n);
            m.uvs.extend_from_slice(&g.uv);
            m.indices.extend(start..start + count);
            m.draws.push(SubMeshDraw { archive, record: rec, start_index: start, index_count: count });
        }
        m
    }
}

/// meshKitBounds: `[minx, miny, minz, maxx, maxy, maxz]`, their centre, and the radius about it holding every vertex.
pub fn bounds(positions: &[f32]) -> ([f64; 6], V3, f64) {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for p in positions.chunks_exact(3) {
        for k in 0..3 {
            b[k] = b[k].min(p[k] as f64);
            b[k + 3] = b[k + 3].max(p[k] as f64);
        }
    }
    let c = [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0, (b[2] + b[5]) / 2.0];
    let r = positions
        .chunks_exact(3)
        .fold(0f64, |r, p| r.max(hypot(&[p[0] as f64 - c[0], p[1] as f64 - c[1], p[2] as f64 - c[2]])));
    (b, c, r)
}
