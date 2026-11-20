//! Holds part a's classic save conversions to the JS: each case in conformance/fixtures/sysa/a_csave.json is
//! `[name, args, answer]`, written by conformance/sysa/a_csave.mjs.

mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_sysa::classic_save as cs;

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "cs.strip" => {
            let mut p = a[0].clone();
            let (live, was) = cs::strip_transformed_race(&mut p, f(&a[1]));
            json!([live, was, p["currentStats"], p["skills"]])
        }
        "cs.angles" => json!([num(cs::classic_pitch_degrees(f(&a[0]))), num(cs::classic_yaw_degrees(f(&a[0])))]),
        "cs.weather" => {
            let w: Vec<f64> = a[0].as_array().into_iter().flatten().map(f).collect();
            json!(cs::convert_classic_climate_weathers(&w))
        }
        "cs.globals" => match cs::classic_global_vars(
            &a[0].as_array().into_iter().flatten().map(|x| json!(f(x))).collect::<Vec<_>>(),
        ) {
            Ok(v) => json!(v),
            Err(e) => json!(e),
        },
        "cs.bank" => {
            let bytes: Vec<u8> = a[0].as_array().into_iter().flatten().map(|b| f(b) as u8).collect();
            let rec = (a[1] == json!(true)).then_some(bytes.as_slice());
            let out = cs::classic_bank_accounts(rec, f(&a[2]) as usize);
            json!(out
                .iter()
                .map(|b| json!({
                    "regionIndex": b.region_index,
                    "accountGold": b.account_gold,
                    "loanTotal": b.loan_total,
                    "loanDueDate": b.loan_due_date,
                    "hasDefaulted": b.has_defaulted
                }))
                .collect::<Vec<_>>())
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn classic_save_matches_the_js() {
    let all = common::cases("a_csave.json");
    assert!(all.len() >= 250, "a_csave.json shrank: {}", all.len());
    let mut failed = Vec::new();
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap_or(""), c[1].as_array().cloned().unwrap_or_default(), &c[2]);
        let got = run(name, &a);
        if !same(&got, want) && failed.len() < 8 {
            failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::from(a)));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
}
