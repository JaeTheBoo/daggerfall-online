//! THE ROOMS' LAW held to the JS: every case of `conformance/fixtures/netrest/elite_room_*.json`.

mod common;
use common::{check, f, num};

use dfo_netrest::elite::room::{self as r, Room};
use serde_json::{json, Value};

fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default()
}
fn idx(v: &Value) -> Vec<usize> {
    v.as_array().map(|a| a.iter().map(|x| f(x) as usize).collect()).unwrap_or_default()
}
fn built(a: &[Value]) -> Room {
    r::eg_room_build(a[0].as_str().unwrap(), &nums(&a[1]), &idx(&a[2]), f(&a[3]), a[4].as_str().unwrap()).unwrap()
}
fn turned(a: &[Value]) -> Room {
    r::eg_room_turned(&built(a), f(&a[5]) as usize, f(&a[6])).unwrap()
}
/// `sum(B)` of the fixture: a room said in brief.
fn sum(b: &Room) -> Value {
    let j = b.to_json();
    let every = |k: &str, n: usize| -> Value {
        Value::Array(
            j[k].as_array().unwrap().iter().enumerate().filter(|(i, _)| i % n == 0).map(|(_, v)| v.clone()).collect(),
        )
    };
    json!({
        "n": [b.floors.len(), b.ramps.len(), b.ceil.len(), b.walls.len(), b.wells.len(), b.lights.len()],
        "sockets": j["sockets"], "way": j["way"], "climbs": j["climbs"], "alcoves": j["alcoves"], "vantage": j["vantage"],
        "walls": every("walls", 7), "floors": every("floors", 3),
    })
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "consts" => {
            let names: serde_json::Map<String, Value> =
                r::EG_ROOM_KINDS.iter().map(|k| (k.to_string(), json!(r::eg_room_name(k)))).collect();
            let d = r::eg_climb_derived();
            assert_eq!(
                [d[0], d[1], d[2], d[3]],
                [r::EG_CLIMB_HANG_CM, r::EG_CLIMB_GRIP_MS, r::EG_CLIMB_MMPS, r::EG_CLIMB_LEDGE_CM]
            );
            let (rd, w) = (r::EG_ROUND, r::EG_ROOM_WINDOW);
            json!({
                "v": r::EG_ROOM_V, "rooms": r::EG_ROOMS, "ways": r::EG_ROOM_WAYS, "kinds": r::EG_ROOM_KINDS, "names": names,
                "climb": [r::EG_CLIMB_HANG_CM, r::EG_CLIMB_GRIP_MS, r::EG_CLIMB_MMPS, r::EG_CLIMB_LEDGE_CM,
                    r::EG_CLIMB_GRIP_QUARTERS, r::EG_CLIMB_PITCH_MIN_CM, r::EG_CLIMB_PITCH_CM, r::EG_CLIMB_PITCHES,
                    r::EG_CLIMB_WAY_MAX_CM, r::EG_CLIMB_SIDE_PITCH_CM, r::EG_STAIR_FIFTHS, r::EG_ROOM_HEAD_CM,
                    r::EG_ROOM_RAIL_CM, r::EG_ROOM_THRESHOLD_CM],
                "side": r::EG_CLIMB_SIDE_CM,
                "round": {"sw": rd.sw, "land": rd.land, "mid": rd.mid, "top": rd.top},
                "door": {"w": r::EG_ROOM_DOOR[0], "h": r::EG_ROOM_DOOR[1]},
                "window": {"sill": w.sill, "head": w.head, "w": w.w, "pier": w.pier},
            })
        }
        "isqrt" => num(r::eg_isqrt(f(&a[0]))),
        "stairrun" => num(r::eg_stair_run(f(&a[0]))),
        "turn" => {
            let t = r::eg_turn(f(&a[0]), f(&a[1]), f(&a[2]));
            json!([num(t[0]), num(t[1])])
        }
        "turnyaw" => num(r::eg_turn_yaw(f(&a[0]), f(&a[1]))),
        "heading" => num(r::eg_heading_of(f(&a[0]))),
        "turnfor" => num(r::eg_turn_for(f(&a[0]), f(&a[1]))),
        "rect" => json!(r::eg_rect(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "pairs" => json!(r::eg_room_pairs(a[0].as_str().unwrap())),
        "draw" => {
            let seq = nums(&a[1]);
            let mut i = 0;
            let mut die = || {
                i += 1;
                seq[i - 1]
            };
            json!(r::eg_room_draw(a[0].as_str().unwrap(), &mut die))
        }
        "build" => built(a).to_json(),
        "buildsum" => sum(&built(a)),
        "turned" => turned(a).to_json(),
        "turnedsum" => sum(&turned(a)),
        "box" => json!(r::eg_room_box(&turned(a)).map(num)),
        "hero" => {
            r::eg_room_hero(&turned(a), f(&a[7]) as usize, &idx(&a[8]), a[9].as_str().unwrap()).unwrap_or(Value::Null)
        }
        _ => panic!("unknown case {name}"),
    }
}

#[test]
fn rooms_match_js() {
    check("elite_room_1.json", 400, run);
    check("elite_room_2.json", 180, run);
    check("elite_room_3.json", 200, run);
}
