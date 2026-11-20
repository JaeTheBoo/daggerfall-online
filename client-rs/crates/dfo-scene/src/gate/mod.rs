//! The Oblivion gate (`model`: `src/world/gate/gateModel.js`, its stone and the face kit) and the pieces drawn with
//! its face kit: the broker's cage (`cage`, `src/world/cageModel.js`), the summoning circle (`rite`,
//! `src/world/riteModel.js`) and the Deadlands' islands and shards (`deadlands`, `src/world/deadlandsLand.js`).
//! `art` and `arena` hold the gate's pictures and the Burning Court. Procedural: no ARENA2 bytes are read.

pub mod arena;
pub mod art;
pub mod cage;
pub mod deadlands;
pub mod model;
pub mod rite;
pub mod spew;
