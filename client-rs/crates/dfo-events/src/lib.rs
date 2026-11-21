//! World event rules the client shows and predicts, ported from the JS in `src/systems` and `src/net`.
//!
//! The servers referee every event: spoils, kills, health and timers. This crate holds what the client needs to show
//! those answers and to send its intents. Each module names the JS file it ports; `conformance/events.fixture.mjs`
//! holds every rule to the JS.

pub mod js;

/// The event board, ground, notices, timers, the kill law and chapter events.
pub mod board;
/// Delves.
pub mod delve;
/// The world-boss dragon and the staff dragon.
pub mod dragon;
/// Elite Gates and their foes.
pub mod elite;
/// Oblivion gates.
pub mod gate;
/// The Sky-Ketch.
pub mod ketch;
/// Raids: kinds, spoils, raiding parties, sea raiders.
pub mod raid;
/// The sea serpent.
pub mod serpent;
/// Sieges.
pub mod siege;
/// Staff events and their spoils.
pub mod staff;
/// Starfall.
pub mod starfall;
/// Super Dungeons.
pub mod super_dungeon;
