//! The player motor, ported from `src/player/motor.js`.
//!
//! The game server replays each motor update the client sends (`game-server/src/shadow.js`), so this port must
//! land on the same numbers as the JS, bit for bit. `conformance/` records JS traces; the tests here replay them.
// The port keeps the JS's own shape: `!(a >= b)` is true for a NaN where `a < b` is not, and index loops read as the
// JS's do, so a reader can hold the two side by side.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_range_contains,
    clippy::needless_range_loop
)]
pub mod camera;
pub mod client;
pub mod climb;
pub mod collider;
pub mod exterior;
mod fdlibm;
pub mod jsmath;
pub mod motor;
pub mod movers;
pub mod parkour;
pub mod ride;
pub mod terrain;
