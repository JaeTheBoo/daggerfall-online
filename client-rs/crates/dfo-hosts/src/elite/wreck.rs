//! A band's wreck on this screen (`src/scenes/eliteGates/egWreckLook.js`): every wing of the band batched in one mesh,
//! a sub-mesh a record, re-laid on the shared clock EG_WRECK_TURN_HZ times a second (each wing leaned by its tilt, then
//! turned by its spin), moved to the eye's hall's centre by its matrix alone; and the underside hung from the eye at its
//! scale. The wings themselves are built by the band's vista (src/world/eliteGates/egVista.js), not here.

use dfo_scene::mesh::{ModelMesh, SubMeshDraw};

/// How many times a second of the shared clock the turning wings are re-laid.
pub const EG_WRECK_TURN_HZ: f64 = 12.0;

/// A wing as the vista builds it: its model, its place about a trial and about a Court, its spin and its tilt.
#[derive(Clone, Debug)]
pub struct Wing {
    pub model: ModelMesh,
    pub at: [f64; 3],
    pub court: Option<[f64; 3]>,
    pub spin: f64,
    pub tilt: f64,
}

/// egWreckBatch's result: the batched model, each vertex's source (position, normal) and its wing, the wings' places
/// and turns, and whether it is laid at the Court's places.
#[derive(Clone, Debug)]
pub struct WreckBatch {
    pub model: ModelMesh,
    src: Vec<f32>,
    owner: Vec<u16>,
    wings: Vec<([f64; 3], [f64; 3], f64, f64)>,
    pub turns: bool,
    pub court: bool,
}

/// egWreckBatch: every wing in one model, a sub-mesh a record (lowest first), each corner its own vertex; laid at the
/// clock's 0 about a trial.
pub fn eg_wreck_batch(wings: &[Wing]) -> WreckBatch {
    let mut recs: Vec<u32> = wings.iter().flat_map(|w| w.model.draws.iter().map(|s| s.record)).collect();
    recs.sort_unstable();
    recs.dedup();
    let mut b = WreckBatch {
        model: ModelMesh::default(),
        src: Vec::new(),
        owner: Vec::new(),
        wings: wings.iter().map(|w| (w.at, w.court.unwrap_or(w.at), w.spin, w.tilt)).collect(),
        turns: wings.iter().any(|w| w.spin != 0.0),
        court: false,
    };
    let mut v = 0u32;
    for rec in recs {
        let start = v;
        let mut archive = 0;
        for (wi, w) in wings.iter().enumerate() {
            let m = &w.model;
            for s in m.draws.iter().filter(|s| s.record == rec) {
                archive = s.archive;
                for i in s.start_index..s.start_index + s.index_count {
                    let j = m.indices[i as usize] as usize;
                    b.src.extend_from_slice(&m.positions[j * 3..j * 3 + 3]);
                    b.src.extend_from_slice(&m.normals[j * 3..j * 3 + 3]);
                    b.model.uvs.extend_from_slice(&m.uvs[j * 2..j * 2 + 2]);
                    b.owner.push(wi as u16);
                    b.model.indices.push(v);
                    v += 1;
                }
            }
        }
        b.model.draws.push(SubMeshDraw { archive, record: rec, start_index: start, index_count: v - start });
    }
    b.model.positions = vec![0.0; v as usize * 3];
    b.model.normals = vec![0.0; v as usize * 3];
    eg_wreck_lay(&mut b, 0.0, false);
    b
}

