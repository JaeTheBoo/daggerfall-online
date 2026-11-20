//! The travellers' marks against the JS: conformance/fixtures/sysb/sw_trav.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::traveller_marks::{self as tm, Due, Sent, TravellerBook};

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|v| !v.is_null())
}

fn book(steps: &[Value]) -> Value {
    let mut b = TravellerBook::default();
    let mut out = Vec::new();
    for s in steps {
        match s[0].as_str().unwrap() {
            "put" => b.put(&s[1], f(&s[2])),
            "live" => out.push(json!(b.live(f(&s[1])))),
            "reset" => b.reset(s[1].as_array().unwrap(), f(&s[2])),
            "drop" => b.drop_id(&s[1]),
            _ => b.clear(),
        }
        out.push(json!(b.size()));
    }
    Value::Array(out)
}

#[test]
fn sw_trav_matches_js() {
    check("sw_trav.json", 1800, |name, a| match name {
        "travellerMarkOf" => {
            let m = tm::traveller_mark_of(
                f(&a[0]),
                f(&a[1]),
                f(&a[2]),
                a[3].as_str().unwrap_or(""),
                a[4] == Value::Bool(true),
            );
            let (x, z) = tm::traveller_world_of(&m);
            let mj = json!({ "px": num(m.px), "py": num(m.py), "fx": num(m.fx), "fy": num(m.fy), "h": num(m.h), "m": m.m, "tv": m.tv });
            json!([mj, { "x": num(x), "z": num(z) }, tm::is_ship_mark(&m.to_json())])
        }
        "travelModeIndex" => json!(tm::travel_mode_index(a[0].as_str().unwrap_or(""))),
        "yawOfHeading" => num(tm::yaw_of_heading(f(&a[0]))),
        "chaseWordKey" => json!(tm::chase_word_key(opt(&a[0]), opt(&a[1]))),
        "travellerDue" => {
            let st = Sent { last: opt(&a[0]).cloned(), at: f(&a[1]) };
            let chasing = a[6].as_bool();
            match tm::traveller_due(
                &st,
                f(&a[2]),
                opt(&a[3]),
                a[4] == Value::Bool(true),
                a[5] == Value::Bool(true),
                chasing,
            ) {
                Some(Due::Send) => json!("send"),
                Some(Due::Clear) => json!("clear"),
                None => Value::Null,
            }
        }
        "travellerBook" => book(a[0].as_array().unwrap()),
        _ => panic!("unknown case {name}"),
    });
}
