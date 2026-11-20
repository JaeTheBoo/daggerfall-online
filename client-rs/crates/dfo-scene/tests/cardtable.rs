//! Where a tavern's card table stands, against the JS (conformance/assets/cardtable.mjs): the same made-up rooms,
//! entrances and table boxes, both tables in turn, every spot bit for bit. Skips without the fixture.

use dfo_scene::card_table::{placed_table_spot, Avoid, RoomProbe, TableSpot, PLACE_RING_M, TAVERN_CARD_TABLES};
use serde_json::{json, Value};
use std::path::PathBuf;

struct Room(u32);
impl RoomProbe for Room {
    fn floor(&self, x: f64, _y: f64, z: f64) -> Option<f64> {
        match self.0 {
            0 if x.abs() > 6.0 || !(-1.0..=10.0).contains(&z) => None,
            0 if x > 2.0 && x < 5.0 && z > 3.0 && z < 4.0 => Some(1.0),
            0 => Some(0.05 * if x > 0.0 { 1.0 } else { 0.0 }),
            1 => (x.abs() <= 5.0 && (0.0..=12.0).contains(&z)).then_some(0.0),
            _ => (x.abs() <= 1.5 && z.abs() <= 1.5).then_some(0.0),
        }
    }
    fn open(&self, x: f64, _y: f64, z: f64, r: f64) -> bool {
        match self.0 {
            0 => {
                x.abs() + r < 6.0
                    && z - r > -1.0
                    && z + r < 10.0
                    && (x + 3.0).hypot(z - 6.0) > r + 0.3
                    && x.hypot(z - 8.0) > r + 0.3
            }
            1 => {
                x.abs() + r < 5.0
                    && z - r > 0.0
                    && z + r < 12.0
                    && ((z - 4.0).abs() > r + 0.1 || (x - 3.0).abs() + r < 0.8)
            }
            _ => x.abs() + r < 1.5 && z.abs() + r < 1.5,
        }
    }
}

fn bits(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}
fn spot(s: &Option<TableSpot>) -> Value {
    s.map_or(Value::Null, |s| {
        json!({ "x": bits(s.x), "y": bits(s.y), "z": bits(s.z), "yawDeg": bits(s.yaw_deg), "cx": bits(s.cx),
                "cz": bits(s.cz), "hx": bits(s.hx), "hz": bits(s.hz) })
    })
}

#[test]
fn table_spots_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/cardtable.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("cardtable: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(json!(bits(PLACE_RING_M)), fx["ring"]);
    let starts = [[0.0, 0.0, 0.0], [-4.5, 0.1, 9.0], [3.0, 0.0, 1.0], [0.0, 0.0, 11.0]];
    let boxes = [[[-0.75, 0.0, -0.5], [0.75, 0.8, 0.5]], [[-0.3, -0.1, -1.1], [0.5, 0.9, 1.1]]];
    let mut cases = fx["cases"].as_array().unwrap().iter();
    for room in 0..3 {
        for (si, start) in starts.iter().enumerate() {
            for (bi, bx) in boxes.iter().enumerate() {
                let mut avoid =
                    vec![Avoid::Round { at: [1.0, 0.0, 3.0], r: 0.5 }, Avoid::Round { at: [-2.0, 6.0, 5.0], r: 0.6 }];
                let mut spots = Vec::new();
                for _ in 0..TAVERN_CARD_TABLES {
                    let s = placed_table_spot(*bx, *start, &Room(room), &avoid);
                    spots.push(spot(&s));
                    if let Some(s) = s {
                        avoid.push(Avoid::Boxed { at: [s.cx, start[1], s.cz], rx: s.hx, rz: s.hz });
                    }
                }
                let c = cases.next().expect("a case");
                assert_eq!(json!(spots), c["spots"], "room {room} start {si} box {bi}");
            }
        }
    }
}
