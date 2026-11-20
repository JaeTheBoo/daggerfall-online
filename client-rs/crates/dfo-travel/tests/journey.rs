//! Holds src/journey.rs to the JS: each case in conformance/fixtures/travel/journey.json is `[name, args, answer]`,
//! written by conformance/travel_journey.fixture.mjs from the real modules. Numbers must match exactly.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_travel::journey::{
    self as jy, ActPlace, ItFees, JourneyAct, JourneyAnswer, JourneyFares, JourneyGround, Knight, Purse, TravelScale,
    Traveller,
};
use dfo_travel::travel::{FareOptions, Pixel, TripCost};

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn cost(v: &Value) -> TripCost {
    TripCost { pieces_cost: f(&v["piecesCost"]), total_cost: f(&v["totalCost"]) }
}
fn cost_json(c: TripCost) -> Value {
    json!({"piecesCost": num(c.pieces_cost), "totalCost": num(c.total_cost)})
}
fn px(v: &Value) -> Pixel {
    Pixel { x: f(&v["x"]) as i64, y: f(&v["y"]) as i64 }
}
fn opt_px(v: &Value) -> Option<Pixel> {
    (!v.is_null()).then(|| px(v))
}
/// `settings | 0` over a missing settings object reads 0.
fn fees(v: &Value) -> ItFees {
    ItFees {
        daily_carriage_fee: f(&v["dailyCarriageFee"]),
        daily_ship_cost: f(&v["dailyShipCost"]),
        daily_captain_fee: f(&v["dailyCaptainFee"]),
    }
}
/// The fixture's traveller view, read as the JS reads the entity it builds from it.
fn traveller(v: &Value) -> Traveller {
    let akatosh_rank = match &v["akatosh"] {
        Value::Null => None,
        Value::String(s) if s == "none" => Some(0.0),
        r => Some(f(r)),
    };
    let knight = v["knight"].as_object().and_then(|k| {
        let rank = if k.get("rank").is_none_or(Value::is_null) { -1.0 } else { f(&k["rank"]) };
        Knight::of(k["order"].as_str().unwrap(), rank)
    });
    let ship = if !v["owned"].is_null() {
        f(&v["owned"]) as i64
    } else if !v["lent"].is_null() {
        f(&v["lent"]) as i64
    } else {
        -1
    };
    Traveller {
        akatosh_rank,
        knight,
        ship,
        has_horse: b(&v["horse"]),
        has_cart: b(&v["cart"]),
        has_dragon: b(&v["dragon"]),
        mercantile: if v["merc"].is_null() { 0.0 } else { f(&v["merc"]) },
        personality: if v["pers"].is_null() { 50.0 } else { f(&v["pers"]) },
    }
}
fn purse(v: &Value) -> Purse {
    let credit = v["credit"].as_array().map_or(0.0, |c| c.iter().map(f).sum());
    Purse { gold_pieces: f(&v["gold"]), credit }
}
fn fares(v: &Value) -> JourneyFares {
    JourneyFares {
        scale: TravelScale { fast: f(&v["scale"][0]), ship: f(&v["scale"][1]) },
        it: ItFees {
            daily_carriage_fee: f(&v["it"][0]),
            daily_ship_cost: f(&v["it"][1]),
            daily_captain_fee: f(&v["it"][2]),
        },
        page_online: false,
    }
}

// The fixture's made-up world, as travel_journey.fixture.mjs draws it.
fn climate_at(x: i64, y: i64) -> i64 {
    223 + (x * 7 + y * 13).abs() % 10
}
fn region_at(x: i64, y: i64) -> Option<f64> {
    (x.abs() % 2 == 0).then(|| ((x + y).abs() % 5) as f64)
}
fn home_of(f: i64) -> Option<f64> {
    match f {
        368 => Some(3.0),
        411 => None,
        f => Some((f % 5) as f64),
    }
}
fn none_at(_: i64, _: i64) -> Option<f64> {
    None
}
fn no_home(_: i64) -> Option<f64> {
    None
}
fn calm(_: Pixel) -> f64 {
    1.0
}
fn storm(end: Pixel) -> f64 {
    if end.x % 3 == 0 {
        1.5
    } else {
        0.75
    }
}
fn ground(name: &str, tide: &str) -> JourneyGround<'static> {
    let home = name == "home";
    JourneyGround {
        climate_at: &climate_at,
        place_region_at: if home { &region_at } else { &none_at },
        order_region: if home { &home_of } else { &no_home },
        sea_tide: if tide == "storm" { &storm } else { &calm },
    }
}

