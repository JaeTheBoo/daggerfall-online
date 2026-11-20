//! `src/world/ships/galleonMesh.js`: the mesh bench every ship of the port builds her parts on. Points, faces and
//! numbers in; a geometry out (positions, normals, uvs, 32-bit indices, a sub-mesh per texture record, a box).
//!
//! A front face's cross(b - a, c - a) points out of it: every face is laid with the normal it should face, and its
//! corners are turned to agree with that normal before they are written. Flat-shaded unless a face is given its
//! corners' own normals. The arithmetic runs in f64 in the JS's order and is kept f32 when finished, as the JS's
//! Float32Arrays keep it.

use crate::makers::js::{cos, hypot, sin, PI};
use crate::makers::meshkit::{Model, Sub};

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scl(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: V3) -> f64 {
    hypot(&a)
}
/// `norm`: a zero (or NaN) length divides by 1, as the JS's `len(a) || 1`.
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [a[0] / l, a[1] / l, a[2] / l]
}
pub fn lerp3(a: V3, b: V3, t: f64) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Newell's normal of a polygon (unnormalised: its length is twice the area).
pub fn newell(pts: &[V3]) -> V3 {
    let mut n = [0.0; 3];
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    n
}

/// Two unit vectors spanning the plane square to `n`.
pub fn basis_of(n: V3) -> (V3, V3) {
    let a = if n[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = norm(cross(a, n));
    (u, cross(n, u))
}

/// A finished bench: the model (a sub-mesh per record, every slot in the bench's archive) and its box
/// (Mesh.bounds: centre and extent, from the f64 points before they were kept f32).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Geometry {
    pub model: Model,
    pub center: V3,
    pub extent: V3,
}

#[derive(Clone, Debug, Default)]
struct Group {
    rec: u32,
    p: Vec<f64>,
    n: Vec<f64>,
    uv: Vec<f64>,
}

/// MeshBench: triangles grouped by the texture record they wear.
#[derive(Clone, Debug)]
pub struct MeshBench {
    pub archive: u32,
    groups: Vec<Group>,
}

impl MeshBench {
    pub fn new(archive: u32) -> Self {
        Self { archive, groups: Vec::new() }
    }

    fn group(&mut self, rec: u32) -> &mut Group {
        let i = match self.groups.iter().position(|g| g.rec == rec) {
            Some(i) => i,
            None => {
                self.groups.push(Group { rec, ..Group::default() });
                self.groups.len() - 1
            }
        };
        &mut self.groups[i]
    }

    /// One triangle facing `facing` (its corners swapped if they wind the other way), each corner's uv, and a normal:
    /// its own flat one unless `normals` gives the corners theirs. A triangle with no area is dropped.
    #[allow(clippy::too_many_arguments)]
    pub fn tri(
        &mut self,
        rec: u32,
        a: V3,
        mut b: V3,
        mut c: V3,
        ua: Uv,
        mut ub: Uv,
        mut uc: Uv,
        facing: Option<V3>,
        mut normals: Option<[V3; 3]>,
    ) {
        let mut n = cross(sub(b, a), sub(c, a));
        if let Some(f) = facing {
            if dot(n, f) < 0.0 {
                std::mem::swap(&mut b, &mut c);
                std::mem::swap(&mut ub, &mut uc);
                normals = normals.map(|m| [m[0], m[2], m[1]]);
                n = scl(n, -1.0);
            }
        }
        let l = len(n);
        if !(l > 1e-12) {
            return;
        }
        let fln = scl(n, 1.0 / l);
        let g = self.group(rec);
        for (i, (p, uv)) in [(a, ua), (b, ub), (c, uc)].into_iter().enumerate() {
            g.p.extend_from_slice(&p);
            let nn = match normals {
                Some(m) => norm(m[i]),
                None => fln,
            };
            g.n.extend_from_slice(&nn);
            g.uv.extend_from_slice(&uv);
        }
    }

    /// A convex polygon facing `facing`, fanned from its first corner.
    pub fn poly(&mut self, rec: u32, pts: &[V3], uvs: &[Uv], facing: V3) {
        for i in 1..pts.len().saturating_sub(1) {
            self.tri(rec, pts[0], pts[i], pts[i + 1], uvs[0], uvs[i], uvs[i + 1], Some(facing), None);
        }
    }

