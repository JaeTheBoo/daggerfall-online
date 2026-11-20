//! The land's display side from src/scenes (snow cover, ground frames, roads past the Bay, yards, monuments,
//! gathering nodes, the living world's travellers): what stands where and how it looks. The server decides outcomes.
//!
//! The land hosts' display duties (src/scenes): what the world's land shows round the player and how the look and
//! the press find it. Each module names its JS file. Nothing here decides an outcome: yields, camps' fuel, a POI's
//! document, the weather and the places known are other homes'.
//!
//! - [`gather`]: gatherHost.js, the nodes' aim, marks, Overworld groups and lines.
//! - [`camps`]: camps.js, the fires' light, the tent, the eye's boxes and names.
//! - [`instanced`]: grahtHost.js and landPropsHost.js, the instanced trees' and landmarks' frame.
//! - [`poi`]: poiHost.js, the places of interest placed, rayed and compared.
//! - [`aurora`]: auroraHost.js, the aurora's door, weight and light.
//! - [`flora`]: floraSeat.js, the flora seated on the drawn ground.
//! - [`ghostfence`]: ghostfenceBuild.js, the curtain, the feet and the clearing.
//! - [`nature`]: yardNature.js, treesHost.js, roadsidePairs.js.
//! - [`town`]: townMeetsHost.js, blockAhead.js, capitalPrebuild.js, townScratch.js, frameKept.js.
//! - [`travel`]: travelViewMarks.js, travelViewDungeonModels.js, overworldForecastHost.js.
//! - [`jungle`]: jungleHost.js, the haze and the canopy.
//! - [`physical`]: physicalItemsLayer.js, the pictures held and their retries.

pub mod aurora;
pub mod camps;
pub mod flora;
pub mod gather;
pub mod gather_host;
pub mod ghostfence;
pub mod ground_frame;
pub mod ground_sets;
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
pub mod skyline;
pub mod snow_cover;
pub mod swap_behind;
pub mod sweeps;
pub mod town;
pub mod travel;
pub mod yard_merge;
pub mod yards;
