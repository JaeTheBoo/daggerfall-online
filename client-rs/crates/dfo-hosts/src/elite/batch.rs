//! A circle's moving pieces batched and culled (`src/scenes/eliteGates/egPieceBatch.js`): each mesh kind is one mesh
//! holding a copy for every piece of its kind, written on the CPU where the law stands it (a copy is its model's
//! vertices plus an offset, or through its slot's whole matrix for a kind that turns). A hidden or culled copy is laid
//! as one point far under every floor; a kind with no copy seen is not drawn. The pose code writes each piece's
//! [`Slot`]; [`PieceBatch::cull`] reads the slots and answers which kinds' vertices must go up again.
// `!(x < y)` keeps the JS's NaN arm; the copies' loops index several parallel arrays, as the JS's do.
#![allow(clippy::neg_cmp_op_on_partial_ord, clippy::needless_range_loop)]

use dfo_scene::elite::kit::bounds;
use dfo_scene::mesh::{ModelMesh, SubMeshDraw};

/// Where a hidden or culled copy's vertices are put: one point, far under every floor.
pub const EG_BATCH_HIDE_Y: f32 = -4000.0;
/// The cull's margin over a copy's own sphere (m).
pub const EG_BATCH_CULL_PAD: f64 = 0.5;
/// A turning copy's matrix entries the batch keeps (its turn's three columns and its move), column-major.
const TURN_AT: [usize; 12] = [0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14];

/// A piece's pose as its pose code writes it: a matrix (a translation for most kinds; zeros when it is gone) and
/// whether it is hidden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub matrix: [f32; 16],
    pub hidden: bool,
}

impl Default for Slot {
    fn default() -> Self {
        let mut m = [0f32; 16];
        m[0] = 1.0;
        m[5] = 1.0;
        m[10] = 1.0;
        m[15] = 1.0;
        Slot { matrix: m, hidden: false }
    }
}

struct Model {
    model: ModelMesh,
    verts: usize,
    centre: [f64; 3],
    r: f64,
}

/// One kind's batch: its models, its copies' slots, and once built its mesh (positions and normals rewritten by the
/// cull), its sub-meshes and whether it draws this frame.
pub struct Kind {
    pub key: String,
    models: Vec<Model>,
    ids: Vec<String>,
    mi: Vec<usize>,
    pub slots: Vec<Slot>,
    vo: Vec<usize>,
    pub turns: bool,
    /// The kind's picture map (a draw's texture remap key; None its models' own).
    pub remap: Option<String>,
    /// The built mesh: positions and normals change at a cull, uvs and indices never.
    pub mesh: Option<ModelMesh>,
    at: Vec<f32>,
    seen: Vec<bool>,
    /// Whether this frame draws the kind (any copy seen and inside).
    pub drawn: bool,
    /// Whether the last cull moved a vertex (the vertices go up again).
    pub dirty: bool,
}

/// The last cull's counts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BatchStats {
    pub kinds: usize,
    pub copies: usize,
    pub drawn: usize,
    pub culled: usize,
    pub hidden: usize,
    pub gl_draws: usize,
    pub tris: usize,
    pub models: usize,
}

/// sphereInPlanes (src/render/bounds.js): is a sphere at least touching the volume six normalised planes bound?
pub fn sphere_in_planes(planes: &[f32; 24], x: f64, y: f64, z: f64, r: f64) -> bool {
    (0..6).all(|k| {
        let p = |j: usize| planes[k * 4 + j] as f64;
        !(p(0) * x + p(1) * y + p(2) * z + p(3) < -r)
    })
}

/// createEgPieceBatch.
#[derive(Default)]
pub struct PieceBatch {
    kinds: Vec<Kind>,
    built: bool,
    last: (usize, usize, usize),
}

impl PieceBatch {
    pub fn new() -> Self {
        Self::default()
    }

    /// A piece of kind `key` wearing `model` (named `model_id`: copies naming the same id share its vertices), its
    /// slot answered by index; `turns` (the kind's first add says) writes it through the slot's whole matrix. Before
    /// `build`; None after it.
    pub fn add(&mut self, key: &str, model_id: &str, model: &ModelMesh, turns: bool) -> Option<usize> {
        if self.built {
            return None;
        }
        let k = match self.kinds.iter().position(|k| k.key == key) {
            Some(i) => &mut self.kinds[i],
            None => {
                self.kinds.push(Kind {
                    key: key.to_string(),
                    models: Vec::new(),
                    ids: Vec::new(),
                    mi: Vec::new(),
                    slots: Vec::new(),
                    vo: vec![0],
                    turns,
                    remap: None,
                    mesh: None,
                    at: Vec::new(),
                    seen: Vec::new(),
                    drawn: false,
                    dirty: false,
                });
                self.kinds.last_mut().unwrap()
            }
        };
        let m = match k.ids.iter().position(|i| i == model_id) {
            Some(m) => m,
            None => {
                let (_, centre, r) = bounds(&model.positions);
                k.models.push(Model { model: model.clone(), verts: model.positions.len() / 3, centre, r });
                k.ids.push(model_id.to_string());
                k.models.len() - 1
            }
        };
        k.slots.push(Slot::default());
        k.mi.push(m);
        Some(k.slots.len() - 1)
    }

