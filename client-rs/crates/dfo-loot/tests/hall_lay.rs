//! The Elite hall laid whole against the JS: `egHallOf` for every hall of `hall-specs.json` (the ascent's laws) and of
//! `hall-lay.json` (the laws before, more of the ascent's, the Brink, whole circles), every field and every number; and the hero registry's copy.

mod common;

use common::{cases, f, same};
use dfo_loot::left::eg_hall::hall_of::{eg_circle_specs, eg_hall_of};
use dfo_loot::left::eg_hall::lay::EG_HERO_FRAGS_JSON;
use serde_json::Value;

/// The spec as `JSON.parse(JSON.stringify(spec))` reads it: -0 said as 0, a number past finite as null.
fn said(v: Value) -> Value {
    match v {
        Value::Number(n) if n.as_f64() == Some(0.0) => Value::from(0),
        Value::Array(a) => Value::Array(a.into_iter().map(said).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, said(v))).collect()),
        v => v,
    }
}

/// The first place two specs differ, as a path.
fn first_diff(a: &Value, b: &Value, at: &str) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                return Some(format!("{at}: length rust {} js {}", x.len(), y.len()));
            }
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| first_diff(p, q, &format!("{at}[{i}]")))
        }
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys()) {
                match (x.get(k), y.get(k)) {
                    (Some(p), Some(q)) => {
                        if let Some(d) = first_diff(p, q, &format!("{at}.{k}")) {
                            return Some(d);
                        }
                    }
                    (p, q) => return Some(format!("{at}.{k}: rust {p:?} js {q:?}")),
                }
            }
            None
        }
        _ => (!same(a, b)).then(|| format!("{at}: rust {a} js {b}")),
    }
}

fn halls(file: &str, name: Option<&str>, min: usize) {
    let all = cases(file);
    let mut bad = Vec::new();
    let mut n = 0;
    for c in all.iter().filter(|c| name.is_none_or(|k| c[0] == k)) {
        let a = c[1].as_array().unwrap();
        n += 1;
        let got = if c[0] == "circle" {
            let all = eg_circle_specs(f(&a[0]) as u32, f(&a[1]), f(&a[2]) as i32, f(&a[3]));
            said(Value::Array(all.into_iter().map(|q| q.unwrap_or(Value::Null)).collect()))
        } else {
            eg_hall_of(f(&a[0]) as u32, f(&a[1]), f(&a[2]) as i32, f(&a[3])).map_or(Value::Null, said)
        };
        if let Some(d) = first_diff(&got, &c[2], "spec") {
            bad.push(format!("{}: {}", c[1], d.chars().take(300).collect::<String>()));
        }
    }
    let shown: Vec<_> = bad.iter().take(25).cloned().collect();
    assert!(bad.is_empty(), "{file}: {} of {n} halls differ:\n{}", bad.len(), shown.join("\n"));
    assert!(n >= min, "{file} shrank: {n} halls");
}

#[test]
fn hero_registry_is_the_js() {
    let want = &cases("hall-lay.json").into_iter().find(|c| c[0] == "heroFrags").unwrap()[2];
    let have: Value = serde_json::from_str(EG_HERO_FRAGS_JSON).unwrap();
    assert!(same(&have, want), "data/eg_hero_frags.json differs from the fixture's dump: copy it again");
}

#[test]
fn halls_laid_match_js() {
    halls("hall-lay.json", Some("spec"), 180);
}

#[test]
fn circles_match_js() {
    halls("hall-lay.json", Some("circle"), 3);
}

#[test]
fn halls_match_js() {
    halls("hall-specs.json", None, 200);
}

/// One hall said to a file (`HALL=seed,h,geo,law HALL_OUT=path`), for reading a difference by hand.
#[test]
#[ignore]
fn say_one_hall() {
    let Ok(h) = std::env::var("HALL") else { return };
    let a: Vec<f64> = h.split(',').map(|s| s.parse().unwrap()).collect();
    let got = eg_hall_of(a[0] as u32, a[1], a[2] as i32, a[3]).map_or(Value::Null, said);
    std::fs::write(std::env::var("HALL_OUT").unwrap(), serde_json::to_string_pretty(&got).unwrap()).unwrap();
}
