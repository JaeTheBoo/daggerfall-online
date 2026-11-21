//! The jungle's floor (src/scenes/jungleFloorHost.js createJungleFloorHost): made the first time the jungle comes within
//! JUNGLE_FLOOR.near of the eye (its pictures read from archive 500, its art built) and kept; then the world frame's
//! second grass field wears it where the floor claims a point, and the meadow keeps out of those points. The gate and the
//! claim are dfo-hosts' `land::jungle_floor`, the art dfo-render's `jungle_floor_art`, the second pass world/frame.rs's.
//!
//! The grass density pref (world.js grassDensity, 0 to 1, Full by default) scales the floor's field; at 0 no floor
//! stands. Not stood here (named): a texture pack's pictures (textureReplacement.js: no pack reader in this client).

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use dfo_assets::baseimage::get_color32;
use dfo_assets::palette::DfPalette;
use dfo_assets::texture::{tex_name, TextureFile};
use dfo_hosts::land::jungle::Where;
use dfo_hosts::land::jungle_floor::{
    depth_at, floor_claims, floor_density, Floor, JUNGLE_FLOOR_ARCHIVE, JUNGLE_FLOOR_SEED,
};
use dfo_render::grass_art::{GrassArt, SheetLevel};
use dfo_render::jungle_floor_art::jungle_floor_art;
use dfo_render::lab_grass::FieldOptions;
use dfo_scene::build::read_arena2;
use dfo_terrain::jungle::region::JungleField;
use dfo_terrain::sampler::TERRAIN_SIZE;

use crate::hosts::exterior::HostFrame;
use crate::world::frame::FloorFeed;

/// BAY-OWN: Bantha's jungle is the Bay map's own area (src/world/jungle/jungleRegion.js jungleFieldOf), as
/// hosts::exterior::jungle reads it.
const BAY_W: i32 = 1000;
const BAY_H: i32 = 500;

/// A scene point as its map pixel and the point in that pixel's own metres, about the ground's `origin` pixel.
fn place(origin: (i32, i32), x: f64, z: f64) -> Where {
    let (px, py) = (origin.0 + (x / TERRAIN_SIZE).floor() as i32, origin.1 - (z / TERRAIN_SIZE).floor() as i32);
    let (cx, cz) = ((px - origin.0) as f64 * TERRAIN_SIZE, -(py - origin.1) as f64 * TERRAIN_SIZE);
    Where { px, py, lx: x - cx, lz: z - cz }
}

/// The floor's pictures, as the floor flats wear them: each record of the player's own TEXTURE.500 in the world's
/// palette (classicRecordRgba: index 0 is air), top row first. None when any is missing.
fn floor_art(arena2: &Path) -> Result<GrassArt, String> {
    let name = tex_name(JUNGLE_FLOOR_ARCHIVE);
    let bytes = read_arena2(arena2, &name)?;
    let pal = read_arena2(arena2, "ART_PAL.COL")?;
    let pal = DfPalette::from_file(&pal, "ART_PAL.COL").map_err(|e| e.0)?;
    let tex = TextureFile::load(&bytes, &name, Some(pal)).map_err(|e| e.0)?;
    let picture = |r: u32| -> Option<SheetLevel> {
        if r as i32 >= tex.record_count() {
            return None;
        }
        let bmp = tex.bitmap(r as i32, 0).ok()??;
        let c = get_color32(&bmp, &tex.palette, Some(0), 0, None, 255).ok()?;
        let (w, h) = (c.width as usize, c.height as usize);
        // get_color32's rows run bottom-up (DFU's); the picture's top row first
        let data = (0..h).rev().flat_map(|y| c.colors[y * w * 4..(y + 1) * w * 4].iter().copied()).collect();
        Some(SheetLevel { width: w, height: h, data })
    };
    jungle_floor_art(picture).ok_or_else(|| format!("{name}: a floor record is missing"))
}

/// The floor's host: where it is in its making, the jungle's field it claims by, and the ground's origin pixel this
/// frame (the claim reads it, the stream moves it).
pub struct JungleFloorHost {
    pub state: Floor,
    field: Rc<RefCell<JungleField>>,
    origin: Rc<Cell<(i32, i32)>>,
}

/// world.js grassDensity over LAB_GRASS.density: the pref's number held to 0..1 (not a number is 0).
fn grass_share(pref: &str) -> f64 {
    pref.trim().parse::<f64>().ok().filter(|v| v.is_finite()).map_or(0.0, |v| v.clamp(0.0, 1.0))
}

impl Default for JungleFloorHost {
    fn default() -> Self {
        JungleFloorHost {
            state: Floor::Idle,
            field: Rc::new(RefCell::new(JungleField::bantha(BAY_W, BAY_H))),
            origin: Rc::new(Cell::new((0, 0))),
        }
    }
}

impl JungleFloorHost {
    /// update: the floor made the first time the jungle comes near the eye, its feed handed to the world frame's
    /// `floor` (its art, its field's options and its claim). Off the Enhanced lane, with the Bantha switch off, or with
    /// no ARENA2, nothing is made (the meadow stands as it did).
    pub fn step(&mut self, f: &HostFrame, arena2: Option<&Path>, floor: &mut Option<FloorFeed>) {
        // src/scenes/world.js stands the floor with the jungle host (shared.js jungleOn: banthaJungle, initial on)
        if !f.enhanced || !f.pref("pref:banthaJungle", true) || !f.outside {
            return;
        }
        // world.js: the pref's share of the lab's field; none at 0 (labGrass off)
        let share = grass_share(f.store.get("pref:grassDensity", "1"));
        if share <= 0.0 {
            return;
        }
        let Some(g) = f.loaded.and_then(|l| l.ground.as_ref()) else { return };
        self.origin.set(g.origin());
        if !self.state.should_make(depth_at(&mut self.field.borrow_mut(), place(g.origin(), f.eye[0], f.eye[2]))) {
            return;
        }
        let Some(arena2) = arena2 else { return };
        match floor_art(arena2) {
            Ok(art) => {
                let (field, origin) = (self.field.clone(), self.origin.clone());
                *floor = Some(FloorFeed {
                    art: Some(art),
                    options: FieldOptions {
                        density: floor_density(share),
                        seed: JUNGLE_FLOOR_SEED,
                        ..Default::default()
                    },
                    claims: Box::new(move |x, z| floor_claims(&mut field.borrow_mut(), place(origin.get(), x, z))),
                });
                self.state = Floor::Ready { paired: true };
            }
            Err(e) => {
                // a read or a build that failed: never asked again, said once
                eprintln!("[jungle] the floor stands no plants: {e}");
                self.state = Floor::Failed;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_density_pref_is_a_share_held_to_one() {
        assert_eq!(grass_share("1"), 1.0);
        assert_eq!(grass_share("0.25"), 0.25);
        assert_eq!(grass_share("4"), 1.0);
        assert_eq!(grass_share("off"), 0.0);
        assert_eq!(grass_share("-1"), 0.0);
    }

    #[test]
    fn a_point_is_placed_as_the_host_frame_places_it() {
        let w = place((902, 271), 30.0, -15.0);
        assert_eq!((w.px, w.py), (902, 272));
        assert!((w.lx - 30.0).abs() < 1e-9 && (w.lz - (TERRAIN_SIZE - 15.0)).abs() < 1e-9);
        let w = place((902, 271), 900.0, 100.0);
        assert_eq!((w.px, w.py), (903, 271));
        assert!((w.lx - (900.0 - TERRAIN_SIZE)).abs() < 1e-9 && (w.lz - 100.0).abs() < 1e-9);
    }
}
