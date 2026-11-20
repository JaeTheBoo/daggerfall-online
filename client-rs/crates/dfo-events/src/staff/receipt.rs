//! A staff event's receipt as the client reads it (`src/net/staffEvent/staffEventReceipt.js` readStaffReceipt): its
//! claims, signed or not, never a verdict on it. Minting is the relay's and verifying a service's.

use serde_json::Value;

use super::law::{staff_event_id_ok, STAFF_EVENT_BOARD_MAX, STAFF_RECEIPT_WIRE_MAX};
use crate::raid::receipt::{id_ok, seed_ok, times_ok};
use crate::raid::util::{absent, receipt_claims, with_signed};

pub const STAFF_RECEIPT_V: &str = "e1";
pub const STAFF_RECEIPT_TTL_S: f64 = 7.0 * 24.0 * 3600.0;
pub const STAFF_RECEIPT_MAX: usize = STAFF_RECEIPT_WIRE_MAX;

/// `staffReceiptValid`: everything an event receipt's claims must be.
pub fn staff_receipt_valid(c: &Value) -> bool {
    if !c.is_object() || ["n", "k", "t", "o", "d", "b", "w", "y"].iter().any(|k| !absent(c, k)) {
        return false;
    }
    if !c.get("v").and_then(Value::as_str).is_some_and(staff_event_id_ok) || !id_ok(c.get("s")) || !seed_ok(c) {
        return false;
    }
    let r = c.get("r").and_then(Value::as_f64);
    r.is_some_and(|r| crate::js::is_integer(r) && (0.0..=STAFF_EVENT_BOARD_MAX).contains(&r))
        && times_ok(c, STAFF_RECEIPT_TTL_S)
}

/// `readStaffReceipt`: the claims with `signed`, or None.
pub fn read_staff_receipt(r: &Value) -> Option<Value> {
    let (c, signed) = receipt_claims(r, STAFF_RECEIPT_V, STAFF_RECEIPT_MAX)?;
    staff_receipt_valid(&c).then(|| with_signed(c, signed))
}
