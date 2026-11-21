//! The snowfall host (src/scenes/snowfallHost.js `createSnowfallHost` and its `tick`): Dynamic Snow's switch, the
//! desert's and the snowless winter set's ground read once per climate, a crossing between inside and out (the
//! runtime's `worldReset`), and what the frame tells the snowpack (dfo-hosts `snowfall::snow_frame`).
//!
//! shortcut: the snowpack itself (dfo-terrain `snow::runtime::SnowfallRuntime`) is not run: it needs a `SnowWorld`
//! over the app's streamed ground and the coverage masks, and its surfaces need the snow surface pass, which dfo-render
//! does not hold. Stand the runtime here once the pass exists; this host already holds the frame it would be handed.

use dfo_assets::maps::world_climate_settings;
use dfo_hosts::snowfall::{snow_frame, snowfall_on, snowless_ground, SnowFrame};
use dfo_hosts::weather::Weather;

use super::HostFrame;

#[derive(Default)]
pub struct SnowfallHost {
    /// The climate the desert's word was read for.
    climate: Option<i32>,
    desert: bool,
    was_inside: Option<bool>,
    /// The crossings in and out the runtime would be reset at.
    pub resets: u32,
    /// The last frame's word to the snowpack (None: the host stands down, off an Enhanced skin).
    pub frame: Option<SnowFrame>,
    /// The game's seconds by the event clock (the snow's pace).
    pub game_seconds: f64,
    // pkg-worldhosts-passes
    /// The snowpack once stood, and whether the masks would not load.
    stand: Option<SnowStand>,
    masks_failed: bool,
}

impl SnowfallHost {
    /// `frame(f)`: outdoors and in (the JS calls it indoors too, with no player).
    pub fn frame(&mut self, f: &HostFrame) {
        if !f.enhanced {
            self.frame = None;
            return;
        }
        let inside = !f.outside;
        if self.was_inside.is_some_and(|w| w != inside) {
            self.resets += 1;
        }
        self.was_inside = Some(inside);
        let ci = f.view.climate.map_or(0, i32::from);
        if self.climate != Some(ci) {
            self.climate = Some(ci);
            // shortcut: no texture pack's winter set is read in the app, so none draws without snow
            self.desert = snowless_ground(world_climate_settings(ci).climate_type, false);
        }
        self.game_seconds = (f64::from(f.view.minute) * 60.0).floor();
        let weather = Weather::from_word(&f.view.weather).unwrap_or_default();
        // the mod's General.Enabled is on by default; the kill door `?snowfall=off` has no command line here
        let on = snowfall_on(true, None);
        self.frame = Some(snow_frame(on, f.view.overworld, weather, self.desert));
    }
}

// pkg-worldhosts-passes: the snowpack stood over the streamed ground and drawn (snowfallHost.js tick and draw).
//
// shortcut (named): no settlements' rectangles and no Basic Roads are handed the snow (every tile reads as wild), the
// blanket's tiles are not drawn, and the surface's rise is the wild depth everywhere (the masks' resolve is the pass's
// flag-back, dfo-render snow_surface.rs).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use dfo_render::snow_surface::SnowTier;
use dfo_terrain::nature::walk_ground_at;
use dfo_terrain::sampler::TERRAIN_SIZE;
use dfo_terrain::snow::ground::surface_normal_at;
use dfo_terrain::snow::law::{BasicRoadsTerrain, Rect, SnowCoverage, SnowSettings, SNOW_MASK_ARCHIVES};
use dfo_terrain::snow::runtime::{
    SnowFrameIn, SnowPlayer, SnowTile, SnowUniforms, SnowWorld, SnowfallRuntime, Tile, SNOW_SURFACE_OFFSET,
};
use dfo_terrain::snow::ToGlobal;

/// A held pixel as the snow reads it (snowGround.js's tile).
struct PixelTile {
    map: (i32, i32),
    corner: [f64; 2],
    samples: Vec<f32>,
    normals: Vec<f32>,
    tiles: Vec<u8>,
    winter: i32,
}

/// SnowCoverageData.GetWinterArchive over a pixel's ground archive: a set's summer archive (x02) wears its x03.
pub fn winter_archive(archive: u16) -> i32 {
    let a = i32::from(archive);
    if a >= 100 && a % 100 == 2 {
        a + 1
    } else {
        a
    }
}

