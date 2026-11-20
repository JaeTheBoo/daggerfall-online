//! The .glb writer, the POI transfer and the chair's seat (`dfo_actors::poi::gltf_export`, `poi::transfer`,
//! `player::chair`) against conformance/portb-terrain/actors.mjs over the same small POI, made store and probes.

use dfo_actors::player::chair::*;
use dfo_actors::poi::gltf_export::*;
use dfo_actors::poi::transfer::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn mesh(n: usize, shift: f64) -> GlbMesh {
    let mut m = GlbMesh::default();
    for v in 0..n {
        let vf = v as f64;
        m.positions.extend([(vf * 0.5 - shift) as f32, ((v % 3) as f64 * 0.25) as f32, (-vf * 0.125) as f32]);
        m.normals.extend([if v % 2 == 1 { 0.0 } else { -0.0 }, 1.0, 0.0]);
        m.uvs.extend([(vf / n as f64) as f32, (1.0 - vf / n as f64) as f32]);
    }
    for i in 0..n.saturating_sub(2) {
        m.indices.extend([i as u32, i as u32 + 1, i as u32 + 2]);
    }
    m.submeshes = vec![(0, 6), (6, m.indices.len() - 6)];
    m
}
fn mat(o: Value) -> Value {
    let mut m = json!({ "color": [0.8, 0.5, 0.2, 1], "twoSided": false, "emissiveColor": [0, 0, 0], "alpha": "opaque",
        "cutoff": 0.5, "wrap": ["repeat", "clamp"], "filter": "linear", "uv": { "offset": [0, 0], "scale": [1, 1], "rotation": 0 } });
    for (k, v) in o.as_object().unwrap() {
        m[k] = v.clone();
    }
    m
}

struct Store {
    shelf: HashMap<String, Value>,
    gone: String,
}
impl PoiStore for Store {
    fn put_asset(&mut self, bytes: &[u8], _: &str) -> Value {
        json!({ "ok": true, "data": { "existed": bytes[0] == 1 } })
    }
    fn history(&mut self, id: &Value) -> Value {
        match id.as_str() {
            Some("poi-a") => {
                json!({ "ok": true, "data": { "liveRev": 2, "revs": [{ "rev": 1, "doc": { "v": 1 } }, { "rev": 2, "doc": { "v": 2 } }] } })
            }
            Some("poi-b") => json!({ "ok": true, "data": { "liveRev": null, "revs": [] } }),
            _ => json!({ "ok": false, "error": "not-found" }),
        }
    }
    fn shelf_entry(&mut self, id: &Value) -> Value {
        let id = id.as_str().unwrap();
        if id == self.gone {
            return json!({ "ok": false, "error": "poi-gone" });
        }
        match self.shelf.get(id) {
            Some(item) => json!({ "ok": true, "data": { "item": item } }),
            None => json!({ "ok": false, "error": "not-found" }),
        }
    }
    fn shelve(&mut self, item: &Value) -> Value {
        self.shelf.insert(item["id"].as_str().unwrap().into(), item.clone());
        json!({ "ok": true, "data": {} })
    }
    fn rand(&mut self) -> [u8; 6] {
        [7; 6]
    }
}

fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), norm(v))).collect()),
        _ => v.clone(),
    }
}

