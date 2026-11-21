//! The streamed exterior world's seam (src/scenes/world.js's pixel stream: `built`, buildPixel and destroyPixel, and the
//! per-pixel hooks its hosts hang on them). The ground (crate::exterior::Ground) keeps the near ring of pixels about the
//! eye and builds the pixels it owes a frame's slice at a time ([`budget`]); every pixel it publishes or lets go is
//! said once as a [`PixelEvent`], and the hosts that stand things per pixel ([`PixelHost`]) take them in order.
//!
//! A pixel built again (its neighbour's town landed on it) is said as Built again: a host lets go of what it stood
//! there and stands it afresh, as the JS's destroyPixel and buildPixel do for a rebuild.

pub mod budget;
pub mod gather;
pub mod land;
// pkg-winrows-landprops
pub mod land_draw;
pub mod landmarks;
pub mod living;
pub mod midring;
pub mod ocean_holes;
pub mod online;
pub mod poi;
// pkg-winrows-livingidx
pub mod living_names;
// pkg-winrows-livingidx end

use std::time::Instant;

use dfo_hosts::sea::ocean_holes::Pit;
use dfo_intent::world_pixel_key;
use dfo_render::SceneData;

use crate::exterior::Ground;
use crate::world::TextureData;
use budget::FrameFit;
use gather::{GatherStand, PixelLand};
use landmarks::Landmarks;
use living::{LivingFeed, TownEvent};
use ocean_holes::OceanHoles;
use poi::PoiStand;

/// One change to the pixels the ground holds, keyed by its world pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelEvent {
    Built((i32, i32)),
    Unbuilt((i32, i32)),
}

impl PixelEvent {
    pub fn pixel(&self) -> (i32, i32) {
        match *self {
            PixelEvent::Built(p) | PixelEvent::Unbuilt(p) => p,
        }
    }

    /// TAMRIEL-WIDE: the world's key of the pixel (src/world/worldWide/worldGrid.js worldPixelKey).
    pub fn key(&self) -> u32 {
        let (x, y) = self.pixel();
        world_pixel_key(x, y)
    }
}

/// What a host reads of a built pixel: its world key (TAMRIEL-WIDE: hosts key their pixels by it), its corner in the
/// scene (x east, z north; the pixel runs +x, +z from it) and the pit it opens. A host that needs more of the pixel
/// adds it here.
pub struct BuiltPixel<'a> {
    pub key: u32,
    pub corner: [f32; 2],
    pub pit: Option<&'a Pit>,
}

/// A host that stands things on each built pixel and takes them away with it.
pub trait PixelHost {
    fn built(&mut self, p: &BuiltPixel);
    fn unbuilt(&mut self, key: u32);
}

/// The stream's frame on the screen: the slice's clock, the per-pixel hosts and what they add to the scene.
#[derive(Default)]
pub struct Hosts {
    pub ocean_holes: OceanHoles,
    pub poi: PoiStand,
    /// The living world's towns, handed on through [`Hosts::towns`].
    pub living: LivingFeed,
    /// The lands' landmarks and the graht-oaks.
    pub landmarks: Landmarks,
    /// The gathering nodes (the book's ground handed in by the client).
    pub gather: GatherStand,
    /// The land hosts' book of the built pixels, and the near trees' slot.
    pub land: land::LandBook,
    frame_start: Option<Instant>,
    frame_ms: f64,
    /// The ground's last scene with the mid ring, before the hosts' meshes: a host that changes alone (a POI's bytes
    /// landed) dresses it again.
    // shortcut: a clone of the ground's scene is kept; hand the renderer the hosts' meshes on their own when it can
    // load meshes apart from the scene.
    base: Option<SceneData>,
    /// The last scene's meshes that cast no sun shadow, by index (dfo-render `Renderer::set_no_cast`).
    pub no_cast: Vec<usize>,
    // pkg-winrows-jflats: the landmarks' casters, which only the sun's maps draw (dfo-render `set_cast_only`)
    pub cast_only: Vec<usize>,
}

impl Hosts {
    /// The stream's hosts; `arena2` serves the living world's town reads.
    pub fn new(arena2: Option<std::path::PathBuf>) -> Hosts {
        Hosts { living: LivingFeed::new(arena2), ..Hosts::default() }
    }

    /// The towns stood and dropped on the stream's pixels since the last call (for crate::hosts::living).
    pub fn towns(&mut self) -> Vec<TownEvent> {
        self.living.take()
    }

    /// A frame starts (`dt` seconds since the last): the slice is sized against it.
    pub fn frame(&mut self, dt: f64) {
        self.frame_start = Some(Instant::now());
        self.frame_ms = dt * 1000.0;
    }

    /// A new place: nothing of the last one's stands.
    pub fn new_place(&mut self) {
        self.ocean_holes = OceanHoles::default();
        self.poi.new_place();
        self.living.new_place();
        self.landmarks.new_place();
        self.gather.new_place();
        self.land.new_place();
        self.base = None;
        self.no_cast.clear();
    }

