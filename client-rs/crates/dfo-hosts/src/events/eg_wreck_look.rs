//! A band's wreck on this screen (`src/scenes/eliteGates/egWreckLook.js`): the torn wings drifting about the hall
//! batched into one mesh (a sub-mesh a record), each wing re-laid on the CPU turned about its own axis on the shared
//! clock `EG_WRECK_TURN_HZ` times a second of it, and the Spire's underside hung from the eye. Every draw casts no
//! shadow.
//!
//! The wreck itself (`src/world/eliteGates/egVista.js` buildEgVista) is not ported: the app hands it in as a [`Vista`].
//! The app makes the meshes from [`WreckLook::wings_model`] and [`WreckLook::under_model`], and uploads the wings'
//! positions and normals again whenever [`WreckLook::frame`] answers true.

use dfo_render::camera::Mat4;
use dfo_scene::makers::js::{cos, sin};
use dfo_scene::mesh::{ModelMesh, SubMeshDraw};

/// How many times a second of the shared clock the turning wings are re-laid.
pub const EG_WRECK_TURN_HZ: f64 = 12.0;

type V3 = [f64; 3];

/// One wing of the wreck: its model, its place about a trial hall's centre and about a Court's, its turn (rad/s) and
/// its lean (rad).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wing {
    pub model: ModelMesh,
    pub at: V3,
    pub court: Option<V3>,
    pub spin: f64,
    pub tilt: f64,
}

/// The Spire's underside: its model, its place from the eye and its scale (1 when the vista gives none).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Under {
    pub model: ModelMesh,
    pub at: V3,
    pub scale: f64,
}

/// A band's wreck as buildEgVista answers it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vista {
    pub band: i32,
    pub wings: Vec<Wing>,
    pub under: Option<Under>,
}

/// A batched wing's places and turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WingAt {
    pub at: V3,
    pub court: V3,
    pub spin: f64,
    pub tilt: f64,
}

/// egWreckBatch's batch: the model, each vertex's own position and normal in its wing (`src`, six floats), its wing
/// (`owner`), each wing's row-major turn and place (`mats`, twelve floats), whether any turns and where it is laid.
#[derive(Clone, Debug, PartialEq)]
pub struct WreckBatch {
    pub model: ModelMesh,
    pub src: Vec<f32>,
    pub owner: Vec<u16>,
    pub mats: Vec<f32>,
    pub wings: Vec<WingAt>,
    pub turns: bool,
    pub court: bool,
}

/// `x || 0`: NaN and 0 are 0.
fn or0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

/// egWreckBatch: every wing in one model, a sub-mesh a record (lowest first), each corner its own vertex; laid at the
/// clock's 0 about a trial hall.
pub fn eg_wreck_batch(wings: &[Wing]) -> WreckBatch {
    let mut recs: Vec<u32> = wings.iter().flat_map(|w| w.model.draws.iter().map(|s| s.record)).collect();
    recs.sort_unstable();
    recs.dedup();
    let n: usize = wings.iter().flat_map(|w| &w.model.draws).map(|s| s.index_count as usize).sum();
    let mut model = ModelMesh {
        positions: vec![0.0; n * 3],
        normals: vec![0.0; n * 3],
        uvs: vec![0.0; n * 2],
        indices: (0..n as u32).collect(),
        draws: Vec::new(),
    };
    let (mut src, mut owner) = (vec![0f32; n * 6], vec![0u16; n]);
    let mut v = 0;
    for &rec in &recs {
        let start = v;
        let mut archive = 0;
        for (wi, w) in wings.iter().enumerate() {
            let m = &w.model;
            for s in m.draws.iter().filter(|s| s.record == rec) {
                archive = s.archive;
                let first = s.start_index as usize;
                for &j in &m.indices[first..first + s.index_count as usize] {
                    let j = j as usize;
                    src[v * 6..v * 6 + 3].copy_from_slice(&m.positions[j * 3..j * 3 + 3]);
                    src[v * 6 + 3..v * 6 + 6].copy_from_slice(&m.normals[j * 3..j * 3 + 3]);
                    model.uvs[v * 2..v * 2 + 2].copy_from_slice(&m.uvs[j * 2..j * 2 + 2]);
                    owner[v] = wi as u16;
                    v += 1;
                }
            }
        }
        model.draws.push(SubMeshDraw {
            archive,
            record: rec,
            start_index: start as u32,
            index_count: (v - start) as u32,
        });
    }
    let mut b = WreckBatch {
        model,
        src,
        owner,
        mats: vec![0.0; wings.len() * 12],
        wings: wings
            .iter()
            .map(|w| WingAt { at: w.at, court: w.court.unwrap_or(w.at), spin: or0(w.spin), tilt: or0(w.tilt) })
            .collect(),
        turns: wings.iter().any(|w| or0(w.spin) != 0.0),
        court: false,
    };
    eg_wreck_lay(&mut b, 0.0, false);
    b
}

