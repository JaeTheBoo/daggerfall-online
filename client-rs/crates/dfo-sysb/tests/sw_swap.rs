//! Changing a class skill against the JS: conformance/fixtures/sysb/sw_swap.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sheet::character::{Career, Character};
use dfo_sheet::jsval::JsNum;
use dfo_sysb::sw::skill_swap as sw;

fn sheet(v: &Value) -> Character {
    serde_json::from_value(v.clone()).expect("a sheet")
}

fn ids(l: &[JsNum]) -> Value {
    Value::Array(l.iter().map(|v| num(v.num())).collect())
}

fn lists(c: &Option<Career>, swapped: bool) -> Value {
    c.as_ref().map_or(Value::Null, |c| {
        let l = |x: &Option<Vec<JsNum>>| ids(x.as_deref().unwrap_or(&[]));
        json!([l(&c.primary_skills), l(&c.major_skills), l(&c.minor_skills), swapped])
    })
}

#[test]
fn sw_swap_matches_js() {
    check("sw_swap.json", 600, |name, a| match name {
        "choices" => {
            let e = sheet(&a[0]);
            let trades: Vec<Value> =
                [22, 29, 26, 34, 14, 1, 0, 3, 18, 30].iter().map(|&o| ids(&sw::swap_trade_choices(&e, o))).collect();
            json!([ids(&sw::swap_out_choices(&e)), sw::swap_in_choices(&e), trades])
        }
        "swap" => {
            let e = sheet(&a[1]);
            let (out, inn, have) = (f(&a[2]) as usize, f(&a[3]) as usize, f(&a[4]));
            let short =
                if e.career.is_some() && f(&a[0]) != 5.0 { num(sw::swap_shortfall(&e, out, inn)) } else { Value::Null };
            let (c, swapped) = sw::swapped_career(&e, out, inn);
            let done = sw::swap_skill(&e, out, inn, have);
            let (ok, text, after) = match &done {
                Ok(d) => {
                    (true, d.text.clone(), json!([lists(&d.career, true), num(d.starting_sum), num(d.current_sum)]))
                }
                Err(w) => (false, w.clone(), Value::Null),
            };
            json!([sw::skill_swap_refusal(&e, out, inn, have), short, lists(&c, swapped), ok, text, after])
        }
        "startAfterRise" => num(sw::start_after_rise(a[0] == json!(true), f(&a[1]), f(&a[2]), f(&a[3]))),
        _ => panic!("unknown case {name}"),
    });
}
