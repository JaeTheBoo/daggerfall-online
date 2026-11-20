//! World event rules the client shows and predicts, ported from the JS in `src/systems` and `src/net`.
//!
//! The servers referee every event: spoils, kills, health and timers. This crate holds what the client needs to show
//! those answers and to send its intents. Each module names the JS file it ports; `conformance/events.fixture.mjs`
//! holds every rule to the JS.

pub mod js;

/// The event board, ground, notices, timers, the kill law and chapter events.
pub mod board;
/// Oblivion gates.
pub mod gate;
/// Elite Gates and their foes.
pub mod elite;
/// Super Dungeons.
pub mod super_dungeon;
/// Sieges.
pub mod siege;
/// Raids: kinds, spoils, raiding parties, sea raiders.
pub mod raid;
/// The world-boss dragon and the staff dragon.
pub mod dragon;
/// Staff events and their spoils.
pub mod staff;
/// The Sky-Ketch.
pub mod ketch;
/// Starfall.
pub mod starfall;
/// Delves.
pub mod delve;
/// The sea serpent.
pub mod serpent;
