//! The Season book's model against the JS: conformance/fixtures/rulesc/b_season_book.json.

mod common;

use common::{f, num};
use dfo_rulesc::systems::season_book as b;
use serde_json::{json, Value};

fn seat(s: &b::SeatSeason) -> Value {
    json!({ "n": num(s.n), "week": num(s.week), "weeks": num(s.weeks), "endMs": num(s.end_ms), "trial": s.trial,
        "month": s.month, "numeral": s.numeral })
}

#[test]
fn season_book() {
    common::check("b_season_book.json", 100, |name, a| match name {
        "realmSeasonAt" => {
            let r = b::realm_season_at(f(&a[0]));
            json!({ "n": num(r.n), "day": num(r.day), "days": num(r.days), "startMs": num(r.start_ms), "endMs": num(r.end_ms) })
        }
        "seatSeasonAt" => {
            b::seat_season_at(f(&a[0]), a[1].as_f64(), a[2].as_bool().unwrap()).map_or(Value::Null, |s| seat(&s))
        }
        "seatSeasonTitle" => {
            json!(b::seat_season_title(&b::seat_season_at(f(&a[0]), a[1].as_f64(), a[2].as_bool().unwrap()).unwrap()))
        }
        "arenaStanding" => json!(b::arena_standing(&a[0])),
        "spireStanding" => json!(b::spire_standing(&a[0])),
        "ladderStanding" => json!(b::ladder_standing(&a[0])),
        "seaStanding" => json!(b::sea_standing(Some(&a[0]), f(&a[1]))),
        "seasonBookModel" => {
            let fest = a[1].as_array().map(|x| (f(&x[0]), f(&x[1])));
            b::season_book_model(&a[0], fest, a[2].as_bool().unwrap())
        }
        _ => panic!("unknown case {name}"),
    });
}
