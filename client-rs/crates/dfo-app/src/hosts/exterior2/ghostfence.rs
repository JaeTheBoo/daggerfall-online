//! The Ghostfence stood on the streamed ground (src/scenes/ghostfenceBuild.js standGhostfence, its drawn side): on
//! every built pixel a pylon's foot stands in, each pylon on the ground at its centre with a footing down to the
//! lowest ground under its plinth, and Ghostgate on the lowest ground under its own footprint, baked into one static
//! mesh a pixel and joined to the scene the stream loads. The fence's frame and pylon places are dfo-rulesj's
//! (src/world/tamriel/ghostfence.js), the seats dfo-hosts' `land::ghostfence`, the models and pictures dfo-scene's.
//!
//! Not stood here (named): the curtain's and the pylons' solids and the late collider adds (the motor's floor), the
//! glow's feet (noteFenceFeet, the glow pass is not wired in this client), and the lava and fence clearing of the
//! landmarks and flats (fireClearing, clearedLandProps: the stream's landmarks host).

use std::collections::HashMap;

use dfo_hosts::land::ghostfence::{foot_matrix, ghostgate_seat, pylon_seat, FOOTING_FROM};
use dfo_render::{MeshData, MeshDraw, SceneData, TexKey};
use dfo_rulesg::biomes::{AuthoredLand, Fit};
use dfo_rulesj::ghostfence::GhostfenceFrame;
use dfo_rulesj::red_mountain::RedMountainFrame;
use dfo_scene::ghostfence::model::{
    ghostfence_pictures, ghostgate_model, pylon_footing, pylon_model, GfModel, Picture, GF_ORB, GF_STONE,
    GHOSTFENCE_ARCHIVE,
};
use dfo_terrain::continent::{Continent, SHORE_BYTE};
use dfo_terrain::sampler::TERRAIN_SIZE;

use crate::exterior::Ground;
use crate::world::TextureData;

/// A world sample's metres.
const SAMPLE_M: f64 = TERRAIN_SIZE / 128.0;
/// BAY-OWN: the Bay map's rows; the fence's samples count up from its south edge (src/world/tamriel/tamrielFrame.js).
const BAY_H: f64 = dfo_terrain::tamriel_land::BAY_H;

/// One model placed: its foot's matrix (pixel-local) and the model.
pub struct Placed {
    pub m: [f32; 16],
    pub model: GfModel,
}

/// What stands on Bay pixel (px, py) of fence `f` over its ground `samples`: each pylon (and its footing where the
/// ground falls away) and Ghostgate, pixel-local.
pub fn fence_on(f: &GhostfenceFrame, px: i64, py: i64, samples: &[f32]) -> Vec<Placed> {
    let (ox, oy) = (px as f64 * 128.0, (BAY_H - py as f64) * 128.0);
    let mut out = Vec::new();
    for &i in f.pylons_in(px, py) {
        let (x, z) = ((f.pts[2 * i] - ox) * SAMPLE_M, (f.pts[2 * i + 1] - oy) * SAMPLE_M);
        let (tx, tz) = (f.tan[2 * i], f.tan[2 * i + 1]);
        if i == f.gate {
            let y = ghostgate_seat(samples, x, z, tx, tz);
            out.push(Placed { m: foot_matrix(x, y, z, tx, tz), model: ghostgate_model() });
            continue;
        }
        let (y, low) = pylon_seat(samples, x, z, tx, tz);
        let m = foot_matrix(x, y, z, tx, tz);
        out.push(Placed { m, model: pylon_model() });
        if y - low > FOOTING_FROM {
            out.push(Placed { m, model: pylon_footing(y - low).0 });
        }
    }
    out
}

/// The placed models as one static mesh, moved to the pixel's `corner` in the scene.
pub fn bake(placed: &[Placed], corner: [f32; 2]) -> Option<MeshData> {
    let mut md = MeshData {
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        indices: Vec::new(),
        draws: Vec::new(),
        model: dfo_render::IDENTITY,
    };
    for p in placed {
        let (m, base, first) = (&p.m, (md.positions.len() / 3) as u32, md.indices.len() as u32);
        for v in p.model.positions.chunks_exact(3) {
            let at = |k: usize| m[k] * v[0] + m[4 + k] * v[1] + m[8 + k] * v[2] + m[12 + k];
            md.positions.extend([at(0) + corner[0], at(1), at(2) + corner[1]]);
        }
        for n in p.model.normals.chunks_exact(3) {
            md.normals.extend((0..3).map(|k| m[k] * n[0] + m[4 + k] * n[1] + m[8 + k] * n[2]));
        }
        md.uvs.extend_from_slice(&p.model.uvs);
        md.indices.extend(p.model.indices.iter().map(|i| i + base));
        md.draws.extend(p.model.sub_meshes.iter().map(|s| MeshDraw {
            first_index: first + s.start_index,
            index_count: s.primitive_count * 3,
            texture: TexKey::new(s.texture_archive as u16, s.texture_record as u16, 0),
        }));
    }
    (!md.indices.is_empty()).then_some(md)
}

