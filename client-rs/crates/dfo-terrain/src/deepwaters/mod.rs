//! Deep Waters over the Bay, ported from src/world/deepWater: the distance bake rebuilt from WOODS.WLD ([`bake`]) and
//! kept on disk ([`cache`]), what the sea knows about one streamed pixel ([`tile`], the seafloor's `FloorTile`), the
//! pixel's own ground clipped or hidden where the sea is carved ([`cap`]), and the sea's surface mesh ([`surface`]).
//! Past the Bay, the continent's own bake ([`tamriel_bake`]) carves its coasts by the same law, with the Imperial City's
//! lake read off the city's plan ([`rumare`]).
//!
//! The browser glue (the worker, its client, IndexedDB) and the load-grace clock and the spawners' list
//! (src/world/deepWater/deepWaterRuntime.js, src/world/deepWater/deepWaterTransients.js) are not here: the native host owns its threads and the rules thread
//! owns the clocks.

pub mod bake;
pub mod cache;
pub mod cap;
pub mod ether_bake;
pub mod rumare;
pub mod surface;
pub mod tamriel_bake;
pub mod tile;
