//! The arena's scene on this client (src/scenes/arena/arenaBouts.js): a bout the relay runs, mirrored.
// shortcut: the floor's scene (worldModes.js enterArenaFloor: the sand, the stands, the puppets) is not stood yet,
// so nothing starts a relay bout here; the arena links (online/arena.rs) hand it the floor's words when it is.
#![allow(dead_code)]

pub mod relay_bout;
