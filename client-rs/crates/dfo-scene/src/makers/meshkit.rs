//! The makers' mesh kit: `src/world/detStandIns.js` MeshBuilder (faces grown in 64-bit floats, kept 32-bit when built)
//! and `src/world/capitalModels.js` vanillaTexels, northward and modelPart (a capital model as the model door serves
//! it).

use super::js::{cos, hypot, sin, PI};
use super::paint::{CAPITAL_ARCHIVE, CAPITAL_CUT_RECORDS};
use crate::mesh::{ModelMesh, SubMeshDraw};

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];
/// A picture: [archive, record].
pub type Tex = [u32; 2];

/// MeshBuilder's default quad corners' texture coordinates.
pub const QUAD_UV: [Uv; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, -1.0], [0.0, -1.0]];

/// One picture's faces, as the JS's group arrays (plain numbers until built).
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub tex: Tex,
    pub positions: Vec<f64>,
    pub normals: Vec<f64>,
    pub uvs: Vec<f64>,
    pub indices: Vec<u32>,
}

/// MeshBuilder: faces grouped by picture in the order each picture was first used.
#[derive(Clone, Debug, Default)]
pub struct MeshBuilder {
    pub groups: Vec<Group>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    fn group(&mut self, tex: Tex) -> &mut Group {
        let i = match self.groups.iter().position(|g| g.tex == tex) {
            Some(i) => i,
            None => {
                self.groups.push(Group { tex, ..Group::default() });
                self.groups.len() - 1
            }
        };
        &mut self.groups[i]
    }

    /// One triangle with a normal, its winding turned to face along it.
    #[allow(clippy::too_many_arguments)]
    pub fn tri_uv(&mut self, tex: Tex, a: V3, b: V3, c: V3, n: V3, ua: Uv, ub: Uv, uc: Uv) {
        let g = self.group(tex);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let flip = cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] < 0.0;
        let verts = if flip { [(a, ua), (c, uc), (b, ub)] } else { [(a, ua), (b, ub), (c, uc)] };
        let base = (g.positions.len() / 3) as u32;
        for (p, uv) in verts {
            g.positions.extend_from_slice(&p);
            g.normals.extend_from_slice(&n);
            g.uvs.extend_from_slice(&uv);
        }
        g.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// tri with its default corners' coordinates.
    pub fn tri(&mut self, tex: Tex, a: V3, b: V3, c: V3, n: V3) {
        self.tri_uv(tex, a, b, c, n, [0.0, 0.0], [1.0, 0.0], [1.0, -1.0]);
    }

    /// A quad p0-p1-p2-p3 (in order round its edge) facing n.
    #[allow(clippy::too_many_arguments)]
    pub fn quad_uv(&mut self, tex: Tex, p0: V3, p1: V3, p2: V3, p3: V3, n: V3, uv: [Uv; 4]) {
        self.tri_uv(tex, p0, p1, p2, n, uv[0], uv[1], uv[2]);
        self.tri_uv(tex, p0, p2, p3, n, uv[0], uv[2], uv[3]);
    }

    pub fn quad(&mut self, tex: Tex, p0: V3, p1: V3, p2: V3, p3: V3, n: V3) {
        self.quad_uv(tex, p0, p1, p2, p3, n, QUAD_UV);
    }

    /// Both faces of a thin sheet.
    #[allow(clippy::too_many_arguments)]
    pub fn sheet(&mut self, tex: Tex, p0: V3, p1: V3, p2: V3, p3: V3, n: V3, uv: [Uv; 4]) {
        self.quad_uv(tex, p0, p1, p2, p3, n, uv);
        self.quad_uv(tex, p0, p1, p2, p3, [-n[0], -n[1], -n[2]], uv);
    }

