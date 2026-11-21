//! The small s..w rules against the JS: conformance/fixtures/sysb/sw_small.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::served::{soul_told, SheetsServed, SoulHome};
use dfo_sysb::sw::shot_tally::ShotTally;
use dfo_sysb::sw::skill_uses::{backstab_counts, pace_jump, tongue_uses};
use dfo_sysb::sw::soul_traps::fill_empty_trap;
use dfo_sysb::sw::start_dungeon::{
    is_privateers_hold, is_start_dungeon, rises_in_start_dungeon, DEFAULT_START_CELL as START,
};
use dfo_sysb::sw::stock_origin::StockOrigins;

/// JS truthiness of a fixture value (a tagged NaN is falsy, -0 too).
fn truthy(v: &Value) -> bool {
    common::tagged(v).map_or_else(|| dfo_sysb::js::truthy(Some(v)), |x| x != 0.0 && !x.is_nan())
}

fn opt(v: Option<Value>) -> Value {
    v.unwrap_or(Value::Null)
}

fn shot_tally(steps: &[Value]) -> Value {
    let mut t = ShotTally::default();
    let out: Vec<Value> = steps
        .iter()
        .map(|s| {
            let s = s.as_array().unwrap();
            let a = |i: usize| s.get(i).map(f).unwrap_or(0.0);
            match s[0].as_str().unwrap() {
                "open" => json!(t.open()),
                "shot" => {
                    t.note_shot(a(1) as u64, a(2) as i64);
                    Value::Null
                }
                "start" => {
                    t.start(s.get(1).filter(|v| !v.is_null()).map(|v| f(v) as u64));
                    Value::Null
                }
                "rec" => {
                    t.note_shot_recoverable(a(1) as i64);
                    Value::Null
                }
                _ => opt(t.stop().map(|m| m.into_iter().map(|(k, v)| json!([k, num(v)])).collect())),
            }
        })
        .collect();
    Value::Array(out)
}

fn stock_origin(steps: &[Value]) -> Value {
    let mut o = StockOrigins::default();
    let out: Vec<Value> = steps
        .iter()
        .map(|s| {
            let s = s.as_array().unwrap();
            let id = || f(&s[1]) as u64;
            match s[0].as_str().unwrap() {
                "of" => opt(o.of(id()).map(Value::from)),
                "set" => {
                    o.set(id(), s[2].as_str().unwrap());
                    Value::Null
                }
                "coin" => opt(o.stock_coin_of(id())),
                "yard" => opt(o.yard_counter_now()),
                _ => {
                    let n = |v: &Value| common::tagged(v).or_else(|| v.as_f64());
                    o.yard_counter_set(n(&s[1]), n(&s[2]));
                    Value::Null
                }
            }
        })
        .collect();
    Value::Array(out)
}

#[test]
fn sw_small_matches_js() {
    check("sw_small.json", 370, |name, a| match name {
        "sheetsServed" => {
            let mut s = SheetsServed::default();
            s.set(a[0] == Value::Bool(true));
            json!(s.get())
        }
        "soulHome" => {
            let mut h = SoulHome::default();
            h.set(truthy(&a[0]));
            json!([h.home_lays_served(), h.soul_left_to_home(truthy(&a[1]))])
        }
        "soulTold" => json!(u8::from(soul_told(&a[0]).is_some())),
        "fillEmptyTrap" => {
            let mut items = a[0].as_array().unwrap().clone();
            let got = fill_empty_trap(&mut items, &a[1], a[2].as_bool().unwrap());
            json!([got, items])
        }
        "backstabCounts" => json!(backstab_counts(a[0].as_bool().unwrap(), Some(&a[1]).filter(|v| !v.is_null()))),
        "tongueUses" => json!(tongue_uses(a[0].as_bool().unwrap(), f(&a[1]))),
        "paceJump" => {
            let mut bank = f(&a[0]);
            let r = pace_jump(&mut bank, f(&a[1]), a[2].as_bool().unwrap());
            json!([r, num(bank)])
        }
        "shotTally" => shot_tally(a[0].as_array().unwrap()),
        "startDungeon" => {
            let l = &a[0];
            json!([
                is_start_dungeon(l, START),
                is_privateers_hold(l),
                rises_in_start_dungeon(l, true, START),
                rises_in_start_dungeon(l, false, START)
            ])
        }
        "stockOrigin" => stock_origin(a[0].as_array().unwrap()),
        _ => panic!("unknown case {name}"),
    });
}
