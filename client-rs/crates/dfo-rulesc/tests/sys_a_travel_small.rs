//! src/systems/travel/travelMapState.js, src/systems/travel/travelPathMode.js, src/systems/travel/seaMark.js and src/systems/travel/travelLairs.js against the JS:
//! conformance/fixtures/rulesc/a_travel_small.json.

mod common;

use common::{f, num};
use dfo_rulesc::js::truthy;
use dfo_rulesc::systems::travel::lairs::{self as lr, LairHost, TravelLairs};
use dfo_rulesc::systems::travel::map_state::{PopUp, TravelMapState};
use dfo_rulesc::systems::travel::path_mode as pm;
use dfo_rulesc::systems::travel::sea_mark as sm;
use serde_json::{json, Value};

fn snap(s: &TravelMapState, live: Option<PopUp>) -> Value {
    let fl = s.filters;
    json!([
        { "dungeons": fl.dungeons, "temples": fl.temples, "homes": fl.homes, "towns": fl.towns, "roads": fl.roads,
          "tracks": fl.tracks, "rivers": fl.rivers, "streams": fl.streams, "witnessed": fl.witnessed },
        { "speedCautious": s.pop_up.speed_cautious, "sleepModeInn": s.pop_up.sleep_mode_inn, "travelShip": s.pop_up.travel_ship },
        num(s.marked_map_id),
        s.save_data(live)
    ])
}

fn water(s: i32, edge: f64) -> impl Fn(f64, f64) -> Option<bool> {
    move |x, z| {
        if x > edge {
            return None;
        }
        let tx = (x / 256.0).floor() as i32 + s;
        let tz = (z / 256.0).floor() as i32 + 2 * s;
        Some(((tx >> 4) + (tz >> 3)) % 2 == 0)
    }
}

fn show(m: sm::SeaLegMark) -> Value {
    match m {
        sm::SeaLegMark::Middle => Value::Null,
        sm::SeaLegMark::At(x, z) => json!({ "x": num(x), "z": num(z) }),
        sm::SeaLegMark::Unbuilt => json!("unbuilt"),
        sm::SeaLegMark::Dry => json!("dry"),
    }
}

struct Host {
    ver: String,
    calls: Vec<Value>,
}

impl LairHost for Host {
    fn lair_at(&mut self, px: f64, py: f64) -> Option<Value> {
        self.calls.push(json!(["lairAt", px, py]));
        ((px as i64 + py as i64) % 3 != 0).then(|| {
            json!({ "mapId": px * 10000.0 + py, "name": format!("L{px}"), "px": px, "py": py,
                    "type": (px as i64 & 3) + 4 })
        })
    }
    fn clone_at(&mut self, px: f64, py: f64) -> Option<Value> {
        self.calls.push(json!(["cloneAt", px, py]));
        (py as i64 % 2 != 0).then(|| json!({ "laid": format!("{px},{py}") }))
    }
    fn region_at(&mut self, px: f64, py: f64) -> f64 {
        ((px as i64 + py as i64) % 61) as f64
    }
    fn version(&mut self) -> String {
        self.ver.clone()
    }
}

