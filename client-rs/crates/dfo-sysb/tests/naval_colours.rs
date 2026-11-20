//! The sea's colours against the JS: conformance/fixtures/sysb/naval_colours.json.

mod common;

use common::{cases, check, f, num};
use dfo_sysb::naval::sea_colours::*;
use serde_json::{json, Value};

fn who(a: &[Value]) -> SeaWho {
    let s = |v: &Value| v.as_str().map(String::from);
    SeaWho {
        faction: a[0].as_str().unwrap().into(),
        hull: f(&a[1]),
        seed: f(&a[2]),
        crown: s(&a[3]),
        legend: s(&a[4]),
        disguise: s(&a[5]),
    }
}

#[test]
fn naval_colours_match_js() {
    let raw = cases("naval_colours.json").into_iter().find(|c| c[0] == "seaFlagsEntries").unwrap()[2].clone();
    let ents: Vec<FlagEntry> = raw
        .as_array()
        .unwrap()
        .iter()
        .map(|e| FlagEntry {
            pos: e[0].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]),
            active: e[1].as_bool().unwrap(),
            colours: e[2].as_str().unwrap().into(),
            seed: f(&e[3]),
            who: who(e[4].as_array().unwrap()),
        })
        .collect();
    check("naval_colours.json", 2000, |name, a| match name {
        "seaPick" => num(sea_pick(f(&a[0]), a[1].as_u64().unwrap() as u32, f(&a[2]))),
        "seaLiveryOf" => serde_json::to_value(sea_livery_of(&who(a))).unwrap(),
        "seaFlagOf" => serde_json::to_value(sea_flag_of(&who(a), a[6].as_str().unwrap())).unwrap(),
        "seaFlagsOf" => {
            let at = [f(&a[0][0]), f(&a[0][1]), f(&a[0][2])];
            Value::Array(
                sea_flags_of(&ents, at).into_iter().map(|(i, fl, ph, d)| json!([i, fl, num(ph), num(d)])).collect(),
            )
        }
        // the entries the flags pass reads: the fixture's own, read back above
        "seaFlagsEntries" => raw.clone(),
        _ => panic!("unknown case {name}"),
    });
}
