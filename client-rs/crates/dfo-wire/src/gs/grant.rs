//! A stand's grant: the relay's signed word on which members of a stand are elite and each one's champion trait
//! (src/net/grantLaw.js `validGrant`), as a stand frame carries it (`gr` the grant whole, `gi` its member;
//! src/net/standGrant.js `readStandGrant`). A grant of no shape is ignored, never a refused frame: the server then
//! stands the foe as one with no grant. Whether the relay signed it is the server's to check.

use super::js::*;
use serde_json::Value;

/// src/net/grantLaw.js `GRANT_KINDS`: each kind and the most members one grant of it holds.
pub const GRANT_KINDS: [(&str, f64); 16] = [
    ("enc", 4.0),
    ("camp", 8.0),
    ("band", 24.0),
    ("bounty", 8.0),
    ("loose", 12.0),
    ("site", 9.0),
    ("managed", 8.0),
    ("giant", 10.0),
    ("rev", 4.0),
    ("quest", 1.0),
    ("ally", 4.0),
    ("watch", 10.0),
    ("kept", 24.0),
    ("encr", 4.0),
    ("star", 24.0),
    ("delve", 12.0),
];
/// src/net/grantLaw.js `GRANT_CHAMPION_TRAITS`.
pub const GRANT_CHAMPION_TRAITS: f64 = 5.0;
/// src/net/wire.js `WORLD_PIXEL_BOUND`.
pub const WORLD_PIXEL_BOUND: f64 = 8192.0;
/// src/net/identityToken.js `CHARACTER_LEVEL_MIN`.
pub const CHARACTER_LEVEL_MIN: f64 = 1.0;
/// src/net/identityToken.js `CHARACTER_LEVEL_MAX`.
pub const CHARACTER_LEVEL_MAX: f64 = 1000.0;
/// src/net/identityToken.js `RENOWN_MAX`.
pub const RENOWN_MAX: f64 = 50.0;

type V<'a> = Option<&'a Value>;

/// src/net/grantLaw.js `intIn`: a safe integer in `lo..=hi`.
fn int_in(v: V, lo: f64, hi: f64) -> bool {
    safe_integer(v) && num(v).is_some_and(|n| n >= lo && n <= hi)
}
/// src/net/identityToken.js `ID_RE`: `/^[A-Za-z0-9_-]{4,40}$/`.
fn id(s: &str) -> bool {
    run_of(s, 4, 40, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}
/// `roomOf(`/room/${q}`) === q`: `/^[A-Za-z0-9_.,:+-]{1,80}$/`.
fn room_key(s: &str) -> bool {
    run_of(s, 1, 80, |c| c.is_ascii_alphanumeric() || "_.,:+-".contains(c))
}
/// src/net/wire.js `worldPixelOk`.
fn world_pixel(v: &Value) -> bool {
    integer(Some(v)) && num(Some(v)).is_some_and(|n| n.abs() < WORLD_PIXEL_BOUND)
}
/// src/net/wire.js `EG_CALL_SG_RE`: `/^[A-Za-z0-9_-]{86}$/`.
fn signature(s: &str) -> bool {
    run_of(s, 86, 86, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// src/net/grantLaw.js `validGrant`: whether `v` is a grant read whole.
pub fn valid_grant(v: &Value) -> bool {
    if !v.is_object() {
        return false;
    }
    let g = |k: &str| get(v, k);
    let Some(max) = string(g("k")).and_then(|k| GRANT_KINDS.iter().find(|(name, _)| *name == k)).map(|(_, m)| *m)
    else {
        return false;
    };
    if !int_in(g("g"), 0.0, f64::from(0x7fff_ffff_u32)) || !string(g("o")).is_some_and(id) {
        return false;
    }
    if !string(g("q")).is_some_and(room_key) {
        return false;
    }
    if !string(g("a")).is_some_and(|a| a.is_empty() || id(a)) {
        return false;
    }
    if !array(g("p")).is_some_and(|p| p.len() == 2 && p.iter().all(world_pixel)) {
        return false;
    }
    if !int_in(g("m"), 0.0, MAX_SAFE) || !int_in(g("x"), 1.0, MAX_SAFE) {
        return false;
    }
    let level_ok = is(g("l"), 0.0) || int_in(g("l"), CHARACTER_LEVEL_MIN, CHARACTER_LEVEL_MAX);
    let renown_ok = is(g("r"), 0.0) || int_in(g("r"), 1.0, RENOWN_MAX);
    if !level_ok || !renown_ok {
        return false;
    }
    if !int_in(g("n"), 1.0, max) || !int_in(g("s"), 0.0, f64::from(u32::MAX)) {
        return false;
    }
    // n is 1..=24 here, so `(1 << n) - 1` is JS's own
    let n = num(g("n")).unwrap_or(1.0) as u32;
    if !int_in(g("e"), 0.0, f64::from((1_u32 << n) - 1)) {
        return false;
    }
    let e = num(g("e")).unwrap_or(0.0) as u32;
    let Some(c) = array(g("c")).filter(|c| c.len() == n as usize) else {
        return false;
    };
    for (i, ci) in c.iter().enumerate() {
        if !int_in(Some(ci), -1.0, GRANT_CHAMPION_TRAITS - 1.0) {
            return false;
        }
        // an elite is never a champion
        if (e >> i) & 1 == 1 && !is(Some(ci), -1.0) {
            return false;
        }
    }
    if !int_in(g("h"), -1.0, f64::from(n) - 1.0) {
        return false;
    }
    g("sg").is_none_or(|sg| sg.as_str().is_some_and(signature))
}

/// src/net/standGrant.js `readStandGrant`: whether a stand frame carries a grant the server reads (`gr` a grant with its
/// signature, `gi` a member's place, 0 or more).
pub fn stand_grant(frame: &Value) -> bool {
    get(frame, "gr").is_some_and(valid_grant)
        && string(get(get(frame, "gr").unwrap_or(&Value::Null), "sg")).is_some()
        && count(get(frame, "gi"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_grant_reads_as_the_relay_signs_it() {
        let sg = "A".repeat(86);
        let gr = json!({"g": 1, "o": "sock1", "q": "cell:1", "a": "", "k": "band", "p": [-4500, 10],
            "m": 0, "x": 5, "l": 0, "r": 0, "n": 3, "s": 7, "e": 1, "c": [-1, 2, -1], "h": -1, "sg": sg});
        assert!(valid_grant(&gr) && stand_grant(&json!({"gr": gr, "gi": 2})));
        let mut champion_elite = gr.clone();
        champion_elite["c"] = json!([0, 2, -1]);
        assert!(!valid_grant(&champion_elite));
        let mut unsigned = gr.clone();
        unsigned.as_object_mut().map(|o| o.remove("sg"));
        assert!(valid_grant(&unsigned) && !stand_grant(&json!({"gr": unsigned, "gi": 0})));
    }
}