/// egWreckLay: the wings laid at clock `t` (s) into the batch's positions and normals: each leaned by its tilt about
/// x, turned by spin t about y and stood at its place (its Court's when `court`).
pub fn eg_wreck_lay(b: &mut WreckBatch, t: f64, court: bool) {
    b.court = court;
    for (w, wa) in b.wings.iter().enumerate() {
        let r = wa.spin * t;
        let (cy, sy, cx, sx) = (cos(r), sin(r), cos(wa.tilt), sin(wa.tilt));
        let at = if court { wa.court } else { wa.at };
        // R = Ry(r) Rx(tilt), its rows; then the place
        let row = [cy, sy * sx, sy * cx, 0.0, cx, -sx, -sy, cy * sx, cy * cx, at[0], at[1], at[2]];
        for (k, x) in row.iter().enumerate() {
            b.mats[w * 12 + k] = *x as f32;
        }
    }
    let (s, mm) = (&b.src, &b.mats);
    for (v, &own) in b.owner.iter().enumerate() {
        let o = own as usize * 12;
        let m = |k: usize| mm[o + k] as f64;
        let g = |k: usize| s[v * 6 + k] as f64;
        let (x, y, z, nx, ny, nz) = (g(0), g(1), g(2), g(3), g(4), g(5));
        let (p, n) = (&mut b.model.positions, &mut b.model.normals);
        let j = v * 3;
        p[j] = (m(0) * x + m(1) * y + m(2) * z + m(9)) as f32;
        p[j + 1] = (m(3) * x + m(4) * y + m(5) * z + m(10)) as f32;
        p[j + 2] = (m(6) * x + m(7) * y + m(8) * z + m(11)) as f32;
        n[j] = (m(0) * nx + m(1) * ny + m(2) * nz) as f32;
        n[j + 1] = (m(3) * nx + m(4) * ny + m(5) * nz) as f32;
        n[j + 2] = (m(6) * nx + m(7) * ny + m(8) * nz) as f32;
    }
}

/// moveTo: a move and a scale `s`, column-major.
pub fn move_to(m: &mut Mat4, x: f64, y: f64, z: f64, s: f64) {
    *m = [0.0; 16];
    (m[0], m[5], m[10]) = (s as f32, s as f32, s as f32);
    (m[12], m[13], m[14], m[15]) = (x as f32, y as f32, z as f32, 1.0);
}

/// The identity matrix.
pub const IDENTITY: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// A look's draw: its matrix and whether it is hidden this frame. It casts no shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookDraw {
    pub matrix: Mat4,
    pub hidden: bool,
}

impl Default for LookDraw {
    fn default() -> Self {
        LookDraw { matrix: IDENTITY, hidden: false }
    }
}

#[derive(Debug)]
struct HeldUnder {
    model: ModelMesh,
    draw: LookDraw,
    at: V3,
    scale: f64,
}

#[derive(Debug)]
struct Held {
    band: i32,
    tick: f64,
    batch: Option<(WreckBatch, LookDraw)>,
    under: Option<HeldUnder>,
    tris: usize,
}

/// What the wreck holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WreckStats {
    pub band: i32,
    pub wings: usize,
    pub under: bool,
    pub draws: usize,
    pub tris: usize,
    pub turns: bool,
}

/// createEgWreckLook: the band's wreck held from one band's stand to the next.
#[derive(Debug, Default)]
pub struct WreckLook {
    pub lite: bool,
    held: Option<Held>,
}