fn place(v: &Value) -> ActPlace {
    match v {
        Value::Null => ActPlace::Own,
        Value::String(_) => ActPlace::Unread,
        p if p["kind"] == "world" => ActPlace::World(p["room"].as_str().unwrap().into()),
        p => ActPlace::Site(opt_px(&p["mapPixel"])),
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "tradeBuyPrice" => num(jy::trade_buy_price(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), b(&a[4]))),
        "essentialPrice" => num(jy::essential_price(f(&a[0]), b(&a[1]))),
        "scaleTripCost" => {
            let scale = a[1].as_array().map(|s| TravelScale { fast: f(&s[0]), ship: f(&s[1]) });
            let (m, p) = a[2].as_array().map_or((0.0, 50.0), |h| (f(&h[0]), f(&h[1])));
            cost_json(jy::scale_trip_cost(cost(&a[0]), scale, m, p, b(&a[3]), b(&a[4])))
        }
        "enoughGold" => json!(jy::enough_gold(f(&a[0]), (!a[1].is_null()).then(|| f(&a[1])), &cost(&a[2]))),
        "guildFastTravel" => {
            // another temple's rank never counts
            let rank = match &a[1] {
                _ if a.len() > 2 => None,
                Value::Null => None,
                Value::String(s) if s == "none" => Some(0.0),
                r => Some(f(r)),
            };
            num(jy::guild_fast_travel(f(&a[0]), rank))
        }
        "carriageTripCost" => {
            let o = FareOptions {
                sleep_mode_inn: b(&a[2]["sleepModeInn"]),
                has_ship: b(&a[2]["hasShip"]),
                travel_ship: b(&a[2]["travelShip"]),
                free_tavern_rooms: b(&a[2]["freeTavernRooms"]),
                has_dragon: false,
            };
            cost_json(jy::carriage_trip_cost(f(&a[0]), f(&a[1]), &o, &fees(&a[3])))
        }
        "seafarerTripCost" => cost_json(jy::seafarer_trip_cost(f(&a[0]), b(&a[1]), &fees(&a[2]))),
        "seafarerTravelTime" => {
            let t = jy::seafarer_travel_time(px(&a[0]), px(&a[1]), b(&a[2]));
            json!({"minutes": t.minutes, "oceanPixels": t.ocean_pixels})
        }
        "journeyTrip" => {
            let act = JourneyAct::from_json(&a[1]).unwrap();
            let g = ground(a[3].as_str().unwrap(), a[4].as_str().unwrap());
            let t = jy::journey_trip(&traveller(&a[0]), &act, px(&a[2]), &g, &fares(&a[5]));
            json!({"minutes": num(t.minutes), "piecesCost": num(t.pieces_cost), "totalCost": num(t.total_cost)})
        }
        "journeyRule" => {
            let v = &a[0];
            let act = JourneyAct::from_json(&a[1]).unwrap();
            let g = ground("home", "calm");
            let board = v.get("board").and_then(opt_px);
            let r = jy::journey_rule(
                &traveller(v),
                &act,
                &place(&a[2]),
                board,
                b(&a[3]).then_some(&g),
                &fares(&a[4]),
                purse(v),
            );
            match r {
                JourneyAnswer::No(text) => json!({"ok": false, "text": text}),
                JourneyAnswer::Paid { text, minutes, .. } => json!({"ok": true, "text": text, "minutes": num(minutes)}),
            }
        }
        _ => panic!("no case {name}"),
    }
}

#[test]
fn journey_matches_js() {
    check("journey.json", 6000, run);
}
