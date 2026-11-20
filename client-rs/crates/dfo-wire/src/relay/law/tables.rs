//! The tables family of the wire's laws, ported from the JS one function at a time (see law/mod.rs).

use serde_json::Value;

/// `validHoldemIn` (not ported yet: refuses everything).
pub fn valid_holdem_in(_v: &Value) -> Value {
    Value::Null
}

/// `validHoldemOut` (not ported yet: refuses everything).
pub fn valid_holdem_out(_v: &Value) -> Value {
    Value::Null
}

/// `validIliacIn` (not ported yet: refuses everything).
pub fn valid_iliac_in(_v: &Value) -> Value {
    Value::Null
}

/// `validIliacOut` (not ported yet: refuses everything).
pub fn valid_iliac_out(_v: &Value) -> Value {
    Value::Null
}

/// `validGambitIn` (not ported yet: refuses everything).
pub fn valid_gambit_in(_v: &Value) -> Value {
    Value::Null
}

/// `validGambitOut` (not ported yet: refuses everything).
pub fn valid_gambit_out(_v: &Value) -> Value {
    Value::Null
}

/// `validArenaIn` (not ported yet: refuses everything).
pub fn valid_arena_in(_v: &Value) -> Value {
    Value::Null
}

/// `readArenaOut` (not ported yet: refuses everything).
pub fn read_arena_out(_v: &Value) -> Value {
    Value::Null
}