impl WreckLook {
    pub fn new(lite: bool) -> Self {
        WreckLook { lite, held: None }
    }

    /// Band `band`'s wreck held, from `built` when it is that band's; nothing done when it is held already. Answers
    /// whether a new one was made.
    pub fn stand(&mut self, band: i32, built: Option<Vista>) -> bool {
        if self.held.as_ref().is_some_and(|h| h.band == band) {
            return false;
        }
        self.release();
        // shortcut: no buildEgVista in Rust, so a band with no built vista holds no wreck; port src/world/eliteGates/egVista.js to make it here.
        let v = built.filter(|v| v.band == band);
        let batch = v.as_ref().filter(|v| !v.wings.is_empty()).map(|v| (eg_wreck_batch(&v.wings), LookDraw::default()));
        let under = v.and_then(|v| v.under).map(|u| HeldUnder {
            draw: LookDraw::default(),
            at: u.at,
            scale: u.scale,
            model: u.model,
        });
        let tris =
            batch.as_ref().map_or(0, |b| b.0.owner.len() / 3) + under.as_ref().map_or(0, |u| u.model.indices.len() / 3);
        self.held = Some(Held { band, tick: 0.0, batch, under, tris });
        true
    }

    /// The wings' batched model, for the app's mesh.
    pub fn wings_model(&self) -> Option<&ModelMesh> {
        self.held.as_ref()?.batch.as_ref().map(|b| &b.0.model)
    }

    /// The underside's model, for the app's mesh.
    pub fn under_model(&self) -> Option<&ModelMesh> {
        self.held.as_ref()?.under.as_ref().map(|u| &u.model)
    }

    /// Its draws: the wings', then the underside's.
    pub fn draws(&self) -> Vec<&LookDraw> {
        let Some(h) = &self.held else { return Vec::new() };
        h.batch.iter().map(|b| &b.1).chain(h.under.iter().map(|u| &u.draw)).collect()
    }

    /// A frame: the wings moved to the eye's hall's centre and laid again when they turn (on the shared clock
    /// `seconds`) or the hall's kind changed (`court`); the underside hung from `eye`. Answers whether the wings were
    /// laid again (their vertices to upload).
    pub fn frame(&mut self, eye: Option<V3>, cx: f64, cy: f64, cz: f64, seconds: f64, court: bool) -> bool {
        let Some(h) = &mut self.held else { return false };
        let mut relaid = false;
        if let Some((b, d)) = &mut h.batch {
            move_to(&mut d.matrix, cx, cy, cz, 1.0);
            let tick = if b.turns && seconds.is_finite() { (seconds * EG_WRECK_TURN_HZ).floor() } else { 0.0 };
            if tick != h.tick || court != b.court {
                h.tick = tick;
                eg_wreck_lay(b, tick / EG_WRECK_TURN_HZ, court);
                relaid = true;
            }
        }
        if let (Some(u), Some(e)) = (&mut h.under, eye) {
            move_to(&mut u.draw.matrix, e[0] + u.at[0], e[1] + u.at[1], e[2] + u.at[2], u.scale);
        }
        relaid
    }

    /// The band let go.
    pub fn release(&mut self) {
        self.held = None;
    }