impl SnowTile for PixelTile {
    fn map_x(&self) -> i32 {
        self.map.0
    }
    fn map_y(&self) -> i32 {
        self.map.1
    }
    fn size(&self) -> f64 {
        TERRAIN_SIZE
    }
    fn tile_map(&self) -> &[u8] {
        &self.tiles
    }
    fn winter_archive(&self) -> i32 {
        self.winter
    }
    fn origin(&self) -> [f64; 3] {
        [self.corner[0], 0.0, self.corner[1]]
    }
    fn height(&self, lx: f64, lz: f64) -> f64 {
        walk_ground_at(&self.samples, lx, lz)
    }
    fn normal(&self, lx: f64, lz: f64) -> [f64; 3] {
        surface_normal_at(&self.normals, lx, lz)
    }
    fn roads(&self) -> Option<Rc<BasicRoadsTerrain>> {
        None
    }
}

/// The streamed ground as the snow reads it: the held pixels' tiles, the town pixel (the scene's origin) and the
/// player's pixel.
#[derive(Default)]
struct StreamedSnow {
    tiles: RefCell<HashMap<(i32, i32), Tile>>,
    origin: RefCell<(i32, i32)>,
    player: RefCell<(i32, i32)>,
}

impl ToGlobal for StreamedSnow {
    /// src/scenes/exterior.js toGlobal: the town pixel's corner is the scene's (0, 0).
    fn to_global(&self, x: f64, z: f64) -> [f64; 2] {
        let (tx, ty) = *self.origin.borrow();
        [tx as f64 * TERRAIN_SIZE + x, (499 - ty) as f64 * TERRAIN_SIZE + z]
    }
}

impl SnowWorld for StreamedSnow {
    fn terrain_at(&self, x: f64, z: f64) -> Option<Tile> {
        let (tx, ty) = *self.origin.borrow();
        let p = (tx + (x / TERRAIN_SIZE).floor() as i32, ty - (z / TERRAIN_SIZE).floor() as i32);
        self.tiles.borrow().get(&p).cloned()
    }
    fn terrains_near(&self, ring: i32) -> Vec<Tile> {
        let (px, py) = *self.player.borrow();
        let tiles = self.tiles.borrow();
        let mut near: Vec<_> = tiles
            .iter()
            .map(|(&(x, y), t)| ((x - px).abs().max((y - py).abs()), (y, x), t.clone()))
            .filter(|n| n.0 <= ring)
            .collect();
        near.sort_by_key(|n| (n.0, n.1));
        near.into_iter().map(|n| n.2).collect()
    }
    fn terrains_in(&self, min_x: f64, min_z: f64, max_x: f64, max_z: f64) -> Vec<Tile> {
        // global metres: x = px * size, z = (499 - py) * size
        let (x0, x1) = ((min_x / TERRAIN_SIZE).floor() as i32, (max_x / TERRAIN_SIZE).floor() as i32);
        let (y0, y1) = (499 - (max_z / TERRAIN_SIZE).floor() as i32, 499 - (min_z / TERRAIN_SIZE).floor() as i32);
        let tiles = self.tiles.borrow();
        let mut out = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if let Some(t) = tiles.get(&(x, y)) {
                    out.push(t.clone());
                }
            }
        }
        out
    }
    fn settlements(&self, _: f64, _: f64, _: f64, _: f64) -> Vec<Rect> {
        Vec::new()
    }
}

/// The mod's three surface masks (snowfallHost.js defaultMasks: public/art/snowfall/snow_surface_masks_<archive>.bytes).
fn read_masks() -> Option<Vec<Vec<u8>>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../public/art/snowfall");
    SNOW_MASK_ARCHIVES.iter().map(|a| std::fs::read(dir.join(format!("snow_surface_masks_{a}.bytes"))).ok()).collect()
}

/// The snowpack and the ground it stands on.
pub struct SnowStand {
    world: Rc<StreamedSnow>,
    runtime: SnowfallRuntime,
}

