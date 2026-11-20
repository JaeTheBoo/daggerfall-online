//! Housing decor: the law both ends read (`src/net/decorLaw.js`, in [`law`]) and the client's own rules round it
//! (`src/systems/decor/*.js`, `src/scenes/decor/`): what a session costs, what the look offers, doors and doorways,
//! the placer's steps, the catalogue's kinds and filters, a piece's use, the access grants and the lines said.
//!
//! Prices, refunds and gold moves are the account service's (online) or the realm judge's (a room no online home
//! holds): the client shows them and sends the intent. `notes/decor.md` lists what the client still decides.

// `!(x > 0.0)` is kept where the JS reads NaN as a refusal
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod acts;
pub mod catalogue;
pub mod doors;
pub mod doorways;
pub mod draft;
pub mod furnish;
pub mod grants;
pub mod law;
pub mod look;
pub mod placer;
pub mod room;
pub mod store;
pub mod usage;
pub mod val;

pub use law::*;
