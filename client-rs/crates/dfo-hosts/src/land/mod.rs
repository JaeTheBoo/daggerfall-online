//! The land's display side from src/scenes (snow cover, ground frames, roads past the Bay, yards, monuments,
//! gathering nodes, the living world's travellers): what stands where and how it looks. The server decides outcomes.
//!
//! The land hosts' display duties (src/scenes): what the world's land shows round the player and how the look and
//! the press find it. Each module names its JS file. Nothing here decides an outcome: yields, camps' fuel, a POI's
//! document, the weather and the places known are other homes'.
//!
//! - [`gather`]: src/scenes/gatherHost.js, the nodes' aim, marks, Overworld groups and lines.
//! - [`camps`]: src/scenes/camps.js, the fires' light, the tent, the eye's boxes and names.
//! - [`instanced`]: src/scenes/grahtHost.js and src/scenes/landPropsHost.js, the instanced trees' and landmarks' frame.
//! - [`poi`]: src/scenes/poiHost.js, the places of interest placed, rayed and compared.
//! - [`aurora`]: src/scenes/auroraHost.js, the aurora's door, weight and light.
//! - [`flora`]: src/scenes/floraSeat.js, the flora seated on the drawn ground.
//! - [`ghostfence`]: src/scenes/ghostfenceBuild.js, the curtain, the feet and the clearing.
//! - [`nature`]: src/scenes/yardNature.js, src/scenes/treesHost.js, src/scenes/roadsidePairs.js.
//! - [`town`]: src/scenes/townMeetsHost.js, src/scenes/blockAhead.js, src/scenes/capitalPrebuild.js, src/scenes/townScratch.js, src/scenes/frameKept.js.
//! - [`travel`]: src/scenes/travelViewMarks.js, src/scenes/travelViewDungeonModels.js, src/scenes/overworldForecastHost.js.
//! - [`jungle`]: src/scenes/jungleHost.js, the haze and the canopy.
//! - [`physical`]: src/scenes/physicalItemsLayer.js, the pictures held and their retries.

pub mod aurora;
pub mod camps;
pub mod flora;
pub mod gather;
pub mod gather_host;
pub mod ghostfence;
pub mod ghostfence_glow;
pub mod ground_frame;
pub mod ground_sets;
pub mod home_look;
pub mod horizon;
pub mod instanced;
pub mod jungle;
pub mod jungle_floor;
pub mod landform_sites;
pub mod monument;
pub mod music_box;
pub mod nature;
pub mod physical;
pub mod place_holds;
pub mod poi;
pub mod poi_import;
pub mod season_reskin;
pub mod skyline;
pub mod skyrim_aurora;
pub mod snow_cover;
pub mod swap_behind;
pub mod sweeps;
pub mod town;
pub mod town_fabric_stand;
pub mod town_gates;
pub mod town_yards;
pub mod travel;
pub mod yard_map;
pub mod yard_merge;
pub mod yards;
