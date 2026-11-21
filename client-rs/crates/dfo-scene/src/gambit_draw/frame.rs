//! src/render/gambitTableDraw.js createGambitTableDraw: the game on the renderer, one frame at a time, as an ordered
//! list of [`Cmd`]s the host plays on the dfo-render seam - textures uploaded and let go, meshes made and freed, and
//! each draw with its matrix (every one without a shadow). The atlases are made on the first frame, the mat painted
//! again only when its look changes and its slab built again only when the board does; [`GambitTableDraw::destroy`]
//! frees everything, once.

use super::canvas::Ctx;
use super::models::{disc_model, fx_quad_model, gambit_plate_model, mat_model, spikes_model, stone_model};
use super::paint::{
    gambit_atlas, gambit_fx_picture, paint_gambit_mat, tint_gambit_atlas, MatLook, GAMBIT_MAT_H, GAMBIT_MAT_W,
};
use super::poses::{basis_matrix, facing_matrix, gambit_piece_draws, Pose, M4};
use super::{
    piece_atlas_key, stand_key, Remap, GAMBIT_ATLAS, GAMBIT_ATLAS_GLOW, GAMBIT_ATLAS_HURT, GAMBIT_BAR_H, GAMBIT_FX,
    GAMBIT_GLOW_TINT, GAMBIT_GLYPHS, GAMBIT_HURT_TINT, GAMBIT_MAT,
};
use crate::gambit::{
    gambit_card_height, GambitPlaces, GAMBIT_CARD_FOOT, GAMBIT_DISC_H, GAMBIT_DISC_SHARE, GAMBIT_WATER_DROP, KG_COLS,
    KG_ROWS,
};
use crate::makers::js::{hypot, sin};
use crate::makers::paint::Picture;
use crate::mesh::ModelMesh;
use dfo_arena::gambit::law::TILE_WATER;

type V3 = [f64; 3];

/// A mesh the draw holds: the mat, the stone, a card's plate by its atlas key, an effects' mesh by its key.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MeshKey {
    Mat,
    Stone,
    Plate(String),
    Fx(String),
}

/// One step for the host, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    /// renderer.uploadTexture(GAMBIT_ARCHIVE, record, ..): `colors` in the GL's order (bottom row first); `cutout` a
    /// clear texel is no texel.
    Upload { record: u32, width: u32, height: u32, colors: Vec<u8>, cutout: bool },
    /// renderer.releaseTexture(GAMBIT_ARCHIVE, record).
    Release(u32),
    /// renderer.createMesh(model), kept under `key`.
    Make(MeshKey, ModelMesh),
    /// renderer.destroyMesh.
    Destroy(MeshKey),
    /// renderer.drawMesh(mesh, model, remap, {noShadow: true}).
    Draw(MeshKey, M4, Option<Remap>),
}

/// A number risen over a struck piece: its cell, its signed text and how far it has risen (cells).
#[derive(Clone, Debug, PartialEq)]
pub struct Float {
    pub at: [f64; 2],
    pub text: String,
    pub rise: f64,
}
/// A shot along its line (cells), `k` its progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub k: f64,
}
/// world/gambitMotion.js's picture: the pieces' poses (None: the look's pieces standing still), the numbers, the shots.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Motion {
    pub pieces: Option<Vec<Pose>>,
    pub floats: Vec<Float>,
    pub shots: Vec<Shot>,
}

/// draw's scene: the board's lay, the mat's look, the sides' crown indices, the motion, the viewer's eye (None: over
/// the host's edge) and the clock (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct GambitScene {
    pub places: GambitPlaces,
    pub look: MatLook,
    pub crowns: [u32; 2],
    pub motion: Option<Motion>,
    pub eye: Option<V3>,
    pub now: f64,
}

/// The game's draw: what it has made, so a frame makes only what is new.
#[derive(Debug)]
pub struct GambitTableDraw {
    alive: bool,
    atlas_ready: bool,
    fx_ready: bool,
    mat: bool,
    stone: bool,
    mat_key: Option<MatLook>,
    mat_places: Option<GambitPlaces>,
    stone_key: Option<Option<Vec<i64>>>,
    plates: Vec<String>,
    meshes: Vec<String>,
}

