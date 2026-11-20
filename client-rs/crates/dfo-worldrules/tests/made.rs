//! The made places' records and the court's rules against the JS: conformance/fixtures/wrules/made.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::made::{self as m, LandingAt};
use serde_json::{json, Value};

fn day(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn translation(px: f64, py: f64) -> [f64; 3] {
    [(px - 500.0) * 819.2, 0.0, (250.0 - py) * 819.2]
}

fn height(x: f64, z: f64) -> f64 {
    if x > 1e6 {
        f64::NAN
    } else {
        0.01 * x - 0.02 * z
    }
}

#[test]
fn made_places_match_js() {
    check("made.json", 650, |name, a| match name {
        "courtText" => {
            let mut o = serde_json::Map::new();
            for (k, v) in m::COURT_TEXT {
                o.insert(k.into(), json!(v));
            }
            Value::Object(o)
        }
        "consts" => json!([
            m::ARRIVE_Z,
            m::WAY_IN_Z,
            m::EXIT_HALF_W,
            m::EXIT_H,
            m::COURT_DOOR_DEPTH,
            m::PORTAL_AFTER_MS,
            m::PORTAL_RISE_MS,
            m::PORTAL_CLOSE_MS,
            m::WAY_IN_HOLD_MS,
            m::WAY_IN_OPEN_MS,
            m::WAY_IN_NEAR_M,
            m::COURT_SILENT_MS,
            m::COURT_DOOR_WAIT_MS,
            m::COURT_FRAME_GAP_MS,
            m::PORTAL_DROP,
            m::GATE_LANDING_M,
            m::GATE_ARENA_BLOCK,
            m::GATE_ARENA_BLOCK_INDEX,
            m::GATE_ARENA_LOCATION_ID,
            m::KT_SHIP_BLOCK,
            m::KT_SHIP_BLOCK_INDEX,
            m::KT_SHIP_LOCATION_ID
        ]),
        "portalFade" => num(m::portal_fade(f(&a[0]), f(&a[1]), f(&a[2]))),
        "wayInStep" => num(m::way_in_step(f(&a[0]), f(&a[1]), a[2].as_bool().unwrap())),
        "gateArenaBlock" => m::gate_arena_block(day(&a[0])),
        "arrivalOf" => {
            let (at, way_in) = m::arrival_of(&m::plan_of_day(day(&a[0])));
            json!({ "at": at, "wayIn": way_in })
        }
        "courtClamp" => {
            let p = a[0].as_array().unwrap();
            let xa: Vec<f64> = a[1].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
            json!(m::court_clamp([f(&p[0]), f(&p[1]), f(&p[2])], &xa, f(&a[2]), day(&a[3]), f(&a[4])))
        }
        "portalDoor" => m::portal_door([f(&a[0][0]), f(&a[0][1])]),
        "courtDoorAabb" => {
            let d = m::portal_door([f(&a[0][0]), f(&a[0][1])]);
            let mx = &d["matrix"];
            let pos = [f(&mx[12]), f(&mx[13]) + f(&d["centre"]["y"]), f(&mx[14])];
            let (lo, hi) = m::court_door_aabb(pos, (f(&d["normal"]["x"]), f(&d["normal"]["z"])));
            json!({ "min": lo, "max": hi })
        }
        "courtDoorAabbX" => {
            let (lo, hi) = m::court_door_aabb([4.0, 1.0 + 2.3, 9.0], (1.0, 0.5));
            json!({ "min": lo, "max": hi })
        }
        "gateLandingFor" => {
            let g = &a[0];
            if g.is_null() || !g["spot"].is_array() {
                return Value::Null;
            }
            let at = LandingAt {
                day: opt(&g["day"]),
                yaw: opt(&g["yaw"]),
                px: f(&g["px"]),
                py: f(&g["py"]),
                spot: [f(&g["spot"][0]), f(&g["spot"][1])],
            };
            m::gate_landing_for(&at, &translation, &height, m::GATE_LANDING_M)
                .map_or(Value::Null, |(pos, normal)| json!({ "pos": pos, "normal": normal }))
        }
        "gateArenaLocation" => m::gate_arena_location(
            f(&a[0]),
            a[1].as_str().unwrap(),
            f(&a[2]),
            a[3].as_str().unwrap(),
            (f(&a[4][0]), f(&a[4][1])),
            a[5].clone(),
        ),
        "ketchShipLocation" => m::ketch_ship_location(
            f(&a[0]),
            a[1].as_str().unwrap(),
            f(&a[2]),
            a[3].as_str().unwrap(),
            (f(&a[4][0]), f(&a[4][1])),
        ),
        "ketchShipBlock" => m::ketch_ship_block(),
        "madeBlockIndex" => {
            let i = m::made_block_index(a[0].as_str().unwrap());
            let gate = if i == Some(m::GATE_ARENA_BLOCK_INDEX) { json!(i) } else { json!(-1) };
            let ketch = if i == Some(m::KT_SHIP_BLOCK_INDEX) { json!(i) } else { json!(-1) };
            json!([gate, ketch])
        }
        _ => panic!("unknown case {name}"),
    });
}