impl SnowfallHost {
    /// `tick`'s runtime frame and `draw`'s tiers: the snowpack stood once the masks load, the held pixels handed to it,
    /// its local window and middle ring drawn by dfo-render's snow surface pass.
    pub fn stand(&mut self, f: &HostFrame, out: &mut super::HostOut) {
        let Some(sf) = self.frame else { return };
        let ground = f.loaded.and_then(|l| l.ground.as_ref());
        let Some(ground) = ground.filter(|_| sf.enabled) else { return };
        if self.stand.is_none() && !self.masks_failed {
            match read_masks().map(|m| SnowCoverage::new(&m)) {
                Some(Ok(c)) => {
                    let world = Rc::new(StreamedSnow::default());
                    let rt = SnowfallRuntime::new(world.clone(), Rc::new(c), Rc::new(SnowSettings::default()));
                    self.stand = Some(SnowStand { world, runtime: rt });
                }
                _ => self.masks_failed = true,
            }
        }
        let Some(s) = &mut self.stand else { return };
        // the held pixels: a pixel rebuilt (new samples) is a new tile
        let pixels = ground.snow_pixels();
        {
            let mut tiles = s.world.tiles.borrow_mut();
            tiles.retain(|k, _| pixels.iter().any(|p| p.0 == *k));
            for (k, c, samples, normals, bytes, archive) in pixels {
                let fresh = tiles.get(&k).is_none_or(|t| t.tile_map() != bytes);
                if fresh {
                    let t = PixelTile {
                        map: k,
                        corner: [f64::from(c[0]), f64::from(c[1])],
                        samples: samples.to_vec(),
                        normals: normals.to_vec(),
                        tiles: bytes.to_vec(),
                        winter: winter_archive(archive),
                    };
                    tiles.insert(k, Rc::new(t));
                }
            }
        }
        *s.world.origin.borrow_mut() = ground.origin();
        let feet = [f.eye[0], f.eye[1] - dfo_scene::build::EYE_HEIGHT, f.eye[2]];
        *s.world.player.borrow_mut() = ground.pixel_at(feet.map(|v| v as f32));
        let player =
            SnowPlayer { x: feet[0], y: feet[1], z: feet[2], grounded: true, swimming: false, levitating: false };
        let winter = f.view.winter.unwrap_or(f.view.season == 3);
        let frame = SnowFrameIn {
            now: f.wall_ms / 1000.0,
            inside: !f.outside,
            player: sf.player_shown.then_some(player),
            raw_player: Some(player),
            winter,
            desert: sf.desert,
            snowing: sf.snowing,
            game_seconds: self.game_seconds,
            npcs: Vec::new(),
            corpses: Vec::new(),
        };
        let shown = s.runtime.frame(&frame);
        let rise = (s.runtime.rendered_depth() + SNOW_SURFACE_OFFSET) as f32;
        if rise <= SNOW_SURFACE_OFFSET as f32 {
            return;
        }
        let mut u = SnowUniforms::default();
        let tier = |pos: &[f32], nrm: &[f32], index: &[u32], o: [f64; 3]| {
            let n = pos.len() / 3;
            let mut p = pos.to_vec();
            for v in p.chunks_exact_mut(3) {
                v[0] += o[0] as f32;
                v[1] += o[1] as f32 + rise;
                v[2] += o[2] as f32;
            }
            SnowTier { pos: p, nrm: nrm.to_vec(), cover: vec![[1.0, 0.0]; n], index: index.to_vec() }
        };
        if shown.local {
            s.runtime.local_uniforms(&mut u);
            let l = &s.runtime.local;
            out.snow.push(tier(&l.pos, &l.nrm, &l.index, u.origin));
        }
        if shown.mid {
            s.runtime.mid_uniforms(&mut u);
            let m = &s.runtime.mid;
            out.snow.push(tier(&m.pos, &m.nrm, &m.index, u.origin));
        }
    }
}

#[cfg(test)]
mod stand_tests {
    use super::*;

    #[test]
    fn a_summer_set_wears_its_winter_and_the_masks_load() {
        assert_eq!(winter_archive(302), 303);
        assert_eq!(winter_archive(403), 403);
        assert_eq!(winter_archive(2), 2);
        let masks = read_masks().expect("public/art/snowfall's masks");
        assert!(SnowCoverage::new(&masks).is_ok());
    }

    #[test]
    fn the_streamed_world_turns_scene_points_global() {
        let w = StreamedSnow::default();
        *w.origin.borrow_mut() = (100, 200);
        assert_eq!(w.to_global(5.0, 6.0), [100.0 * TERRAIN_SIZE + 5.0, 299.0 * TERRAIN_SIZE + 6.0]);
        let t: Tile = Rc::new(PixelTile {
            map: (100, 201),
            corner: [0.0, -TERRAIN_SIZE],
            samples: vec![],
            normals: vec![],
            tiles: vec![0; 128 * 128],
            winter: 303,
        });
        w.tiles.borrow_mut().insert((100, 201), t);
        assert!(w.terrain_at(10.0, -10.0).is_some());
        assert!(w.terrain_at(10.0, 10.0).is_none());
        let g = w.to_global(10.0, -10.0);
        assert_eq!(w.terrains_in(g[0], g[1], g[0] + 1.0, g[1] + 1.0).len(), 1);
        *w.player.borrow_mut() = (100, 200);
        assert_eq!(w.terrains_near(1).len(), 1);
        assert!(w.terrains_near(0).is_empty());
    }
}