/// The fence's pictures: the stone, and the orb with its own light.
// shortcut: the stone keeps its own painted colours (the JS lays world/dfLook.js's Daggerfall look over it); run it
// through dfo-scene's df_look when that look is wired for made pictures.
fn pictures() -> Vec<TextureData> {
    let (stone, orb) = ghostfence_pictures();
    let key = |r: u32| TexKey::new(GHOSTFENCE_ARCHIVE as u16, r as u16, 0);
    let td = |r, p: &Picture, glow: bool| TextureData {
        key: key(r),
        width: p.width,
        height: p.height,
        rgba: p.data.clone(),
        window: None,
        glow: glow.then(|| p.data.clone()),
    };
    vec![td(GF_STONE, &stone, false), td(GF_ORB, &orb, true)]
}

/// The fence on the ground the app stands: about the Red Mountain found on the authored province rings under the fit
/// the continent's bake was made with (the ground's own), and only where its Ghostgate stands on the bake's land.
// shortcut: the rings stand in for the traced land (no Tamriel trace is loaded in the app) and put the Red Mountain
// out at sea off the bake's Morrowind, so no fence stands yet; read the trace's BiomeLand when it is loaded.
pub fn fence_of_bake() -> Option<GhostfenceFrame> {
    let c = Continent::load_default().ok()?;
    let f = fence_frame(&AuthoredLand { fit: Fit { ox: c.fit.0, oy: c.fit.1, ppu: c.fit.2 } })?;
    (c.height_byte(f.gate_pixel.0 as i32, f.gate_pixel.1 as i32) > SHORE_BYTE).then_some(f)
}

/// The fence about `land`'s Red Mountain, None where it has none.
pub fn fence_frame(land: &AuthoredLand) -> Option<GhostfenceFrame> {
    RedMountainFrame::stand(land).map(|rm| GhostfenceFrame::new(&rm))
}

/// The fence's frame (made once) and each built pixel's mesh, kept while its ground is the same.
#[derive(Default)]
pub struct GhostfenceHost {
    frame: Option<Option<GhostfenceFrame>>,
    /// By pixel: its ground's samples (their address: a rebuilt pixel's are new) and its mesh.
    baked: HashMap<(i64, i64), (usize, Option<MeshData>)>,
}

impl GhostfenceHost {
    /// The fence's meshes joined to the stream's fresh `scene` for every pixel `g` holds, and its pictures (the
    /// caller sends those the renderer lacks).
    pub fn dress(&mut self, g: &Ground, scene: &mut SceneData) -> Vec<TextureData> {
        let frame = self.frame.get_or_insert_with(fence_of_bake);
        let Some(f) = frame.as_ref() else { return Vec::new() };
        let mut keep = HashMap::new();
        for &(px, py) in f.by_pixel.keys() {
            let p = (px as i32, py as i32);
            let (Some((samples, _)), Some(b)) = (g.pixel_terrain(p), g.built(p)) else { continue };
            let id = samples.as_ptr() as usize;
            let held = self.baked.remove(&(px, py)).filter(|h| h.0 == id);
            let h = held.unwrap_or_else(|| (id, bake(&fence_on(f, px, py, samples), b.corner)));
            keep.insert((px, py), h);
        }
        self.baked = keep;
        let before = scene.meshes.len();
        scene.meshes.extend(self.baked.values().filter_map(|h| h.1.clone()));
        if scene.meshes.len() > before {
            pictures()
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_authored_land_has_a_red_mountain() {
        let f = fence_frame(&AuthoredLand::default()).expect("Morrowind's Red Mountain");
        assert!(!f.by_pixel.is_empty(), "pylons on its ring");
    }

    #[test]
    fn a_pylon_stands_on_its_ground_and_bakes_at_its_corner() {
        let rm = RedMountainFrame::at_bay(1200.0, 200.0);
        let f = GhostfenceFrame::new(&rm);
        let (&(px, py), _) = f.by_pixel.iter().find(|(_, v)| !v.contains(&f.gate)).expect("a pixel with pylons");
        let n = 129 * 129;
        let flat = vec![10.0f32; n];
        let placed = fence_on(&f, px, py, &flat);
        assert_eq!(placed.len(), f.pylons_in(px, py).len(), "no footing on flat ground");
        let md = bake(&placed, [1000.0, -500.0]).expect("drawn");
        let ys = md.positions.chunks_exact(3).map(|v| v[1]).fold(f32::MAX, f32::min);
        assert!(ys < placed[0].m[13], "its sunk plinth below its seat");
        let x = md.positions.chunks_exact(3).map(|v| v[0]).fold(f32::MAX, f32::min);
        assert!((1000.0..1000.0 + TERRAIN_SIZE as f32 + 30.0).contains(&x), "at its corner");
        let mut hill = flat.clone();
        hill.iter_mut().enumerate().for_each(|(k, h)| *h = (k % 129) as f32 * 2.0);
        assert!(fence_on(&f, px, py, &hill).len() > placed.len(), "a footing where the ground falls away");
    }
}
