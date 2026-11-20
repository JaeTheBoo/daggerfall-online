//! A dragon's receipt as the client reads it (`src/net/dragon/dragonReceipt.js` readDragonReceipt): its claims,
//! signed or not, never a verdict on it. Minting is the relay's and verifying the account service's.

use serde_json::Value;

use super::law::DRAGON_PLACES;
use crate::raid::receipt::{id_ok, seed_ok, times_ok};
use crate::raid::util::{absent, receipt_claims, safe_int, with_signed};

pub const DRAGON_RECEIPT_V: &str = "z1";
pub const DRAGON_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const DRAGON_RECEIPT_MAX: usize = 512;
pub const DRAGON_EARNED: [&str; 2] = ["dealt", "stood"];
pub const DRAGON_RECEIPT_LV_MAX: f64 = 999.0;
/// `bossBody.js BODY_MEASURE_MAX`.
pub const BODY_MEASURE_MAX: f64 = 999_999.0;

/// `bossBody.js bodyMeasureValid`: six whole numbers, each 0..BODY_MEASURE_MAX, the fifth 0 or 1.
pub fn body_measure_valid(m: &Value) -> bool {
    let Some(m) = m.as_array().filter(|m| m.len() == 6) else { return false };
    let ok = m
        .iter()
        .all(|n| n.as_f64().is_some_and(|x| crate::js::is_safe_integer(x) && (0.0..=BODY_MEASURE_MAX).contains(&x)));
    ok && m[4].as_f64().is_some_and(|x| x <= 1.0)
}

/// `dragonReceiptValid`: everything a dragon receipt's claims must be.
pub fn dragon_receipt_valid(c: &Value) -> bool {
    if !c.is_object() || ["d", "h", "w", "y", "n", "k", "t", "o", "r"].iter().any(|k| !absent(c, k)) {
        return false;
    }
    if !safe_int(c, "q").is_some_and(|q| q >= 0.0) {
        return false;
    }
    if !absent(c, "p") && !safe_int(c, "p").is_some_and(|p| (0.0..DRAGON_PLACES).contains(&p)) {
        return false;
    }
    let b = c.get("b").and_then(Value::as_f64);
    if b != Some(0.0) && b != Some(1.0) {
        return false;
    }
    if !id_ok(c.get("s")) || !seed_ok(c) {
        return false;
    }
    if !c.get("x").and_then(Value::as_str).is_some_and(|x| DRAGON_EARNED.contains(&x)) {
        return false;
    }
    if !safe_int(c, "l").is_some_and(|l| (1.0..=DRAGON_RECEIPT_LV_MAX).contains(&l)) {
        return false;
    }
    if c.get("m").is_some_and(|m| !body_measure_valid(m)) {
        return false;
    }
    times_ok(c, DRAGON_RECEIPT_TTL_S)
}

/// `readDragonReceipt`: the claims with `signed`, or None.
pub fn read_dragon_receipt(r: &Value) -> Option<Value> {
    let (c, signed) = receipt_claims(r, DRAGON_RECEIPT_V, DRAGON_RECEIPT_MAX)?;
    dragon_receipt_valid(&c).then(|| with_signed(c, signed))
}
