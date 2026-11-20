//! `src/net/cacheProof.js`, the page's half: the room a proof is for, the coffer a map's dungeon holds, a proof's
//! claims read (never a verdict), and the one proof the page keeps. Minting and verifying (Ed25519) are the relay's
//! and the account service's and are not ported.

use serde_json::Value;

use super::aurum_cache::aurum_cache_dungeon_key;
use super::util::{b64url_decode, text_decode};
use crate::js::is_safe_integer;

/// src/net/cacheProof.js `CACHE_PROOF_V`.
pub const CACHE_PROOF_V: &str = "q1";
/// src/net/cacheProof.js `CACHE_PROOF_TTL_S`: a long dungeon's visit.
pub const CACHE_PROOF_TTL_S: f64 = 6.0 * 3600.0;
/// src/net/cacheProof.js `CACHE_PROOF_MAX`: the longest proof read.
pub const CACHE_PROOF_MAX: usize = 400;
/// src/net/cacheProof.js `CACHE_BAY_IDS`: the Bay's pixel ids, under which a map id keys by its low 20 bits.
pub const CACHE_BAY_IDS: u32 = 500_000;
const MAP_MAX: f64 = 4_294_967_295.0;

/// src/net/cacheProof.js `cacheProofRoomMap`: the map id of a dungeon's room (`dungeon:m<id>` then `.`, `:` or the end).
pub fn cache_proof_room_map(key: &str) -> Option<f64> {
    let rest = key.strip_prefix("dungeon:m")?;
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    let (digits, tail) = rest.split_at(end);
    if digits.is_empty() || digits.len() > 10 || digits.starts_with('0') {
        return None;
    }
    if !(tail.is_empty() || tail.starts_with('.') || tail.starts_with(':')) {
        return None;
    }
    let id = digits.parse::<f64>().ok()?;
    (id <= MAP_MAX).then_some(id)
}

/// src/net/cacheProof.js `cacheProofPlace`: the cache a map id's dungeon holds, `d<id>`. A Bay id keys by its low 20 bits,
/// a map id past the Bay's whole.
pub fn cache_proof_place(map_id: Option<f64>) -> Option<String> {
    let m = map_id.filter(|m| is_safe_integer(*m) && *m >= 1.0 && *m <= MAP_MAX)?;
    let whole = m as u32;
    let low = whole & 0xfffff; // BAY-OWN: a Bay id keeps its low 20 bits, a port id keys whole
    aurum_cache_dungeon_key(f64::from(if low < CACHE_BAY_IDS { low } else { whole }))
}

/// src/net/cacheProof.js `ID_RE` (src/net/identityToken.js): an account id.
fn id_ok(s: &str) -> bool {
    (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// src/net/cacheProof.js `cacheProofValid`: exactly `s`, `m`, `i`, `e` - an account id, a map id, and a span of at most the
/// proof's life.
pub fn cache_proof_valid(c: &Value) -> bool {
    let Some(m) = c.as_object() else { return false };
    if m.keys().any(|k| !["s", "m", "i", "e"].contains(&k.as_str())) {
        return false;
    }
    if !m.get("s").and_then(Value::as_str).is_some_and(id_ok) {
        return false;
    }
    let n = |k: &str| m.get(k).and_then(Value::as_f64).filter(|x| is_safe_integer(*x));
    let (Some(map), Some(i), Some(e)) = (n("m"), n("i"), n("e")) else { return false };
    if !(1.0..=MAP_MAX).contains(&map) {
        return false;
    }
    e > i && e - i <= CACHE_PROOF_TTL_S
}

/// src/net/cacheProof.js `readCacheProof`: the claims of a proof the page was handed, or None.
pub fn read_cache_proof(r: Option<&Value>) -> Option<Value> {
    let r = r?.as_str()?;
    if r.encode_utf16().count() > CACHE_PROOF_MAX {
        return None;
    }
    let parts: Vec<&str> = r.split('.').collect();
    if parts.len() != 3 || parts[0] != CACHE_PROOF_V || parts[2].is_empty() {
        return None;
    }
    let raw = b64url_decode(parts[1])?;
    let c: Value = serde_json::from_str(&text_decode(&raw)).ok()?;
    cache_proof_valid(&c).then_some(c)
}

/// src/net/cacheProof.js's kept proof: the last a welcome brought, with its room's coffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CacheProofKeep {
    kept: Option<(String, String)>,
}

impl CacheProofKeep {
    /// Nothing kept.
    pub fn new() -> Self {
        Self::default()
    }

    /// src/net/cacheProof.js `keepCacheProof`: keep a welcome's proof for its room, when it is one for that room's dungeon.
    pub fn keep(&mut self, room: Option<&Value>, proof: Option<&Value>) {
        let room_key = match room {
            None | Some(Value::Null) => String::new(),
            Some(Value::String(s)) => s.clone(),
            Some(other) => other.to_string(),
        };
        let place = cache_proof_place(cache_proof_room_map(&room_key));
        let Some(c) = read_cache_proof(proof) else { return };
        if let Some(place) = place {
            if cache_proof_place(c.get("m").and_then(Value::as_f64)) == Some(place.clone()) {
                self.kept = proof.and_then(Value::as_str).map(|p| (place, p.to_string()));
            }
        }
    }

    /// src/net/cacheProof.js `cacheProofFor`: the kept proof for cache `id`, or None.
    pub fn proof_for(&self, id: &str) -> Option<&str> {
        self.kept.as_ref().filter(|(p, _)| p == id).map(|(_, proof)| proof.as_str())
    }
}
