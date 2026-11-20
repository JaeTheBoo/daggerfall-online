//! A home's rooms to rent, its words and scene, and the seats' book's chat words and seat clock against the JS
//! (conformance/fixtures/seats/rent.json).
mod common;

use common::{check, f, num, untag};
use dfo_seats::home_rent as r;
use dfo_seats::seat_book::{self as book, SeatClock, SeatCommand};
use serde_json::{json, Value};

fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn o(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}
fn command(c: Option<SeatCommand>) -> Value {
    match c {
        None => Value::Null,
        Some(SeatCommand::Op { op, key }) => json!({ "op": op, "key": key }),
        Some(SeatCommand::Usage(u)) => json!({ "error": u }),
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "goldSum" => {
            let n = f(&a[0]);
            json!([r::gold_sum(n), r::rent_row_label(n), r::rent_short_line(n)])
        }
        "accountWords" => r::account_words(a[0] == true).into(),
        "homeSceneName" => r::home_scene_name(f(&a[0]), a[1].as_str().unwrap()).into(),
        "rentDayWords" => {
            let d = f(&a[0]);
            json!([
                r::rent_tenant_label(d),
                r::rent_welcome_line(d),
                r::rent_done_line(3.0, d),
                r::rent_confirm_lines(3.0, d, 50.0),
                r::rent_days_lines(d, 1500.0)
            ])
        }
        "rentPickLines" => json!(r::rent_pick_lines(a[0].as_str().unwrap())),
        "rentFullLine" => r::rent_full_line().into(),
        "homeBedIsMine" => json!(r::home_bed_is_mine(o(&a[0]), f(&a[1]))),
        "rentDayRows" => json!(r::rent_day_rows(o(&a[0]), f(&a[1]))),
        "rentNoneLine" => r::rent_none_line(a[0].as_array().unwrap(), f(&a[1])).into(),
        "rentable" => json!(r::rentable(a[0].as_array().unwrap())),
        "rentPriceStep" => num(r::rent_price_step(f(&a[0]), f(&a[1]))),
        "rentRowSub" => r::rent_row_sub(o(&a[0]), a[1] == true, f(&a[2])).into(),
        "rentAnchorOfRoom" => r::rent_anchor_of_room(v3(&a[0]), v3(&a[1]))
            .map_or(Value::Null, |p| json!([num(p[0]), num(p[1]), num(p[2])])),
        "rentRoomsView" => {
            let found: Vec<r::FoundRoom> = a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| r::FoundRoom { id: f(&x["id"]), name: x["name"].as_str().unwrap().into(), eye: v3(&x["eye"]) })
                .collect();
            let room_of = |p: [f64; 3]| {
                found
                    .iter()
                    .find(|x| {
                        let d = [x.eye[0] - p[0], x.eye[1] - p[1], x.eye[2] - p[2]];
                        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= 3.0
                    })
                    .map(|x| x.id)
            };
            let rows = r::rent_rooms_view(&found, a[1].as_array().unwrap(), room_of, v3(&a[2]));
            Value::Array(
                rows.into_iter()
                    .map(|x| {
                        json!({ "id": x.id, "name": x.name, "eye": x.eye, "offer": x.offer, "number": x.number,
                            "offerable": x.offerable })
                    })
                    .collect(),
            )
        }
        "parseSeatCommand" => {
            let t = a[0].as_str().unwrap();
            let siege = regex_free_swap(t);
            json!([command(book::parse_seat_command(t)), command(book::parse_siege_command(&siege))])
        }
        "seatClock" => {
            let mut c = SeatClock::default();
            Value::Array(
                a[0].as_array()
                    .unwrap()
                    .iter()
                    .map(|s| {
                        let t = f(&s[1]);
                        match s[0].as_str().unwrap() {
                            "live" => json!(c.live(t)),
                            "heard" => {
                                c.heard(t);
                                Value::Null
                            }
                            _ => {
                                c.frame(t);
                                Value::Null
                            }
                        }
                    })
                    .collect(),
            )
        }
        other => panic!("no Rust for {other}"),
    }
}
/// The fixture's siege line: its first "seat" made "siege" and its first "strike" "void", any case.
fn regex_free_swap(t: &str) -> String {
    let swap = |s: &str, from: &str, to: &str| match s.to_lowercase().find(from) {
        Some(i) => format!("{}{to}{}", &s[..i], &s[i + from.len()..]),
        None => s.to_string(),
    };
    swap(&swap(t, "seat", "siege"), "strike", "void")
}

#[test]
fn rent_and_book_match_the_js() {
    check("rent.json", 80, |n, a| run(n, &a.iter().map(untag).collect::<Vec<_>>()));
}
