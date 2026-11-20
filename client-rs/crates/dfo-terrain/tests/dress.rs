//! The ground's dress against the JS's (conformance/assets/dress.mjs): the same made-up set dressed in the same
//! zones' ground, each record's texels hash for hash. Skips without the fixture.

use dfo_terrain::dress::{
    compile_dress, dress_layers, fleck_draw, hex_rgb, set_exposure, set_prototypes, Dress, FleckSpec, Layer, Material,
};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

const BASE: [[i32; 3]; 5] = [[40, 60, 110], [120, 90, 60], [70, 110, 50], [128, 128, 120], [150, 140, 130]];
fn noise(r: i32, x: i32, y: i32) -> i32 {
    let h = ((x + 1) as u32).wrapping_mul(0x9e3779b1)
        ^ ((y + 7) as u32).wrapping_mul(0x85ebca77)
        ^ ((r + 3) as u32).wrapping_mul(0xc2b2ae3d);
    (h >> 24) as i32 - 128
}
/// dress.mjs stubSet.
fn stub_set(scale: f64) -> Vec<Layer> {
    (0..56)
        .map(|r| {
            let w = match r {
                10 => 0,
                9 => 128,
                _ => 64,
            };
            let mut colors = vec![0u8; (w * w * 4) as usize];
            for y in 0..w {
                for x in 0..w {
                    let n = noise(r, x, y);
                    let c = match r {
                        0..=3 => r,
                        46 => 4,
                        47 => {
                            if x < y {
                                1
                            } else {
                                4
                            }
                        }
                        55 => {
                            if x + y < w {
                                2
                            } else {
                                4
                            }
                        }
                        _ => {
                            if ((x * 2 + y + (n >> 4)) as f64) < w as f64 * 1.5 {
                                r % 4
                            } else {
                                (r * 3 + 1) % 4
                            }
                        }
                    } as usize;
                    let o = ((y * w + x) * 4) as usize;
                    for i in 0..3 {
                        let v = ((BASE[c][i] + ((n >> (i * 2)) % 20)) as f64 * scale).floor();
                        colors[o + i] = v.clamp(0.0, 255.0) as u8;
                    }
                    colors[o + 3] = if n & 1 != 0 { 255 } else { 200 };
                }
            }
            Layer { width: w as usize, height: w as usize, colors }
        })
        .collect()
}

fn material(v: &Value) -> Option<Material> {
    let rgb = |h: &Value| hex_rgb(h.as_str().expect("a hex colour"));
    Some(Material {
        ramp: v.get("ramp")?.as_array()?.iter().map(rgb).collect(),
        keep: v.get("keep").and_then(Value::as_f64),
        contrast: v.get("contrast").and_then(Value::as_f64),
        fleck: v.get("fleck").map(|f| FleckSpec {
            colors: f["colors"].as_array().unwrap().iter().map(rgb).collect(),
            share: f["share"].as_f64().unwrap(),
        }),
    })
}

#[test]
fn the_dress_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/dress.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("dress: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let set = stub_set(1.0);
    let classic = stub_set(0.9);
    let protos: Vec<Value> = set_prototypes(&set)
        .iter()
        .map(|p| p.map_or(Value::Null, |p| json!(f64s(&[p.rgb[0], p.rgb[1], p.rgb[2], p.lum, p.sd]))))
        .collect();
    assert_eq!(json!(protos), fx["protos"]);
    let exposure = set_exposure(&set, Some(&classic));
    assert_eq!(json!(f64s(&[exposure])), fx["exposure"]);
    for d in fx["dresses"].as_array().unwrap() {
        let name = d["name"].as_str().unwrap();
        let g = &d["dress"];
        let dress = Dress { dirt: material(&g["dirt"]), grass: material(&g["grass"]), stone: material(&g["stone"]) };
        let compiled: Vec<Value> = compile_dress(&dress)
            .iter()
            .map(|m| {
                m.as_ref().map_or(Value::Null, |m| {
                    let stops: Vec<f64> = m.stops.iter().flatten().copied().collect();
                    json!({ "stops": f64s(&stops), "lum": f64s(&m.lum), "mid": f64s(&[m.mid]),
                        "fleck": m.fleck.as_ref().map(|f| f.salt) })
                })
            })
            .collect();
        assert_eq!(json!(compiled), d["compiled"], "{name} compiled");
        let out = dress_layers(&set, &dress, exposure);
        for (r, (l, want)) in out.iter().zip(d["records"].as_array().unwrap()).enumerate() {
            let got = if *l == set[r] && want == "same" { "same".to_string() } else { fnv(&l.colors) };
            assert_eq!(json!(got), *want, "{name} record {r}");
        }
    }
    let draws: Vec<f64> = (0..64).map(|i| fleck_draw(i * 7 - 100, i * 13 - 300, i % 56, i * 131 + 7)).collect();
    assert_eq!(json!(f64s(&draws)), fx["fleckDraws"]);
}

#[test]
fn an_empty_dress_leaves_the_set() {
    let set = stub_set(1.0);
    assert_eq!(dress_layers(&set, &Dress::default(), 1.0), set);
}
