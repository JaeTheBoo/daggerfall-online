//! The shared test helper `f` reads a fixture value as JS `Number()` does.

mod common;

use serde_json::json;

#[test]
fn f_reads_as_js_number() {
    assert_eq!(common::f(&json!("0x10")), 16.0);
    assert!(common::f(&json!("inf")).is_nan());
    assert!(common::f(&json!("infinity")).is_nan());
    assert_eq!(common::f(&json!(" -Infinity ")), f64::NEG_INFINITY);
    assert_eq!(common::f(&json!("")), 0.0);
    assert_eq!(common::f(&json!([5])), 5.0);
    assert_eq!(common::f(&json!([["7"]])), 7.0);
    assert_eq!(common::f(&json!([])), 0.0);
    assert!(common::f(&json!([1, 2])).is_nan());
    assert!(common::f(&json!({})).is_nan());
}
