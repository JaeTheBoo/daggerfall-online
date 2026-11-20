//! A town's gate roads against the JS's (conformance/assets/gateroads.mjs): the fixture's synthetic pixels laid with
//! and without the arms taken up, a yard, the arms alone and one way, hash for hash. Skips without the fixture.

use dfo_terrain::gateroads::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// Standard base64, padded.
fn b64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let mut out = Vec::new();
    for ch in s.as_bytes().chunks(4) {
        let n = ch.iter().take_while(|&&c| c != b'=').count();
        let v = ch[..n].iter().fold(0u32, |a, &c| a << 6 | val(c) as u32) << (6 * (4 - n));
        out.extend(&v.to_be_bytes()[1..n]);
    }
    out
}

#[test]
fn gate_roads_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/gateroads.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    for c in fx.as_array().unwrap() {
        let seed = &c["seed"];
        let inp = |k: &str| b64(c["input"][k].as_str().unwrap());
        let (tilemap, paths, tile_data) = (inp("tilemap"), inp("paths"), inp("tileData"));
        let (blocked, inside, ground) = (inp("blocked"), inp("inside"), inp("ground"));
        assert_eq!((tilemap.len(), tile_data.len()), (128 * 128, 129 * 129));
        let gates: Vec<Gate> = c["gates"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| Gate {
                x: g["x"].as_f64().unwrap(),
                y: g["y"].as_f64().unwrap(),
                ox: g["ox"].as_f64().unwrap(),
                oy: g["oy"].as_f64().unwrap(),
                half: g["half"].as_f64(),
            })
            .collect();
        let town =
            GateTown { gates: gates.clone(), blocked: blocked.clone(), inside: Some(inside.clone()), yard: None };
        let plain_town = GateTown { inside: None, ..town.clone() };
        for (key, t, gr) in [("arms", &town, Some(&ground[..])), ("plain", &plain_town, None)] {
            let (mut tm, mut pa) = (tilemap.clone(), paths.clone());
            let laid = lay_gate_roads(&mut tm, &mut pa, &tile_data, t, gr);
            assert_eq!(c[key], json!({ "laid": laid, "tilemap": fnv(&tm), "paths": fnv(&pa) }), "seed {seed} {key}");
        }
        let yard_town = GateTown {
            yard: Some(Box::new(GateTown {
                gates: gates[..3].to_vec(),
                blocked: blocked.clone(),
                inside: None,
                yard: None,
            })),
            ..GateTown::default()
        };
        let yard = yard_roads(&tilemap, Some(&paths), &tile_data, &yard_town);
        assert_eq!(c["yard"], json!(yard.map(|y| fnv(&y))), "seed {seed} yard");
        assert_eq!(yard_roads(&tilemap, Some(&paths), &tile_data, &plain_town), None);

        let (mut tm, mut pa) = (tilemap.clone(), paths.clone());
        let cut = take_up_arms(&mut tm, &mut pa, &inside, &ground);
        assert_eq!(c["cut"], json!(fnv(&cut)));
        assert_eq!(c["cutTiles"], json!(fnv(&tm)));
        let open = |i: usize| match blocked[i] {
            1 => f64::INFINITY,
            2 => 6.0,
            _ => 1.0,
        };
        let way = gate_way(64 + 20 * 128, open, |i| i == 70 + 50 * 128);
        assert_eq!(c["way"], json!(way), "seed {seed} way");
    }
}
