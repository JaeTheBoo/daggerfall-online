//! The Oblivion gate's face kit (`src/world/gate/gateModel.js` faces, spike and the models' assembly) and the pieces
//! drawn with it: the broker's cage (`cage`, `src/world/cageModel.js`), the summoning circle (`rite`,
//! `src/world/riteModel.js`) and the Deadlands' islands and shards (`deadlands`, `src/world/deadlandsLand.js`).
//! `model`, `art` and `arena` hold the gate's stone off its bake, its pictures and the Burning Court.
//! TODO(dedupe): `model` repeats this face kit; fold one into the other. Procedural: no ARENA2 bytes are read.

pub mod arena;
pub mod art;
pub mod cage;
pub mod deadlands;
pub mod model;
pub mod rite;
pub mod spew;

use crate::makers::js::{cos, sin, PI};
use crate::makers::meshkit::{Model, Sub, Uv, V3};
use crate::mesh::js_hypot;
use std::collections::BTreeMap;

/// gateModel.js: the gate's archive and its stone, plinth and sigil records.
pub const GATE_ARCHIVE: u32 = 38101;
pub const GATE_STONE_RECORD: u32 = 0;
pub const GATE_PLINTH_RECORD: u32 = 1;
pub const RITE_SIGIL_RECORD: u32 = 2;

/// GATE_PART: what a face belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Stone = 0,
    Spike = 1,
}

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn norm(v: V3) -> V3 {
    let l = js_hypot(&v);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [v[0] / l, v[1] / l, v[2] / l]
}

/// One record's flat-shaded triangles.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub p: Vec<f64>,
    pub n: Vec<f64>,
    pub uv: Vec<f64>,
    pub parts: Vec<u8>,
}

/// faces(): flat-shaded triangles gathered by record (in record order when assembled), each tagged with its part.
#[derive(Clone, Debug)]
pub struct Faces {
    pub by_rec: BTreeMap<u32, Group>,
    part: Part,
}

impl Default for Faces {
    fn default() -> Self {
        Self { by_rec: BTreeMap::new(), part: Part::Stone }
    }
}

impl Faces {
    pub fn new() -> Self {
        Self::default()
    }
    /// as(): the part the next faces belong to.
    pub fn set_part(&mut self, p: Part) {
        self.part = p;
    }
    #[allow(clippy::too_many_arguments)]
    pub fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        let part = self.part as u8;
        let g = self.by_rec.entry(rec).or_default();
        g.parts.push(part);
        let n = norm(cross(sub(b, a), sub(c, a)));
        for (v, u) in [(a, ua), (b, ub), (c, uc)] {
            g.p.extend_from_slice(&v);
            g.n.extend_from_slice(&n);
            g.uv.extend_from_slice(&u);
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv) {
        self.tri(rec, a, b, c, ua, ub, uc);
        self.tri(rec, a, c, d, ua, uc, ud);
    }

    /// The models' assembly (toModel): every record's faces in record order, each vertex its own index; each record's
    /// picture from `tex_of`.
    pub fn to_model(&self, tex_of: impl Fn(u32) -> [u32; 2]) -> Model {
        let mut m = Model::default();
        let mut v = 0u32;
        for (&rec, g) in &self.by_rec {
            let n = (g.p.len() / 3) as u32;
            m.positions.extend(g.p.iter().map(|&x| x as f32));
            m.normals.extend(g.n.iter().map(|&x| x as f32));
            m.uvs.extend(g.uv.iter().map(|&x| x as f32));
            m.indices.extend(v..v + n);
            m.sub_meshes.push(Sub { tex: tex_of(rec), start_index: v, primitive_count: n / 3 });
            v += n;
        }
        m
    }

    /// assemble: every record a picture of the gate's archive.
    pub fn assemble(&self) -> Model {
        self.to_model(|rec| [GATE_ARCHIVE, rec])
    }
}

/// spike(): a four-sided horn of the stone from base `b`, `w` across its foot, to `tip`, each face wound outward.
pub fn spike(f: &mut Faces, b: V3, w: f64, tip: V3) {
    f.set_part(Part::Spike);
    let ax = norm(sub(tip, b));
    let up = if ax[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let s1 = norm(cross(ax, up));
    let s2 = norm(cross(ax, s1));
    let q: Vec<V3> = (0..4)
        .map(|k| {
            let a = (k as f64 / 4.0) * PI * 2.0 + PI / 4.0;
            let (c, s) = (cos(a), sin(a));
            [b[0] + (s1[0] * c + s2[0] * s) * w, b[1] + (s1[1] * c + s2[1] * s) * w, b[2] + (s1[2] * c + s2[2] * s) * w]
        })
        .collect();
    for k in 0..4 {
        let (a, c) = (q[k], q[(k + 1) % 4]);
        let n = cross(sub(c, a), sub(tip, a));
        let mid = [
            (a[0] + c[0] + tip[0]) / 3.0 - b[0],
            (a[1] + c[1] + tip[1]) / 3.0 - b[1],
            (a[2] + c[2] + tip[2]) / 3.0 - b[2],
        ];
        if n[0] * mid[0] + n[1] * mid[1] + n[2] * mid[2] >= 0.0 {
            f.tri(GATE_STONE_RECORD, a, c, tip, [0.0, 0.0], [0.25, 0.0], [0.12, 0.8]);
        } else {
            f.tri(GATE_STONE_RECORD, a, tip, c, [0.0, 0.0], [0.12, 0.8], [0.25, 0.0]);
        }
    }
}
