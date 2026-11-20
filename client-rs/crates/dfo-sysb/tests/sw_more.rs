//! More s..w rules against the JS: conformance/fixtures/sysb/sw_more.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sheet::character::Character;
use dfo_sysb::sw::sailing_cabin::{self as cabin, CabinAsk};
use dfo_sysb::sw::sheet_pace::{pace_of_sheet, SheetWatch};
use dfo_sysb::sw::skill_swap_kept::{kept_after_swap, kept_lists_of};
use dfo_sysb::sw::spec_reset::{reset_gold, spec_reset_refusal, Family};
use dfo_sysb::sw::stock_theft::{theft_step, TheftStep};

fn opt<T: Into<Value>>(v: Option<T>) -> Value {
    v.map_or(Value::Null, Into::into)
}

fn kept(v: Vec<Vec<Vec<f64>>>) -> Value {
    json!(v)
}

fn sheet_watch(speeds: &[Value], answers: &[Value]) -> Value {
    let mut w = SheetWatch::default();
    let (mut n, mut out) = (0, Vec::new());
    for sp in speeds {
        let e: Character = serde_json::from_value(json!({ "stats": { "speed": sp } })).unwrap();
        let told = match w.read(&pace_of_sheet(&e)) {
            None => false,
            Some(key) => {
                let a = &answers[n % answers.len()];
                n += 1;
                let ok = a.get("ok") == Some(&Value::Bool(true));
                w.answered(key, ok, a.get("why").and_then(Value::as_str))
            }
        };
        out.push(Value::Bool(told));
    }
    json!([out, n])
}

#[test]
fn sw_more_matches_js() {
    check("sw_more.json", 390, |name, a| match name {
        "paceOfSheet" => {
            let e: Character = serde_json::from_value(a[0].clone()).unwrap();
            let p = pace_of_sheet(&e);
            json!({ "foot": num(p.foot), "ride": num(p.ride), "jump": num(p.jump) })
        }
        "sheetWatch" => sheet_watch(a[0].as_array().unwrap(), a[1].as_array().unwrap()),
        "keptListsOf" => kept(kept_lists_of(&a[0])),
        "keptAfterSwap" => kept(kept_after_swap(&a[0], &a[1])),
        "cabinHull" => json!([cabin::cabin_ship_type(&a[0]), opt(cabin::cabin_block_name(&a[0]))]),
        "cabinSceneName" => opt(cabin::cabin_scene_name(&a[0])),
        "hasSailingCabin" => json!(cabin::has_sailing_cabin(&a[0])),
        "cabinEntryRefusal" => {
            let o = &a[3];
            let t = |k: &str| o.get(k) == Some(&Value::Bool(true));
            let ask = CabinAsk {
                listed: a[1] == Value::Bool(true),
                active: a[2] == Value::Bool(true),
                sailing: t("sailing"),
                disembarking: t("disembarking"),
                aboard: t("aboard"),
                hostile: t("hostile"),
            };
            opt(cabin::cabin_entry_refusal(&a[0], ask))
        }
        "readSailingCabin" => opt(cabin::read_sailing_cabin(&a[0])),
        "savedCabinBoat" => opt(cabin::saved_cabin_boat(&a[0], &a[1])),
        "specResetRefusal" => {
            let fam = Family::of(a[0].as_str().unwrap());
            opt(spec_reset_refusal(fam, a[1] == Value::Bool(true), f(&a[2]), a[3] == Value::Bool(true)))
        }
        "resetGold" => num(reset_gold(f(&a[0]), (!a[1].is_null()).then(|| f(&a[1])))),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn theft_asks_again_only_for_an_untaken_cupboard() {
    assert_eq!(theft_step(true, 0, true, true, None), TheftStep::Judged(true));
    assert_eq!(theft_step(false, 0, true, false, None), TheftStep::Judged(false));
    assert_eq!(theft_step(true, 0, false, false, Some("untaken")), TheftStep::Again);
    assert_eq!(theft_step(true, 1, false, false, Some("untaken")), TheftStep::Again);
    assert_eq!(theft_step(true, 2, false, false, Some("untaken")), TheftStep::Unheard);
    assert_eq!(theft_step(false, 0, false, false, Some("untaken")), TheftStep::Unheard);
    assert_eq!(theft_step(true, 0, false, false, Some("caught")), TheftStep::Unheard);
}
