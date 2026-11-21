//! The world's sections held to the JS: `conformance/net9sect.fixture.mjs` folded a siege's words (src/net/siege/siegeLink.js
//! foldSiege), stepped the real dragon host through a watch's fight (src/scenes/dragonHost.js over src/net/dragon/dragonLink.js)
//! and landed other players' camps (the real src/scenes/camps.js applyOwner, off the real src/scenes/exteriorFoes.js applyFoes), into
//! fixtures/net9sect/sections.json; [`dfo_net::section_feed::SectionBook`] reads the same words to the same rows.

use dfo_events::dragon::link::MySite;
use dfo_hosts::foes::dragon::dragon_act;
use dfo_net::section_feed::SectionBook;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net9sect/sections.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net9sect")).unwrap()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

/// A number as JSON.stringify wrote it: a non-finite one is null.
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NEG_INFINITY)
}

/// The same JSON, numbers by their bits (an integer and its float alike; JS's -Infinity, written null, as null).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64().unwrap().to_bits() == y.as_f64().unwrap().to_bits(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn the_siege_folds_its_rooms_words_as_the_link_does() {
    let fx = fixture();
    let mut book = SectionBook::default();
    for (i, step) in fx["siege"].as_array().unwrap().iter().enumerate() {
        assert!(book.heard("onSiege", &[step["word"].clone(), step["room"].clone()], f(&step["now"])));
        let got = serde_json::to_value(book.siege_state()).unwrap();
        assert!(same(&got, &step["state"]), "step {i}\n got {got}\nwant {}", step["state"]);
        let npcs = serde_json::to_value(book.siege()).unwrap();
        assert!(same(&npcs, &step["state"]["npcs"]), "step {i}");
    }
}

#[test]
fn the_dragon_rows_as_its_host_draws_it() {
    let fx = fixture();
    let d = &fx["dragon"];
    let (sx, sz, k) = (f(&d["site"]["sx"]), f(&d["site"]["sz"]), f(&d["K"]));
    let mut book = SectionBook::default();
    for (i, step) in d["steps"].as_array().unwrap().iter().enumerate() {
        let t = f(&step["t"]);
        for w in step["words"].as_array().unwrap() {
            assert!(book.heard("onDragon", &[w.clone(), json!("cell")], t));
        }
        let site = book.dragon_watch(t).map(|w| MySite { w: w.w, sx, sz });
        let row = book.dragon(t, site, f(&step["far"]));
        assert_eq!(book.dragon_state()["w"].as_f64(), step["w"].as_f64(), "step {i}");
        assert_eq!(number_of(&book.dragon_state()["hp"]), f(&step["hp"]), "step {i}");
        let want = &step["row"];
        let Some(row) = row else {
            assert!(want.is_null(), "step {i}: the host draws it");
            continue;
        };
        assert!(!want.is_null(), "step {i}: the host draws none");
        let p = &want["p"];
        assert_eq!(row.mine, want["mine"] == true, "step {i}");
        assert_eq!(
            row.feet.map(f64::to_bits),
            [f(&p["x"]), f(&p["a"]).max(0.0), f(&p["z"])].map(f64::to_bits),
            "step {i}"
        );
        assert_eq!((sx + row.feet[0] * k).to_bits(), f(&want["pos"][0]).to_bits(), "step {i}: the scene's x");
        assert_eq!(row.feet[1].to_bits(), f(&want["pos"][1]).to_bits(), "step {i}: over the ground");
        assert_eq!((sz + row.feet[2] * k).to_bits(), f(&want["pos"][2]).to_bits(), "step {i}: the scene's z");
        assert_eq!(row.yaw.to_bits(), f(&p["yw"]).to_bits(), "step {i}");
        assert_eq!(row.moving, want["moving"] == true, "step {i}");
        assert_eq!(
            row.blow.map(|b| (b.at, b.wu)),
            want["blow"].as_object().map(|b| (f(&b["at"]), f(&b["wu"]))),
            "step {i}"
        );
        assert_eq!(row.hurt_at, n(&want["hurtAt"]), "step {i}");
        let act = dragon_act(row.shown().as_ref(), t, row.blow, row.moving, row.hurt_at);
        assert_eq!(act.act, want["act"], "step {i}");
        assert_eq!(act.frame, f(&want["frame"]), "step {i}");
        assert_eq!(act.k, want["k"].as_f64(), "step {i}");
    }
}

fn number_of(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

#[test]
fn other_players_camps_land_as_their_owners_words_say() {
    let fx = fixture();
    let c = &fx["camps"];
    // the words come through the world's seam, which holds the fixture's room, halos and dungeon as the JS did
    let mut w = dfo_net::intent::NetWorld::new();
    w.sections.me = c["self"].as_str().map(str::to_string);
    let halos = c["halos"].as_array().unwrap().iter().map(|h| h.as_str().unwrap().to_string()).collect();
    w.set_room(c["room"].as_str().map(str::to_string), halos);
    w.set_dungeon(c["location"].as_str().map(str::to_string), None);
    for (i, step) in c["steps"].as_array().unwrap().iter().enumerate() {
        let on = match step["on"].as_str().unwrap() {
            "onFoes" => "onFoes",
            "onAct" => "onAct",
            o => panic!("no word {o}"),
        };
        w.heard_relay(&dfo_net::relay::Event::Feature { on, args: step["args"].as_array().unwrap().clone() });
        let book = &w.sections;
        let got = serde_json::to_value(book.camp_records()).unwrap();
        assert!(same(&got, &step["camps"]), "step {i}\n got {got}\nwant {}", step["camps"]);
        for (m, rows) in [600.0, 640.0, 700.0].into_iter().zip(step["rows"].as_array().unwrap()) {
            let got: Vec<Value> = book.camps(m).iter().map(|r| json!({"pos": r.pos.to_vec(), "lit": r.lit})).collect();
            assert!(same(&Value::Array(got), rows), "step {i} minute {m}");
        }
    }
}