    /// Kind `key`'s picture map; answers whether the kind is held.
    pub fn remap(&mut self, key: &str, map: Option<String>) -> bool {
        match self.kind_mut(key) {
            Some(k) => {
                k.remap = map;
                true
            }
            None => false,
        }
    }

    pub fn kind_mut(&mut self, key: &str) -> Option<&mut Kind> {
        self.kinds.iter_mut().find(|k| k.key == key)
    }

    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// Kind `key`'s slot `i`, for the pose code to write.
    pub fn slot_mut(&mut self, key: &str, i: usize) -> Option<&mut Slot> {
        self.kind_mut(key)?.slots.get_mut(i)
    }

    /// Every kind made one mesh of its copies (all hidden until the first cull): a sub-mesh a record over every copy
    /// that wears it, the records in the order the copies first wear them. Answers how many kinds it built.
    pub fn build(&mut self) -> usize {
        if self.built {
            return 0;
        }
        self.built = true;
        for k in &mut self.kinds {
            let c = k.slots.len();
            let mut vo = vec![0usize; c + 1];
            for i in 0..c {
                vo[i + 1] = vo[i] + k.models[k.mi[i]].verts;
            }
            let nv = vo[c];
            let mut recs: Vec<((u32, u32), u32)> = Vec::new();
            for i in 0..c {
                for sm in &k.models[k.mi[i]].model.draws {
                    let id = (sm.archive, sm.record);
                    match recs.iter_mut().find(|r| r.0 == id) {
                        Some(r) => r.1 += sm.index_count,
                        None => recs.push((id, sm.index_count)),
                    }
                }
            }
            let mut mesh = ModelMesh {
                positions: vec![0.0; nv * 3],
                normals: vec![0.0; nv * 3],
                uvs: vec![0.0; nv * 2],
                indices: Vec::new(),
                draws: Vec::new(),
            };
            for &((archive, record), n) in &recs {
                let start = mesh.indices.len() as u32;
                for i in 0..c {
                    let m = &k.models[k.mi[i]].model;
                    for sm in m.draws.iter().filter(|s| (s.archive, s.record) == (archive, record)) {
                        let r = sm.start_index as usize..(sm.start_index + sm.index_count) as usize;
                        mesh.indices.extend(m.indices[r].iter().map(|&x| x + vo[i] as u32));
                    }
                }
                mesh.draws.push(SubMeshDraw { archive, record, start_index: start, index_count: n });
            }
            for i in 0..c {
                let m = &k.models[k.mi[i]].model;
                mesh.normals[vo[i] * 3..vo[i + 1] * 3].copy_from_slice(&m.normals);
                mesh.uvs[vo[i] * 2..vo[i + 1] * 2].copy_from_slice(&m.uvs);
                for p in vo[i]..vo[i + 1] {
                    mesh.positions[p * 3 + 1] = EG_BATCH_HIDE_Y;
                }
            }
            k.vo = vo;
            k.at = vec![f32::NAN; c * if k.turns { TURN_AT.len() } else { 3 }];
            k.seen = vec![false; c];
            k.mesh = Some(mesh);
        }
        self.kinds.len()
    }

