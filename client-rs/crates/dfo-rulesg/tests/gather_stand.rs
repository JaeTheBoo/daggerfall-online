//! The node table held to the JS: `conformance/net10prof.fixture.mjs` ran the real gathering kinds' `nodesOf`
//! (herbHost.js, mineHost.js, treeHost.js, huntHost.js, fishHost.js) over synthetic pixels' ground, and mineHost.js
//! standDungeonVeins over a dungeon's wall (fixtures/net10prof/stand.json). The same ground stands the same nodes in
//! the same places, bit for bit.

use dfo_rulesg::gather_stand::{
    pixel_nodes, stand_dungeon_veins, BookWord, ForestFlat, LocationRect, PixelEntry, Terrain,
};
use dfo_rulesg::node_law::Ground;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture() -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net10prof/stand.json");
    serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net10prof")).unwrap()
}
fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        o => o.clone(),
    }
}
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
/// The fixture's ground formula, made again.
fn terrain(g: &Value) -> (Vec<f32>, Vec<u8>) {
    let (seed, base, amp) = (g["seed"].as_i64().unwrap(), n(&g["base"]), n(&g["amp"]));
    let mut samples = vec![0f32; 129 * 129];
    for a in 0..129i64 {
        for b in 0..129i64 {
            samples[(a * 129 + b) as usize] = (base + ((a * 3 + b * 5 + seed) % 97) as f64 / 97.0 * amp) as f32;
        }
    }
    let tiles = [1u8, 2, 3, 3, 2, 0, 1, 2];
    let mut tilemap = vec![0u8; 128 * 128];
    for y in 0..128i64 {
        for x in 0..128i64 {
            tilemap[(y * 128 + x) as usize] =
                tiles[((x * 7 + y * 13 + seed) % 8) as usize] | if (x + y) % 5 == 0 { 0x40 } else { 0 };
        }
    }
    (samples, tilemap)
}
fn disk(cx: i64, cy: i64, r: i64) -> Vec<u8> {
    (0..128 * 128).map(|i| u8::from((i % 128 - cx).pow(2) + (i / 128 - cy).pow(2) <= r * r)).collect()
}
fn forest_of(count: i64, s: i64) -> Vec<ForestFlat> {
    (0..count)
        .map(|i| ForestFlat {
            id: i as f64,
            group: format!("g{}", i % 3),
            i: i as f64,
            x: (((i * 37 + s) % 128) as f64 + 0.5) * 6.4,
            y: (3 + i % 7) as f64,
            z: (((i * 53 + s * 3) % 128) as f64 + 0.5) * 6.4,
            wood: match i % 4 {
                0 => Some(0.6),
                1 => Some(0.2),
                _ => None,
            },
        })
        .collect()
}
fn rocks_of(v: &Value) -> Vec<[f64; 6]> {
    v.as_array().map_or_else(Vec::new, |l| l.iter().map(|b| core::array::from_fn(|i| n(&b[i]))).collect())
}

#[test]
fn a_pixels_kinds_stand_the_nodes_the_js_stands() {
    let fx = fixture();
    let stands = fx["stands"].as_array().unwrap();
    assert!(stands.len() >= 8);
    let verge = |x: f64, z: f64, reach: f64| (x + z).floor() % 97.0 > reach * 20.0;
    for (i, c) in stands.iter().enumerate() {
        let (samples, tilemap) = terrain(&c["ground"]);
        let rect = c.get("rect").filter(|r| r.is_object()).map(|r| {
            let rect = LocationRect::new(n(&r["xMin"]), n(&r["xMax"]), n(&r["yMin"]), n(&r["yMax"]));
            match c["shape"].as_array() {
                Some(s) => {
                    rect.with_shape(&disk(s[0].as_i64().unwrap(), s[1].as_i64().unwrap(), s[2].as_i64().unwrap()))
                }
                None => rect,
            }
        });
        let (rocks, near) = (rocks_of(&c["rocks"]), rocks_of(&c["near"]));
        let forest = forest_of(c["forest"].as_i64().unwrap(), c["ground"]["seed"].as_i64().unwrap());
        let info = &c["info"];
        let entry = PixelEntry {
            ground: Ground {
                x: n(&c["px"][0]),
                y: n(&c["px"][1]),
                day: n(&c["day"]),
                climate: n(&info["climate"]),
                region: info["region"].as_f64(),
                confirmed: false,
                jungle: info["jungle"] == true,
            },
            terrain: Terrain { samples: &samples, tilemap: &tilemap, beach: None },
            rect: rect.as_ref(),
            rocks: &rocks,
            near: &near,
            verge: if c["verge"] == true { Some(&verge) } else { None },
            forest: &forest,
        };
        let book = BookWord {
            open: true,
            herbalism100: c["specs"]["herbalism"].as_str().map(str::to_string),
            mining100: c["specs"]["mining"].as_str().map(str::to_string),
        };
        let confirmed = c["confirmed"] == true;
        // the witnesses' word on the pixel, as it would hold it confirmed or not
        let fact = confirmed.then(|| json!({"state": "confirmed", "climate": info["climate"], "region": info["region"], "jungle": info["jungle"]}));
        let mine = serde_json::to_value(pixel_nodes(&entry, &book, fact.as_ref())).unwrap();
        let theirs = c["nodes"].as_array().unwrap();
        let mine = mine.as_array().unwrap();
        for (k, (a, b)) in mine.iter().zip(theirs).enumerate() {
            assert_eq!(norm(a), norm(b), "stand {i} {:?}, node {k}", c["px"]);
        }
        assert_eq!(mine.len(), theirs.len(), "stand {i} {:?}: how many", c["px"]);
    }
}

#[test]
fn a_dungeons_veins_stand_on_its_wall_as_the_js_stands_them() {
    let fx = fixture();
    let wall = |m: f64, b: f64| (m < 0.8).then(|| [m * 100.0, 1.5, dfo_motor::jsmath::cos(b) * 10.0]);
    for d in fx["deep"].as_array().unwrap() {
        let mine = stand_dungeon_veins(n(&d["id"]), n(&d["day"]), n(&d["climate"]), d["confirmed"] == true, &wall);
        let mut mine = serde_json::to_value(mine).unwrap();
        // standDungeonVeins's nodes carry no kind; gatherHost.js stand adds it
        for m in mine.as_array_mut().unwrap() {
            m.as_object_mut().unwrap().remove("kind");
        }
        assert_eq!(norm(&mine), norm(&d["nodes"]), "{d}");
    }
}

#[test]
fn a_shut_book_or_another_word_stands_nothing() {
    let samples = vec![0.05f32; 129 * 129];
    let tiles = vec![2u8; 128 * 128];
    let entry = PixelEntry {
        ground: Ground { x: -300.0, y: 120.0, day: 20_000.0, climate: 231.0, ..Ground::default() },
        terrain: Terrain { samples: &samples, tilemap: &tiles, beach: None },
        rect: None,
        rocks: &[],
        near: &[],
        verge: None,
        forest: &[],
    };
    assert!(pixel_nodes(&entry, &BookWord::default(), None).is_empty());
    let open = BookWord { open: true, ..BookWord::default() };
    assert!(!pixel_nodes(&entry, &open, None).is_empty(), "past the Bay too");
    let other = json!({"state": "confirmed", "climate": 230, "region": null});
    assert!(pixel_nodes(&entry, &open, Some(&other)).is_empty());
}
