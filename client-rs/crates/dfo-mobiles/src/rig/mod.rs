//! The neutral rig: the body, its pieces and its runtime animation, ported from src/characters (src/characters/neutralBody.js,
//! pieces/, src/characters/palettes.js, src/characters/raceCharacter.js, src/characters/animate.js). Display only: the faces carry baked colours and animation
//! groups, and the runtime moves vertices by gait, pose and clip.

pub mod animate;
pub mod hair;
pub mod neutral;
pub mod palettes;
pub mod pieces;
pub mod race;
pub mod scales;
pub mod tail;

pub use neutral::{build_neutral_body, BodyOpts, Build, Ramps, Zone};
pub use pieces::{Face, Group, Rgb};