    /// The cull this frame (`planes` the view-projection's six normalised planes; None culls nothing): each copy seen
    /// and inside written where its slot stands it, each other one put away. Answers how many kinds draw.
    pub fn cull(&mut self, planes: Option<&[f32; 24]>) -> usize {
        let (mut drawn, mut culled, mut hidden) = (0, 0, 0);
        for k in &mut self.kinds {
            let Some(mesh) = k.mesh.as_mut() else { continue };
            let (mut any, mut dirty) = (false, false);
            let a = if k.turns { TURN_AT.len() } else { 3 };
            for i in 0..k.slots.len() {
                let s = k.slots[i];
                let m = &s.matrix;
                let b = &k.models[k.mi[i]];
                let mut show = !s.hidden && m[15] != 0.0;
                if !show {
                    hidden += 1;
                }
                let c = b.centre;
                let at = |j: usize| m[j] as f64;
                let centre = if k.turns {
                    [
                        at(0) * c[0] + at(4) * c[1] + at(8) * c[2] + at(12),
                        at(1) * c[0] + at(5) * c[1] + at(9) * c[2] + at(13),
                        at(2) * c[0] + at(6) * c[1] + at(10) * c[2] + at(14),
                    ]
                } else {
                    [c[0] + at(12), c[1] + at(13), c[2] + at(14)]
                };
                if show
                    && planes
                        .is_some_and(|p| !sphere_in_planes(p, centre[0], centre[1], centre[2], b.r + EG_BATCH_CULL_PAD))
                {
                    show = false;
                    culled += 1;
                }
                any |= show;
                let o = i * a;
                let keep: Vec<f32> = if k.turns {
                    TURN_AT.iter().map(|&j| m[j]).collect()
                } else if show {
                    vec![m[12], m[13], m[14]]
                } else {
                    vec![0.0; 3]
                };
                if show == k.seen[i] && (!show || k.at[o..o + a] == keep[..]) {
                    continue;
                }
                dirty = true;
                k.seen[i] = show;
                let (ov, src, sn) = (k.vo[i] * 3, &b.model.positions, &b.model.normals);
                if !show {
                    if k.turns {
                        k.at[o..o + a].fill(f32::NAN);
                    } else {
                        k.at[o..o + a].copy_from_slice(&keep);
                    }
                    for p in 0..b.verts {
                        mesh.positions[ov + p * 3..ov + p * 3 + 3].copy_from_slice(&[0.0, EG_BATCH_HIDE_Y, 0.0]);
                    }
                    continue;
                }
                k.at[o..o + a].copy_from_slice(&keep);
                for p in 0..b.verts {
                    let q = p * 3;
                    let (x, y, z) = (src[q], src[q + 1], src[q + 2]);
                    if k.turns {
                        // the JS works in doubles and stores floats: one rounding a coordinate
                        let (x, y, z) = (x as f64, y as f64, z as f64);
                        let (nx, ny, nz) = (sn[q] as f64, sn[q + 1] as f64, sn[q + 2] as f64);
                        let g = |j: usize| m[j] as f64;
                        mesh.positions[ov + q] = (g(0) * x + g(4) * y + g(8) * z + g(12)) as f32;
                        mesh.positions[ov + q + 1] = (g(1) * x + g(5) * y + g(9) * z + g(13)) as f32;
                        mesh.positions[ov + q + 2] = (g(2) * x + g(6) * y + g(10) * z + g(14)) as f32;
                        mesh.normals[ov + q] = (g(0) * nx + g(4) * ny + g(8) * nz) as f32;
                        mesh.normals[ov + q + 1] = (g(1) * nx + g(5) * ny + g(9) * nz) as f32;
                        mesh.normals[ov + q + 2] = (g(2) * nx + g(6) * ny + g(10) * nz) as f32;
                    } else {
                        mesh.positions[ov + q] = x + m[12];
                        mesh.positions[ov + q + 1] = y + m[13];
                        mesh.positions[ov + q + 2] = z + m[14];
                    }
                }
            }
            k.dirty = dirty;
            k.drawn = any;
            if any {
                drawn += 1;
            }
        }
        self.last = (drawn, culled, hidden);
        drawn
    }

    /// Copy `i`'s vertex `p` where the cull wrote it.
    pub fn copy_vertex(&self, key: &str, i: usize, p: usize) -> Option<[f32; 3]> {
        let k = self.kinds.iter().find(|k| k.key == key)?;
        let mesh = k.mesh.as_ref()?;
        if i >= k.slots.len() || p >= k.models[k.mi[i]].verts {
            return None;
        }
        let o = (k.vo[i] + p) * 3;
        Some([mesh.positions[o], mesh.positions[o + 1], mesh.positions[o + 2]])
    }

    /// What the batch holds and what its last cull drew.
    pub fn stats(&self) -> BatchStats {
        let mut s = BatchStats { kinds: self.kinds.len(), ..Default::default() };
        (s.drawn, s.culled, s.hidden) = self.last;
        for k in &self.kinds {
            s.copies += k.slots.len();
            s.models += k.models.len();
            s.tris += k.mi.iter().map(|&m| k.models[m].model.indices.len() / 3).sum::<usize>();
            if k.drawn {
                s.gl_draws += k.mesh.as_ref().map_or(0, |m| m.draws.len());
            }
        }
        s
    }

    /// Gone with the level.
    pub fn clear(&mut self) {
        self.kinds.clear();
        self.built = false;
    }
}
