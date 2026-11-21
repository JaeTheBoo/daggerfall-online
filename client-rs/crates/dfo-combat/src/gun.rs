//! The guns and the bow's own laws: the gun machine and the pistols' pair (`src/combat/gun/gunMachine.js`,
//! `src/combat/gun/pistolPair.js`), the guns' feel (`src/combat/gun/gunFeel.js`: the recoil spring, the screen shake, the reload, the muzzle light,
//! the Morrowind arm's kick), the sprite sheet's geometry (`src/combat/gun/gunSheet.js`, `src/combat/gun/gunPlacement.js`, `src/combat/gun/pistolStrip.js`,
//! `src/combat/gun/thunderlockStrip.js`), the rifle hold's ease (`src/combat/gun/rifleStance.js` rifleStanceStep), the bow's bloom and fast-shot stacks
//! (`src/combat/bowBloom.js`) and the arrow's pure rules (`src/combat/arrowFlight.js`).
//!
//! What draws (pixel keying, the viewmodels, the stances' skeleton solves, the arrow's mesh matrices) belongs to the
//! render thread and is not here.

pub mod arrow;
pub mod bloom;
pub mod feel;
pub mod machine;
pub mod sheet;

pub use arrow::*;
pub use bloom::*;
pub use feel::*;
pub use machine::*;
pub use sheet::*;
