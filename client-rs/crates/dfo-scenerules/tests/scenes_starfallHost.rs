//! The fallen star's defence against the JS: conformance/fixtures/scenerules/scenes_starfallHost.json.

mod common;

use common::{check, f, num, same};
use std::collections::HashSet;

use dfo_events::starfall::client::{star_held_line, Mine, StarSiteRef};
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

fn star_words(ops: &[Value], sites: &Value) {
    let mut words = StarWords::default();
    let mut said: std::collections::HashMap<&str, HashSet<&str>> =
        [("7.1@10,20", HashSet::new()), ("7.3@4321,3999", HashSet::new())].into_iter().collect();
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        if a[0] == "held" {
            // the JS keeps a Map in insertion order; compare keyed rows
            let got: serde_json::Map<String, Value> =
                words.held.iter().map(|(k, h)| (k.clone(), json!([k, h.top, num(h.c), h.at]))).collect();
            let want: serde_json::Map<String, Value> =
                want.as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap().to_string(), r.clone())).collect();
            assert!(same(&Value::Object(got.clone()), &Value::Object(want.clone())), "op {n}: {got:?} {want:?}");
            continue;
        }
        let w = &a[1];
        let my_lane = f(&a[2]);
        let mut out = Vec::new();
        match words.on_star(w) {
            StarEvent::None => {}
            StarEvent::Receipt(r) => out.push(json!(["receipt", r])),
            StarEvent::HeldFirst { key } => {
                let site = sites.as_array().unwrap().iter().find(|s| {
                    dfo_events::starfall::client::star_held_key(f(&s["n"]), f(&s["k"]), f(&s["px"]), f(&s["py"])) == key
                });
                let lane = site.map_or(0.0, |s| f(&s["lane"]));
                let site_ref = site.map(|s| StarSiteRef {
                    n: f(&s["n"]),
                    k: f(&s["k"]),
                    px: f(&s["px"]),
                    py: f(&s["py"]),
                    coven: &STAR_COVENS[0],
                    near: s["near"].as_str().unwrap().into(),
                });
                let h = &words.held[&key];
                let line = star_held_line(site_ref.as_ref(), &h.top, h.c);
                let unsaid = said.get(key.as_str()).is_none_or(|s| !s.contains("heldRegion"));
                if let Some(line) = line.filter(|_| unsaid && (lane == 0.0 || lane == my_lane)) {
                    if let Some(s) = said.get_mut(key.as_str()) {
                        s.insert("heldRegion");
                    }
                    out.push(json!(["say", line]));
                }
            }
            StarEvent::Ledger { key, was } => {
                out.push(json!(["credited", key, f(&w["n"]), w.get("hm").cloned().unwrap_or(Value::Null)]));
                if said.contains_key(key.as_str()) {
                    out.push(json!(["moves", was]));
                }
            }
        }
        let got = json!(out);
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
        "starfallStands" => json!(starfall_stands(f(&a[0]))),
        "starPhases" => {
            let sites: Vec<[f64; 4]> =
                a[0].as_array().unwrap().iter().map(|s| [f(&s[0]), f(&s[1]), f(&s[2]), f(&s[3])]).collect();
            json!(star_phases(&sites, f(&a[1])).into_iter().map(|(k, p)| json!([k, p])).collect::<Vec<_>>())
        }
        "nearestStar" => {
            let rows: Vec<(bool, String, [f64; 3])> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| {
                    (r[0] == json!(true), r[1].as_str().unwrap().to_string(), [f(&r[2][0]), f(&r[2][1]), f(&r[2][2])])
                })
                .collect();
            let stars: Vec<(bool, &str, [f64; 3])> = rows.iter().map(|(k, p, h)| (*k, p.as_str(), *h)).collect();
            let feet = a[1].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
            json!(nearest_star(&stars, feet))
        }
        "starWords" => {
            star_words(a[0].as_array().unwrap(), &a[1]);
            Value::Null
        }
        "circleBroken" => json!(circle_broken(a[0] == json!(true))),
        k => panic!("unknown case {k}"),
    });
}
