//! Eye Of The Beholder: the sprite body seen from behind, its camera and the gear it carries (src/player/eyeOfTheBeholder/).
//!
//! - [`camera`]: the third-person camera, its settings and auto toggles.
//! - [`billboard`]: which sprite table, view and frame the body shows.
//! - [`sprite`]: the frame's sprite key, size and offset; [`rider_masks`] holds the rider's spare masks.
//! - [`layered_weapon`]: the weapon drawn into the paper doll's hand.
//! - [`holster`], [`back_shield`], [`lantern`]: what hangs on the back and hip.
//!
//! All of it is display; the server decides hits, gear and outcomes.

pub mod back_shield;
pub mod billboard;
pub mod camera;
pub mod holster;
pub mod lantern;
pub mod layered_weapon;
pub mod rider_masks;
pub mod sprite;
