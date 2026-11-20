//! The Ketch's receipt as the page reads it, ported from `src/net/ketch/ketchReceipt.js` (`ketchReceiptValid`,
//! `readKetchReceipt`). Minting and verifying are the relay's and the account service's.

use serde_json::{Map, Value};

use super::kit::{body_measure_valid, hex_of, id_ok, receipt_claims, safe_int, signed_claims};

pub const KT_RECEIPT_V: &str = "y1";
/// A week, in seconds.
pub const KT_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const KT_RECEIPT_MAX: usize = 560;
pub const KT_EARNED: [&str; 2] = ["dealt", "stood"];
pub const KT_RECEIPT_BOSS: &str = "warden";
pub const KT_RECEIPT_VOYAGE_MAX: f64 = 4_294_967_295.0;
pub const KT_RECEIPT_LV_MAX: f64 = 999.0;

/// `[i, e]` a receipt carries: issued and expiring, epoch seconds, `e` after `i` by at most `ttl`.
pub fn times_ok(c: &Map<String, Value>, ttl: f64) -> bool {
    match (safe_int(c.get("i")), safe_int(c.get("e"))) {
        (Some(i), Some(e)) => e > i && e - i <= ttl,
        _ => false,
    }
}

/// Is `v` a string one of `list`?
pub fn str_in(v: Option<&Value>, list: &[&str]) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| list.contains(&s))
}

/// Everything a well-formed Ketch receipt's claims must be.
pub fn ketch_receipt_valid(c: &Map<String, Value>) -> bool {
    if ["n", "k", "t", "w", "y", "r", "h", "p"].iter().any(|k| c.contains_key(*k)) {
        return false;
    }
    let in_range = |k: &str, lo: f64, hi: f64| safe_int(c.get(k)).is_some_and(|x| x >= lo && x <= hi);
    in_range("d", 0.0, KT_RECEIPT_VOYAGE_MAX)
        && c.get("b").and_then(Value::as_str) == Some(KT_RECEIPT_BOSS)
        && c.get("o").and_then(Value::as_str).is_some_and(|o| hex_of(o, 16))
        && c.get("s").and_then(Value::as_str).is_some_and(id_ok)
        && in_range("c", 0.0, 4_294_967_295.0)
        && str_in(c.get("x"), &KT_EARNED)
        && in_range("l", 1.0, KT_RECEIPT_LV_MAX)
        && c.get("m").is_none_or(body_measure_valid)
        && times_ok(c, KT_RECEIPT_TTL_S)
}

/// The claims of a receipt the page's socket was handed, signed or not (never a verdict), or None.
pub fn read_ketch_receipt(r: &Value) -> Option<Value> {
    let (c, signed) = receipt_claims(r.as_str()?, KT_RECEIPT_V, KT_RECEIPT_MAX)?;
    ketch_receipt_valid(&c).then(|| signed_claims(c, signed))
}
