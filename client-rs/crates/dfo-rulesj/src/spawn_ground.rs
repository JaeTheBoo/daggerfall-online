//! The spawn law the ground and the Overworld share (src/world/spawnGroundPlace.js): the spawn the roll would stand on
//! a pixel (none past the Veil, in the open zone, on the sea, on a wet plateau, where its clocks ran out, across a
//! path, or past the Bay where a place stands), and the place a pixel's ground is shaped for.

use dfo_terrain::ether::in_ether;
use dfo_travel::world::in_bay;
use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};

/// CLIMATES.Ocean (src/formats/mapsTables.js).
pub const CLIMATE_OCEAN: i64 = 223;

/// What the host holds that the law reads.
pub trait SpawnGroundHost {
    type Place;
    /// The map files' climate page.
    fn climate_index(&self, px: i64, py: i64) -> i64;
    /// Whether the open zone's mask (none: no zone) covers the pixel.
    fn in_open_zone(&self, px: i64, py: i64) -> bool;
    /// Whether a ruin's levelled plateau there stands over the beach.
    fn plateau_dry(&self, px: i64, py: i64) -> bool;
    /// Whether the spawn's clocks have run out on the pixel.
    fn spawn_gone(&self, px: i64, py: i64) -> bool;
    /// Whether no path crosses the pixel; none until the road network lands.
    fn path_free(&self, px: i64, py: i64) -> Option<bool>;
    /// Whether a place stands, or would, on a pixel past the Bay.
    fn place_at(&self, px: i64, py: i64) -> bool;
    /// The spawn's location on the pixel, cloned from its template and not stood.
    fn clone_at(&mut self, px: i64, py: i64) -> Option<Self::Place>;
}

/// createSpawnGroundPlace's two: `online` whether the page plays online, `ether_sea` whether the Eltheric Ocean streams.
pub struct SpawnGround {
    pub online: bool,
    pub ether_sea: bool,
}

impl SpawnGround {
    /// spawnAt: `clocks` false reads the spawn alive or dead, for the ground.
    pub fn spawn_at<H: SpawnGroundHost>(&self, h: &mut H, px: i64, py: i64, clocks: bool) -> Option<H::Place> {
        if self.ether_sea && in_ether(px as i32, py as i32) {
            return None;
        }
        if h.in_open_zone(px, py) || h.climate_index(px, py) == CLIMATE_OCEAN || !h.plateau_dry(px, py) {
            return None;
        }
        if clocks && h.spawn_gone(px, py) {
            return None;
        }
        if h.path_free(px, py) == Some(false) {
            return None;
        }
        if !in_bay(px as f64, py as f64) && h.place_at(px, py) {
            return None;
        }
        h.clone_at(px, py)
    }

    /// groundLocationAt: what stands there (`stood`), else online the spawn the roll stands, alive or dead.
    pub fn ground_location_at<H: SpawnGroundHost>(
        &self,
        h: &mut H,
        px: i64,
        py: i64,
        stood: Option<H::Place>,
    ) -> Option<H::Place> {
        if stood.is_some() {
            return stood;
        }
        if !self.online || !spawns_dungeon(WORLD_SALT, px as f64, py as f64, ANY_SPAWN_CHANCE) {
            return None;
        }
        self.spawn_at(h, px, py, false)
    }
}