impl Default for GambitTableDraw {
    fn default() -> Self {
        Self::new()
    }
}

fn upload(record: u32, pic: &Picture, cutout: bool) -> Cmd {
    Cmd::Upload { record, width: pic.width, height: pic.height, colors: pic.bottom_up(), cutout }
}

impl GambitTableDraw {
    pub fn new() -> Self {
        GambitTableDraw {
            alive: true,
            atlas_ready: false,
            fx_ready: false,
            mat: false,
            stone: false,
            mat_key: None,
            mat_places: None,
            stone_key: None,
            plates: Vec::new(),
            meshes: Vec::new(),
        }
    }

    /// meshCount: how many meshes it holds.
    pub fn mesh_count(&self) -> usize {
        self.plates.len() + self.meshes.len() + self.mat as usize + self.stone as usize
    }

    fn plate(&mut self, out: &mut Vec<Cmd>, key: &str) -> MeshKey {
        if !self.plates.iter().any(|k| k == key) {
            out.push(Cmd::Make(MeshKey::Plate(key.into()), gambit_plate_model(key)));
            self.plates.push(key.into());
        }
        MeshKey::Plate(key.into())
    }

    fn fx(&mut self, out: &mut Vec<Cmd>, key: &str, model: impl FnOnce() -> ModelMesh) -> MeshKey {
        if !self.meshes.iter().any(|k| k == key) {
            out.push(Cmd::Make(MeshKey::Fx(key.into()), model()));
            self.meshes.push(key.into());
        }
        MeshKey::Fx(key.into())
    }

    fn paint_mat(&mut self, out: &mut Vec<Cmd>, places: &GambitPlaces, look: &MatLook) {
        let same_look = self.mat_key.as_ref() == Some(look);
        if self.mat && same_look && self.mat_places.as_ref() == Some(places) {
            return;
        }
        if !same_look || !self.mat {
            let mut ctx = Ctx::new();
            paint_gambit_mat(&mut ctx, look);
            if self.mat_key.is_some() {
                out.push(Cmd::Release(GAMBIT_MAT)); // the cache keeps a key's first picture: a new look is a new upload
            }
            let pic =
                Picture { width: GAMBIT_MAT_W, height: GAMBIT_MAT_H, rgba: ctx.raster(GAMBIT_MAT_W, GAMBIT_MAT_H) };
            out.push(upload(GAMBIT_MAT, &pic, false));
            self.mat_key = Some(look.clone());
        }
        let tiles_key = Some(look.tiles.clone().filter(|t| !t.is_empty()));
        if !self.mat || self.mat_places.as_ref() != Some(places) || tiles_key != self.stone_key {
            if self.mat {
                out.push(Cmd::Destroy(MeshKey::Mat));
            }
            if self.stone {
                out.push(Cmd::Destroy(MeshKey::Stone));
            }
            out.push(Cmd::Make(MeshKey::Mat, mat_model(places, look.tiles.as_deref())));
            self.mat = true;
            let sm = look.tiles.as_deref().and_then(|t| stone_model(places, t));
            self.stone = sm.is_some();
            if let Some(sm) = sm {
                out.push(Cmd::Make(MeshKey::Stone, sm));
            }
            self.mat_places = Some(places.clone());
            self.stone_key = tiles_key;
        }
    }

