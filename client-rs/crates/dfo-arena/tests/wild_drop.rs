//! Replays `fixtures/arena-wild/drop.json`: the drop's answer applied, the packs, the offer, the records, the
//! chunks, the risen body's place and the towns a rise tries.
#[path = "wild_fx.rs"]
mod fx;

use dfo_arena::wild::death::{
    rise_pick_ok, wild_chunks, wild_fall_words, wild_rise_picks, wild_spawn_spot, wild_took_any, RiseHit, SpawnSpotOpts,
};
use dfo_arena::wild::drop::{wild_packs, wild_record, wild_sworn_at_side, wild_take_took, wild_took_of, worn_offer};
use dfo_arena::wild::insure::wild_policy_key_ok;
use dfo_arena::wild::mask::WildMask;
use fx::{dec, f, jf, load, make_mask};
use serde_json::{json, Value};

fn sorted(v: &[Value]) -> Vec<String> {
    let mut s: Vec<String> = v.iter().map(Value::to_string).collect();
    s.sort();
    s
}

#[test]
fn take_took() {
    let d = load("drop");
    for t in d["takes"].as_array().unwrap() {
        let mut ent = load_entity();
        let (party, revs) = (load_party(), load_revs());
        let mut packs = wild_packs(Some(&party), Some(&revs));
        let mut before = Vec::new();
        let took = dec(&t["took"]);
        let gold = dec(&t["gold"]);
        let out = wild_take_took(
            &mut ent,
            Some(&took),
            Some(&gold).filter(|g| !g.is_null()),
            &mut |x| before.push(x.clone()),
            &mut packs,
        );
        let ctx = format!("took {} gold {}", t["took"], t["gold"]);
        assert_eq!(fx::enc(&json!(out.items)), t["out"]["items"], "{ctx}");
        let letters = out.letters.map_or(Value::Null, |(n, g)| json!({ "n": jf(n), "gold": jf(g) }));
        assert_eq!(letters, t["out"]["letters"], "{ctx}");
        assert_eq!(fx::enc(&json!(before)), t["before"], "{ctx}");
        assert_eq!(fx::enc(&ent), t["ent"], "{ctx}");
        let want = t["packs"].as_array().unwrap();
        assert_eq!(packs.len(), want.len(), "{ctx}");
        for (p, w) in packs.iter().zip(want) {
            assert_eq!(json!(p.f), w["f"], "{ctx}");
            let items: Vec<Value> = p.items.iter().map(fx::enc).collect();
            // shortcut: a kit's pieces in the gear's key order (serde_json's sorted map), not the save's insertion order
            assert_eq!(sorted(&items), sorted(w["items"].as_array().unwrap()), "{ctx} {}", p.f);
            if let Some(kit) = &p.kit {
                let id = p.f.trim_start_matches("kit:");
                let r = t["revs"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap();
                assert_eq!(fx::enc(&Value::Object(kit.gear.clone())), r["companion"]["gear"], "{ctx} gear");
            }
        }
    }
}

fn it(o: Value) -> Value {
    let mut b = json!({ "group": "Weapons", "templateIndex": 113, "material": 0 });
    for (k, v) in o.as_object().unwrap() {
        b[k] = v.clone();
    }
    b
}
fn load_entity() -> Value {
    json!({
        "goldPieces": 5000,
        "items": [it(json!({ "uid": "aaaaaaaaaaaaaaaa", "equipSlot": 3 })), it(json!({ "provenance": "bbbbbbbbbbbbbbbb" })),
            it(json!({ "templateIndex": 120, "material": 2 })), it(json!({ "templateIndex": 120, "material": 2, "stackCount": 3 })),
            { "group": "MiscItems", "templateIndex": 275, "uid": "cccccccccccccccc", "value": 900 },
            { "group": "Currency", "templateIndex": 0, "stackCount": 40 }],
        "wagonItems": [{ "group": "Currency", "templateIndex": 0, "stackCount": 300 }, it(json!({ "uid": "dddddddddddddddd" }))],
    })
}
fn load_party() -> Value {
    json!([{ "boat": 1, "name": "Ash", "items": [it(json!({ "uid": "eeeeeeeeeeeeeeee" })), { "group": "Currency", "stackCount": 99 }] },
        { "boat": 1, "name": "NoItems" }, null])
}
fn load_revs() -> Value {
    json!([
        { "id": "r1", "sworn": true, "companion": { "items": [it(json!({ "provenance": "ffffffffffffffff" }))],
            "gear": { "head": it(json!({ "templateIndex": 107, "uid": "1111111111111111" })), "hand": null, "n": 5, "body": it(json!({ "templateIndex": 108 })) } } },
        { "id": "r2", "sworn": true, "companion": { "items": [it(json!({}))] } },
        { "id": "r3", "sworn": true, "defeated": true, "companion": { "items": [] } },
    ])
}

#[test]
fn packs_offer_records() {
    let d = load("drop");
    let sets = [
        wild_packs(Some(&load_party()), Some(&load_revs())),
        wild_packs(
            None,
            Some(&json!([{ "id": "a", "sworn": true, "companion": { "state": "away", "items": [] } },
                { "id": "b", "sworn": true, "companion": { "state": "with", "items": [1] } }])),
        ),
        wild_packs(Some(&json!([{ "items": "no" }])), Some(&json!("no"))),
    ];
    for (ps, w) in sets.iter().zip(d["packsOf"].as_array().unwrap()) {
        let w = w.as_array().unwrap();
        assert_eq!(ps.len(), w.len());
        for (p, wp) in ps.iter().zip(w) {
            assert_eq!(json!(p.f), wp["f"]);
            assert_eq!(sorted(&p.items), sorted(wp["items"].as_array().unwrap()));
        }
    }
    for s in d["sworn"].as_array().unwrap() {
        let got: Vec<Value> = wild_sworn_at_side(Some(&s[0])).into_iter().cloned().collect();
        assert_eq!(Value::Array(got), s[1], "{s}");
    }
    let taken: Vec<Value> = vec![
        it(json!({ "uid": "aaaaaaaaaaaaaaaa", "stackCount": 2.7 })),
        json!({ "group": "Currency", "stackCount": 50 }),
        json!({ "templateIndex": 3, "provenance": "pp", "uid": 9 }),
        json!({}),
    ];
    let from: Vec<String> = ["bag", "gold", "cart", "kit:x"].iter().map(|s| s.to_string()).collect();
    assert_eq!(json!([wild_took_of(&taken, &from)]), d["tookOf"]);
    for a in d["anys"].as_array().unwrap() {
        let g = dec(&a[1]);
        assert_eq!(
            json!(wild_took_any(a[0].as_array().unwrap().len(), Some(&g).filter(|g| !g.is_null()))),
            a[2],
            "{a}"
        );
    }
    for r in d["recs"].as_array().unwrap() {
        assert_eq!(wild_record(&r[0]), r[1], "{r}");
    }
    let off = &d["offer"];
    let items: Vec<Value> = off["items"].as_array().unwrap().clone();
    let lose = off["lose"].as_array().unwrap();
    let can_lose = |x: &Value| items.iter().position(|y| y == x).is_some_and(|i| lose[i] == json!(true));
    let got: Vec<Value> = worn_offer(&items, &can_lose).into_iter().cloned().collect();
    assert_eq!(Value::Array(got), off["out"]);
    assert_eq!(json!(wild_fall_words()), d["fallWords"]);
    for k in d["insure"]["keys"].as_array().unwrap() {
        assert_eq!(json!(wild_policy_key_ok(k[0].as_str())), k[1], "{k}");
    }
}

#[test]
fn chunks_spots_rises() {
    let d = load("drop");
    let chunks = d["chunks"].as_array().unwrap();
    let list: Vec<Value> = d["chunkList"].as_array().unwrap().iter().map(dec).collect();
    for c in chunks {
        let size = c["size"].as_u64().map_or(16, |s| s as usize);
        let bytes = f(&c["bytes"]);
        assert_eq!(json!(wild_chunks(&list, size, bytes)), c["out"], "{c}");
    }
    for s in d["spots"].as_array().unwrap() {
        let centre = [f(&s["centre"][0]), f(&s["centre"][1]), f(&s["centre"][2])];
        let bodies: Vec<Option<[f64; 3]>> = s["bodies"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])]))
            .collect();
        let never = s["never"].as_bool().unwrap();
        let clear = move |p: [f64; 3], face: f64| !never && (p[0].floor() + p[2].floor() + face.floor()) % 3.0 != 0.0;
        let o = SpawnSpotOpts {
            bodies: &bodies,
            clear: &clear,
            yaw: f(&s["yaw"]),
            room: fx::fo(s.get("room")).unwrap_or(2.5),
            step: fx::fo(s.get("step")).unwrap_or(2.0),
            reach: fx::fo(s.get("reach")).unwrap_or(8.0),
        };
        let got = wild_spawn_spot(centre, &o);
        assert_eq!(
            json!({ "pos": [jf(got.pos[0]), jf(got.pos[1]), jf(got.pos[2])], "yaw": jf(got.yaw) }),
            s["out"],
            "{s}"
        );
    }
    let mk = make_mask(&d["maskSpec"]);
    let hits: Vec<RiseHit> = d["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| RiseHit {
            kind: h["kind"].as_str().unwrap().into(),
            x: f(&h["mapPixel"]["x"]),
            y: f(&h["mapPixel"]["y"]),
        })
        .collect();
    for r in d["rises"].as_array().unwrap() {
        let m: Option<&WildMask> = if r["mask"].as_bool().unwrap() { Some(&mk) } else { None };
        let picks = wild_rise_picks(
            m,
            (f(&r["px"]["x"]), f(&r["px"]["y"])),
            r["inDungeon"].as_bool().unwrap(),
            r["kill"].as_bool().unwrap(),
        );
        let got: Vec<Vec<bool>> = picks.iter().map(|p| hits.iter().map(|h| rise_pick_ok(*p, m, h)).collect()).collect();
        assert_eq!(json!(got), r["out"], "{}", r["px"]);
    }
}
