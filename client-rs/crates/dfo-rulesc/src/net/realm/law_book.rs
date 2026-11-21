//! The law book (`src/net/realm/lawBook.js`), the page's half: the crimes the realm keeps, the seat a crime was seen at,
//! a trial, and the lawful read of the book (its regions' maps of bounties, pardons and wanted counts).

use serde_json::{json, Map, Value};

use super::kill_renown::REGIONS;
use crate::js::{js_key_order, number_to_string, string_to_number};
use crate::net::v::{is_safe, n, rec, undef};

/// `LAW_CRIMES` (src/systems/crimes.js numbers): Pickpocketing, Theft, Attempted Breaking and Entering, Breaking and
/// Entering, Assault, Murder.
pub const LAW_CRIMES: [f64; 6] = [12.0, 13.0, 1.0, 3.0, 4.0, 5.0];
/// `TRIED_CRIMES`: the law's crimes and Criminal Conspiracy.
pub const TRIED_CRIMES: [f64; 7] = [12.0, 13.0, 1.0, 3.0, 4.0, 5.0, 7.0];
/// `LAW_MAPS`: the book's region maps.
pub const LAW_MAPS: [&str; 4] = ["bn", "pd", "pn", "wr"];
const FINE_MOST: f64 = 12_000.0;
const DAYS_MOST: f64 = 900.0;
const REP_MOST: f64 = 1000.0;

fn count(v: Option<&Value>, most: f64) -> bool {
    is_safe(v) && n(v).is_some_and(|x| x >= 0.0 && x <= most)
}

fn region_key_ok(k: &str) -> bool {
    let x = string_to_number(k);
    number_to_string(x) == k && (0.0..REGIONS).contains(&x)
}

fn law_map_ok(v: Option<&Value>) -> bool {
    rec(v).is_some_and(|m| {
        m.iter().all(|(k, x)| {
            region_key_ok(k) && count(Some(x), crate::net::v::MAX_SAFE) && n(Some(x)).is_some_and(|x| x > 0.0)
        })
    })
}

/// `lawMapOf`: a lawful, non-empty region map, a copy.
pub fn law_map_of(v: Option<&Value>) -> Option<Value> {
    let m = rec(v).filter(|m| !m.is_empty() && law_map_ok(v))?;
    Some(Value::Object(js_key_order(m).into_iter().map(|k| (k.clone(), m[k].clone())).collect()))
}

/// `lawMapsOk`: every map the record holds lawful, and its wanted count whole.
pub fn law_maps_ok(a: Option<&Value>) -> bool {
    let g = |k: &str| a.and_then(|a| a.get(k));
    LAW_MAPS.iter().all(|k| undef(g(k)) || law_map_ok(g(k)))
        && (undef(g("wn")) || count(g("wn"), crate::net::v::MAX_SAFE))
}

/// `lawCrimeOk`.
pub fn law_crime_ok(v: Option<&Value>) -> bool {
    n(v).is_some_and(|c| LAW_CRIMES.contains(&c))
}

/// `lawSeatOk`: `town:` or `interior:`, `m` and up to ten digits, perhaps `.` and a short name.
pub fn law_seat_ok(v: Option<&Value>) -> bool {
    let Some(s) = v.and_then(Value::as_str) else { return false };
    let Some(rest) = s.strip_prefix("town:").or_else(|| s.strip_prefix("interior:")) else { return false };
    let Some(rest) = rest.strip_prefix('m') else { return false };
    let (digits, name) = rest.split_once('.').map_or((rest, None), |(d, x)| (d, Some(x)));
    let name_ok = name.is_none_or(|x| {
        (1..=40).contains(&x.len()) && x.bytes().all(|b| b.is_ascii_alphanumeric() || b"_~-".contains(&b))
    });
    (1..=10).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()) && name_ok
}

/// `lawTrialOf`: a lawful trial, a copy, or None.
pub fn law_trial_of(v: Option<&Value>) -> Option<Value> {
    let t = v.filter(|t| t.is_object() || t.is_array())?;
    let g = |k: &str| t.get(k);
    let ok = count(g("n"), crate::net::v::MAX_SAFE)
        && n(g("c")).is_some_and(|c| TRIED_CRIMES.contains(&c))
        && law_seat_ok(g("s"))
        && matches!(n(g("y")), Some(y) if y == 0.0 || y == 2.0)
        && count(g("f"), FINE_MOST)
        && count(g("d"), DAYS_MOST)
        && is_safe(g("fr"))
        && n(g("fr")).is_some_and(|x| x.abs() <= REP_MOST);
    ok.then(|| json!({ "n": t["n"], "c": t["c"], "s": t["s"], "y": t["y"], "f": t["f"], "d": t["d"], "fr": t["fr"] }))
}

/// `lawBookOf`: the lawful book, or None when it holds nothing.
pub fn law_book_of(v: Option<&Value>) -> Option<Value> {
    let b = rec(v)?;
    let mut out = Map::new();
    if law_crime_ok(b.get("c")) && law_seat_ok(b.get("s")) {
        out.insert("c".into(), b["c"].clone());
        out.insert("s".into(), b["s"].clone());
        if n(b.get("w")) == Some(1.0) {
            out.insert("w".into(), json!(1));
        }
    }
    if count(b.get("n"), crate::net::v::MAX_SAFE) && n(b.get("n")).is_some_and(|x| x > 0.0) {
        out.insert("n".into(), b["n"].clone());
    }
    if let Some(t) = law_trial_of(b.get("t")) {
        out.insert("t".into(), t);
    }
    for k in LAW_MAPS {
        if let Some(m) = law_map_of(b.get(k)) {
            out.insert(k.into(), m);
        }
    }
    if count(b.get("dm"), crate::net::v::MAX_SAFE) {
        out.insert("dm".into(), b["dm"].clone());
    }
    (!out.is_empty()).then_some(Value::Object(out))
}
