//! The dungeon, gate and event rules the drawing trace left: what the client shows and predicts of a room's shared
//! loot, the super dungeon, the gates, the delve sites, the realm's cross-levelling and the card tables. Each module
//! names its JS file; `README.md` lists what the client decides today (CLIENT-DECIDES) and what stays the host's.

pub mod gate_court;
pub mod interior_shelf;
pub mod ql_places;
pub mod realm_level;
pub mod room_claims;
pub mod sd_steps_ride;
pub mod spawned_location;
