//! The loot ladder and the world events' leftovers, ported from the JS the servers also run.
//!
//! - The ladder (`src/systems/loot`): rarity, affixes, Legendaries, sockets, curses and the level gate (`rarity`,
//!   `level_gate`, `gems`, `curse`, `imprint`, `drought`, `scry`, `codex`); the item generator and its tables
//!   (`generate`, `tables`, `themes`, `abyss`, `claims`, `body_loot`, ...); the Legendary powers (`powers`).
//! - Every world event's spoils with their item pieces (`spoils`).
//! - What dfo-events left: the gate, Elite and delve folds, and the Elite hall generator (`left`).
//!
//! The servers roll and award loot. The client keeps these rolls so it shows and predicts what it does today;
//! `client-rs/README.md` (dfo-loot) lists where the client still decides.

pub mod shared;
pub mod abyss;
pub mod body_loot;
pub mod claims;
pub mod codex;
pub mod curse;
pub mod drought;
pub mod gems;
pub mod generate;
pub mod grant_uid;
pub mod imprint;
pub mod left;
pub mod level_gate;
pub mod life_adds;
pub mod piles;
pub mod powers;
pub mod rarity;
pub mod room_carried;
pub mod scry;
pub mod server_bodies;
pub mod spoils;
pub mod tables;
pub mod themes;