    /// An axis-aligned box centred at c with extents s.
    pub fn box_(&mut self, tex: Tex, c: V3, s: V3, uv_scale: f64) {
        let [cx, cy, cz] = c;
        let [hx, hy, hz] = [s[0] / 2.0, s[1] / 2.0, s[2] / 2.0];
        let p = |x: f64, y: f64, z: f64| [cx + x * hx, cy + y * hy, cz + z * hz];
        let u = |w: f64, h: f64| [[0.0, 0.0], [w * uv_scale, 0.0], [w * uv_scale, -h * uv_scale], [0.0, -h * uv_scale]];
        self.quad_uv(tex, p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.), [0., 0., 1.], u(s[0], s[1]));
        self.quad_uv(
            tex,
            p(1., -1., -1.),
            p(-1., -1., -1.),
            p(-1., 1., -1.),
            p(1., 1., -1.),
            [0., 0., -1.],
            u(s[0], s[1]),
        );
        self.quad_uv(tex, p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.), [1., 0., 0.], u(s[2], s[1]));
        self.quad_uv(
            tex,
            p(-1., -1., -1.),
            p(-1., -1., 1.),
            p(-1., 1., 1.),
            p(-1., 1., -1.),
            [-1., 0., 0.],
            u(s[2], s[1]),
        );
        self.quad_uv(tex, p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.), [0., 1., 0.], u(s[0], s[2]));
        self.quad_uv(
            tex,
            p(-1., -1., -1.),
            p(1., -1., -1.),
            p(1., -1., 1.),
            p(-1., -1., 1.),
            [0., -1., 0.],
            u(s[0], s[2]),
        );
    }

    /// A cylinder along +Y from `base`, radius r, height h, `seg` sides; `v_repeat` metres a picture's height.
    #[allow(clippy::too_many_arguments)]
    pub fn cylinder_y(&mut self, tex: Tex, base: V3, r: f64, h: f64, seg: u32, v_repeat: f64, caps: bool) {
        let [bx, by, bz] = base;
        for i in 0..seg {
            let a0 = (i as f64 / seg as f64) * PI * 2.0;
            let a1 = ((i + 1) as f64 / seg as f64) * PI * 2.0;
            let am = (a0 + a1) / 2.0;
            let p = |a: f64, y: f64| [bx + cos(a) * r, by + y, bz + sin(a) * r];
            let n = [cos(am), 0.0, sin(am)];
            let (u0, u1, v) = (i as f64 / seg as f64, (i + 1) as f64 / seg as f64, -h / v_repeat);
            self.quad_uv(tex, p(a0, 0.0), p(a1, 0.0), p(a1, h), p(a0, h), n, [[u0, 0.0], [u1, 0.0], [u1, v], [u0, v]]);
            if caps {
                self.tri(tex, [bx, by + h, bz], p(a0, h), p(a1, h), [0.0, 1.0, 0.0]);
                self.tri(tex, [bx, by, bz], p(a1, 0.0), p(a0, 0.0), [0.0, -1.0, 0.0]);
            }
        }
    }

    /// The number of position values so far, per group (capitalShapes.js translated's mark).
    pub fn mark(&self) -> Vec<usize> {
        self.groups.iter().map(|g| g.positions.len()).collect()
    }

    /// capitalShapes.js translated: everything added since `mark`, moved by (x, y, z).
    pub fn shift_since(&mut self, mark: &[usize], x: f64, y: f64, z: f64) {
        for (k, g) in self.groups.iter_mut().enumerate() {
            let mut i = mark.get(k).copied().unwrap_or(0);
            while i < g.positions.len() {
                g.positions[i] += x;
                g.positions[i + 1] += y;
                g.positions[i + 2] += z;
                i += 3;
            }
        }
    }

    /// build: the groups joined in order, the arrays 32-bit.
    pub fn build(&self) -> Model {
        let mut m = Model::default();
        let (mut v, mut i) = (0u32, 0u32);
        for g in &self.groups {
            m.positions.extend(g.positions.iter().map(|&x| x as f32));
            m.normals.extend(g.normals.iter().map(|&x| x as f32));
            m.uvs.extend(g.uvs.iter().map(|&x| x as f32));
            m.indices.extend(g.indices.iter().map(|&k| k + v));
            m.sub_meshes.push(Sub { tex: g.tex, start_index: i, primitive_count: g.indices.len() as u32 / 3 });
            v += (g.positions.len() / 3) as u32;
            i += g.indices.len() as u32;
        }
        m
    }
}

