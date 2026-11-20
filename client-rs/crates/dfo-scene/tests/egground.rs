//! The Elite Gates' ground (`dfo_scene::elite::ground`) against the JS's (conformance/assets/egground.mjs): every
//! disc's floor, passage, chamber deco, door and vignette of the fixture's halls, record for record, as Float32
//! hashes of positions, normals and UVs, and the count of pieces laid. Without the fixture the match test skips.

use std::path::PathBuf;

use dfo_scene::elite::ground::{self, Cut, Deco, Disc, HallSpec, Passage, Vignette, EG_DOOR};
use dfo_scene::elite::kit::MeshKit;
use dfo_scene::elite::room::{room_collider_into, room_model_into, Room, RoomRecs};
use serde_json::{json, Value};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/egground.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

/// The kit's records as the part records a faces() builder: [rec, vertices, positions, normals, uvs].
fn hashed(kit: &MeshKit) -> Value {
    let m = kit.pack(0);
    let recs: Vec<Value> = m
        .draws
        .iter()
        .map(|d| {
            let (a, n) = (d.start_index as usize, d.index_count as usize);
            json!([
                d.record,
                n,
                f32s(&m.positions[a * 3..(a + n) * 3]),
                f32s(&m.normals[a * 3..(a + n) * 3]),
                f32s(&m.uvs[a * 2..(a + n) * 2])
            ])
        })
        .collect();
    Value::Array(recs)
}

fn de<T: serde::de::DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).expect("fixture field")
}

/// One item laid as the part lays it: the records and the pieces' count.
fn lay(spec: &HallSpec, band: i32, it: &Value) -> (Value, u64) {
    if it["k"] == "rooms" {
        let rooms: Vec<Room> = de(&it["rooms"]);
        let r = &it["roomRecs"];
        let rec = |k: &str| r[k].as_u64().unwrap() as u32;
        let recs = RoomRecs { floor: rec("floor"), root: rec("root"), wall: rec("wall"), rail: rec("rail") };
        let mut col = Vec::new();
        room_collider_into(spec.x0, &rooms, &mut col);
        assert_eq!(f32s(&col.iter().map(|&v| v as f32).collect::<Vec<_>>()), it["collider"], "rooms' collider");
        let (mut kit, mut pieces) = (MeshKit::new(), 0u64);
        room_model_into(&mut kit, spec.x0, &rooms, recs, &mut |f, b| {
            pieces += 1;
            b(f)
        });
        return (hashed(&kit), pieces);
    }
    let mut kit = MeshKit::new();
    let mut pieces = 0u64;
    {
        let mut piece = |b: &mut dyn FnMut(&mut MeshKit)| {
            pieces += 1;
            b(&mut kit);
        };
        match it["k"].as_str().unwrap() {
            "floor" => {
                let d: Disc = de(&it["disc"]);
                let mut k2 = MeshKit::new();
                ground::eg_disc_floor(&mut k2, spec, &d, it["rec"].as_u64().unwrap() as u32, band);
                return (hashed(&k2), 0);
            }
            "door" => ground::eg_doorway(spec, &de::<Disc>(&it["disc"]), EG_DOOR, band, &mut piece),
            "cave" => {
                let q: Passage = de(&it["cave"]);
                let runs: [Vec<[f64; 2]>; 2] = de(&it["runs"]);
                let cuts: [Vec<Cut>; 2] = de(&it["cuts"]);
                ground::eg_passage(spec, &q, &runs, &cuts, it["foot"].as_f64().unwrap(), band, &mut piece);
            }
            "deco" => {
                let d: Deco = de(&it["deco"]);
                match d.t.as_str() {
                    "wall" => ground::eg_ring_arcade(spec, &d, band, &mut piece),
                    "tiers" => ground::eg_tier_benches(spec, &d, &mut piece),
                    "hall" => ground::eg_long_walls(spec, &d, band, &mut piece),
                    _ => ground::eg_choke_arch(spec, &d, &mut piece),
                }
            }
            _ => {
                let mut k2 = MeshKit::new();
                ground::eg_vignette(&mut k2, spec, &de::<Vignette>(&it["vig"]));
                return (hashed(&k2), 0);
            }
        }
    }
    (hashed(&kit), pieces)
}

#[test]
fn ground_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("egground: no fixture, skipped");
        return;
    };
    let (mut checked, mut bad) = (0, Vec::new());
    for hall in fx.as_array().unwrap() {
        let spec: HallSpec = de(&hall["spec"]);
        let band = hall["band"].as_i64().unwrap() as i32;
        for (i, it) in hall["items"].as_array().unwrap().iter().enumerate() {
            let (recs, pieces) = lay(&spec, band, it);
            let want_pieces = it["pieces"].as_u64().unwrap();
            if recs != it["recs"] || pieces != want_pieces {
                bad.push(format!(
                    "circle {} hall {} item {i} ({}): {} vs {} pieces {pieces} vs {want_pieces}",
                    hall["c"], hall["spec"]["h"], it["k"], recs, it["recs"]
                ));
            }
            checked += 1;
        }
    }
    assert!(checked > 400, "only {checked} items");
    assert!(
        bad.is_empty(),
        "{} of {checked} differ; first: {}",
        bad.len(),
        bad.iter().take(3).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn arch_curves_meet_their_springings() {
    for style in ["round", "pointed", "lancet", "squat"] {
        let c = ground::eg_arch_curve(style, 1.0, 0.0, 8);
        assert_eq!(c.len(), 9);
        assert!((c[0][0] + 1.0).abs() < 1e-9 && c[0][1].abs() < 1e-9, "{style}: {:?}", c[0]);
        assert!((c[8][0] - 1.0).abs() < 1e-9 && c[8][1].abs() < 1e-9, "{style}: {:?}", c[8]);
        assert!(ground::eg_ground_arch_rise(style, 1.0) > 0.4);
    }
}
