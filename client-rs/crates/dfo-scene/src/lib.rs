//! ARENA2 blocks laid out as the JS client lays them out, handed to dfo-render as [`dfo_render::SceneData`].
//!
//! Ported from (each module names its JS):
//! - `rdb`: `src/world/rdbLayout.js` and `src/world/dungeon/dungeonLights.js` (an RDB dungeon block);
//! - `rmb`: `src/world/rmbLayout.js`, `src/world/rmbFlats.js`, `src/world/puddleDry.js` (an RMB town block);
//! - `mesh`: `src/world/meshReader.js` (an ARCH3D model's arrays);
//! - `climate`: `src/world/climateSwaps.js` and `src/world/dungeon/dungeonTextures.js` (which archive draws);
//! - `mat`: `src/world/mat4.js` (`trs`, `multiply`);
//! - `build`: the scene hosts' placement and texture rules (`src/scenes/dungeonContext.js`, `src/scenes/exterior.js`,
//!   `src/scenes/dataPipeline.js`, `src/world/locationLayout.js`).
//!
//! The client displays: nothing here decides a game outcome.

pub mod build;
pub mod climate;
pub mod mat;
pub mod mesh;
pub mod rdb;
pub mod rmb;

pub use build::{load_block, load_town, Built, Place, SceneTexture};

/// DFU's MeshReader.GlobalScale (meshReader.js GLOBAL_SCALE): native units to metres.
pub const GLOBAL_SCALE: f64 = 0.025;