/// capitalShapes.js translated: what `f` adds to `mb`, moved by (x, y, z).
pub fn translated(mb: &mut MeshBuilder, x: f64, y: f64, z: f64, f: impl FnOnce(&mut MeshBuilder)) {
    let mark = mb.mark();
    f(mb);
    mb.shift_since(&mark, x, y, z);
}

/// A sub-mesh: its picture, its first index and its triangle count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sub {
    pub tex: Tex,
    pub start_index: u32,
    pub primitive_count: u32,
}

/// A built model (dfMeshToModel's shape, its doors left out: no bake carries them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Model {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub sub_meshes: Vec<Sub>,
}

impl Model {
    /// The renderer's mesh.
    pub fn into_mesh(self) -> ModelMesh {
        ModelMesh {
            draws: self
                .sub_meshes
                .iter()
                .map(|s| SubMeshDraw {
                    archive: s.tex[0],
                    record: s.tex[1],
                    start_index: s.start_index,
                    index_count: s.primitive_count * 3,
                })
                .collect(),
            positions: self.positions,
            normals: self.normals,
            uvs: self.uvs,
            indices: self.indices,
        }
    }
}

/// CAPITAL_TEXEL_METRES: a picture's span on a capital's faces, metres.
pub const CAPITAL_TEXEL_METRES: f64 = 1.6;
const TIE: f64 = 1e-3;
const RANK: [u8; 3] = [1, 0, 2];

/// capitalShapes.js flatTriangles: the triangles a tree's cut picture covers (their own coordinates kept).
pub fn flat_triangles(m: &Model) -> Option<Vec<bool>> {
    let cut = |s: &Sub| s.tex[0] == CAPITAL_ARCHIVE && CAPITAL_CUT_RECORDS.contains(&s.tex[1]);
    if !m.sub_meshes.iter().any(cut) {
        return None;
    }
    let mut marks = vec![false; m.indices.len() / 3];
    for s in m.sub_meshes.iter().filter(|s| cut(s)) {
        let at = s.start_index as usize / 3;
        marks[at..at + s.primitive_count as usize].fill(true);
    }
    Some(marks)
}

