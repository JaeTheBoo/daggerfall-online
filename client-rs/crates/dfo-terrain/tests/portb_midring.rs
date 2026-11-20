//! The middle ring's mesh (`dfo_terrain::midring_mesh`) against conformance/portb-terrain/midring.mjs over the same made
//! ring past the Bay: its vertex buffers' hashes, its build's steps, its order and the runs a built pixel cuts.

use dfo_terrain::farflora::{GroundArt, TreeArt};
use dfo_terrain::floracover::flora_spec;
use dfo_terrain::midring_mesh::*;
use serde_json::{json, Value};
use std::path::PathBuf;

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

const ART: TreeArt = TreeArt { rgb: [40.3, 90.6, 30.2], h: 9.5, w: 4.2 };
const GROUND: GroundArt = GroundArt { dirt: [120.0, 90.0, 60.0], grass: [50.0, 110.0, 40.0], stone: [128.0; 3] };

fn summary(mut it: MidRingVertexSteps<'_>) -> Value {
    let mut steps = 0;
    let v = loop {
        steps += 1;
        if let Some(v) = it.step() {
            break v;
        }
    };
    json!({
        "steps": steps, "side": v.side, "positions": f32s(&v.positions), "normals": f32s(&v.normals),
        "colors": fnv(&v.colors), "sea": fnv(&v.sea), "coarse": f32s(&v.coarse),
        "flora": v.flora.as_ref().map(|f| fnv(f)),
        "sample": [v.positions[3 * 777 + 1] as f64, v.colors[3 * 777], v.coarse[777] as f64],
    })
}

#[test]
fn the_ring_is_the_js_ring() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/midring.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: {} missing (node conformance/portb-terrain.fixture.mjs)", p.display());
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let (base_x, base_y, radius, sub, sea_y) = (1500, -300, 12, 2, -100.0);
    let side = ((2 * radius + 1) * sub + 1) as usize;
    let n = side * side;
    let heights: Vec<f32> =
        (0..n).map(|v| if v % 17 == 0 { sea_y as f32 } else { ((v * 7919) % 1013) as f32 * 0.75 - 100.0 }).collect();
    let flora: Vec<u32> = (0..n as u32)
        .map(|v| ((v * 31) & 255) | (((v * 7) & 63) << 8) | ((((v * 13) & 127) + 64) << 16) | (((v * 3) & 31) << 24))
        .collect();
    let wet: Vec<u8> = (0..n).map(|v| u8::from(v % 23 == 0)).collect();
    let tint_at =
        |px: i32, py: i32| [((px * 37 + py * 11) & 255) as u8, ((px * 5 + 200) & 255) as u8, ((py * 13) & 255) as u8];
    let ring_at = |px: i32, py: i32| (px * 3 - py * 2) as f64 * 1.25;
    let snow_at = |px: i32, py: i32| 100.0 + ((px + py) & 7) as f64 * 20.0;
    let flora_at = |px: i32, py: i32| {
        ((px + py) % 5 != 0).then(|| PixelFlora {
            spec: flora_spec(504, false, (px & 1) == 1),
            lands: None,
            art: Some(ART),
            ground: Some(GROUND),
            byte: 100.0 + (py & 63) as f64,
        })
    };
    let mut o = MidRingInput::new(&heights, base_x, base_y, &tint_at, sea_y);
    (o.radius, o.sub) = (radius, sub);
    let bare = summary(MidRingVertexSteps::new(o));
    let mut o = MidRingInput::new(&heights, base_x, base_y, &tint_at, sea_y);
    (o.radius, o.sub) = (radius, sub);
    o.ring_at = Some(&ring_at);
    o.wet = Some(&wet);
    o.snow_at = Some(&snow_at);
    o.flora = Some(&flora);
    o.flora_at = Some(&flora_at);
    let full = summary(MidRingVertexSteps::new(o));
    assert_eq!(bare, want["bare"]);
    assert_eq!(full, want["full"]);

    let ord = mid_ring_order(base_x, base_y, base_x + 3, base_y + 2, radius, sub);
    let first: Vec<Value> = ord.order[..5].iter().map(|p| json!([p.px, p.py, p.at, p.d])).collect();
    let ow = &want["order"];
    assert_eq!((ord.indices.len(), ord.wide), (ow["n"].as_u64().unwrap() as usize, ow["wide"].as_bool().unwrap()));
    assert_eq!(fnv(&ord.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()), ow["hash"]);
    assert_eq!(json!(first), ow["first"]);
    let runs = mid_ring_runs(&ord.order, ord.indices.len(), |x, y| (x + y) % 3 == 0);
    assert_eq!(json!(runs.iter().map(|r| [r.0, r.1]).collect::<Vec<_>>()), want["runs"]);

    let mut canopy = [0u8; 8];
    let lift = plant_canopy(&mut canopy, 1, 0.37, Some(&ART));
    assert_eq!(json!(canopy), want["canopy"]);
    assert_eq!(lift, want["lift"].as_f64().unwrap());
    let mut col = [0u8; 3];
    lay_ground(&mut col, 0, Some(&GROUND), 0.2, 0.5, 0.3);
    assert_eq!(json!(col), want["ground"]);
}
