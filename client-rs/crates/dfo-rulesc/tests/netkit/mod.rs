//! What the net tests share: an argument as the JS saw it ("#undef" is undefined), and numbers and flags read off
//! the case.
#![allow(dead_code)]

use serde_json::Value;

/// Argument `i`: None where the JS passed undefined.
pub fn a(args: &[Value], i: usize) -> Option<&Value> {
    args.get(i).filter(|v| v.as_str() != Some("#undef"))
}

/// Argument `i` as a number.
pub fn f(args: &[Value], i: usize) -> f64 {
    super::common::f(args.get(i).unwrap_or(&Value::Null))
}

/// Argument `i` as a string.
pub fn st(args: &[Value], i: usize) -> &str {
    args.get(i).and_then(Value::as_str).unwrap_or("")
}

/// Argument `i` as a flag.
pub fn b(args: &[Value], i: usize) -> bool {
    args.get(i).and_then(Value::as_bool).unwrap_or(false)
}

/// Argument `i` as an owned value (null for undefined).
pub fn o(args: &[Value], i: usize) -> Value {
    a(args, i).cloned().unwrap_or(Value::Null)
}
