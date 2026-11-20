//! The sea's storms and treasure fleets against the JS: conformance/fixtures/rulesc/b_sea_events.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::sea::events as e;
use serde_json::{json, Value};

fn n(v: &Value) -> f64 {
    if v.is_null() {
        f64::NAN
    } else {
        f(v)
    }
}

fn storm(s: &e::Storm) -> Value {
    json!({ "n": num(s.n), "start": num(s.start), "end": num(s.end), "x0": num(s.x0), "y0": num(s.y0),
        "x1": num(s.x1), "y1": num(s.y1), "r": num(s.r) })
}

fn fleet(f: &e::Fleet) -> Value {
    let ships: Vec<Value> = f
        .ships
        .iter()
        .map(|s| {
            json!({ "seed": s.seed, "classId": s.class_id, "flag": s.flag,
            "station": [num(s.station[0]), num(s.station[1])] })
        })
        .collect();
    json!({ "n": num(f.n), "start": num(f.start), "end": num(f.end), "band": f.band,
        "from": { "x": num(f.from.0), "y": num(f.from.1) }, "to": { "x": num(f.to.0), "y": num(f.to.1) },
        "name": f.name, "purse": num(f.purse), "ships": ships })
}

fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        i += 1;
        *list.get(i - 1).expect("the Rust drew more rolls than the JS")
    }
}

#[test]
fn sea_events() {
    common::check("b_sea_events.json", 550, |name, a| match name {
        "stormOf" => storm(&e::storm_of(n(&a[0]))),
        "fleetOf" => fleet(&e::fleet_of(n(&a[0]))),
        "stormAt" => e::storm_at(n(&a[0])).map_or(Value::Null, |s| storm(&s)),
        "nextStorm" => storm(&e::next_storm(f(&a[0]))),
        "stormEye" => {
            let t = f(&a[0]);
            let (x, y) = e::storm_eye(&e::next_storm(t), t);
            json!({ "x": num(x), "y": num(y) })
        }
        "stormWrackSlot" => {
            let t = f(&a[0]);
            num(e::storm_wrack_slot(&e::next_storm(t), t))
        }
        "nextFleet" => fleet(&e::next_fleet(f(&a[0]))),
        "fleetPlace" => {
            let t = f(&a[0]);
            let nf = e::next_fleet(t);
            let (x, y, yaw) = e::fleet_place(&nf, t);
            let band = e::fleet_band_at(&nf, nf.start + (t % e::FLEET_SAIL_MS));
            json!([{ "x": num(x), "y": num(y), "yaw": num(yaw) }, band])
        }
        "fleetAt" => e::fleet_at(n(&a[0])).map_or(Value::Null, |x| fleet(&x)),
        "stormHere" => e::storm_here(f(&a[0]), f(&a[1]), f(&a[2])).map_or(Value::Null, |s| storm(&s)),
        "wrackOf" => {
            let yields: Vec<f64> = a[3].as_array().unwrap().iter().map(f).collect();
            let (good, count, mut r) = e::wrack_of(f(&a[0]), f(&a[1]), a[2].as_str().unwrap(), &yields);
            if yields.len() == 1 {
                json!([good, count.map(num)])
            } else {
                json!([good, count.map(num), num(r()), num(r())])
            }
        }
        "stormStrikeOf" => e::storm_strike_of(&mut roller(&a[0]))
            .map_or(Value::Null, |s| json!({ "hull": num(s.hull), "sail": num(s.sail), "fire": s.fire })),
        "stormHurt" => {
            let strike =
                e::Strike { hull: e::STORM_STRIKE_HULL, sail: e::STORM_STRIKE_SAIL, fire: a[2].as_bool().unwrap() };
            let (h, s, c, fire) = e::storm_hurt(f(&a[0]), f(&a[1]), &strike);
            json!({ "hull": num(h), "sail": num(s), "crew": num(c), "fire": fire })
        }
        _ => panic!("unknown case {name}"),
    });
}
