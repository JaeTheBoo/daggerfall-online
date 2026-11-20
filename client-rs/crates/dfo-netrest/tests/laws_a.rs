//! The might, the regions' clock, the Tides and the referee's uses held to the JS: every case of
//! `conformance/fixtures/netrest/laws_a.json`.

mod common;
use common::{check, f, num, tagged};

use dfo_netrest::laws::{might, referee as ru, region_clock as rc, tide as td};
use serde_json::{json, Value};

const MIN_CASES: usize = 3000;

/// A value as a number where it is one (tagged numbers too), else NaN: what `Number.isSafeInteger` and `===` see.
fn jn(v: &Value) -> f64 {
    tagged(v).or_else(|| v.as_f64()).unwrap_or(f64::NAN)
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().map(|a| a.iter().map(jn).collect()).unwrap_or_default()
}
fn nvs(xs: &[f64]) -> Value {
    Value::Array(xs.iter().map(|x| num(*x)).collect())
}
fn opt_n(o: Option<f64>) -> Value {
    o.map_or(Value::Null, num)
}
fn bank(v: &Value) -> ru::SwingBank {
    ru::SwingBank { n: jn(&v["n"]), at: jn(&v["at"]) }
}
fn bank_v(b: ru::SwingBank) -> Value {
    json!({"n": num(b.n), "at": num(b.at)})
}

#[test]
fn laws_a() {
    check("laws_a.json", MIN_CASES, |name, a| match name {
        "might.consts" => nvs(&[might::MIGHT_NONE, might::MIGHT_MOST]),
        "might.of" => num(might::might_of(&nums(&a[0]))),
        "might.signed" => opt_n(might::might_signed(&a[0])),
        "rc.consts" => nvs(&[
            rc::REGION_CLOCK_REGIONS,
            rc::REGION_ACTS_SETTLE_DAYS,
            rc::REGION_CLOCK_TURN,
            rc::REGION_CLOCK_MAX_LAG,
            rc::REGION_HALF_DAYS,
            rc::REGION_IMPULSE_MAX,
            rc::REGION_PROSPERITY_MAX,
            rc::REGION_TERM_MAX,
            rc::REGION_TERM_HALF,
        ]),
        "rc.ok" => json!(rc::region_clock_ok(jn(&a[0]))),
        "rc.due" => {
            let (due, cursor) = rc::region_clock_due(&nums(&a[0]), jn(&a[1]));
            json!({"due": nvs(&due), "cursor": num(cursor)})
        }
        "rc.halved" => num(rc::halved_toward0(jn(&a[0]), jn(&a[1]))),
        "rc.impulse" => num(rc::region_impulse(f(&a[0]))),
        "rc.halvings" => num(rc::region_halvings(jn(&a[0]), jn(&a[1]))),
        "rc.step" => num(rc::region_prosperity_step(jn(&a[0]), jn(&a[1]), jn(&a[2]))),
        "rc.stepTo" => {
            let (v, from, to) = (jn(&a[0]), jn(&a[1]), jn(&a[2]));
            let imps = a[3].as_array().map(|x| x.iter().map(jn).collect::<Vec<_>>());
            let of = |t: f64| {
                let i = t - from - 1.0;
                imps.as_ref().and_then(|v| v.get(i as usize).copied()).unwrap_or(f64::NAN)
            };
            num(rc::region_prosperity_step_to(v, from, to, imps.as_ref().map(|_| &of as &dyn Fn(f64) -> f64)))
        }
        "rc.at" => num(rc::region_prosperity_at(jn(&a[0]), jn(&a[1]), jn(&a[2]))),
        "rc.term" => num(rc::region_term_of(f(&a[0]))),
        "tide.tables" => json!([
            td::TIDE_SALT,
            td::TIDES.iter().map(|t| json!([t.0, t.1, t.2])).collect::<Vec<_>>(),
            td::TIDE_LANDS,
            td::HARVEST_KINDS,
            td::HARVEST_YIELD,
            td::BLIGHT_YIELD,
            td::STORMS_FISH,
            td::BANDITS_COURIER
        ]),
        "tide.name" => json!(td::tide_name(a[0].as_str().unwrap_or(""))),
        "tide.words" => json!(td::tide_words(a[0].as_str().unwrap_or(""))),
        "tide.landOf" => json!(td::tide_land_of(jn(&a[0]))),
        "tide.landName" => json!(td::tide_land_name(a[0].as_str())),
        "tide.of" => json!(td::tide_of(jn(&a[0]), a[1].as_str())),
        "tide.at" => json!(td::tide_at(jn(&a[0]), jn(&a[1]), a[2].as_bool().unwrap_or(false))),
        "tide.line" => json!(td::tide_line(jn(&a[0]), a[1].as_str(), a[2].as_str())),
        "tide.yield" => num(td::tide_yield(a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""))),
        "tide.courier" => num(td::tide_courier(a[0].as_str().unwrap_or(""))),
        "ru.consts" => json!([
            ru::SWING_FLOOR_S,
            ru::SWING_CREDIT_BANK,
            ru::SWING_PAIR_FLOOR_S,
            ru::REFEREE_SEND_MS,
            ru::REFEREE_CREDITS_MAX,
            ru::home_swing_bank(),
            ru::CAST_CREDIT_FLOOR_S,
            ru::CAST_CREDIT_BANK,
            ru::SWING_SKILLS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            ru::REFEREE_SKILLS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            ru::WEAPON_SKILLS.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>()
        ]),
        "ru.skillOf" => opt_n(ru::swing_skill_of(if a[0].is_null() { None } else { Some(jn(&a[0])) })),
        "ru.paired" => json!(ru::paired_hands(jn(&a[0]), jn(&a[1]))),
        "ru.draw" => {
            let mut b = bank(&a[0]);
            let got = ru::draw_swing_credits(&mut b, jn(&a[1]), jn(&a[2]), jn(&a[3]), jn(&a[4]));
            json!({"got": num(got), "bank": bank_v(b)})
        }
        "ru.take" => {
            let mut b = bank(&a[0]);
            let ok = ru::take_swing_credit(&mut b, jn(&a[1]), ru::SWING_FLOOR_S);
            json!({"ok": ok, "bank": bank_v(b)})
        }
        "ru.back" => json!(ru::back_turned(jn(&a[0]), jn(&a[1]), jn(&a[2]), jn(&a[3]), jn(&a[4]))),
        _ => panic!("unknown case {name}"),
    });
}
