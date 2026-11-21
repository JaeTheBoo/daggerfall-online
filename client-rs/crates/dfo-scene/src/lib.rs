//! ARENA2 blocks laid out as the JS client lays them out, handed to dfo-render as [`dfo_render::SceneData`].
//!
//! Ported from (each module names its JS):
//! - `rdb`: `src/world/rdbLayout.js` and `src/world/dungeon/dungeonLights.js` (an RDB dungeon block);
//! - `dungeon`: `src/world/dungeon/dungeonLayout.js`, `src/world/smallerDungeons.js`, `src/world/tamrielDungeons.js`
//!   (a whole dungeon, past the Bay too);
//! - `interior`: `src/world/interior/interiorLayout.js` and `src/world/interior/interiorLights.js` (a building's interior);
//! - `doors`: `src/world/staticDoors.js` (door faces as display data);
//! - `lands`: `src/world/lands/landPropMesh.js`, `src/world/lands/landProps.js` (the landmarks past the Bay: made, and where they stand);
//! - `ghostfence`: `src/world/tamriel/ghostfenceModel.js` (the Ghostfence's pylons and Ghostgate);
//! - `jungle`: `src/world/jungle/jungleModels.js`, `src/world/jungle/jungleCanopy.js`, `src/world/jungle/grahtOaks.js` (the jungle's trees and light);
//! - `wod`: `src/world/worldOfDaggerfall/` (World of Daggerfall's placement and its stretched rock's UVs);
//! - `skyrim`: `src/world/tamriel/skyrimFlora*.js` (Skyrim's plants);
//! - `rmb`: `src/world/rmbLayout.js`, `src/world/rmbFlats.js`, `src/world/puddleDry.js` (an RMB town block);
//! - `mesh`: `src/world/meshReader.js` (an ARCH3D model's arrays);
//! - `seams`: `src/world/arch3dSeams.js` (the holes in Daggerfall's own stairs and ceilings, closed);
//! - `climate`: `src/world/climateSwaps.js` and `src/world/dungeon/dungeonTextures.js` (which archive draws);
//! - `mat`: `src/world/mat4.js` (`trs`, `multiply`);
//! - `places`, `outline`: `src/scenes/tamrielPlacesHost.js` and what it calls (`src/world/tamrielCapitals.js`,
//!   `src/world/capitalPlans.js`, `src/world/arenaLocations.js`, `src/world/tamrielCountry.js`, `src/world/townOutline.js`): the places past the Bay by pixel;
//! - `own`: the port's own blocks there (capitals' landmarks, the Imperial City, town walls), read from the JS's bake;
//! - `build`: the scene hosts' placement and texture rules (`src/scenes/dungeonContext.js`, `src/scenes/exterior.js`,
//!   `src/scenes/dataPipeline.js`, `src/world/locationLayout.js`).
//!
//! - `gambit_draw`: `src/render/gambitTableDraw.js` (King's Gambit's pieces on the cloth, as data the seam takes);
//! - `guild_furniture`: `src/world/guildFurniture.js` (the guild hall's pieces);
//! - `curated`: `src/world/dungeon/curatedRecords.js` (the curated delve blocks' shipped records).
//!
//! The client displays: nothing here decides a game outcome.

pub mod arena;
pub mod bridge;
pub mod build;
pub mod caravan;
pub mod card_faces;
pub mod card_table;
pub mod cards;
pub mod castles;
pub mod city_gate;
pub mod climate;
pub mod curated;
pub mod df_look;
pub mod doors;
pub mod dread;
pub mod dungeon;
pub mod dungeon_dress;
pub mod elite;
pub mod events;
pub mod fabric_interior;
pub mod festival;
pub mod fissure;
pub mod fissure_model;
pub mod gambit;
pub mod gambit_draw;
pub mod gate;
pub mod ghostfence;
pub mod ground_align;
pub mod guild_furniture;
pub mod impostor;
pub mod interior;
pub mod interior_glass;
pub mod jungle;
pub mod ketch;
pub mod lands;
pub mod lantern_swing;
pub mod lefay;
pub mod lockpick_art;
pub mod makers;
pub mod mat;
pub mod merchant;
pub mod mesh;
pub mod naval;
pub mod ocean_miasma;
pub mod outline;
pub mod own;
pub mod places;
pub mod poi;
pub mod poi_mesh;
pub mod port;
pub mod prefab;
pub mod rdb;
pub mod rmb;
pub mod sail_away;
pub mod sd;
pub mod seams;
pub mod ship_refit;
mod ship_refit_data;
pub mod ships;
pub mod sign_solid;
pub mod skyrim;
pub mod starfall;
pub mod studio_art;
pub mod sunbaby;
pub mod tex_remap;
pub mod townstand;
pub mod travel_dungeon;
pub mod wagons;
pub mod windmill;
pub mod windmill_interior;
pub mod wod;

pub use build::{
    load_block, load_dungeon, load_interior, load_place, load_town, load_town_at, Built, Place, SceneTexture,
};

/// DFU's MeshReader.GlobalScale (src/world/meshReader.js GLOBAL_SCALE): native units to metres.
pub const GLOBAL_SCALE: f64 = 0.025;
