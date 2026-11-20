//! The JavaScript value rules the family law reads its records by. A family is a JSON record (`serde_json::Value`),
//! read field by field as the JS reads it: `undefined` is an absent field (`None`), and every coercion (`Number(v)`,
//! `v | 0`, `String(v)`, truthiness) is the JS one.

use serde_json::Map;
pub use serde_json::Value;

pub use dfo_items::js::{strict_eq, to_number, truthy, value_to_string};

/// An object's map.
pub type Obj = Map<String, Value>;

/// `v?.[k]`: a field of an object (an array's fields are its indices, not read here).
pub fn g<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v?.as_object()?.get(k)
}

/// `Number(v)`.
pub fn n(v: Option<&Value>) -> f64 {
    to_number(v)
}

/// `Number(v) || 0`.
pub fn n0(v: Option<&Value>) -> f64 {
    let x = to_number(v);
    if x.is_nan() || x == 0.0 {
        0.0
    } else {
        x
    }
}

/// `v | 0`.
pub fn i(v: Option<&Value>) -> i32 {
    crate::js::to_int32(to_number(v))
}

/// `v >>> 0`.
pub fn u(v: Option<&Value>) -> u32 {
    crate::js::to_uint32(to_number(v))
}

/// A number as JSON writes it (a whole one whole; a non-finite one `null`).
pub fn num(x: f64) -> Value {
    crate::js::num(x)
}

/// `Number.isInteger(v)`.
pub fn is_int(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(|x| x.is_finite() && x.trunc() == x)
}

/// `Number.isFinite(v)`.
pub fn is_fin(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64).is_some_and(f64::is_finite)
}

/// `Number.isSafeInteger(v)`.
pub fn is_safe(v: Option<&Value>) -> bool {
    crate::js::safe_int(v).is_some()
}

/// `v == null`.
pub fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `!!v && typeof v === 'object'` (an array counts).
pub fn objlike(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_)) | Some(Value::Array(_)))
}

/// `!!v && typeof v === 'object' && !Array.isArray(v)`.
pub fn is_obj(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Object(_)))
}

/// `String(v ?? '')`.
pub fn s(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(x) => value_to_string(x),
    }
}

/// `String(v)` (`undefined` as JS writes it).
pub fn s_raw(v: Option<&Value>) -> String {
    dfo_items::js::template_string(v)
}

/// JS `String.prototype.trim`.
pub fn trim(x: &str) -> &str {
    dfo_items::js::trim(x)
}

/// `typeof v === 'string'`.
pub fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// `Math.max(a, b)`: NaN wins, and +0 over -0 (`f64::max`, and so `dfo_items::js::max`, may answer either zero).
pub fn max(a: f64, b: f64) -> f64 {
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { b } else { a };
    }
    dfo_items::js::max(a, b)
}

/// `Math.min(a, b)`: NaN wins, and -0 under +0.
pub fn min(a: f64, b: f64) -> f64 {
    if a == 0.0 && b == 0.0 {
        return if a.is_sign_negative() { a } else { b };
    }
    dfo_items::js::min(a, b)
}

/// `Math.max(lo, Math.min(hi, v))`.
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    max(lo, min(hi, v))
}

/// `Math.round`.
pub fn round(x: f64) -> f64 {
    crate::js::round(x)
}

/// `p.kind ?? 'member'`.
pub fn kind(p: &Value) -> String {
    match g(Some(p), "kind") {
        None | Some(Value::Null) => "member".into(),
        Some(Value::String(s)) => s.clone(),
        // the JS compares with `===`: a kind that is not a string never equals one
        // shortcut: two equal non-string kinds compare equal here (the JS's arrays and objects never do);
        // only a corrupt save holds one.
        Some(x) => format!("\u{0}{x}"),
    }
}

/// The field `k` of an object, set (an object only; anything else is left as it is).
pub fn set(v: &mut Value, k: &str, x: Value) {
    if let Some(m) = v.as_object_mut() {
        m.insert(k.into(), x);
    }
}

/// `delete v[k]`.
pub fn del(v: &mut Value, k: &str) {
    if let Some(m) = v.as_object_mut() {
        m.shift_remove(k);
    }
}

