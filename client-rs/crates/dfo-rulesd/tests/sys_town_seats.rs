//! townSeats.js: the seats off the locations, the regions' powers, the seats past the Bay, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::town::seats::*;
use netkit::f;
use serde_json::{json, Value};

fn book_json(b: &SeatsBook) -> Value {
    json!({
        "list": b.list(),
        "powers": b.powers.iter().map(|(r, k)| json!([r, k])).collect::<Vec<_>>(),
        "extra": b.extra.iter().map(|(s, k)| json!([s, k])).collect::<Vec<_>>(),
        "version": b.version,
    })
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

#[test]
fn town_seats() {
    let mut book = SeatsBook::default();
    common::check("sys_town_seats.json", 120, |name, args| match name {
        "hasPalace" => json!(has_palace(&args[0])),
        "seatOfLocation" => json!(seat_of_location(&args[0], &default_region_name, &|_| false)),
        "derive" => {
            let locs = arr(&args[0]);
            if args[1] == "hub3" {
                book = derive_town_seats(&locs, &default_region_name, &|_| true, &|k| k % 3 == 0);
                book_json(&book)
            } else {
                let b = derive_town_seats(
                    &locs,
                    &default_region_name,
                    &|l| l["name"].as_str() != Some("Glenpoint"),
                    &|_| false,
                );
                book_json(&b)
            }
        }
        "tamrielSeatsOf" => json!(tamriel_seats_of(&arr(&args[0]), &arr(&args[1]))),
        "replace" => {
            replace_seats(&mut book, args[0].as_str().unwrap(), &arr(&args[1]));
            book_json(&book)
        }
        "pixel" => json!(seat_at_pixel(&book, f(args, 0), f(args, 1))),
        "seatAtMapId" => json!(seat_at_map_id(&book, args.first())),
        "totals" => {
            if args.is_empty() {
                seat_totals(&book.list())
            } else {
                let tam = tamriel_seats_of(
                    &[
                        json!({ "key": 900001, "name": "Solitude", "region": 64, "px": 1500, "py": 300 }),
                        json!({ "key": 900002, "name": "Mournhold", "region": 66, "px": 3700, "py": 900 }),
                        json!({ "key": 900003, "name": " ", "region": 66, "px": 1, "py": 1 }),
                    ],
                    &[
                        json!({ "key": 900010, "name": "Whiterun", "region": 64, "px": 1700, "py": 500 }),
                        json!({ "key": 900011, "name": "Bad", "region": 999, "px": 1, "py": 1 }),
                        json!({ "key": 900012, "name": "Riften", "region": 64, "px": 1900.5, "py": 600 }),
                        json!({ "key": 900013, "name": "Daggerfall Two", "region": 17, "px": 5, "py": 5 }),
                    ],
                );
                seat_totals(&tam.iter().collect::<Vec<_>>())
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
