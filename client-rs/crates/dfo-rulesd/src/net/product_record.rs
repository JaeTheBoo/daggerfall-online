//! A crafted piece's product record (src/net/productRecord.js), the reader's half: a record's claims checked for shape and
//! read back, its mint version and a Master's lines. Minting and the signature's check are the account service's
//! (Ed25519 over the service's key); the page only reads what the record claims.

use serde_json::{Map, Value};

use super::master_law::master_record_lines_valid;
use super::recipe_law::{self as rl, is_integer, s, MAKER_MAX, MASTERWORK};

/// The only version this reads (`PRODUCT_RECORD_V`).
pub const PRODUCT_RECORD_V: &str = "p1";
/// The bound on a record's length (`PRODUCT_RECORD_MAX`).
pub const PRODUCT_RECORD_MAX: usize = 704;
/// The mint versions (`MINT_V_*`) and the one this build mints at (`MINT_VERSION`).
pub const MINT_V_LAST_PASS: f64 = 1.0;
pub const MINT_V_LINES: f64 = 2.0;
pub const MINT_V_ARMOR_LEAN: f64 = 3.0;
pub const MINT_V_JEWEL_KIN: f64 = 4.0;
pub const MINT_VERSION: f64 = MINT_V_JEWEL_KIN;
pub const MINT_V_MASTER: f64 = 5.0;

fn safe_int(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.trunc() == x && x.abs() <= 9007199254740991.0)
}

/// `craftMintVersion(asked)`: the client's version, never past this build's; one below JEWEL-KIN is none's.
pub fn craft_mint_version(asked: &Value) -> f64 {
    match asked.as_f64() {
        Some(a) if safe_int(asked) && a >= MINT_V_JEWEL_KIN => a.min(MINT_VERSION),
        _ => MINT_V_LINES,
    }
}

fn hex16(v: &Value) -> bool {
    v.as_str().is_some_and(|s| s.len() == 16 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

fn char_id(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `handOk(r, f)`: a jeweller's hand on a jewel, a Provisioner's on any dish, a Chef's on a feast alone.
fn hand_ok(r: &Value, f: &Value) -> bool {
    if s(r, "kind") == Some("jewel") {
        return rl::jewel_hand_ok(r, Some(f));
    }
    if s(r, "kind") != Some("dish") {
        return false;
    }
    let f = f.as_f64();
    let feast = s(r, "id").and_then(dfo_sysa::cook_items::dish_of).is_some_and(|d| d.party);
    f == Some(dfo_sysa::cook_items::HAND_PROVISIONER) || (f == Some(dfo_sysa::cook_items::HAND_CHEF) && feast)
}

/// `productRecordValid(c)`: everything a well-formed record's claims must be.
pub fn product_record_valid(c: &Value) -> bool {
    let Some(m) = c.as_object() else { return false };
    if ["n", "k", "t", "o", "d", "b", "w", "y", "e"].iter().any(|k| m.contains_key(*k)) {
        return false;
    }
    let st = |k: &str| m.get(k).and_then(Value::as_str);
    if !m.get("p").is_some_and(hex16)
        || !st("s").is_some_and(dfo_events::gate::receipt::id_ok)
        || !st("h").is_some_and(char_id)
    {
        return false;
    }
    let Some(r) = rl::recipe_by_id(m.get("r")) else { return false };
    let q = m.get("q").unwrap_or(&Value::Null);
    if !is_integer(q) {
        return false;
    }
    let qn = q.as_f64().unwrap_or(f64::NAN);
    let q_ok = if !rl::rolls_quality(r) {
        qn == -1.0
    } else {
        !(qn < 0.0 || qn > MASTERWORK as f64) || (s(r, "kind") == Some("kit") && qn == -1.0)
    };
    if !q_ok {
        return false;
    }
    let maker = m.get("m");
    let maker_null = matches!(maker, Some(Value::Null));
    // `c.m !== null` with m undefined fails the string test, as the JS's does.
    if !maker_null
        && !maker.and_then(Value::as_str).is_some_and(|x| !x.is_empty() && dfo_rulesc::js::utf16_len(x) <= MAKER_MAX)
    {
        return false;
    }
    let cn = m.get("c").unwrap_or(&Value::Null);
    if !safe_int(cn) || !cn.as_f64().is_some_and(|x| (0.0..=4294967295.0).contains(&x)) {
        return false;
    }
    let i = m.get("i").unwrap_or(&Value::Null);
    if !safe_int(i) || !i.as_f64().is_some_and(|x| x >= 0.0) {
        return false;
    }
    if let Some(a) = m.get("a") {
        if a.as_f64() != Some(1.0) || maker_null {
            return false;
        }
        if !(qn == MASTERWORK as f64 || s(r, "family") == Some("furniture")) {
            return false;
        }
    }
    if let Some(u) = m.get("u") {
        if u.is_null() || !rl::dye_ok(Some(r), Some(u)) {
            return false;
        }
    }
    if let Some(f) = m.get("f") {
        if !hand_ok(r, f) {
            return false;
        }
    }
    let v = m.get("v");
    if let Some(v) = v {
        if !(safe_int(v) && v.as_f64().is_some_and(|x| x >= MINT_V_LAST_PASS)) {
            return false;
        }
    }
    if let Some(l) = m.get("l") {
        let v_ok = v.and_then(Value::as_f64).is_some_and(|x| x >= MINT_V_MASTER);
        if !(qn == MASTERWORK as f64 && v_ok && master_record_lines_valid(l)) {
            return false;
        }
    }
    true
}

/// `readProductRecord(rec)`: the claims of a record, signed or not, with `signed`; None for anything else.
pub fn read_product_record(rec: &Value) -> Option<Map<String, Value>> {
    let rec = rec.as_str().filter(|r| dfo_rulesc::js::utf16_len(r) <= PRODUCT_RECORD_MAX)?;
    let parts: Vec<&str> = rec.split('.').collect();
    if parts.len() != 3 || parts[0] != PRODUCT_RECORD_V {
        return None;
    }
    let raw = dfo_events::gate::receipt::b64url_decode(parts[1])?;
    let c: Value = serde_json::from_str(&String::from_utf8_lossy(&raw)).ok()?;
    if !product_record_valid(&c) {
        return None;
    }
    let mut out = c.as_object()?.clone();
    out.insert("signed".into(), Value::Bool(!parts[2].is_empty()));
    Some(out)
}

/// `mintVersionOf(rec)`: the record's `v`, 0 for none.
pub fn mint_version_of(rec: &Value) -> Value {
    read_product_record(rec).and_then(|c| c.get("v").filter(|v| !v.is_null()).cloned()).unwrap_or(Value::from(0))
}

/// `masterLinesOf(rec)`: a Master's work's lines as its record signs them, or None.
pub fn master_lines_of(rec: &Value) -> Option<Value> {
    read_product_record(rec).and_then(|c| c.get("l").filter(|v| !v.is_null()).cloned())
}
