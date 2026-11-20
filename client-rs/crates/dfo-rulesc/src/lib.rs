//! The client rules still left outside the scenes, the UI, the world and the drawing: the src/net laws, and the
//! src/systems, characters, combat, player, ai and formats files no other crate ports. Each module names the JS file
//! it ports and what it leaves out. The servers referee every outcome; the rules the JS client still decides are
//! listed in `crates/dfo-rulesc/README.md` under CLIENT-DECIDES.

// `!(a > b)` is the JS's own test, true when either side is NaN: the ports keep it word for word.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod js;

// src/net: the laws the relay and the homes share with the page
pub mod net;
// src/systems
pub mod systems;
// src/characters, src/combat, src/player, src/ai, src/formats
pub mod ai;
pub mod characters;
pub mod combat;
pub mod formats;
pub mod player;
