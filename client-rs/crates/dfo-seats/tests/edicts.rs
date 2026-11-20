//! The held seat as the client lives it (src/systems/seatEdicts.js) against the JS (conformance/fixtures/seats/edicts.json): a
//! scripted host - its seats, where the player stands, the clocks - and what each of the edicts' reads and asks answers.
mod common;

use std::cell::Cell;

use common::{check, f, num, untag};
use dfo_seats::edicts::{self, EdictsHost, SeatEdicts};
use serde_json::{json, Value};

struct Host {
    seats: Vec<Value>,
    here: f64,
    guild: Option<String>,
    minutes: f64,
    tide: String,
    now: Cell<f64>,
}
impl EdictsHost for Host {
    fn seat_at(&self, map_id: &Value) -> Option<Value> {
        self.seats.iter().find(|s| s["key"].as_f64().is_some() && s["key"].as_f64() == map_id.as_f64()).cloned()
    }
    fn here(&self) -> Value {
        json!(self.here)
    }
    fn seats(&self) -> Vec<Value> {
        self.seats.clone()
    }
    fn guild_id(&self) -> Option<String> {
        self.guild.clone()
    }
    fn minutes(&self) -> f64 {
        self.minutes
    }
    /// The fixture's map: west of 0 Skyrim, from 50000 Morrowind, a strip of the Bay's north Orsinium, else Wayrest.
    fn region_at(&self, px: f64, py: f64) -> f64 {
        if px < 0.0 {
            64.0
        } else if px >= 50000.0 {
            65.0
        } else if py < 150.0 {
            26.0
        } else {
            23.0
        }
    }
    fn tide_at(&self, _region: f64) -> String {
        self.tide.clone()
    }
    fn now_ms(&self) -> f64 {
        self.now.get()
    }
}

fn asks(a: edicts::CampAsk) -> Value {
    json!([a.orc_camp.map(|(site, r)| json!([site, num(r)])), a.claim.map(|(site, r, _)| json!([site, num(r)]))])
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "bountyPaidText" => json!([edicts::bounty_paid_text(f(&a[0])), edicts::bounty_den_paid_text(f(&a[0]))]),
        "lairDenOf" => json!(edicts::lair_den_of(Some(&a[0]).filter(|c| !c.is_null()))),
        "isNight" => json!(edicts::is_night(f(&a[0]))),
        "edictsRun" => {
            let h = &a[0];
            let host = Host {
                seats: a[1].as_array().unwrap().clone(),
                here: f(&h["here"]),
                guild: h["guild"].as_str().map(str::to_string),
                minutes: f(&h["minutes"]),
                tide: h["tide"].as_str().unwrap_or("calm").into(),
                now: Cell::new(1e6),
            };
            let mut ed = SeatEdicts::new();
            let mut out = Vec::new();
            let mut towns = host.seats.clone();
            towns.push(Value::Null);
            for town in &towns {
                let (said, _) = ed.arrived(&host, Some(town).filter(|t| !t.is_null()));
                out.push(json!(["arrived", town.get("key"), said, ed.festive(&host)]));
            }
            for m in [102.0, 103.0, 105.0, 3405.0, 104.0, 999.0] {
                out.push(json!(["shop", m, num(ed.shop_factor(&host, &json!(m)))]));
            }
            for m in [0.0, 300.0, 700.0, 1100.0, 1439.0] {
                out.push(json!(["guard", m, num(ed.guard_level_bonus(&host, m)), num(ed.crime_factor(&host))]));
            }
            for (x, y) in [(400.0, 300.0), (-1200.0, 40000.0), (55.0, 60.0), (90000.0, 50000.0), (480.0, 210.0)] {
                out.push(json!(["at", x, y, ed.bounty_at(&host, x, y), ed.orcs_at(&host, x, y)]));
            }
            for site in [
                "camp:55:60",
                "camp:-1200:40000",
                "den:lair:55:60",
                "den:lair:55:60",
                "den:hideout:56:61",
                "camp:x",
                "camp:400:300",
            ] {
                out.push(json!(["camp", site, asks(ed.camp_cleared(&host, site))]));
                host.now.set(host.now.get() + 60.0 * 1000.0);
            }
            host.now.set(host.now.get() + 11.0 * 60.0 * 1000.0);
            out.push(json!(["camp", "den:lair:55:60", asks(ed.camp_cleared(&host, "den:lair:55:60"))]));
            out.push(json!(["den", "lair", 55, 60, asks(ed.den_cleared(&host, "lair", 55.0, 60.0))]));
            out.push(json!(["den", "x", 55, 60, asks(ed.den_cleared(&host, "x", 55.0, 60.0))]));
            Value::Array(out)
        }
        other => panic!("no Rust for {other}"),
    }
}

#[test]
fn edicts_match_the_js() {
    check("edicts.json", 20, |n, a| run(n, &a.iter().map(untag).collect::<Vec<_>>()));
}