#[test]
fn travel_small() {
    common::check("a_travel_small.json", 90, |name, a| match name {
        "mapState" => {
            let mut s = TravelMapState::default();
            let mut out = Vec::new();
            for step in a[0].as_array().unwrap() {
                let arg = &step[1];
                let mut live = None;
                match step[0].as_str().unwrap() {
                    "restore" => {
                        s.restore(if arg.is_null() { &Value::Null } else { arg });
                    }
                    "mark" => s.set_marked_map_id(arg.as_f64().or_else(|| common::tagged(arg))),
                    "popup" => s.set_pop_up(
                        truthy(arg.get("speedCautious")),
                        truthy(arg.get("sleepModeInn")),
                        truthy(arg.get("travelShip")),
                    ),
                    "live" => {
                        live = Some(PopUp {
                            speed_cautious: truthy(arg.get("speedCautious")),
                            sleep_mode_inn: truthy(arg.get("sleepModeInn")),
                            travel_ship: truthy(arg.get("travelShip")),
                        })
                    }
                    _ => s.reset(),
                }
                out.push(snap(&s, live));
            }
            Value::Array(out)
        }
        "freshMap" => {
            let s = TravelMapState::default();
            let v = snap(&s, None);
            json!([v[0], v[1]])
        }
        "pathMode" => {
            let mut stored = a[0].as_str().map(String::from);
            let mut m = pm::PathMode::read(stored.as_deref());
            let mut out = vec![json!(m.0)];
            for next in ["free", "x", "free", "roads"] {
                let (now, changed) = m.set(next);
                if changed {
                    stored = Some(now.into());
                }
                out.push(json!([now, stored]));
            }
            let (now, changed) = m.toggle();
            if changed {
                stored = Some(now.into());
            }
            out.push(json!([now, stored]));
            out.push(json!(pm::travel_path_uses_roads(m.0)));
            Value::Array(out)
        }
        "pickTakesPlace" => json!(pm::pick_takes_place(
            a[0].as_bool().unwrap(),
            a[1].as_bool().unwrap(),
            a[2].as_bool().unwrap(),
            a[3].as_str().unwrap()
        )),
        "fineMoveHeld" => json!([
            pm::fine_move_held(false, false),
            pm::fine_move_held(true, false),
            pm::fine_move_held(false, true),
            pm::fine_move_held(false, false)
        ]),
        "pathText" => {
            let mut v = vec![json!(pm::TRAVEL_PATH_DEFAULT), json!(pm::TRAVEL_PATH_STORE_KEY)];
            for k in ["roads", "free", "label", "tipRoads", "tipFree", "fellBack"] {
                v.push(json!(pm::travel_path_text(k).unwrap()));
            }
            Value::Array(v)
        }
        "seaConsts" => json!([sm::PIXEL_TILES, sm::MARK_BLOCK_HALF]),
        "seaLegWindow" => {
            let (x, z) = sm::sea_leg_window(f(&a[0]), f(&a[1]));
            json!({ "x": num(x), "z": num(z) })
        }
        "seaLegMark" if a.len() == 5 => json!([null, show(sm::sea_leg_mark((0.0, 0.0), None))]),
        "seaLegMark" => {
            let w = water(f(&a[0]) as i32, f(&a[1]));
            let o = sm::sea_leg_window(f(&a[2]), f(&a[3]));
            json!([sm::sea_leg_built_at(o, &w), show(sm::sea_leg_mark(o, Some(&w)))])
        }
        "seaLegMarkAll" => json!([
            show(sm::sea_leg_mark((0.0, 0.0), Some(&|_, _| Some(true)))),
            show(sm::sea_leg_mark((0.0, 0.0), Some(&|_, _| Some(false))))
        ]),
        "lairCellOf" => num(lr::lair_cell_of(f(&a[0]), f(&a[1]))),
        "lairSite" => {
            let (px, py) = lr::lair_site(f(&a[0]));
            json!({ "px": num(px), "py": num(py) })
        }
        "lairs" => {
            let steps = common::cases("a_travel_small.json").into_iter().find(|c| c[0] == "lairs").unwrap()[2].clone();
            let mut host = Host { ver: "v1".into(), calls: Vec::new() };
            let mut lairs = TravelLairs::new(f(&a[0]) as usize);
            let mut out = Vec::new();
            for s in steps.as_array().unwrap() {
                let q = &s[0];
                host.calls.clear();
                let got = match q[0].as_str().unwrap() {
                    "rows" => {
                        let budget = (!q[3].is_null()).then(|| f(&q[3]) as usize);
                        let at = (f(&q[1]["x"]), f(&q[1]["y"]));
                        Value::Array(lairs.rows_near(&mut host, at, f(&q[2]), budget))
                    }
                    "place" => lairs.lair_place_at(&mut host, f(&q[1]), f(&q[2])).unwrap_or(Value::Null),
                    _ => {
                        host.ver = "v2".into();
                        Value::Null
                    }
                };
                out.push(json!([q, got, lairs.gen, host.calls]));
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