    /// A quad a-b-c-d (in order round it) facing `facing`.
    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, uvs: [Uv; 4], facing: V3) {
        self.poly(rec, &[a, b, c, d], &uvs, facing);
    }

    pub fn triangle_count(&self) -> usize {
        self.groups.iter().map(|g| g.p.len() / 9).sum()
    }

    /// `finish`: a sub-mesh per record in record order, each slot the bench's archive. None when it holds nothing.
    pub fn finish(&self) -> Option<Geometry> {
        let mut groups: Vec<&Group> = self.groups.iter().filter(|g| !g.p.is_empty()).collect();
        if groups.is_empty() {
            return None;
        }
        groups.sort_by_key(|g| g.rec);
        let mut m = Model::default();
        let (mut min, mut max) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        let mut v = 0u32;
        for g in groups {
            let start = v;
            m.positions.extend(g.p.iter().map(|&x| x as f32));
            m.normals.extend(g.n.iter().map(|&x| x as f32));
            m.uvs.extend(g.uv.iter().map(|&x| x as f32));
            let count = (g.p.len() / 3) as u32;
            m.indices.extend(v..v + count);
            for p in g.p.chunks_exact(3) {
                for k in 0..3 {
                    if p[k] < min[k] {
                        min[k] = p[k];
                    }
                    if p[k] > max[k] {
                        max[k] = p[k];
                    }
                }
            }
            v += count;
            m.sub_meshes.push(Sub { tex: [self.archive, g.rec], start_index: start, primitive_count: count / 3 });
        }
        Some(Geometry {
            model: m,
            center: [0, 1, 2].map(|k| (min[k] + max[k]) / 2.0),
            extent: [0, 1, 2].map(|k| (max[k] - min[k]) / 2.0),
        })
    }
}

/// `toFixed(4)`'s key of an f32 coordinate: its sign and its value in ten-thousandths, a half rounded up. `x * 1e4` is
/// exact in f64 for an f32 `x` (24 + 14 bits), so the tie is the JS's own; -0 keys as 0, as toFixed prints it.
fn weld_key(x: f32) -> (bool, f64) {
    let v = (x as f64).abs() * 1e4;
    let f = v.floor();
    (x < 0.0, if v - f >= 0.5 { f + 1.0 } else { f })
}

/// `colliderOf`: a collider's triangles out of a geometry, corners welded where they coincide to 0.1 mm. Its normals
/// and uvs are zeros; its box the geometry's.
pub fn collider_of(g: &Geometry) -> Geometry {
    let p = &g.model.positions;
    let mut keys: std::collections::HashMap<[(bool, u64); 3], u32> = std::collections::HashMap::new();
    let (mut pos, mut idx) = (Vec::new(), Vec::new());
    for &v in &g.model.indices {
        let v = v as usize * 3;
        let key = [0, 1, 2].map(|k| {
            let (s, n) = weld_key(p[v + k]);
            (s, n as u64)
        });
        let at = *keys.entry(key).or_insert_with(|| {
            pos.extend_from_slice(&p[v..v + 3]);
            (pos.len() / 3 - 1) as u32
        });
        idx.push(at);
    }
    let n = pos.len();
    Geometry {
        model: Model {
            normals: vec![0.0; n],
            uvs: vec![0.0; n / 3 * 2],
            sub_meshes: vec![Sub { tex: [0, 0], start_index: 0, primitive_count: idx.len() as u32 / 3 }],
            positions: pos,
            indices: idx,
        },
        center: g.center,
        extent: g.extent,
    }
}

/// `planarUv`: a point's two in-plane coordinates over the tile, on the world's axes where the face is square to one.
pub fn planar_uv(p: V3, n: V3, tile: [f64; 2]) -> Uv {
    let (ax, ay, az) = (n[0].abs(), n[1].abs(), n[2].abs());
    let (u, v) = if ay >= ax && ay >= az {
        (p[2], p[0])
    } else if ax >= az {
        (if n[0] >= 0.0 { p[2] } else { -p[2] }, p[1])
    } else {
        (if n[2] >= 0.0 { -p[0] } else { p[0] }, p[1])
    };
    [if tile[0] != 0.0 { u / tile[0] } else { u }, if tile[1] != 0.0 { v / tile[1] } else { v }]
}