/// `v[k] ??= {}` / `[]`: the field, minted as `init` when nullish.
pub fn ensure<'a>(v: &'a mut Value, k: &str, init: Value) -> &'a mut Value {
    if !v.is_object() {
        *v = Value::Object(Obj::new());
    }
    let m = v.as_object_mut().expect("object");
    if nullish(m.get(k)) {
        m.insert(k.into(), init);
    }
    m.get_mut(k).expect("field")
}

/// An array field read as JS `Array.isArray(v) ? v : []`.
pub fn arr(v: Option<&Value>) -> &[Value] {
    match v {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

/// `v ?? []` read as an iterable list (a non-array reads as none here: the JS would throw).
pub fn list<'a>(v: Option<&'a Value>, k: &str) -> &'a [Value] {
    arr(g(v, k))
}

/// The keys of every object reordered as a JS object holds them (array indices ascending first), deep - what the
/// JS's `JSON.stringify` of the same record writes.
pub fn js_order(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(js_order),
        Value::Object(m) => {
            let keys: Vec<String> = dfo_items::js::js_key_order(m).into_iter().cloned().collect();
            let mut out = Obj::new();
            for k in keys {
                if let Some(mut x) = m.shift_remove(&k) {
                    js_order(&mut x);
                    out.insert(k, x);
                }
            }
            *m = out;
        }
        _ => {}
    }
}

/// `JSON.parse(JSON.stringify(v))` for a record read off JSON: the same value (a copy).
pub fn copy(v: &Value) -> Value {
    v.clone()
}

/// JS string `<` (UTF-16 code units).
pub fn str_lt(a: &str, b: &str) -> bool {
    crate::js::js_str_lt(a, b)
}

/// `String.prototype.slice(0, n)` in UTF-16 units.
pub fn slice_units(x: &str, n: usize) -> String {
    dfo_items::js::slice_units(x, n)
}

/// JS `length` of a string.
pub fn len(x: &str) -> usize {
    crate::js::js_len(x)
}

/// An integer written as JS writes a number (`String(3)` is `3`).
pub fn num_str(x: f64) -> String {
    dfo_items::js::number_to_string(x)
}

/// A whole number as `Intl.NumberFormat('en')` writes it (the text manager's `{x, number}`): grouped by thousands.
pub fn grouped(x: f64) -> String {
    if !x.is_finite() || x.trunc() != x {
        return num_str(x);
    }
    let raw = format!("{}", x.abs() as u64);
    let mut out = String::new();
    for (k, c) in raw.chars().enumerate() {
        if k > 0 && (raw.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if x < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `t(key, fallback, params)` as the English text answers it: the fallback with `{name}` and `{name, number}` filled.
pub fn t(fallback: &str, params: &[(&str, Value)]) -> String {
    let mut out = fallback.to_string();
    for (k, v) in params {
        let plain = s(Some(v));
        let numbered = match v {
            Value::Number(x) => grouped(x.as_f64().unwrap_or(f64::NAN)),
            _ => plain.clone(),
        };
        out = out.replace(&format!("{{{k}, number}}"), &numbered).replace(&format!("{{{k}}}"), &plain);
    }
    out
}

/// The index of the person `id` (strict `===`) in a family's `people`.
pub fn person_ix(family: &Value, id: Option<&Value>) -> Option<usize> {
    list(Some(family), "people").iter().position(|p| strict_eq(g(Some(p), "id"), id))
}

/// `family.people[i]`.
pub fn person_mut(family: &mut Value, ix: usize) -> &mut Value {
    &mut family["people"][ix]
}

/// The JS `Set` / `includes` test of a number list: does `list` hold `x` (`===`)?
pub fn has(list: &[Value], x: Option<&Value>) -> bool {
    list.iter().any(|v| strict_eq(Some(v), x))
}

/// `new Map(list.map((p) => [p?.id, p])).get(id)`: the LAST person of that id (a later one replaces an earlier).
pub fn last_ix(people: &[Value], id: Option<&Value>) -> Option<usize> {
    people.iter().rposition(|p| strict_eq(g(Some(p), "id"), id))
}
