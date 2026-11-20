//! The core family of the wire's laws, ported from the JS one function at a time (see law/mod.rs).

use serde_json::Value;

/// `validPose` (not ported yet: refuses everything).
pub fn valid_pose(_v: &Value) -> Value {
    Value::Null
}

/// `validLook` (not ported yet: refuses everything).
pub fn valid_look(_v: &Value) -> Value {
    Value::Null
}

/// `sanitizeName` (not ported yet: refuses everything).
pub fn sanitize_name(_v: &Value) -> Value {
    Value::Null
}

/// `sanitizeChat` (not ported yet: refuses everything).
pub fn sanitize_chat(_v: &Value) -> Value {
    Value::Null
}

/// `visibleText` (not ported yet: refuses everything).
pub fn visible_text(_v: &Value) -> Value {
    Value::Null
}

/// `nameAllowed` (not ported yet: refuses everything).
pub fn name_allowed(_v: &Value) -> Value {
    Value::Null
}

/// `maskText` (not ported yet: refuses everything).
pub fn mask_text(_v: &Value) -> Value {
    Value::Null
}

/// `textCaught` (not ported yet: refuses everything).
pub fn text_caught(_v: &Value) -> Value {
    Value::Null
}
