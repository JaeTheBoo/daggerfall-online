//! `src/net/canon.js`: stable JSON (sorted keys), so two records that mean the same thing compare equal whatever
//! key order a client wrote.

use serde_json::Value;

use super::util::{js_num_str, json_quote, utf16_cmp};

/// src/net/canon.js `canon`: the value as JSON with every object's keys sorted (JS's sort: UTF-16 code units).
pub fn canon(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.as_f64().filter(|x| x.is_finite()).map_or("null".into(), js_num_str),
        Value::String(s) => json_quote(s),
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort_by(|a, b| utf16_cmp(a, b));
            let parts: Vec<String> = keys.iter().map(|k| format!("{}:{}", json_quote(k), canon(&m[*k]))).collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}
