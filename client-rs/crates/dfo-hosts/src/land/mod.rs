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
pub mod ghostfence;
pub mod instanced;
pub mod jungle;
pub mod nature;
pub mod physical;
pub mod poi;
pub mod town;
pub mod travel;