/// vanillaTexels: every face mapped again on the axis plane it turns to most, a picture every `metres`.
pub fn vanilla_texels(mut m: Model, metres: f64) -> Model {
    let p: Vec<f64> = m.positions.iter().map(|&x| x as f64).collect();
    let nm: Vec<f64> = m.normals.iter().map(|&x| x as f64).collect();
    let ix = &m.indices;
    let mut uvs = vec![0f32; (p.len() / 3) * 2];
    let kept = flat_triangles(&m);
    let o: [f64; 3] = std::array::from_fn(|k| {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut i = k;
        while i < p.len() {
            lo = lo.min(p[i]);
            hi = hi.max(p[i]);
            i += 3;
        }
        if p.is_empty() {
            0.0
        } else {
            ((lo + hi) / 2.0 / metres).floor()
        }
    });
    let most = |n: &[f64; 3]| {
        if n[1] >= n[0] && n[1] >= n[2] {
            1
        } else if n[0] >= n[2] {
            0
        } else {
            2
        }
    };
    let same = |q: &[f64], i: usize, k: usize| q[i] == q[k] && q[i + 1] == q[k + 1] && q[i + 2] == q[k + 2];
    // a quad's first half: its triangle, its first corner and the plane it was mapped on
    let mut first: Option<(usize, usize, usize)> = None;
    let mut t = 0;
    while t < ix.len() {
        if kept.as_ref().is_some_and(|k| k[t / 3]) {
            for k in 0..3 {
                let v = ix[t + k] as usize;
                uvs[v * 2] = m.uvs[v * 2];
                uvs[v * 2 + 1] = m.uvs[v * 2 + 1];
            }
            first = None;
            t += 3;
            continue;
        }
        let (a, b, c) = (ix[t] as usize * 3, ix[t + 1] as usize * 3, ix[t + 2] as usize * 3);
        let (ux, uy, uz) = (p[b] - p[a], p[b + 1] - p[a + 1], p[b + 2] - p[a + 2]);
        let (vx, vy, vz) = (p[c] - p[a], p[c + 1] - p[a + 1], p[c + 2] - p[a + 2]);
        let own = [(uy * vz - uz * vy).abs(), (uz * vx - ux * vz).abs(), (ux * vy - uy * vx).abs()];
        let len = hypot(&own);
        let mut axis = most(&own);
        let second = first.is_some_and(|(ft, fa, _)| ft + 3 == t && same(&p, fa, a) && same(&nm, fa, a));
        let fax = first.map_or(0, |f| f.2);
        if second && own[fax] * 3f64.sqrt() >= len * (1.0 - 1e-9) {
            axis = fax;
        } else {
            let nn = [nm[a].abs(), nm[a + 1].abs(), nm[a + 2].abs()];
            let mut order = [1usize, 0, 2];
            order.sort_by(|&q, &r| (own[r] - own[q]).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
            let (i, j) = (order[0], order[1]);
            if own[i] - own[j] <= TIE * own[i] {
                axis = if nn[i] > nn[j] {
                    i
                } else if nn[j] > nn[i] {
                    j
                } else if RANK[i] < RANK[j] {
                    i
                } else {
                    j
                };
            }
        }
        first = if second { None } else { Some((t, a, axis)) };
        for i in [a, b, c] {
            let (u, w) = match axis {
                1 => (p[i] / metres - o[0], p[i + 2] / metres - o[2]),
                0 => (p[i + 2] / metres - o[2], p[i + 1] / metres - o[1]),
                _ => (p[i] / metres - o[0], p[i + 1] / metres - o[1]),
            };
            uvs[(i / 3) * 2] = u as f32;
            uvs[(i / 3) * 2 + 1] = w as f32;
        }
        t += 3;
    }
    m.uvs = uvs;
    m
}

/// northward: a model drawn as a map reads (+z south) turned into the world's frame (+z north).
pub fn northward(mut m: Model) -> Model {
    for i in (2..m.positions.len()).step_by(3) {
        m.positions[i] = -m.positions[i];
        m.normals[i] = -m.normals[i];
    }
    for t in m.indices.chunks_exact_mut(3) {
        t.swap(1, 2);
    }
    m
}

/// A landmark as the model door serves it (installCapitals): northward, at vanilla's texel density.
pub fn landmark(mb: &MeshBuilder) -> Model {
    vanilla_texels(northward(mb.build()), CAPITAL_TEXEL_METRES)
}

/// modelPart: the triangles of `m` (the world's frame) whose middles stand in [x0, z0, x1, z1] (x east, z south).
pub fn model_part(m: &Model, [x0, z0, x1, z1]: [f64; 4]) -> Model {
    let p = &m.positions;
    let in_rect = |x: f64, z_north: f64| x >= x0 && x < x1 && -z_north >= z0 && -z_north < z1;
    let mut remap = std::collections::HashMap::new();
    let mut out = Model::default();
    for sm in &m.sub_meshes {
        let start = out.indices.len() as u32;
        let mut t = sm.start_index as usize;
        while t < (sm.start_index + sm.primitive_count * 3) as usize {
            let (a, b, c) = (m.indices[t] as usize, m.indices[t + 1] as usize, m.indices[t + 2] as usize);
            t += 3;
            let mx = (p[a * 3] as f64 + p[b * 3] as f64 + p[c * 3] as f64) / 3.0;
            let mz = (p[a * 3 + 2] as f64 + p[b * 3 + 2] as f64 + p[c * 3 + 2] as f64) / 3.0;
            if !in_rect(mx, mz) {
                continue;
            }
            for v in [a, b, c] {
                let n = *remap.entry(v).or_insert_with(|| {
                    let n = (out.positions.len() / 3) as u32;
                    out.positions.extend_from_slice(&p[v * 3..v * 3 + 3]);
                    out.normals.extend_from_slice(&m.normals[v * 3..v * 3 + 3]);
                    out.uvs.extend_from_slice(&m.uvs[v * 2..v * 2 + 2]);
                    n
                });
                out.indices.push(n);
            }
        }
        let end = out.indices.len() as u32;
        if end > start {
            out.sub_meshes.push(Sub { tex: sm.tex, start_index: start, primitive_count: (end - start) / 3 });
        }
    }
    out
}