    /// draw: one frame of `scene`. `atlas_cell` paints the card atlas's cells on the first frame (a key's picture,
    /// GAMBIT_CELL_W x GAMBIT_CELL_H RGBA top row first; None leaves it clear): the game's own pictures are
    /// [`super::gambit_cell_picture`]. Nothing after destroy.
    pub fn draw(&mut self, scene: &GambitScene, atlas_cell: &mut dyn FnMut(&str) -> Option<Picture>) -> Vec<Cmd> {
        let mut out = Vec::new();
        if !self.alive {
            return out;
        }
        if !self.atlas_ready {
            let atlas = gambit_atlas(atlas_cell);
            out.push(upload(GAMBIT_ATLAS, &atlas, false));
            out.push(upload(GAMBIT_ATLAS_HURT, &tint_gambit_atlas(&atlas, GAMBIT_HURT_TINT), false));
            out.push(upload(GAMBIT_ATLAS_GLOW, &tint_gambit_atlas(&atlas, GAMBIT_GLOW_TINT), false));
            self.atlas_ready = true;
        }
        if !self.fx_ready {
            out.push(upload(GAMBIT_FX, &gambit_fx_picture(), true));
            self.fx_ready = true;
        }
        let p = &scene.places;
        let look = &scene.look;
        let cell = p.cell;
        let t = scene.now / 1000.0;
        let eye = scene.eye.unwrap_or_else(|| {
            let a = p.at(7, KG_ROWS + 6);
            [a[0], p.top + 0.6, a[2]]
        });
        self.paint_mat(&mut out, p, look);
        let ident = basis_matrix([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0; 3], 1.0, 1.0, 1.0);
        if self.mat {
            out.push(Cmd::Draw(MeshKey::Mat, ident, None));
        }
        if self.stone {
            out.push(Cmd::Draw(MeshKey::Stone, ident, None));
        }
        let still: Vec<Pose>;
        let poses = match scene.motion.as_ref().and_then(|m| m.pieces.as_ref()) {
            Some(v) => v,
            None => {
                still = look
                    .pieces
                    .iter()
                    .map(|q| Pose {
                        id: q.id,
                        kind: super::PieceKind { side: q.side, king: q.king, unit: q.unit },
                        at: [q.col as f64, q.row as f64],
                        shake: None,
                        tip: None,
                        hp: q.hp.unwrap_or(1.0),
                        max_hp: q.max_hp.unwrap_or(1.0),
                        flash: false,
                        glow: false,
                        pile: None,
                        fall: None,
                        thrown: None,
                    })
                    .collect();
                &still
            }
        };
        let disc = (cell * GAMBIT_DISC_SHARE) / 2.0;
        let up = [0.0, 1.0, 0.0];
        for d in gambit_piece_draws(p, poses, look.selected) {
            let key = self.plate(&mut out, &piece_atlas_key(d.piece.kind, scene.crowns));
            out.push(Cmd::Draw(key, d.plate, d.remap));
            if let Some(at) = d.disc {
                let k = d.piece.kind;
                let sk = stand_key(k.side, k.king, Some(d.piece.id) == look.selected);
                let mk = self.fx(&mut out, &sk.clone(), || disc_model(&sk));
                let m = basis_matrix([1.0, 0.0, 0.0], up, [0.0, 0.0, 1.0], at, disc, GAMBIT_DISC_H, disc);
                out.push(Cmd::Draw(mk, m, None));
            }
            if let Some(bar) = d.bar {
                let h = cell * GAMBIT_BAR_H;
                let well = self.fx(&mut out, "well", || fx_quad_model("well", false));
                out.push(Cmd::Draw(well, facing_matrix(bar.at, eye, bar.width, h, false), None));
                if bar.share > 0.0 {
                    let m = facing_matrix(bar.at, eye, bar.width, h, false);
                    let x = [m[0] as f64 / bar.width, m[1] as f64 / bar.width, m[2] as f64 / bar.width];
                    let z = [m[8] as f64, m[9] as f64, m[10] as f64];
                    let o = [m[12] as f64 + z[0] * 0.0008, m[13] as f64, m[14] as f64 + z[2] * 0.0008];
                    let fill = self.fx(&mut out, "fill", || fx_quad_model("fill", false));
                    out.push(Cmd::Draw(fill, basis_matrix(x, up, z, o, bar.width * bar.share, h, 1.0), None));
                }
            }
        }
        let rr = [p.right[0], 0.0, p.right[1]];
        let tt = [p.to_host[0], 0.0, p.to_host[1]];
        for hz in &look.hazards {
            let o = p.at(hz.col, hz.row);
            let ph = ((hz.col * 7 + hz.row * 13) % 10) as f64;
            if !hz.active {
                let pulse = 1.0 + 0.12 * sin(t * 6.0 + ph);
                let ring = self.fx(&mut out, "ring", || fx_quad_model("ring", true));
                let s = cell * 0.9 * pulse;
                let m = basis_matrix([1.0, 0.0, 0.0], up, [0.0, 0.0, 1.0], [o[0], p.top + 0.0008, o[2]], s, 1.0, s);
                out.push(Cmd::Draw(ring, m, None));
                let bob = cell * (0.2 + 0.05 * sin(t * 4.0 + ph));
                let bang = self.fx(&mut out, "bang", || fx_quad_model("bang", false));
                let s = cell * 0.36 * pulse;
                out.push(Cmd::Draw(bang, facing_matrix([o[0], p.top + bob, o[2]], eye, s, s, false), None));
            } else if hz.kind == "fire" {
                for (i, dx) in [-0.22, 0.0, 0.22].into_iter().enumerate() {
                    let fi = i as f64;
                    let flick = 0.85 + 0.2 * sin(t * 9.0 + fi * 2.1 + ph) + 0.08 * sin(t * 23.0 + fi);
                    let a = [o[0] + p.right[0] * dx * cell, p.top, o[2] + p.right[1] * dx * cell];
                    let flame = self.fx(&mut out, "flame", || fx_quad_model("flame", false));
                    let hh = cell * [0.42, 0.6, 0.4][i] * flick;
                    out.push(Cmd::Draw(flame, facing_matrix(a, eye, cell * 0.3, hh, false), None));
                }
            } else if hz.kind == "spikes" {
                let sp = self.fx(&mut out, "spikes", spikes_model);
                out.push(Cmd::Draw(sp, basis_matrix(rr, up, tt, [o[0], p.top, o[2]], cell, cell * 0.32, cell), None));
            } else {
                for (i, dx) in [-0.2, 0.16, 0.0].into_iter().enumerate() {
                    let k = (t / 1.4 + i as f64 / 3.0 + ph / 10.0) % 1.0;
                    let s = cell * 0.16 * (1.0 - 0.35 * k);
                    let a = [o[0] + p.right[0] * dx * cell, p.top + k * cell * 0.55, o[2] + p.right[1] * dx * cell];
                    let b = self.fx(&mut out, "bubble", || fx_quad_model("bubble", false));
                    out.push(Cmd::Draw(b, facing_matrix(a, eye, s, s, false), None));
                }
            }
        }
        for r in 0..KG_ROWS {
            for c in 0..KG_COLS {
                let water = look.tiles.as_ref().and_then(|t| t.get((r * KG_COLS + c) as usize)) == Some(&TILE_WATER);
                if !water {
                    continue;
                }
                for (i, v) in [0.35, 0.68].into_iter().enumerate() {
                    let (cf, rf) = (c as f64, r as f64);
                    let drift = 0.1 * sin(t * 0.8 + cf * 1.3 + rf * 0.7 + i as f64 * 2.0);
                    let o = p.at_f(cf + drift, rf + v - 0.5);
                    let rp = self.fx(&mut out, "ripple", || fx_quad_model("ripple", true));
                    let at = [o[0], p.top - GAMBIT_WATER_DROP + 0.0005, o[2]];
                    out.push(Cmd::Draw(rp, basis_matrix(rr, up, tt, at, cell * 0.7, 1.0, cell * 0.2), None));
                }
            }
        }
        let h = gambit_card_height(cell);
        let (gw, gh) = (cell * 0.2, cell * 0.3);
        let (floats, shots) = scene.motion.as_ref().map_or((&[][..], &[][..]), |m| (&m.floats[..], &m.shots[..]));
        for f in floats {
            let o = p.at_f(f.at[0], f.at[1]);
            let glyphs: Vec<char> = f.text.chars().filter(|ch| GAMBIT_GLYPHS.iter().any(|g| g.0 == *ch)).collect();
            let base = [o[0], p.top + h * 0.9 + f.rise * cell, o[2]];
            let to = {
                let v = [eye[0] - base[0], 0.0, eye[2] - base[2]];
                let m = hypot(&v);
                let m = if m == 0.0 || m.is_nan() { 1.0 } else { m };
                [v[0] / m, v[1] / m, v[2] / m]
            };
            let x = [up[1] * to[2] - up[2] * to[1], up[2] * to[0] - up[0] * to[2], up[0] * to[1] - up[1] * to[0]];
            let n = glyphs.len() as f64;
            for (i, ch) in glyphs.iter().enumerate() {
                let off = (i as f64 - (n - 1.0) / 2.0) * gw * 0.95;
                let key = ch.to_string();
                let g = self.fx(&mut out, &key, || fx_quad_model(&key, false));
                let at = [base[0] + x[0] * off, base[1], base[2] + x[2] * off];
                out.push(Cmd::Draw(g, facing_matrix(at, eye, gw, gh, false), None));
            }
        }
        for s in shots {
            for k in 0..4 {
                let kf = k as f64;
                let q = 0f64.max(s.k - kf * 0.07);
                let c2 = [s.from[0] + (s.to[0] - s.from[0]) * q, s.from[1] + (s.to[1] - s.from[1]) * q];
                let o = p.at_f(c2[0], c2[1]);
                let sz = cell * (0.14 - kf * 0.02);
                let sh = self.fx(&mut out, "shot", || fx_quad_model("shot", false));
                let at = [o[0], p.top + GAMBIT_CARD_FOOT + h / 2.0 - sz / 2.0, o[2]];
                out.push(Cmd::Draw(sh, facing_matrix(at, eye, sz, sz, false), None));
            }
        }
        out
    }

