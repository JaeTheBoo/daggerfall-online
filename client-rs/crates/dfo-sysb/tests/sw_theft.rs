//! Theft and the stolen mark against the JS: conformance/fixtures/sysb/sw_theft.json.

mod common;

use std::collections::HashSet;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::theft::{self as th, TheftRoll};

fn ids(v: &Value) -> Vec<u64> {
    v.as_array().unwrap().iter().map(|x| f(x) as u64).collect()
}

fn roll(r: &TheftRoll, key: &str) -> Value {
    let mut o = json!({ "weightAndNumItems": num(r.load), "chance": num(r.chance) });
    o[key] = json!(r.seen);
    o
}

fn keeping(steps: &[Value]) -> Value {
    let mut k: HashSet<u64> = HashSet::from([0]);
    let mut out = Vec::new();
    for s in steps {
        let a = |i: usize| f(&s[i]) as u64;
        out.push(json!(match s[0].as_str().unwrap() {
            "take" => th::taken_from_keeping(Some(&mut k), a(1), a(2)),
            "ret" => th::returned_to_keeping(Some(&k), a(1)),
            _ => th::landed_in_keeping(Some(&mut k), a(1), a(2), a(3)),
        }));
        let mut held: Vec<u64> = k.iter().copied().collect();
        held.sort_unstable();
        out.push(json!(held));
    }
    json!([
        out,
        th::taken_from_keeping(None, 0, 1),
        th::returned_to_keeping(None, 0),
        th::landed_in_keeping(None, 0, 0, 0)
    ])
}

#[test]
fn sw_theft_matches_js() {
    check("sw_theft.json", 460, |name, a| match name {
        "theftBasket" => {
            let (b, af) = (ids(&a[0]), ids(&a[1]));
            json!([th::theft_basket(&b, &af), th::shop_shelf_theft(&b, &af)])
        }
        "theft" => {
            let (w, n, pp, q, r) = (f(&a[0]), f(&a[1]) as usize, f(&a[2]), f(&a[3]), f(&a[4]));
            let p = th::private_property_theft(w, n, pp, q, r).map(|r| {
                let mut o = roll(&r, "detected");
                o["tally"] = json!(true);
                o
            });
            json!([num(th::shoplifting_load(w, n)), p, roll(&th::shoplift_attempt(w, n, pp, q, r), "caught")])
        }
        "marks" => {
            let l = a[0].as_array().unwrap();
            let mut m = l.clone();
            th::mark_stolen(&mut m);
            let cl: Vec<Value> = l
                .iter()
                .map(|it| {
                    let mut it = it.clone();
                    th::clear_stolen(&mut it);
                    it
                })
                .collect();
            let st: Vec<bool> = l.iter().map(|it| it.get(th::STOLEN_MARK) == Some(&Value::Bool(true))).collect();
            json!([m, cl, st])
        }
        "keeping" => keeping(a[0].as_array().unwrap()),
        "piecesOf" => num(th::pieces_of(a[0].as_array().unwrap())),
        "confiscatedText" => json!(th::confiscated_text(f(&a[0]))),
        "lines" => json!([th::STOLEN_LINE, th::STOLEN_TAG]),
        _ => panic!("unknown case {name}"),
    });
}
