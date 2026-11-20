//! Replays `fixtures/arena-wild/zone.json`: the masks (in the Bay and past it), their queries, outlines, anchors,
//! journeys, the day's halls and the giants, and the rings' words.
#[path = "wild_fx.rs"]
mod fx;

use dfo_arena::wild::giants::WildGiantField;
use dfo_arena::wild::halls::{wild_hall_picks, wild_ring_border_distance};
use dfo_arena::wild::mask::{
    mask_world_box, ring_of_depth, wild_edge_chains, wild_inside, wild_near, wild_ring_anchors, wild_ring_at,
    wild_ring_chains, Pt,
};
use dfo_arena::wild::zone::{
    wild_journey, wild_loot_opts, wild_ring_bonus, wild_ring_loot, wild_ring_name, wild_travel_fee, Journey,
};
use dfo_arena::wild::{text, zone::LootMults};
use fx::{f, fo, jf, load, make_mask};
use serde_json::{json, Value};

fn chains(c: &[Vec<Pt>]) -> Value {
    Value::Array(
        c.iter().map(|ch| Value::Array(ch.iter().map(|p| json!({ "x": jf(p.x), "y": jf(p.y) })).collect())).collect(),
    )
}

#[test]
fn masks_and_queries() {
    let z = load("zone");
    let mut n = 0;
    for c in z["cases"].as_array().unwrap() {
        let name = c["spec"]["name"].as_str().unwrap();
        let mk = make_mask(&c["spec"]);
        let want = &c["mask"];
        let s = |v: &[u8]| v.iter().map(|b| char::from(b'0' + b)).collect::<String>();
        assert_eq!(s(&mk.inside), want["inside"].as_str().unwrap(), "{name} inside");
        assert_eq!(s(&mk.near), want["near"].as_str().unwrap(), "{name} near");
        assert_eq!(json!(mk.depth), want["depth"], "{name} depth");
        assert_eq!(json!(mk.max_depth), want["maxDepth"], "{name} maxDepth");
        assert_eq!(serde_json::to_value(mk.bbox).unwrap(), want["box"], "{name} box");
        assert_eq!(json!(mk.bits), want["bits"], "{name} bits");
        assert_eq!(serde_json::to_value(mask_world_box(&mk)).unwrap(), c["worldBox"], "{name} worldBox");
        for (i, p) in c["points"].as_array().unwrap().iter().enumerate() {
            let (x, y) = (f(&p[0]), f(&p[1]));
            assert_eq!(json!(wild_ring_at(x, y, Some(&mk))), c["ringAt"][i], "{name} ringAt {x},{y}");
            assert_eq!(json!(wild_inside(Some(&mk), x, y)), c["inside"][i], "{name} inside {x},{y}");
            assert_eq!(json!(wild_near(Some(&mk), x, y)), c["near"][i], "{name} near {x},{y}");
            n += 1;
        }
        assert_eq!(chains(&wild_edge_chains(Some(&mk), None)), c["edge"], "{name} edge");
        for r in 1..=4u32 {
            assert_eq!(chains(&wild_ring_chains(Some(&mk), r)), c["rings"][r as usize - 1], "{name} ring {r}");
        }
        let anchors: Vec<Value> = wild_ring_anchors(Some(&mk))
            .iter()
            .map(|a| json!({ "ring": a.ring, "x": jf(a.x), "y": jf(a.y) }))
            .collect();
        assert_eq!(Value::Array(anchors), c["anchors"], "{name} anchors");
        let ds: Vec<Value> =
            [0.0, 1.0, 2.0, 3.0, 7.0, 100.0, 65000.0, -1.0].iter().map(|d| json!(ring_of_depth(&mk, *d))).collect();
        assert_eq!(Value::Array(ds), c["depthRings"], "{name} depthRings");
        for j in c["journeys"].as_array().unwrap() {
            let a = &j["args"];
            let got = wild_journey(
                Some((f(&a["from"]["x"]), f(&a["from"]["y"]))),
                Some((f(&a["to"]["x"]), f(&a["to"]["y"]))),
                Some(&mk),
                f(&a["now"]),
                fo(a.get("lastAt")),
                fo(a.get("gold")).unwrap_or(f64::NAN),
            );
            let got = match got {
                Journey::Ok { fee } => json!({ "ok": true, "fee": jf(fee) }),
                Journey::No { text } => json!({ "ok": false, "text": text }),
            };
            assert_eq!(got, j["out"], "{name} journey {a}");
        }
        if let Some(halls) = c.get("halls") {
            let bd: Vec<Value> = wild_ring_border_distance(&mk).iter().map(|d| json!(d)).collect();
            assert_eq!(Value::Array(bd), c["borderDist"], "{name} borderDist");
            for h in halls.as_array().unwrap() {
                let got = wild_hall_picks(&mk, &fx::free_at, f(&h["day"]), h["poolMax"].as_u64().unwrap() as usize);
                let got: Vec<Value> = got
                    .iter()
                    .map(
                        |g| json!({ "x": jf(g.x), "y": jf(g.y), "ring": g.ring, "key": g.key, "cx": g.cx, "cy": g.cy }),
                    )
                    .collect();
                assert_eq!(Value::Array(got), h["out"], "{name} halls day {} pool {}", h["day"], h["poolMax"]);
            }
            let hfn = fx::height_at;
            let mut plain = WildGiantField::new(&mk, &fx::free_at, None);
            let mut high = WildGiantField::new(&mk, &fx::free_at, Some(&hfn));
            for (k, g) in c["giants"].as_array().unwrap().iter().enumerate() {
                let kk = (k / 2) as u32;
                let dead = move |g: u32| (g + kk).is_multiple_of(5);
                let field = if g["withHeight"].as_bool().unwrap() { &mut high } else { &mut plain };
                let got: Vec<Value> = field
                    .at(f(&g["now"]), &dead)
                    .iter()
                    .map(|g| json!({ "g": g.g, "ring": g.ring, "x": jf(g.x), "y": jf(g.y), "heading": jf(g.heading) }))
                    .collect();
                assert_eq!(Value::Array(got), g["out"], "{name} giants {k}");
            }
        }
    }
    assert!(n > 2000, "{n} points");
}

#[test]
fn ring_words() {
    let z = load("zone");
    for r in z["ring"].as_array().unwrap() {
        let k = f(&r["ring"]);
        assert_eq!(jf(wild_ring_loot(k)), r["loot"], "loot {k}");
        assert_eq!(wild_ring_name(k), r["name"], "name {k}");
        assert_eq!(wild_ring_bonus(k), r["bonus"], "bonus {k}");
        assert_eq!(jf(wild_travel_fee(k)), r["fee"], "fee {k}");
        assert_eq!(text::ring(k), r["text"], "{k}");
        assert_eq!(json!([text::ring_cross(k, true), text::ring_cross(k, false)]), r["cross"], "{k}");
        let lo =
            |m: LootMults| json!({ "lootDropMult": jf(m.loot_drop_mult), "lootQualityMult": jf(m.loot_quality_mult) });
        assert_eq!(
            json!([lo(wild_loot_opts(None, None, k)), lo(wild_loot_opts(Some(3.0), Some(0.5), k))]),
            r["lootOpts"]
        );
        let e = &r["ether"];
        assert_eq!(text::ether_ring_name(k), e["name"], "{k}");
        assert_eq!(text::ether_ring_bonus(k), e["bonus"], "{k}");
        assert_eq!(text::ether_ring(k), e["ring"], "{k}");
        assert_eq!(json!([text::ether_ring_cross(k, true), text::ether_ring_cross(k, false)]), e["cross"], "{k}");
    }
}