    /// destroy: every mesh freed and every texture let go, once.
    pub fn destroy(&mut self) -> Vec<Cmd> {
        let mut out = Vec::new();
        if !self.alive {
            return out;
        }
        self.alive = false;
        out.extend(self.plates.drain(..).map(|k| Cmd::Destroy(MeshKey::Plate(k))));
        out.extend(self.meshes.drain(..).map(|k| Cmd::Destroy(MeshKey::Fx(k))));
        if self.mat {
            out.push(Cmd::Destroy(MeshKey::Mat));
        }
        if self.stone {
            out.push(Cmd::Destroy(MeshKey::Stone));
        }
        if self.atlas_ready {
            out.extend([GAMBIT_ATLAS, GAMBIT_ATLAS_HURT, GAMBIT_ATLAS_GLOW].map(Cmd::Release));
        }
        if self.fx_ready {
            out.push(Cmd::Release(GAMBIT_FX));
        }
        if self.mat_key.is_some() {
            out.push(Cmd::Release(GAMBIT_MAT));
        }
        self.mat = false;
        self.stone = false;
        self.mat_key = None;
        self.atlas_ready = false;
        self.fx_ready = false;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gambit::gambit_places;
    use crate::gambit_draw::paint::LookPiece;

    fn scene() -> GambitScene {
        let piece =
            |id, side, col, row| LookPiece { id, side, col, row, king: id == 1, unit: 9, hp: None, max_hp: None };
        GambitScene {
            places: gambit_places([0.0, 0.8, 0.0], 0.0, [0.0, 0.0, 2.0], false),
            look: MatLook {
                layout: "open-field".into(),
                tiles: Some(vec![0; 195]),
                pieces: vec![piece(1, 0, 7, 12), piece(2, 1, 7, 0)],
                ..MatLook::default()
            },
            crowns: [0, 1],
            motion: None,
            eye: None,
            now: 0.0,
        }
    }

    #[test]
    fn made_once_painted_again_on_a_new_look_freed_once() {
        let mut d = GambitTableDraw::new();
        let mut s = scene();
        let first = d.draw(&s, &mut |_| None);
        let uploads = first.iter().filter(|c| matches!(c, Cmd::Upload { .. })).count();
        assert_eq!(uploads, 5, "three atlases, the fx, the mat");
        assert_eq!(d.mesh_count(), 1 + 2 + 4, "the mat, two plates, two stands, the well and the fill");
        let again = d.draw(&s, &mut |_| None);
        assert!(!again.iter().any(|c| matches!(c, Cmd::Upload { .. } | Cmd::Make(..))));
        s.look.selected = Some(2);
        let third = d.draw(&s, &mut |_| None);
        assert_eq!(third.first(), Some(&Cmd::Release(GAMBIT_MAT)));
        assert!(!third.iter().any(|c| matches!(c, Cmd::Make(MeshKey::Mat, _))), "the same board keeps its slab");
        let gone = d.destroy();
        assert_eq!(gone.iter().filter(|c| matches!(c, Cmd::Destroy(_))).count(), 8, "with the chosen stand");
        assert!(d.destroy().is_empty() && d.draw(&s, &mut |_| None).is_empty());
    }
}
