//! A town's receipt as the client reads it (`src/net/raid/raidReceipt.js` readRaidReceipt): its claims, signed or not,
//! never a verdict on it. Minting is the relay's and verifying the account service's.

use serde_json::Value;

use super::law::{raid_key_ok, RAID_TYPES};
use super::util::{absent, receipt_claims, safe_int, with_signed};

pub const RAID_RECEIPT_V: &str = "w1";
pub const RAID_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const RAID_RECEIPT_MAX: usize = 512;

/// `src/net/identityToken.js ID_RE`: an account's id, 4 to 40 of `[A-Za-z0-9_-]`.
pub fn id_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| {
        (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

/// `c.c`: a seed, a whole 32-bit number.
pub fn seed_ok(c: &Value) -> bool {
    safe_int(c, "c").is_some_and(|x| (0.0..=4_294_967_295.0).contains(&x))
}

/// `c.i` and `c.e`: issued and expiring, the expiry after the issue and at most `ttl` past it.
pub fn times_ok(c: &Value, ttl: f64) -> bool {
    match (safe_int(c, "i"), safe_int(c, "e")) {
        (Some(i), Some(e)) => e > i && e - i <= ttl,
        _ => false,
    }
}

/// `raidReceiptValid`: everything a raid receipt's claims must be.
pub fn raid_receipt_valid(c: &Value) -> bool {
    if !c.is_object() {
        return false;
    }
    if ["n", "k", "t", "o", "d", "b"].iter().any(|k| !absent(c, k)) {
        return false;
    }
    if !c.get("w").and_then(Value::as_str).is_some_and(raid_key_ok) || !id_ok(c.get("s")) || !seed_ok(c) {
        return false;
    }
    let y = c.get("y").and_then(Value::as_f64);
    if !y.is_some_and(|y| crate::js::is_integer(y) && (0.0..RAID_TYPES).contains(&y))
        || !times_ok(c, RAID_RECEIPT_TTL_S)
    {
        return false;
    }
    absent(c, "v") || c.get("v").and_then(Value::as_f64) == Some(1.0)
}

/// `readRaidReceipt`: the claims with `signed`, or None.
pub fn read_raid_receipt(r: &Value) -> Option<Value> {
    let (c, signed) = receipt_claims(r, RAID_RECEIPT_V, RAID_RECEIPT_MAX)?;
    raid_receipt_valid(&c).then(|| with_signed(c, signed))
}
