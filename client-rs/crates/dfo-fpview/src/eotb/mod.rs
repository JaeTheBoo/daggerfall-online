//! Eye Of The Beholder: the sprite body seen from behind, its camera and the gear it carries (src/player/eyeOfTheBeholder/).
//!
//! - [`camera`]: the third-person camera, its settings and auto toggles.
//! - [`billboard`]: which sprite table, view and frame the body shows.
//! - [`sprite`]: the frame's sprite key, size and offset; [`rider_masks`] holds the rider's spare masks.
//! - [`layered_weapon`]: the weapon drawn into the paper doll's hand.
//! - [`layered_armor`]: the worn-armour body's outfit code, its sprite and its composed picture; [`layered_shield`]
//!   the shield on its free arm, [`layered_spell`] a cast's burst in its hands.
//! - [`layered_warm`]: a look's clips composed before they play.
//! - [`holster`], [`holster_flail`], [`back_shield`], [`quiver`], [`lantern`]: what hangs on the back and hip;
//!   [`glow`] a weapon's glow on the sprite.
//! - [`body`]: the sprite body's billboard machine, its settings, placement and torch point.
//! - [`wagon`]: the cart that follows the body under the cart transport mode.
//!
//! All of it is display; the server decides hits, gear and outcomes.

pub mod back_shield;
pub mod billboard;
pub mod body;
pub mod camera;
pub mod glow;
pub mod holster;
pub mod holster_flail;
pub mod lantern;
pub mod layered_armor;
pub mod layered_shield;
pub mod layered_spell;
pub mod layered_warm;
pub mod layered_weapon;
pub mod quiver;
pub mod rider_masks;
pub mod sprite;
pub mod wagon;
