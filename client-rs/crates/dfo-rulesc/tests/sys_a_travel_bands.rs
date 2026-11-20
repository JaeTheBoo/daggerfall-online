//! src/systems/travel/travelBands.js against the JS: conformance/fixtures/rulesc/a_travel_bands.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::travel::bands as b;
use serde_json::{json, Value};

fn land(x: f64, z: f64) -> bool {
    (x / 9000.0).floor() % 7.0 != 3.0 && (z / 11000.0).floor() % 5.0 != 2.0
}

fn arr(o: Option<b::Band>) -> Value {
    o.map_or(Value::Null, |b| {
        json!([b.id, num(b.cx), num(b.cy), num(b.life), b.seed, b.night, num(b.born.0), num(b.born.1), num(b.born_ms)])
    })
}

fn band(args: &[Value]) -> b::Band {
    b::band_of(f(&args[0]), f(&args[1]), f(&args[2]), args[3].as_bool().unwrap(), &mut |_, _| true).unwrap()
}

#[test]
fn travel_bands() {
    common::check("a_travel_bands.json", 600, |name, a| match name {
        "consts" => json!([
            b::BAND_CELL_PX,
            b::BAND_LIFE_MS,
            b::BAND_CHANCE_DAY,
            b::BAND_CHANCE_NIGHT,
            b::BAND_WANDER_MPS,
            b::BAND_LEG_MS,
            b::BAND_SIZE_WEIGHTS,
            b::BAND_LEVEL_MAX,
            b::BAND_SIGHT_DAY_M,
            b::BAND_SIGHT_NIGHT_M,
            b::BAND_CHASE_MPS,
            b::BAND_LEASH_M,
            b::BAND_GIVE_UP_MS,
            b::BAND_CONTACT_M,
            b::BAND_STAND_M,
            b::BAND_STAND_MIN_M,
            b::BAND_STAND_RETRY_MS,
            b::BAND_STAND_TRIES,
            b::BAND_REACH_PX,
            b::BANDS_WIRE_MAX,
            b::BAND_WORD_MS
        ]),
        "bandOf" => arr(b::band_of(f(&a[0]), f(&a[1]), f(&a[2]), a[3].as_bool().unwrap(), &mut land)),
        "bandFacts" => {
            let x = band(a);
            json!([b::band_make_seed(&x), b::band_size_of(&x), b::band_level_of(&x)])
        }
        "wanderAt" => {
            let w = b::wander_at(&band(a), f(&a[4]), &mut land);
            json!([num(w.x), num(w.z), num(w.heading)])
        }
        "bandsNear" => Value::Array(
            b::bands_near((f(&a[0]), f(&a[1])), f(&a[2]), a[3].as_bool().unwrap(), &mut land, f(&a[4]))
                .into_iter()
                .map(|x| arr(Some(x)))
                .collect(),
        ),
        "bandPixelOf" => {
            let (x, y) = b::band_pixel_of(f(&a[0]), f(&a[1]));
            json!({ "x": num(x), "y": num(y) })
        }
        "bandSight" => num(b::band_sight(a[0].as_bool().unwrap())),
        "bandStandBearing" => {
            let s = b::band_stand_bearing(
                f(&a[0]),
                f(&a[1]),
                f(&a[2]),
                a[3].as_bool().unwrap(),
                f(&a[4]),
                f(&a[5]),
                f(&a[6]),
                f(&a[7]),
            );
            json!([num(s.yaw_rad), num(s.bearing_degrees)])
        }
        "bandChaseStep" => {
            let s = b::band_chase_step(
                (f(&a[0]), f(&a[1])),
                (f(&a[2]), f(&a[3])),
                f(&a[4]),
                f(&a[5]),
                f(&a[6]),
                f(&a[7]),
                f(&a[8]),
                f(&a[9]),
            );
            let what = match s.what {
                Some(b::ChaseWhat::Contact) => json!("contact"),
                Some(b::ChaseWhat::Lost) => json!("lost"),
                None => Value::Null,
            };
            json!([num(s.pos.0), num(s.pos.1), num(s.dist), num(s.best), num(s.gain_at), what])
        }
        "bandLabel" => json!(b::band_label(a[0].as_str(), f(&a[1]))),
        "chaseWordOf" => {
            let chases: Vec<(String, (f64, f64))> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| (c[0].as_str().unwrap().to_string(), (f(&c[1]), f(&c[2]))))
                .collect();
            let spent: Vec<String> = a[1].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
            b::chase_word_of(&chases, &spent)
        }
        "validBandWord" => b::valid_band_word(&a[0]),
        "bandLifeOf" => num(b::band_life_of(a[0].as_str().unwrap())),
        "bandNearMe" => json!(b::band_near_me(a[0].as_str().unwrap(), (f(&a[1]), f(&a[2])), f(&a[3]))),
        _ => panic!("unknown case {name}"),
    });
}