#[test]
fn the_glb_transfer_and_seats_are_the_js_ones() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/actors.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: {} missing (node conformance/portb-terrain.fixture.mjs)", p.display());
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let sha = |c: &str| c.repeat(32);
    let parts = vec![
        GlbPart {
            name: Some("Wall".into()),
            key: "p1".into(),
            mesh: mesh(7, 0.0),
            t: [1.5, 0.0, -2.0],
            r: [0.0, 0.3826834, 0.0, 0.9238795],
            s: [1.0, 2.0, 1.0],
            materials: vec![
                mat(json!({ "texture": sha("aa"), "uv": { "offset": [0.25, 0], "scale": [2, 1], "rotation": 0.5 } })),
                mat(
                    json!({ "emissiveColor": [2, 1, 0.5], "emissive": sha("bb"), "alpha": "cutout", "twoSided": true }),
                ),
            ],
        },
        GlbPart {
            name: None,
            key: "p2".into(),
            mesh: mesh(5, 1.0),
            t: [0.0, 1.0, 0.0],
            r: [0.0, 0.0, 0.0, 1.0],
            s: [0.5; 3],
            materials: vec![
                mat(
                    json!({ "texture": sha("cc"), "filter": "nearest", "alpha": "blend", "emissiveColor": [0.4, 0.2, 0] }),
                ),
                mat(json!({ "texture": sha("dd") })),
            ],
        },
    ];
    let pic = |b: &[u8], f: &str| GlbPicture { bytes: b.to_vec(), format: f.into() };
    let pictures = HashMap::from([
        (sha("aa"), pic(&[1, 2, 3, 4, 5], "png")),
        (sha("bb"), pic(&[9, 8, 7], "webp")),
        (sha("cc"), pic(&[6, 6], "jpeg")),
    ]);
    let lights = vec![
        GlbLight { t: [2.0, 3.0, -1.0], color: [1.0, 0.8, 0.6], radius: 6.0, intensity: 1.5, flicker: true },
        GlbLight { t: [-0.0, 1.0, 0.0], color: [0.1, 0.2, 0.9], radius: 3.0, intensity: 0.4, flicker: false },
    ];
    let glb = write_glb(&GlbModel { name: "Tower".into(), parts, lights, pictures });
    let jl = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    assert_eq!(std::str::from_utf8(&glb[20..20 + jl]).unwrap().trim_end(), want["glb"]["json"].as_str().unwrap());
    assert_eq!(fnv(&glb[20 + jl..]), want["glb"]["bin"]);
    assert_eq!(
        (glb.len(), fnv(&glb)),
        (want["glb"]["n"].as_u64().unwrap() as usize, want["glb"]["hash"].as_str().unwrap().into())
    );
    let bare = write_glb(&GlbModel { name: "Empty".into(), ..Default::default() });
    assert_eq!((json!(bare.len()), json!(fnv(&bare))), (want["bare"]["n"].clone(), want["bare"]["hash"].clone()));
    let q = mirror_quat_x([0.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        json!([mirror_quat_x([0.1, 0.2, -0.3, 0.9]), q.map(|v| v == 0.0 && v.is_sign_negative())]),
        want["quat"]
    );

    let names: Vec<String> = ["  My Tower: été!  2 ", "???", &"a".repeat(80), "x_y-z  w", "", "Ωmega 7 ✨"]
        .iter()
        .map(|n| file_name_of(n, "glb", "poi"))
        .collect();
    assert_eq!(json!(names), want["names"]);
    let entry =
        json!({ "id": "lib-0123456789ab", "name": "Bench", "parts": [{ "b": 2, "a": 1 }], "10": "ten", "2": "two" });
    let copies: Vec<String> = [0, 3, 7].iter().map(|&k| copy_id_of(&entry, k, &content_of(&entry))).collect();
    assert_eq!(json!(copies), want["copies"]);

    let mut other = entry.clone();
    other["name"] = json!("Other");
    let mut store = Store { shelf: HashMap::from([("lib-0123456789ab".to_string(), other)]), gone: copies[0].clone() };
    let pack = ReadPack {
        pois: vec![
            json!({ "id": "poi-a", "name": "A" }),
            json!({ "id": "poi-b", "name": "B" }),
            json!({ "id": "poi-c", "name": "C" }),
        ],
        shelf: vec![entry.clone(), json!({ "id": "lib-ffffffffffff", "name": "New" }), entry.clone()],
        assets: vec![("s1".into(), "mesh".into(), vec![1]), ("s2".into(), "texture".into(), vec![2])],
    };
    let mut steps = Vec::new();
    let imported = import_pack(&pack, &mut store, |d, o| steps.push([d, o]));
    assert_eq!(norm(&imported), norm(&want["imported"]));
    assert_eq!(json!(steps), want["steps"]);

    let box_ = Aabb { min: [1.0, 0.0, 2.0], max: [1.6, 1.1, 2.5] };
    let turned = [0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let probe = |k: &str| -> Box<dyn Fn(f64, f64, f64) -> Option<f64>> {
        match k {
            "back" => Box::new(|_, z, from: f64| Some(if z > 2.4 { from.min(1.05) } else { 0.47 })),
            "table" => Box::new(|_, _, from| Some(if from > 1.0 { 1.08 } else { 0.5 })),
            "none" => Box::new(|_, _, _| None),
            _ => Box::new(|_, _, _| Some(0.1)),
        }
    };
    for s in want["seats"].as_array().unwrap() {
        let from = s[2].as_array().map(|a| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]);
        let m = s[1].as_bool().unwrap().then_some(&turned[..]);
        let seat = chair_seat_of(&box_, m, probe(s[0].as_str().unwrap()), from);
        let got = json!({ "feet": seat.feet, "yaw": seat.yaw, "top": seat.top, "eye": seat.eye, "pitch": seat.pitch, "seatY": seat.seat_y });
        assert_eq!(norm(&got), norm(&s[3]), "seat {s}");
    }
    let ray = |o: [f64; 3], _: [f64; 3], _: f64| if o[0] > 1.2 { 0.6 } else { f64::INFINITY };
    let over = chair_probe_over(&ray, box_);
    assert_eq!(norm(&json!([over(1.5, 2.2, 1.0), over(1.0, 2.2, 1.0)])), norm(&want["probe"]));
    let chairs: Vec<Value> =
        [41100, 41105, 41101, 43307].iter().map(|&m| json!([is_chair_model(m), chair_kind(m)])).collect();
    assert_eq!(json!(chairs), want["chairs"]);
}
