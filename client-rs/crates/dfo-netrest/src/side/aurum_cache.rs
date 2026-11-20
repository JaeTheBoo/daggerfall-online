//! `src/net/aurumCacheLaw.js`: one Aurum coffer in every dungeon, its id the dungeon's key, its amount and its spot
//! the id's own hash - never a roll, so the service and every page agree.

use serde_json::Value;

use crate::js::is_safe_integer;

/// src/net/aurumCacheLaw.js `AURUM_CACHE_AURUM_MIN`.
pub const AURUM_CACHE_AURUM_MIN: f64 = 5.0;
/// src/net/aurumCacheLaw.js `AURUM_CACHE_AURUM_MAX`.
pub const AURUM_CACHE_AURUM_MAX: f64 = 10.0;
/// src/net/aurumCacheLaw.js `AURUM_CACHE_DUNGEON_MAX`: a dungeon's id is an unsigned 32-bit number.
pub const AURUM_CACHE_DUNGEON_MAX: f64 = 4_294_967_295.0;

/// src/net/aurumCacheLaw.js `aurumCacheDungeonKey`: a dungeon's place key `d<id>`, or None for an id that is no dungeon's.
pub fn aurum_cache_dungeon_key(id: f64) -> Option<String> {
    (is_safe_integer(id) && (0.0..=AURUM_CACHE_DUNGEON_MAX).contains(&id)).then(|| format!("d{}", id as u64))
}

/// The same, for a value that may not be a number (`Number.isSafeInteger` is false for anything else).
pub fn aurum_cache_dungeon_key_of(id: Option<&Value>) -> Option<String> {
    aurum_cache_dungeon_key(id?.as_f64()?)
}

/// src/net/aurumCacheLaw.js `aurumCacheIdOk`: a dungeon's place key in its one spelling.
pub fn aurum_cache_id_ok(id: Option<&Value>) -> bool {
    let Some(s) = id.and_then(Value::as_str) else { return false };
    let rest: String = s.chars().skip(1).collect();
    let n = crate::peer::util::str_number(&rest);
    aurum_cache_dungeon_key(n).as_deref() == Some(s)
}

/// src/net/aurumCacheLaw.js `aurumCacheUnit`: a string's hash in [0, 1) - FNV-1a over UTF-16 units, then murmur3's finish.
pub fn aurum_cache_unit(s: &str) -> f64 {
    let mut h: u32 = 0x811c_9dc5;
    for c in s.encode_utf16() {
        h = (h ^ u32::from(c)).wrapping_mul(0x0100_0193);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    f64::from(h) / 4_294_967_296.0
}

/// src/net/aurumCacheLaw.js `aurumCacheAurumOf`: the Aurum cache `id` gives.
pub fn aurum_cache_aurum_of(id: &str) -> f64 {
    AURUM_CACHE_AURUM_MIN
        + (aurum_cache_unit(&format!("{id}|aurum")) * (AURUM_CACHE_AURUM_MAX - AURUM_CACHE_AURUM_MIN + 1.0)).floor()
}

/// src/net/aurumCacheLaw.js `aurumCacheSpotOf`: `(pile, bearing)` - which treasure pile in [0, 1), and the way from it in
/// [0, 2 pi).
pub fn aurum_cache_spot_of(id: &str) -> (f64, f64) {
    (aurum_cache_unit(&format!("{id}|pile")), 2.0 * std::f64::consts::PI * aurum_cache_unit(&format!("{id}|way")))
}