    pub fn stats(&self) -> WreckStats {
        let h = self.held.as_ref();
        let b = h.and_then(|h| h.batch.as_ref()).map(|b| &b.0);
        let u = h.and_then(|h| h.under.as_ref());
        WreckStats {
            band: h.map_or(-1, |h| h.band),
            wings: b.map_or(0, |b| b.wings.len()),
            under: u.is_some(),
            draws: b.map_or(0, |b| b.model.draws.len()) + u.map_or(0, |u| u.model.draws.len()),
            tris: h.map_or(0, |h| h.tris),
            turns: b.is_some_and(|b| b.turns),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::fnv_f32;
    use dfo_js::jsmath::hypot as js_hypot;

    /// The Node run's hand-made wing `k` (Float32 arrays, as the JS's).
    fn wing_model(k: f64) -> ModelMesh {
        let mut m = ModelMesh::default();
        for i in 0..6 {
            let fi = i as f64;
            m.positions
                .extend([sin(fi * 1.7 + k) * 3.3, fi * 0.37 - k, cos(fi * 0.9 * k + 1.0) * 2.1].map(|v| v as f32));
            let (nx, ny, nz) = (sin(fi + k), cos(fi * 2.0), 0.3);
            let l = js_hypot(&[nx, ny, nz]);
            m.normals.extend([nx / l, ny / l, nz / l].map(|v| v as f32));
            m.uvs.extend([fi / 7.0, (k + fi) / 9.0].map(|v| v as f32));
        }
        m.indices = vec![0, 1, 2, 2, 1, 3, 3, 4, 5, 5, 4, 0];
        let sm =
            |record, start_index, tris: u32| SubMeshDraw { archive: 38241, record, start_index, index_count: tris * 3 };
        m.draws = if k == 1.0 { vec![sm(7, 0, 2), sm(3, 6, 2)] } else { vec![sm(7, 3, 3)] };
        m
    }

    fn fnv_u32(v: &[u32]) -> u32 {
        crate::events::fnv_bytes(v.iter().flat_map(|x| x.to_le_bytes()))
    }

    // Pinned from a Node run of src/scenes/eliteGates/egWreckLook.js egWreckBatch / egWreckLay on the same two wings.
    #[test]
    fn the_batch_and_its_lay_match_the_js() {
        let wings = [
            Wing { model: wing_model(1.0), at: [10.5, -3.25, 40.125], court: None, spin: 0.013, tilt: 0.21 },
            Wing {
                model: wing_model(2.0),
                at: [-20.0, 7.0, 12.0],
                court: Some([33.0, -9.0, 70.5]),
                spin: 0.0,
                tilt: -0.4,
            },
        ];
        let mut b = eg_wreck_batch(&wings);
        let d: Vec<[u32; 4]> =
            b.model.draws.iter().map(|s| [s.archive, s.record, s.start_index, s.index_count / 3]).collect();
        assert_eq!(d, [[38241, 3, 0, 2], [38241, 7, 6, 5]]);
        assert!(b.turns);
        let m = &b.model;
        assert_eq!(
            [fnv_f32(&m.positions), fnv_f32(&m.normals), fnv_f32(&m.uvs), fnv_u32(&m.indices)],
            [0x59b7a17a, 0x2ed97e5e, 0x20ecf098, 0xe1077a41]
        );
        eg_wreck_lay(&mut b, 37.25, true);
        assert_eq!(
            [fnv_f32(&b.model.positions), fnv_f32(&b.model.normals), fnv_f32(&b.mats)],
            [0x9bee648a, 0xdf29b3c2, 0x2a343fa4]
        );
    }

    #[test]
    fn the_look_turns_on_the_clock_and_hangs_the_underside() {
        let mut w = WreckLook::new(false);
        let wing = Wing { model: wing_model(1.0), at: [1.0, 2.0, 3.0], court: None, spin: 0.5, tilt: 0.0 };
        let under = Under { model: wing_model(2.0), at: [0.0, 300.0, 0.0], scale: 4.0 };
        let v = Vista { band: 2, wings: vec![wing], under: Some(under) };
        assert!(w.stand(2, Some(v)));
        assert!(!w.stand(2, None), "the band held already");
        let s = w.stats();
        assert_eq!((s.band, s.wings, s.under, s.draws, s.tris, s.turns), (2, 1, true, 3, 8, true));
        assert!(!w.frame(Some([5.0, 6.0, 7.0]), 100.0, 0.0, 40.0, 0.05, false), "inside the first tick");
        assert!(w.frame(Some([5.0, 6.0, 7.0]), 100.0, 0.0, 40.0, 0.1, false), "the next tick lays again");
        let d = w.draws();
        assert_eq!((d[0].matrix[12], d[0].matrix[14]), (100.0, 40.0));
        assert_eq!((d[1].matrix[0], d[1].matrix[13]), (4.0, 306.0));
        w.release();
        assert_eq!(w.stats().band, -1);
        assert!(w.stand(3, None) && w.draws().is_empty(), "no vista built for the band: nothing held");
    }
}
