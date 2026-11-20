//! The tavern against the JS: conformance/fixtures/sysb/sw_tavern.json.

mod common;

use common::{check, f, num};
use dfo_economy::trade_modes::Skills;
use serde_json::{json, Value};

use dfo_sysb::sw::tavern as tv;

fn skills(v: &Value) -> Skills {
    if v.is_null() {
        return Skills::default();
    }
    Skills { mercantile: f(&v["mercantile"]), personality: f(&v["personality"]) }
}

#[test]
fn sw_tavern_matches_js() {
    check("sw_tavern.json", 1200, |name, a| match name {
        "menu" => {
            let on = a[0] == Value::Bool(true);
            let prices: Vec<Value> = (0..12).map(|i| tv::tavern_menu_price(i, on).map_or(Value::Null, num)).collect();
            json!([tv::tavern_menu_labels(on), prices])
        }
        "roomPrice" => {
            let (cost, hearts) = tv::calculate_room_cost(f(&a[0]), f(&a[1]));
            let p = tv::room_price(f(&a[0]), f(&a[1]), f(&a[2]), skills(&a[3]), a[4] == Value::Bool(true), false);
            json!([{ "cost": num(cost), "freeForHeartsDay": hearts }, num(p)])
        }
        "rooms" => {
            let rooms = a[0].as_array().unwrap();
            let now = f(&a[1]);
            let hours: Vec<Value> = rooms.iter().map(|r| num(tv::room_remaining_hours(Some(r), now))).collect();
            let days: Vec<Value> = rooms.iter().map(|r| num(tv::days_already_rented(Some(r), now))).collect();
            json!([
                hours,
                num(tv::room_remaining_hours(None, now)),
                tv::remove_expired_rooms(rooms, now).len(),
                days,
                num(tv::days_already_rented(None, now))
            ])
        }
        "findRentedRoom" => {
            json!(tv::find_rented_room(a[0].as_array().unwrap(), &a[1], &a[2], a[3] == Value::Bool(true), |_| true))
        }
        "rentalDecision" => {
            let ask = tv::RentalAsk {
                room: Some(&a[1]).filter(|r| !r.is_null()),
                now_minutes: 1440.0,
                doy: 45.0,
                quality: 12.0,
                free: a[2] == Value::Bool(true),
                skills: Skills { mercantile: 30.0, personality: 70.0 },
                online: a[3] == Value::Bool(true),
                page_online: false,
            };
            tv::rental_decision(a[0].as_str().unwrap(), &ask)
        }
        "renewRoom" => {
            let mut r = a[0].clone();
            tv::renew_room(&mut r, f(&a[1]));
            r
        }
        "freshRoom" => tv::fresh_room(&json!("Inn"), &json!(0), &json!(4), f(&a[0]), 100.0, 2.0, f(&a[1])),
        "canEat" => json!(tv::can_eat((!a[0].is_null()).then(|| f(&a[0])), f(&a[1]))),
        "eatOrDrink" => tv::eat_or_drink(f(&a[0]) as usize, f(&a[1]), f(&a[2]), a[3] == Value::Bool(true)),
        _ => panic!("unknown case {name}"),
    });
}
