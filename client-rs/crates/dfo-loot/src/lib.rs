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
