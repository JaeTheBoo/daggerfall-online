//! The place a pixel's ground is shaped for (src/world/spawnGroundPlace.js createSpawnGroundPlace: `spawnAt`,
//! `groundLocationAt`), the place the town meets read (src/scenes/townMeetsHost.js createTownMeets' `groundLocationAt`,
//! wired by src/scenes/groundFrameHost.js to src/scenes/spawnGroundHost.js `_liftLocationAt`): what stands on the pixel,
//! else online the spawn the roll stands there, alive or dead. Past the Bay the place is the build's own (the host's
//! `_locationToBuild`): `lift_location_at` names which.
//!
//! The roll is dfo-worldrules' (`spawned::spawns_dungeon`); the reads of the world (the open zone's mask, the climate,
//! a ruin's plateau, the spawn clocks, the road network's path test, a place past the Bay) are the host's [`SpawnWorld`].
//! The town meets' outlines, the blocks read ahead and the towns about a pixel are `dfo_hosts::land::town`; the files
//! fetched ahead (src/scenes/blockAhead.js's worker and waits) are WIRING.

use dfo_terrain::ether::in_ether;
use dfo_terrain::in_bay;
use dfo_worldrules::spawned::{spawns_dungeon, ANY_SPAWN_CHANCE, WORLD_SALT};

/// MAPS' climate index of the open sea.
pub const OCEAN: i32 = 223;

/// What the spawn law reads of the world.
pub trait SpawnWorld {
    /// The Eltheric Ocean streams (`etherSea`).
    fn ether_sea(&self) -> bool;
    /// The open zone's mask covers the pixel.
    fn in_open_zone(&self, px: i32, py: i32) -> bool;
    fn climate(&self, px: i32, py: i32) -> i32;
    /// A ruin's levelled plateau there stands over the beach.
    fn plateau_dry(&self, px: i32, py: i32) -> bool;
    /// The spawn's clocks have run out on the pixel.
    fn spawn_gone(&self, px: i32, py: i32) -> bool;
    /// No path crosses the pixel; None before the road network lands.
    fn path_free(&self, px: i32, py: i32) -> Option<bool>;
    /// A place stands (or would) on a pixel past the Bay.
    fn place_at(&self, px: i32, py: i32) -> bool;
}

/// `spawnAt(px, py, { clocks })`: whether the roll's spawn stands on the pixel (the host then clones its location).
pub fn spawn_at(w: &dyn SpawnWorld, px: i32, py: i32, clocks: bool) -> bool {
    !(w.ether_sea() && in_ether(px, py))
        && !w.in_open_zone(px, py)
        && w.climate(px, py) != OCEAN
        && w.plateau_dry(px, py)
        && !(clocks && w.spawn_gone(px, py))
        && w.path_free(px, py) != Some(false)
        && (in_bay(px, py) || !w.place_at(px, py))
}

/// What a pixel's ground is shaped for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundPlace {
    /// The location that stands there.
    Stood,
    /// Online, the roll's spawn (alive or dead).
    Spawn,
    None,
}

/// `groundLocationAt(px, py, stood)`.
pub fn ground_location_at(w: &dyn SpawnWorld, online: bool, px: i32, py: i32, stood: bool) -> GroundPlace {
    if stood {
        return GroundPlace::Stood;
    }
    if online
        && spawns_dungeon(WORLD_SALT, f64::from(px), f64::from(py), ANY_SPAWN_CHANCE)
        && spawn_at(w, px, py, false)
    {
        return GroundPlace::Spawn;
    }
    GroundPlace::None
}

/// Whose answer `_liftLocationAt` takes: on the Bay, `ground_location_at`; past it, the build's own place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiftFrom {
    Ground,
    Build,
}

/// `_liftLocationAt(x, y)`'s choice.
pub fn lift_location_at(px: i32, py: i32) -> LiftFrom {
    if in_bay(px, py) {
        LiftFrom::Ground
    } else {
        LiftFrom::Build
    }
}
