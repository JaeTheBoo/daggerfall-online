//! The super dungeon's, delves' and rooms' display side from src/scenes (superDungeon, delve, room loot, spoils, coffers):
//! their looks, lights, voices and sound cues. The server decides every outcome.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // the JS's NaN reads: a NaN fails every test

pub mod aurum_coffer;
pub mod delve_host;
pub mod delve_pieces;
pub mod ocean_abyss;
pub mod remnant_rig;
pub mod remnant_voice;
pub mod sd_arena_read;
pub mod sd_end;
pub mod sd_fx;
pub mod sd_host;
pub mod sd_voice;
pub mod spoils_floor;
pub mod trophy_art;