/// egWreckLay: the wings laid at clock `t` (s) into the batch's own positions and normals - each leaned by its tilt
/// about x, turned by spin t about y and stood at its place (its Court's when `court`).
pub fn eg_wreck_lay(b: &mut WreckBatch, t: f64, court: bool) {
    use dfo_motor::jsmath::{cos, sin};
    b.court = court;
    let mats: Vec<[f64; 12]> = b
        .wings
        .iter()
        .map(|&(at, ct, spin, tilt)| {
            let r = spin * t;
            let (cy, sy, cx, sx) = (cos(r), sin(r), cos(tilt), sin(tilt));
            let p = if court { ct } else { at };
            // R = Ry(r) Rx(tilt), its rows; then the place (the JS stores them in a float array)
            [cy, sy * sx, sy * cx, 0.0, cx, -sx, -sy, cy * sx, cy * cx, p[0], p[1], p[2]].map(|x| x as f32 as f64)
        })
        .collect();
    for (v, &own) in b.owner.iter().enumerate() {
        let m = &mats[own as usize];
        let s = |k: usize| b.src[v * 6 + k] as f64;
        let (x, y, z, nx, ny, nz) = (s(0), s(1), s(2), s(3), s(4), s(5));
        let j = v * 3;
        b.model.positions[j] = (m[0] * x + m[1] * y + m[2] * z + m[9]) as f32;
        b.model.positions[j + 1] = (m[3] * x + m[4] * y + m[5] * z + m[10]) as f32;
        b.model.positions[j + 2] = (m[6] * x + m[7] * y + m[8] * z + m[11]) as f32;
        b.model.normals[j] = (m[0] * nx + m[1] * ny + m[2] * nz) as f32;
        b.model.normals[j + 1] = (m[3] * nx + m[4] * ny + m[5] * nz) as f32;
        b.model.normals[j + 2] = (m[6] * nx + m[7] * ny + m[8] * nz) as f32;
    }
}

/// moveTo: a move and a scale, column-major.
pub fn move_to(x: f64, y: f64, z: f64, s: f64) -> [f32; 16] {
    let mut m = [0f32; 16];
    m[0] = s as f32;
    m[5] = s as f32;
    m[10] = s as f32;
    m[12] = x as f32;
    m[13] = y as f32;
    m[14] = z as f32;
    m[15] = 1.0;
    m
}

/// The underside as the vista builds it: its model, where it hangs from the eye, its scale.
#[derive(Clone, Debug)]
pub struct Under {
    pub model: ModelMesh,
    pub at: [f64; 3],
    pub scale: f64,
}

/// createEgWreckLook: the band held, its wings' batch and draw matrix, its underside and its matrix.
#[derive(Debug, Default)]
pub struct WreckLook {
    pub band: Option<i64>,
    pub batch: Option<WreckBatch>,
    pub wings_matrix: [f32; 16],
    pub under: Option<Under>,
    pub under_matrix: [f32; 16],
    tick: f64,
    /// Whether the last frame re-laid the wings (their vertices go up again).
    pub relaid: bool,
}

impl WreckLook {
    /// Band `band`'s wreck held from its vista's wings and underside; nothing done when it is held already. Answers
    /// whether a new one was made.
    pub fn stand(&mut self, band: i64, wings: &[Wing], under: Option<Under>) -> bool {
        if self.band == Some(band) {
            return false;
        }
        *self = WreckLook {
            band: Some(band),
            batch: (!wings.is_empty()).then(|| eg_wreck_batch(wings)),
            wings_matrix: move_to(0.0, 0.0, 0.0, 1.0),
            under_matrix: move_to(0.0, 0.0, 0.0, 1.0),
            under,
            ..Default::default()
        };
        true
    }

    /// A frame: the wings moved to the eye's hall's centre and laid again when they turn (at the shared clock
    /// `seconds`) or the hall is of the other kind (`court`); the underside hung from `eye`.
    pub fn frame(&mut self, eye: Option<[f64; 3]>, centre: [f64; 3], seconds: f64, court: bool) {
        self.relaid = false;
        if let Some(b) = self.batch.as_mut() {
            self.wings_matrix = move_to(centre[0], centre[1], centre[2], 1.0);
            let tick = if b.turns && seconds.is_finite() { (seconds * EG_WRECK_TURN_HZ).floor() } else { 0.0 };
            if tick != self.tick || court != b.court {
                self.tick = tick;
                eg_wreck_lay(b, tick / EG_WRECK_TURN_HZ, court);
                self.relaid = true;
            }
        }
        if let (Some(u), Some(e)) = (self.under.as_ref(), eye) {
            self.under_matrix = move_to(e[0] + u.at[0], e[1] + u.at[1], e[2] + u.at[2], u.scale);
        }
    }

    /// The band let go.
    pub fn release(&mut self) {
        *self = WreckLook::default();
    }

    /// Its draws (a sub-mesh a record) and triangles.
    pub fn stats(&self) -> (usize, usize) {
        let w = self.batch.as_ref().map_or((0, 0), |b| (b.model.draws.len(), b.owner.len() / 3));
        let u = self.under.as_ref().map_or((0, 0), |u| (u.model.draws.len(), u.model.indices.len() / 3));
        (w.0 + u.0, w.1 + u.1)
    }
}
