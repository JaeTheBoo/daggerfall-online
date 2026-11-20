//! The few JS behaviours the sessions lean on: `JSON.stringify`'s text, `x | 0`, a number read the way `Number(v)`
//! reads one, and `wrapAngle` (src/world/mat4.js).

use dfo_wire::relay::law::core::js_number_string;
use serde_json::Value;

/// `JSON.stringify(v)`: numbers as JS writes them (`1`, never `1.0`; `1e+21`), keys in their order.
pub fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                out.push_str(&n.to_string());
            } else {
                let f = n.as_f64().unwrap_or(0.0);
                out.push_str(&if f.is_finite() { js_number_string(f) } else { "null".into() });
            }
        }
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap_or_default()),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap_or_default());
                out.push(':');
                write(x, out);
            }
            out.push('}');
        }
    }
}

/// A JSON number for `f`, written as JS writes it (an integral value as an integer).
pub fn num(f: f64) -> Value {
    dfo_wire::relay::law::num(f)
}

/// `Number(v)` for the JSON a frame carries: absent and `undefined` are NaN, `null` is 0.
pub fn number(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Some(_) => f64::NAN,
    }
}

/// `v | 0`: ToInt32.
pub fn int32(v: Option<&Value>) -> i32 {
    let f = number(v);
    if !f.is_finite() {
        return 0;
    }
    let m = f.trunc().rem_euclid(4_294_967_296.0);
    (if m >= 2_147_483_648.0 { m - 4_294_967_296.0 } else { m }) as i32
}

/// src/world/mat4.js `wrapAngle`: into (-PI, PI].
pub fn wrap_angle(a: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let mut r = a % two_pi;
    if r > std::f64::consts::PI {
        r -= two_pi;
    }
    if r <= -std::f64::consts::PI {
        r += two_pi;
    }
    r
}

/// `Number.isInteger(v)`.
pub fn is_integer(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Number(n)) if n.as_f64().is_some_and(|f| f.is_finite() && f.fract() == 0.0))
}

/// `Number.isSafeInteger(v)`.
pub fn is_safe_integer(v: Option<&Value>) -> bool {
    is_integer(v) && number(v).abs() <= 9_007_199_254_740_991.0
}

/// `Number.isFinite(v)`.
pub fn is_finite(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Number(n)) if n.as_f64().is_some_and(f64::is_finite))
}

/// `Math.min(a, b)`: NaN wins, where `f64::min` drops it.
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

/// `Math.max(a, b)`: NaN wins, where `f64::max` drops it.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stringify_writes_numbers_as_js() {
        assert_eq!(
            stringify(&json!({"a": 1.0, "b": 1.5, "c": [true, null, "x\n"]})),
            r#"{"a":1,"b":1.5,"c":[true,null,"x\n"]}"#
        );
        assert_eq!(stringify(&json!(1e21)), "1e+21");
    }

    #[test]
    fn int32_wraps() {
        assert_eq!(int32(Some(&json!(4_294_967_297.0))), 1);
        assert_eq!(int32(Some(&json!(-1.7))), -1);
        assert_eq!(int32(None), 0);
    }
}

/// JS truthiness of a JSON value.
pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
