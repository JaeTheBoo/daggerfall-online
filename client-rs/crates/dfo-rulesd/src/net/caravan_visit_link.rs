//! A caravan's visit link (src/net/caravanVisitLink.js): its two pure reads, whether a cell's record still stands the
//! caravan where the visitor's link was made (`caravanStands`) and the record a cell's park word stands its team on
//! (`caravanRecordOf`). The link itself (the session, its retries and callbacks) is the host's glue.

use dfo_trades::horse::wire::{valid_hcc_record, HCC_WIRE_DEPLOYED};
use serde_json::Value;

/// `CARAVAN_STANDS_NATIVES` (dfo-sysa caravan_room): how far the wagon may stand from where the visit began.
const STANDS: f64 = dfo_sysa::caravan_room::CARAVAN_STANDS_NATIVES;

/// `caravanStands(raw, at)`: the record's wagon is a deployed caravan within the stand of `at` (x and z).
pub fn caravan_stands(raw: &Value, at: Option<&[f64]>) -> bool {
    let Some(rec) = (!raw.is_null()).then(|| valid_hcc_record(raw)).flatten() else { return false };
    let Some(w) = rec.get("w").filter(|w| dfo_rulesc::js::truthy(Some(w))) else { return false };
    let Some(at) = at else { return false };
    let p = |i: usize| w["position"].get(i).and_then(Value::as_f64).unwrap_or(f64::NAN);
    let a = |i: usize| at.get(i).copied().unwrap_or(f64::NAN);
    w["kind"].as_f64() == Some(HCC_WIRE_DEPLOYED)
        && w["model"] == "caravan"
        && (p(0) - a(0)).abs() <= STANDS
        && (p(2) - a(2)).abs() <= STANDS
}

/// `caravanRecordOf(e)`: the park word's record, moved to where the town watch threw it when it did (`y`).
pub fn caravan_record_of(e: &Value) -> Value {
    let r = e.get("r").filter(|r| !r.is_null());
    match r {
        Some(r) if e.get("y").and_then(Value::as_f64).is_some_and(f64::is_finite) => {
            dfo_trades::wagon::warden::thrown_record(r)
        }
        Some(r) => r.clone(),
        None => Value::Null,
    }
}
