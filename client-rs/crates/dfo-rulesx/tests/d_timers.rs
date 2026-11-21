//! The Timers window's source against the JS (conformance/dfo-rulesx/d_timers.mjs): each case a run of reads over one
//! host, the seat ask's clock carried through the run.
mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_rulesx::timers_source::{relay_of, serpent_fell_at, timers_source, SeatAsk, TimersIn};

const REGION_NAMES: [&str; 4] = ["Alik'r Desert", "Dragontail Mountains", "Glenpoint Foothills", "Daggerfall"];

fn truthy(v: &Value) -> bool {
    !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.0) && v.as_str() != Some("")
}
fn some(v: &Value) -> Option<Value> {
    truthy(v).then(|| v.clone())
}

#[test]
fn timers_source_matches_the_js() {
    let cases = common::cases("d_timers.json");
    assert_eq!(cases.len(), 3);
    for c in &cases {
        let (args, want) = (c[1].as_array().unwrap(), c[2].as_array().unwrap());
        let offset = f(&args[0]);
        let minutes: Vec<f64> = args[2].as_array().unwrap().iter().map(f).collect();
        let mut seat_ask = SeatAsk::default();
        for (r, want) in args[1].as_array().unwrap().iter().zip(want) {
            let st = &r["st"];
            let eg = st["eg"] != false;
            let seat = st.get("seat").filter(|s| !s.is_null());
            let t = TimersIn {
                online: truthy(&st["online"]),
                clock_heard: truthy(&st["heard"]),
                now: f(&st["now"]),
                pixel: st["pixel"].clone(),
                gate_site: some(&st["gate"]),
                gate_lanes: st["lanes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|l| (l["lane"].clone(), some(&l["c"]["site"])))
                    .collect(),
                fronts: truthy(&st["lanesOk"]),
                serpent_site: some(&st["serpent"]),
                sd: some(&st["sd"]),
                stars: some(&st["stars"]),
                elite: if eg { some(&st["elite"]) } else { None },
                eg_client: eg,
                seat_open: seat.map(|s| s.get("open").cloned().unwrap_or(Value::Null)),
                seats: seat.and_then(|s| some(&s["data"]["seats"])),
                zero: seat.and_then(|s| s.get("zero").cloned()),
                region: st["region"].as_u64().and_then(|i| REGION_NAMES.get(i as usize)).map(|s| s.to_string()),
                raids_on: truthy(&st["raidsOn"]),
            };
            let mut asked = 0;
            let got = timers_source(
                &t,
                r["ask"] == true,
                &mut seat_ask,
                // no seat book: the ask's clock is noted, nothing is read
                || asked += usize::from(seat.is_some()),
                |relay| json!({ "at": minutes.iter().map(|m| num(relay(*m))).collect::<Vec<_>>(), "name": REGION_NAMES[1], "soon": 1_800_000 }),
                offset,
            );
            let serpent_fell = match (&got, &t.serpent_site) {
                (Some(_), Some(site)) => {
                    let d = f(&site["day"]);
                    let fell = st["serpentFell"] == true;
                    json!([d, d + 1.0].map(|day| serpent_fell_at(Some(d), day, || fell.then_some(day * 10.0 + d))))
                }
                _ => Value::Null,
            };
            let mine = json!({ "got": got, "asked": asked, "serpentFell": serpent_fell });
            assert!(same(&mine, want), "read {r}\n  js:   {want}\n  rust: {mine}");
        }
    }
    assert!(relay_of(f64::NAN, 0.0).is_nan());
}