/// `box`'s options.
pub struct BoxOpts<'a> {
    pub axes: [V3; 3],
    pub tile: [f64; 2],
    pub skip: &'a [usize],
    /// `uvFace(faceIndex, corner)`, in place of the planar uv.
    pub uv_face: Option<&'a dyn Fn(usize, usize) -> Uv>,
}

impl Default for BoxOpts<'_> {
    fn default() -> Self {
        Self { axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], tile: [1.0, 1.0], skip: &[], uv_face: None }
    }
}

/// The box's six faces in the JS's order: +X, -X, +Y, -Y, +Z, -Z, each its four corners' signs.
const BOX_FACES: [(usize, f64, [[f64; 3]; 4]); 6] = [
    (0, 1.0, [[1., -1., -1.], [1., 1., -1.], [1., 1., 1.], [1., -1., 1.]]),
    (0, -1.0, [[-1., -1., 1.], [-1., 1., 1.], [-1., 1., -1.], [-1., -1., -1.]]),
    (1, 1.0, [[-1., 1., -1.], [-1., 1., 1.], [1., 1., 1.], [1., 1., -1.]]),
    (1, -1.0, [[-1., -1., 1.], [-1., -1., -1.], [1., -1., -1.], [1., -1., 1.]]),
    (2, 1.0, [[1., -1., 1.], [1., 1., 1.], [-1., 1., 1.], [-1., -1., 1.]]),
    (2, -1.0, [[-1., -1., -1.], [-1., 1., -1.], [1., 1., -1.], [1., -1., -1.]]),
];

/// `box`: centre `c`, half sizes `h` along its axes, six faces outward, each uv'd planar on its tile or by `uv_face`.
pub fn box_(bench: &mut MeshBench, rec: u32, c: V3, h: V3, o: &BoxOpts) {
    let [x, y, z] = o.axes;
    let pt = |s: [f64; 3]| add(add(add(c, scl(x, s[0] * h[0])), scl(y, s[1] * h[1])), scl(z, s[2] * h[2]));
    for (fi, (axis, sign, cs)) in BOX_FACES.iter().enumerate() {
        if o.skip.contains(&fi) {
            continue;
        }
        let n = if *sign > 0.0 { o.axes[*axis] } else { scl(o.axes[*axis], -1.0) };
        let pts = cs.map(pt);
        let uvs: [Uv; 4] = match o.uv_face {
            Some(f) => [0, 1, 2, 3].map(|k| f(fi, k)),
            None => pts.map(|p| planar_uv(p, n, o.tile)),
        };
        bench.quad(rec, pts[0], pts[1], pts[2], pts[3], uvs, n);
    }
}

/// `prism`'s options (its `ref` axis is not ported: no part here passes one).
#[derive(Clone, Copy)]
pub struct PrismOpts {
    pub cap_rec: Option<u32>,
    pub caps: [bool; 2],
    pub smooth: bool,
    pub u_round: f64,
    pub tile_v: f64,
    pub twist: f64,
}

impl Default for PrismOpts {
    fn default() -> Self {
        Self { cap_rec: None, caps: [true, true], smooth: false, u_round: 1.0, tile_v: 1.0, twist: 0.0 }
    }
}

impl PrismOpts {
    pub fn smooth() -> Self {
        Self { smooth: true, ..Self::default() }
    }
}

