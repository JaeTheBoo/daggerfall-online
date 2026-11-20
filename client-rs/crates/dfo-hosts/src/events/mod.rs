//! World events' display side from src/scenes (starfall, Oblivion gates, elite gates, the super dungeon, delves,
//! portals): their looks, lights and sound cues. The server decides every outcome.
pub mod deadlands_air;
pub mod eg_air;
pub mod eg_call;

/// FNV-1a over the samples' little-endian bytes: the tests' pin of a made sound against the JS's.
#[cfg(test)]
pub(crate) fn fnv_f32(s: &[f32]) -> u32 {
    fnv_bytes(s.iter().flat_map(|v| v.to_le_bytes()))
}
/// FNV-1a over bytes.
#[cfg(test)]
pub(crate) fn fnv_bytes(b: impl IntoIterator<Item = u8>) -> u32 {
    b.into_iter().fold(0x811c_9dc5u32, |h, x| (h ^ x as u32).wrapping_mul(0x0100_0193))
}
pub mod eg_arch;
/// The ruin and the wreck on this screen (src/scenes/eliteGates/egGroundLook.js, src/scenes/eliteGates/egWreckLook.js, src/scenes/eliteGates/egOcclude.js).
pub mod eg_ground_look;
pub mod eg_look_draw;
pub mod eg_lord_fall;
pub mod eg_occlude;
pub mod eg_wreck_look;
pub mod gate_boss;
pub mod gate_court;
pub mod gate_flame;
pub mod gate_telegraph;
pub mod gate_words;
pub mod mw_magic_fx;
pub mod portal_counter;
pub mod portal_fx;
pub mod portal_skins;
pub mod rite;
pub mod rocket;
pub mod starfall;
