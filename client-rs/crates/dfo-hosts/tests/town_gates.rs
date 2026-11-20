//! A kept ring's gates and blocks on two made blocks, and a wall's inside, held to the JS: src/world/townGates.js
//! townGateRoads and insideWall run on the same blocks with node.

use dfo_hosts::land::town_gates::*;
use dfo_scene::own::rmb_from_json;
use serde_json::{json, Value};

fn fnv(xs: &[u8]) -> u32 {
    xs.iter().fold(0x811c9dc5u32, |h, &x| (h ^ u32::from(x)).wrapping_mul(0x01000193))
}

fn auto(cells: &[(usize, usize, u8)]) -> Value {
    let mut a = vec![0u8; 4096];
    for &(x, y, v) in cells {
        a[y * 64 + x] = v;
    }
    json!(a)
}

fn obj(m: i32, x: i32, z: i32, r: i32) -> Value {
    json!({ "modelIdNum": m, "modelId": m.to_string(), "xPos": x, "yPos": 0, "zPos": z, "yRotation": r })
}

#[test]
#[allow(clippy::approx_constant)] // node's digits, pinned as printed
fn kept_ring_matches_js() {
    let a = rmb_from_json(&json!({
        "fldHeader": { "autoMapData": auto(&[(10, 10, 3), (11, 10, 3), (40, 50, 0xfb), (63, 0, 7)]) },
        "subRecords": [{ "xPos": 1000, "zPos": 2000, "yRotation": 256,
            "exterior": { "block3dObjectRecords": [obj(446, 120, -40, 512), obj(445, 0, 0, 0)] } }],
        "misc3dObjectRecords": [obj(41000, 800, -3000, 0)],
        "miscFlatObjectRecords": [{ "xPos": 1600, "zPos": -1000, "textureArchive": 199, "textureRecord": 10 }],
    }));
    let b = rmb_from_json(&json!({
        "fldHeader": { "autoMapData": auto(&[(0, 63, 2)]) },
        "subRecords": [{ "xPos": 3000, "zPos": 500, "yRotation": -768,
            "exterior": { "block3dObjectRecords": [obj(446, -200, 64, 100)] } }],
        "misc3dObjectRecords": [],
        "miscFlatObjectRecords": [{ "xPos": 2500, "zPos": -2000, "textureArchive": 210, "textureRecord": 4 }],
    }));
    let blocks = [a, b];
    let rmb_at = |bx: usize, _by: usize| blocks.get(bx);
    let t = GateTownIn {
        w: 2,
        h: 1,
        origin: [48, 56],
        rmb_at: &rmb_at,
        capital: false,
        walled: false,
        bay: false,
        wall: None,
        carrier: None,
    };
    let town = town_gate_roads(&t).unwrap();
    // node: townGateRoads(loc, maps, blocks).gates
    let g: Vec<[f64; 5]> = town.gates.iter().map(|g| [g.x, g.y, g.ox, g.oy, g.half.unwrap()]).collect();
    assert_eq!(
        g,
        [
            [52.70008784731646, 64.05657476004593, -0.7071067811865476, -0.7071067811865475, 0.76015625],
            [76.67714383597394, 70.86426488234646, 0.8876396204028539, -0.4605387109582401, 0.76015625],
        ]
    );
    let hard = town.blocked.iter().filter(|&&v| v == 1).count();
    let soft = town.blocked.iter().filter(|&&v| v == 2).count();
    assert_eq!((fnv(&town.blocked), hard, soft), (3558990380, 3, 3));
    assert!(town.yard.is_none() && town.inside.is_none());
    assert!(town_gate_roads(&GateTownIn { capital: true, ..t }).is_none());
}

#[test]
fn inside_wall_matches_js() {
    let line = [[10.0, -20.0], [180.0, -20.0], [190.0, 90.0], [20.0, 100.0]];
    let mut cells = vec![0u8; 128 * 64];
    for i in (0..cells.len()).step_by(37) {
        cells[i] = 1;
    }
    let ins = inside_wall(&line, &cells, 128, [48, 56]);
    // node: insideWall({ line }, cells, 128, { x: 48, y: 56 })
    assert_eq!((fnv(&ins), ins.iter().map(|&v| u32::from(v)).sum::<u32>()), (1961595272, 461));
}
