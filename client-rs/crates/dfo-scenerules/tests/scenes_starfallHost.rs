//! The fallen star's defence against the JS: conformance/fixtures/scenerules/scenes_starfallHost.json.

mod common;

use common::{check, f, num, same};
use dfo_events::starfall::client::Mine;
use dfo_events::starfall::coven::{star_master_of, STAR_COVENS, STAR_PROVINCE_COVENS};
use dfo_scenerules::scenes::starfall::starfall_host::*;
use serde_json::{json, Value};

fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

fn blow_scenario(ops: &[Value]) {
    let mut store = StarBlows::default();
    let mut star: Option<StarCount> = None;
    let mut me = "a".to_string();
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let got = match a[0].as_str().unwrap() {
            "load" => {
                store = StarBlows::load(opt_str(&a[1]));
                Value::Null
            }
            "set" => {
                store.set(a[1].as_str().unwrap(), a[2].as_str().unwrap(), f(&a[3]), f(&a[4]));
                Value::Null
            }
            "credited" => {
                if a[4] == json!(true) && star.is_none() {
                    star = Some(StarCount::default());
                }
                let s = if a[4] == json!(true) { star.as_mut() } else { None };
                credited_said(&mut store, s, &me, a[1].as_str().unwrap(), f(&a[2]), f(&a[3]));
                Value::Null
            }
            "blowsOf" => num(star.as_mut().unwrap().blows_of(&store, &me, "10.3")),
            "who" => {
                me = a[1].as_str().unwrap().to_string();
                Value::Null
            }
            k => panic!("unknown op {k}"),
        };
        let got = json!([got, Value::Object(store.map.clone())]);
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

fn leash_scenario(ops: &[Value]) {
    let (mut away, mut lost) = (f64::NAN, f64::NAN);
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let b = |v: &Value| v == &json!(true);
        let got = match a[0].as_str().unwrap() {
            "leash" => json!(leash_slipped(&mut away, f(&a[1]), b(&a[2]))),
            "holds" => {
                let (h, forgot) = star_holds(b(&a[1]), f(&a[2]));
                json!([h, forgot])
            }
            "lost" => json!(master_lost(&mut lost, f(&a[1]), b(&a[2]))),
            k => panic!("unknown op {k}"),
        };
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

fn word_scenario(ops: &[Value], site: &Value) {
    let mut clock = StarWordClock::default();
    let mut mine = Mine::default();
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let m = &a[2];
        mine.struck = m["struck"] == json!(true);
        mine.own = m["own"] == json!(true);
        mine.kw = f(&m["kw"]);
        mine.kn = f(&m["kn"]);
        mine.wc = f(&m["wc"]);
        mine.hb = f(&m["hb"]);
        mine.mf = m["mf"] == json!(true);
        let ok = a[3] == json!(true);
        let mut sent = Vec::new();
        clock.word(f(&a[1]), f(&site["n"]), f(&site["k"]), f(&site["px"]), f(&site["py"]), &mine, 12.0, |w| {
            sent.push(serde_json::to_value(w).unwrap());
            ok
        });
        let got = json!(sent);
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

fn ledger(v: &Value) -> Option<StarLedger> {
    v.is_object().then(|| StarLedger { p: f(&v["p"]), w: f(&v["w"]), lt: f(&v["lt"]), why: f(&v["why"]) })
}

#[test]
fn scenes_starfall_host_matches_js() {
    check("scenes_starfallHost.json", 400, |name, a| match name {
        "blowGet" => num(StarBlows::load(opt_str(&a[0])).get(a[1].as_str().unwrap(), a[2].as_str().unwrap())),
        "blowScenario" => {
            blow_scenario(a[0].as_array().unwrap());
            Value::Null
        }
        "leashScenario" => {
            leash_scenario(a[0].as_array().unwrap());
            Value::Null
        }
        "wordScenario" => {
            word_scenario(a[0].as_array().unwrap(), &a[1]);
            Value::Null
        }
        "ledgerSaid" => {
            let l = ledger(&a[0]).unwrap();
            let coven =
                a[3].as_str().and_then(|id| STAR_COVENS.iter().chain(STAR_PROVINCE_COVENS.iter()).find(|c| c.id == id));
            let m = star_master_of(f(&a[0]["b"]), f(&a[2]), coven);
            let said = ledger_said(&l, ledger(&a[1]).as_ref(), &m, a[4] == json!(true));
            json!(said.into_iter().map(|(id, text)| json!([id, text])).collect::<Vec<_>>())
        }
        "circleBroken" => json!(circle_broken(a[0] == json!(true))),
        k => panic!("unknown case {k}"),
    });
}