    /// The ground's step about `eye` (`settle`: everything owed, waited for), the pixels it built and let go handed
    /// to the hosts. When anything changed: the scene with the mid ring and the hosts' meshes in it, and the
    /// textures not yet sent.
    pub fn step(&mut self, g: &mut Ground, eye: [f32; 3], settle: bool) -> Result<Option<Dressed>, String> {
        g.start_mid_ring();
        let busy_ms = self.frame_start.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0);
        let fit = FrameFit { interval_ms: self.frame_ms, busy_ms, ..Default::default() };
        let fresh = if settle { g.settle() } else { g.follow(eye, fit)? };
        let events = g.take_events();
        dispatch(
            &events,
            |p| g.built(p),
            &mut [
                &mut self.ocean_holes,
                &mut self.poi,
                &mut self.living,
                &mut self.landmarks,
                &mut self.gather,
                &mut self.land,
            ],
        );
        let mut textures = Vec::new();
        let ground_moved = fresh.is_some();
        if let Some((mut scene, t)) = fresh {
            scene.meshes.extend(g.mid_ring());
            self.base = Some(scene);
            textures = t;
        }
        let wall_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
        let town = g.town_rect();
        let land = |p: (i32, i32)| {
            let (samples, tiles) = g.pixel_terrain(p)?;
            let rect = town.filter(|t| (t.0, t.1) == p).map(|t| t.2);
            Some(PixelLand { samples, tiles, rect, flats: g.pixel_flats(p).unwrap_or(&[]) })
        };
        // pkg-winrows-pairs2: the town's place the woods close round or clear (its outline)
        self.landmarks.town_place(g.town_place());
        // pkg-winrows-pairs
        self.landmarks.paint(&|p| g.pixel_paths(p).map(<[u8]>::to_vec));
        self.landmarks.frame(&g.lands_frame(), &land);
        // pkg-winrows-landprops
        self.landmarks.look(eye.map(f64::from));
        let marks = self.gather.frame(&|p| g.pixel_land(p).ok(), &land, eye.map(f64::from));
        let hosts_moved = self.poi.frame(&|x, z| g.height_at(x, z), wall_ms) | self.landmarks.take_changed() | marks;
        let Some(base) = self.base.as_ref().filter(|_| ground_moved || hosts_moved) else { return Ok(None) };
        let mut scene = base.clone();
        if self.gather.ground.is_some() {
            textures.extend(g.flat_archive(gather::NODE_FLAT_ARCHIVE));
        }
        self.gather.sink(&mut scene, &|a, r| g.flat_size(a, r));
        scene.billboards.extend(self.gather.node_flats(&|a, r| g.flat_size(a, r)));
        scene.meshes.extend(self.ocean_holes.meshes().cloned());
        let first = scene.meshes.len();
        scene.meshes.extend(self.poi.meshes().cloned());
        self.no_cast = (self.poi.meshes_casting().map(|(_, c)| c).enumerate())
            .filter(|&(_, c)| !c)
            .map(|(k, _)| first + k)
            .collect();
        // pkg-winrows-jungleprops: the landmarks' and graht-oaks' meshes, the nearest casters' casting
        let lfirst = scene.meshes.len();
        for (k, (m, casts)) in self.landmarks.meshes_casting().enumerate() {
            scene.meshes.push(m.clone());
            if !casts {
                self.no_cast.push(lfirst + k);
            }
        }
        // pkg-winrows-jflats: the casters cast only; the jungle's flats and far trees (the rainforest archive's)
        self.cast_only =
            (self.landmarks.meshes_casting().enumerate()).filter(|(_, (_, c))| *c).map(|(k, _)| lfirst + k).collect();
        if self.landmarks.has_flats() {
            textures.extend(g.flat_archive(dfo_scene::jungle::models::JUNGLE_ARCHIVE as u16));
        }
        scene.billboards.extend(self.landmarks.billboards(&|a, r| g.flat_size(a, r)));
        scene.billboards.extend(self.gather.billboards().cloned());
        textures.extend(self.ocean_holes.textures());
        textures.extend(self.poi.textures());
        textures.extend(self.landmarks.textures());
        textures.extend(self.gather.textures());
        Ok(Some((scene, textures)))
    }
}

/// A scene and the textures it still needs sent.
pub type Dressed = (SceneData, Vec<TextureData>);

/// Hand `events` to every host in order; a Built whose pixel the ground no longer holds (built and let go within one
/// frame) is passed over, its Unbuilt following.
pub fn dispatch<'a>(
    events: &[PixelEvent],
    built: impl Fn((i32, i32)) -> Option<BuiltPixel<'a>>,
    hosts: &mut [&mut dyn PixelHost],
) {
    for e in events {
        match *e {
            PixelEvent::Built(p) => {
                let Some(b) = built(p) else { continue };
                for h in hosts.iter_mut() {
                    h.built(&b);
                }
            }
            PixelEvent::Unbuilt(_) => {
                for h in hosts.iter_mut() {
                    h.unbuilt(e.key());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log(Vec<String>);
    impl PixelHost for Log {
        fn built(&mut self, p: &BuiltPixel) {
            self.0.push(format!("+{}", p.key));
        }
        fn unbuilt(&mut self, key: u32) {
            self.0.push(format!("-{key}"));
        }
    }

    #[test]
    fn events_reach_every_host_in_order_and_a_pixel_gone_already_is_passed_over() {
        let view =
            |pixel: (i32, i32)| BuiltPixel { key: world_pixel_key(pixel.0, pixel.1), corner: [0.0; 2], pit: None };
        let held = |p: (i32, i32)| (p != (9, 9)).then(|| view(p));
        let (mut a, mut b) = (Log::default(), Log::default());
        let ev = [PixelEvent::Built((1, 2)), PixelEvent::Built((9, 9)), PixelEvent::Unbuilt((1, 2))];
        dispatch(&ev, held, &mut [&mut a, &mut b]);
        let k = world_pixel_key(1, 2).to_string();
        assert_eq!(a.0, [format!("+{k}"), format!("-{k}")]);
        assert_eq!(a.0, b.0);
        // TAMRIEL-WIDE: a pixel past the Bay's west edge keys apart from the Bay's own.
        assert_ne!(PixelEvent::Built((-5, 250)).key(), PixelEvent::Built((995, 249)).key());
    }
}