/// `prism`: a tapered prism from `p0` (radius r0) to `p1` (radius r1), `sides` faces round it, capped as asked.
#[allow(clippy::too_many_arguments)]
pub fn prism(bench: &mut MeshBench, rec: u32, p0: V3, p1: V3, r0: f64, r1: f64, sides: u32, o: PrismOpts) {
    let axis = sub(p1, p0);
    let l = len(axis);
    if !(l > 1e-9) {
        return;
    }
    let w = scl(axis, 1.0 / l);
    let (e1, e2) = basis_of(w);
    let sides_f = sides as f64;
    let angle = |k: u32| o.twist + (k as f64 / sides_f) * PI * 2.0;
    let ring_at = |p: V3, r: f64, k: u32| {
        let a = angle(k);
        add(p, add(scl(e1, cos(a) * r), scl(e2, sin(a) * r)))
    };
    let dir_at = |k: u32| {
        let a = angle(k);
        add(scl(e1, cos(a)), scl(e2, sin(a)))
    };
    for k in 0..sides {
        let (a0, a1, b0, b1) = (ring_at(p0, r0, k), ring_at(p0, r0, k + 1), ring_at(p1, r1, k), ring_at(p1, r1, k + 1));
        let mid = norm(add(dir_at(k), dir_at(k + 1)));
        let u0 = (k as f64 / sides_f) * o.u_round;
        let u1 = ((k + 1) as f64 / sides_f) * o.u_round;
        let v1 = l / o.tile_v;
        if o.smooth {
            let (n0, n1) = (dir_at(k), dir_at(k + 1));
            bench.tri(rec, a0, a1, b1, [u0, 0.0], [u1, 0.0], [u1, v1], Some(mid), Some([n0, n1, n1]));
            bench.tri(rec, a0, b1, b0, [u0, 0.0], [u1, v1], [u0, v1], Some(mid), Some([n0, n1, n0]));
        } else {
            bench.quad(rec, a0, a1, b1, b0, [[u0, 0.0], [u1, 0.0], [u1, v1], [u0, v1]], mid);
        }
    }
    let cap_rec = o.cap_rec.unwrap_or(rec);
    let cap = |bench: &mut MeshBench, p: V3, r: f64, n: V3| {
        let (mut pts, mut uvs) = (Vec::new(), Vec::new());
        for k in 0..sides {
            pts.push(ring_at(p, r, k));
            let a = (k as f64 / sides_f) * PI * 2.0;
            uvs.push([0.5 + 0.5 * cos(a), 0.5 + 0.5 * sin(a)]);
        }
        bench.poly(cap_rec, &pts, &uvs, n);
    };
    if o.caps[0] && r0 > 0.0 {
        cap(bench, p0, r0, scl(w, -1.0));
    }
    if o.caps[1] && r1 > 0.0 {
        cap(bench, p1, r1, w);
    }
}

/// `rope`: a four-sided smooth prism from each point to the next, its v carried along the run's length.
pub fn rope(bench: &mut MeshBench, rec: u32, points: &[V3], r: f64) {
    rope_with(bench, rec, points, r, 4, 0.5);
}

pub fn rope_with(bench: &mut MeshBench, rec: u32, points: &[V3], r: f64, sides: u32, tile_v: f64) {
    let mut along = 0.0;
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let l = len(sub(b, a));
        let before = bench.group(rec).uv.len();
        let o = PrismOpts { caps: [false, false], smooth: true, tile_v, ..PrismOpts::default() };
        prism(bench, rec, a, b, r, r, sides, o);
        let uv = &mut bench.group(rec).uv;
        let mut k = before + 1;
        while k < uv.len() {
            uv[k] += along / tile_v;
            k += 2;
        }
        along += l;
    }
}

/// `sagging`: a catenary's sag between two points, `n` pieces, the middle `sag` metres under the chord.
pub fn sagging(a: V3, b: V3, sag: f64, n: u32) -> Vec<V3> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let mut p = lerp3(a, b, t);
            p[1] -= sag * 4.0 * t * (1.0 - t);
            p
        })
        .collect()
}

/// carrackModel.js `mirroredX`: x negated (normals with it), triangles wound back, uvs as they were.
pub fn mirrored_x(g: &Geometry) -> Geometry {
    let mut out = g.clone();
    for p in out.model.positions.chunks_exact_mut(3) {
        p[0] = -p[0];
    }
    for n in out.model.normals.chunks_exact_mut(3) {
        n[0] = -n[0];
    }
    for t in out.model.indices.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    out.center[0] = -g.center[0];
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weld_key_rounds_halves_up_and_keeps_minus_zero_as_zero() {
        assert_eq!(weld_key(0.03125), (false, 313.0));
        assert_eq!(weld_key(-0.03125), (true, 313.0));
        assert_eq!(weld_key(-0.0), (false, 0.0));
        assert_eq!(weld_key(-0.00001), (true, 0.0));
    }

    #[test]
    fn a_face_turns_to_its_facing() {
        let mut b = MeshBench::new(1);
        let (o, x, z) = ([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        b.tri(7, o, x, z, [0.0; 2], [0.0; 2], [0.0; 2], Some([0.0, 1.0, 0.0]), None);
        let g = b.finish().unwrap();
        assert_eq!(&g.model.normals[..3], &[0.0, 1.0, 0.0]);
        assert_eq!(g.model.sub_meshes[0].tex, [1, 7]);
    }
}
