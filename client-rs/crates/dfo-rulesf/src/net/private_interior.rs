//! The rooms a player's own interiors, boats and caravans keep (`src/net/privateInterior.js`): `caravanRoomOf`,
//! `privateInteriorPrefix`, `privateInteriorRoom`, `privateBoatRoom` and `privateInteriorMatches`. The room key's
//! reader (`privateInteriorOf`, `caravanKeyOf`) is dfo-powers `staff::rooms`.
//!
//! Left out: `privateInteriorAdmits` is the relay's gate on who may enter.

use sha2::{Digest, Sha256};

use dfo_powers::staff::rooms::{private_interior_of, PrivateRoom};

/// `caravanRoomOf(k)`: a caravan's room by its park key (24 hex), or None.
pub fn caravan_room_of(k: &str) -> Option<String> {
    (k.len() == 24 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        .then(|| format!("caravan:{k}"))
}

/// `digest(s, bytes)`: the first bytes of SHA-256, in hex.
fn digest(s: &str, bytes: usize) -> String {
    Sha256::digest(s.as_bytes()).iter().take(bytes).map(|b| format!("{b:02x}")).collect()
}

/// `/^[A-Za-z0-9_-]{4,64}$/`: an account or character id.
fn identity(v: &str) -> bool {
    (4..=64).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `/^owned:([a-f0-9]{32})\.([a-f0-9]{16})$/`.
fn prefix_ok(p: &str) -> bool {
    let hex = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    p.strip_prefix("owned:").and_then(|r| r.split_once('.')).is_some_and(|(o, c)| hex(o, 32) && hex(c, 16))
}

/// `privateInteriorPrefix(account, character)`: `owned:<owner>.<slot>`, hashed so the room names nobody.
pub fn private_interior_prefix(account: &str, character: &str) -> Option<String> {
    if !identity(account) || !identity(character) {
        return None;
    }
    let owner = digest(&format!("private-interior:account:{account}"), 16);
    let slot = digest(&format!("private-interior:character:{character}"), 8);
    Some(format!("owned:{owner}.{slot}"))
}

/// JS `Number.isInteger`.
fn is_integer(x: f64) -> bool {
    x.is_finite() && x.trunc() == x
}

/// `privateInteriorRoom(prefix, mapId, buildingKey)`: a home's room, or None.
pub fn private_interior_room(prefix: &str, map_id: f64, building_key: f64) -> Option<String> {
    if !prefix_ok(prefix) || !is_integer(map_id) || !is_integer(building_key) || building_key == 0.0 {
        return None;
    }
    Some(format!("{prefix}:{}.{}", dfo_js::to_uint32(map_id), dfo_js::to_uint32(building_key)))
}

/// `privateBoatRoom(prefix, uid)`: a boat's cabin, or None.
pub fn private_boat_room(prefix: &str, uid: f64) -> Option<String> {
    (prefix_ok(prefix) && is_integer(uid) && uid.abs() <= 9_007_199_254_740_991.0 && uid > 0.0)
        .then(|| format!("{prefix}:boat.{}", dfo_js::num_str(uid)))
}

/// `privateInteriorMatches(key, mapId, buildingKey)`: the key is this home's room.
pub fn private_interior_matches(key: &str, map_id: f64, building_key: f64) -> bool {
    let Some(PrivateRoom::Home { map_id: m, building_key: b, .. }) = private_interior_of(key) else {
        return false;
    };
    is_integer(map_id)
        && is_integer(building_key)
        && m == f64::from(dfo_js::to_uint32(map_id))
        && b == f64::from(dfo_js::to_uint32(building_key))
}
