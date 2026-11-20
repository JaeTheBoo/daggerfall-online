//! The one rule of the relay's bout brain the client reads: a bout's seed, by which every screen names the relay's
//! fighters alike. Ported from `src/net/arena/arenaBrain.js` (`arenaBoutSeed`). The brain itself - the referee, the
//! AI fighters, a private session - runs on the relay; the client mirrors it (arena_link).
use super::js;

/// `arenaBoutSeed`: the bout id's first eight characters read as hex (`parseInt(.., 16) >>> 0`).
pub fn arena_bout_seed(o: &str) -> u32 {
    js::to_uint32(js::parse_int_hex(&js::utf16_prefix(o, 8)))
}
