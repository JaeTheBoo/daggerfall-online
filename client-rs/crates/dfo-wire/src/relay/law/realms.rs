//! The realms family of the wire's laws, ported from the JS one function at a time (see law/mod.rs).

use serde_json::Value;

/// `validDelveIn` (not ported yet: refuses everything).
pub fn valid_delve_in(_v: &Value) -> Value {
    Value::Null
}

/// `validDelveOut` (not ported yet: refuses everything).
pub fn valid_delve_out(_v: &Value) -> Value {
    Value::Null
}

/// `validKetchIn` (not ported yet: refuses everything).
pub fn valid_ketch_in(_v: &Value) -> Value {
    Value::Null
}

/// `validKetchOut` (not ported yet: refuses everything).
pub fn valid_ketch_out(_v: &Value) -> Value {
    Value::Null
}

/// `validEgIn` (not ported yet: refuses everything).
pub fn valid_eg_in(_v: &Value) -> Value {
    Value::Null
}

/// `validEgOut` (not ported yet: refuses everything).
pub fn valid_eg_out(_v: &Value) -> Value {
    Value::Null
}

/// `validSdIn` (not ported yet: refuses everything).
pub fn valid_sd_in(_v: &Value) -> Value {
    Value::Null
}

/// `validSdOut` (not ported yet: refuses everything).
pub fn valid_sd_out(_v: &Value) -> Value {
    Value::Null
}
