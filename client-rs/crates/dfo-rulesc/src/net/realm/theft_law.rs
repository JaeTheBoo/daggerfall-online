//! A theft the server judges where it counts every skill (`src/net/realm/theftLaw.js`): the page names the pieces of a
//! counter's basket (`shop`) or a stranger's cupboard (`house`) it took, the stock rolls the theft, and the page acts
//! out the answer.

use serde_json::{json, Value};

use crate::net::realm::stock_ask::{stock_ask_ok, STOCK_ASKS_MAX};
use crate::net::v::{arr, is_safe, rec, s};

/// `theftKindOk`.
pub fn theft_kind_ok(k: Option<&Value>) -> bool {
    matches!(s(k), Some("shop" | "house"))
}

fn at_ok(kind: &str, at: &str) -> bool {
    match kind {
        "shop" => at.starts_with("shelf:") || at.starts_with("guild:"),
        _ => at.starts_with("house:"),
    }
}

/// `theftFrameOk`: whether `m` is a theft the home can ask judged.
pub fn theft_frame_ok(m: Option<&Value>) -> bool {
    let Some(f) = rec(m) else { return false };
    let Some(kind) = s(f.get("k")).filter(|_| theft_kind_ok(f.get("k"))) else { return false };
    let Some(ps) = arr(f.get("ps")) else { return false };
    !ps.is_empty()
        && ps.len() <= STOCK_ASKS_MAX
        && ps.iter().all(|a| {
            stock_ask_ok(Some(a))
                && a.get("pay").is_none()
                && match a.get("at") {
                    None => true,
                    // JS RegExp.test reads a non-string through String(): only a string can start with a kind
                    Some(Value::String(at)) => at_ok(kind, at),
                    Some(_) => false,
                }
        })
}

/// `theftListOk`: whether `name` is a list a theft of kind `k` takes from (`shelf|seat|...`).
pub fn theft_list_ok(k: &str, name: &str) -> bool {
    at_ok(k, &name.replacen('|', ":", 1))
}

/// `readTheftAnswer`: whether the stock saw the character caught; null when it is no answer.
pub fn read_theft_answer(f: Option<&Value>) -> Value {
    let Some(m) = rec(f) else { return Value::Null };
    if s(m.get("t")) != Some("stole") || !is_safe(m.get("q")) {
        return Value::Null;
    }
    let q = m.get("q").cloned().unwrap_or(Value::Null);
    if m.get("ok") == Some(&Value::Bool(true)) {
        if let Some(c) = m.get("caught").and_then(Value::as_bool) {
            return json!({ "q": q, "ok": true, "caught": c });
        }
    }
    let why = s(m.get("why")).unwrap_or("refused");
    json!({ "q": q, "ok": false, "why": why })
}
