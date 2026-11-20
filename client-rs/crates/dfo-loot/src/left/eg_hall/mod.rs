//! The Elite hall generator and the hall law around it (`src/net/eliteGates`): the route (`src/net/eliteGates/egRoute.js`), the route's
//! proofs (`src/net/eliteGates/egRouteProof.js`), the span solver and its bridges (`src/net/eliteGates/egSpanLaw.js`), the fair trail's support readers
//! (`src/net/eliteGates/egFair.js`) and the Molten Rim (`src/net/eliteGates/egLaw.js`).
//!
//! A hall spec is the JSON the JS lays (metres, the hall's own frame); every reader here takes it as a
//! `serde_json::Value` and reads it as the JS does, a missing number as JS `undefined` would read.

// The JS's own comparisons read NaN as false (`!(a < b)`), its min and max propagate it: kept as written.
#![allow(
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_clamp,
    clippy::manual_range_contains,
    clippy::too_many_arguments
)]

pub mod ascent;
pub mod fair;
pub mod frag;
pub mod hall_of;
pub mod lay;
pub mod rim;
pub mod room;
pub mod route;
pub mod route_proof;
pub mod span;
pub mod span_gen;

use serde_json::Value;

/// A number field, or `None` when it is missing or not a number.
pub(crate) fn num(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// A number field, or `d` when it is missing (`v.k ?? d`).
pub(crate) fn or(v: &Value, k: &str, d: f64) -> f64 {
    num(v, k).unwrap_or(d)
}

/// A number field as JS arithmetic reads it: NaN when missing.
pub(crate) fn nan(v: &Value, k: &str) -> f64 {
    num(v, k).unwrap_or(f64::NAN)
}

/// A string field, or "".
pub(crate) fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// An array field, or an empty slice.
pub(crate) fn list<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// The spec's law (`spec.law ?? spec.v ?? 0`).
pub(crate) fn law_of(spec: &Value) -> f64 {
    num(spec, "law").or_else(|| num(spec, "v")).unwrap_or(0.0)
}
