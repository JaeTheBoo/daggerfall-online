//! src/systems/quest/clock.js's leftovers held to the JS (`conformance/rulesd/quest_clock.mjs`).

mod common;
mod netkit;
mod quest_kit;

use std::collections::HashMap;

use dfo_quest::resource::Site;
use dfo_rulesd::systems::quest::clock_rules as c;
use serde_json::{json, Map, Value};

use common::{f, num};

struct Stand {
    player: (i64, i64),
    factions: HashMap<i32, i32>,
}

const LOCS: [(&str, &str, f64, f64); 4] = [
    ("Daggerfall", "Daggerfall", 32768.0 * 207.0 + 5.0, 32768.0 * (499.0 - 213.0) + 9.0),
    ("Wayrest", "Wayrest", 32768.0 * 840.0 + 1.0, 32768.0 * (499.0 - 301.0)),
    ("Sentinel", "Sentinel", 32768.0 * 90.0, 32768.0 * (499.0 - 340.0)),
    ("Daggerfall", "Ruins", 32768.0 * 210.0, 32768.0 * (499.0 - 240.0)),
];

impl c::TripWorld for Stand {
    fn player_pixel(&self) -> (i64, i64) {
        self.player
    }
    fn location_coords(&self, region: &str, location: &str) -> Option<(f64, f64)> {
        LOCS.iter().find(|l| l.0 == region && l.1 == location).map(|l| (l.2, l.3))
    }
    fn region_name(&self, region: i32) -> Option<String> {
        let n = match region {
            17 => "Daggerfall",
            19 => "Wayrest",
            20 => "Sentinel",
            61 => "Skyrim",
            _ => return None,
        };
        Some(n.to_string())
    }
    fn faction_region(&self, faction_id: i32) -> Option<i32> {
        self.factions.get(&faction_id).copied()
    }
    fn climate_index(&self, x: i64, y: i64) -> i64 {
        224 + (x + y) % 7
    }
}

fn travel(args: &[Value]) -> Value {
    let mut q = quest_kit::parse(netkit::st(args, 0)).expect("parse");
    for (name, sd) in args[1].as_object().unwrap() {
        let place = q.resource_mut(name).and_then(|r| r.place_mut()).unwrap();
        place.site = Some(Site {
            region_name: sd["regionName"].as_str().unwrap().into(),
            location_name: sd["locationName"].as_str().unwrap().into(),
            world_pixel: sd["worldPixel"].as_array().map(|p| (f(&p[0]), f(&p[1]))),
            ..Site::default()
        });
    }
    let mut factions = HashMap::new();
    for (i, (name, p)) in args[2].as_object().unwrap().iter().enumerate() {
        let person = q.resource_mut(name).and_then(|r| r.person_mut()).unwrap();
        person.is_individual = p["individual"].as_bool().unwrap();
        person.individual_at_home = p["atHome"].as_bool().unwrap();
        person.faction_id = Some(5000 + i as i32);
        factions.insert(5000 + i as i32, f(&p["region"]) as i32);
    }
    let pl = args[3].as_array().unwrap();
    let w = Stand { player: (f(&pl[0]) as i64, f(&pl[1]) as i64), factions };
    let mut out = Map::new();
    out.insert("all".into(), json!(c::travel_time_seconds(&q, None, true, false, &w)));
    out.insert("allHome".into(), json!(c::travel_time_seconds(&q, None, true, true, &w)));
    out.insert("allOneWay".into(), json!(c::travel_time_seconds(&q, None, false, true, &w)));
    for r in q.resources.iter().filter(|r| r.place().is_some()) {
        let n = &r.symbol.name;
        out.insert(format!("one:{n}"), json!(c::travel_time_seconds(&q, Some(n), true, false, &w)));
        out.insert(format!("way:{n}"), json!(c::travel_time_seconds(&q, Some(n), false, false, &w)));
    }
    Value::Object(out)
}

#[test]
fn clock_rules_match_the_js() {
    common::check("quest_clock.json", 600, |name, args| match name {
        "consts" => json!([c::PLAYED_STEP_MAX_SECONDS, c::ONLINE_DELAY_SECONDS]),
        "clockCounts" | "waveIsAwaited" => {
            let q = quest_kit::parse(netkit::st(args, 0)).expect("parse");
            let mut out = Map::new();
            for r in &q.resources {
                let n = r.symbol.name.clone();
                if name == "clockCounts" && r.clock().is_some() {
                    out.insert(n, json!(c::clock_counts(&q, &r.symbol.name)));
                } else if name == "waveIsAwaited" && r.foe().is_some() {
                    out.insert(n, json!(c::wave_is_awaited(&q, &r.symbol.name)));
                }
            }
            if name == "clockCounts" {
                out.insert("nosuchclock".into(), json!(c::clock_counts(&q, "nosuchclock")));
            } else {
                out.insert(String::new(), json!(c::wave_is_awaited(&q, "")));
                out.insert("nosuchfoe".into(), json!(c::wave_is_awaited(&q, "nosuchfoe")));
            }
            Value::Object(out)
        }
        "charge" => num(c::charge_seconds(f(&args[0]), f(&args[1]), f(&args[2]), f(&args[3]), f(&args[4]))),
        "raisedSince" => num(c::raised_since(f(&args[0]), f(&args[1]))),
        "live" => num(c::live_remaining_seconds(
            netkit::b(args, 0),
            netkit::b(args, 1),
            f(&args[2]),
            netkit::b(args, 3),
            f(&args[4]),
        )),
        "tick" => {
            let (left, ran) = c::tick_remaining(f(&args[0]), netkit::b(args, 1), f(&args[2]));
            json!([num(left), ran])
        }
        "days" => json!(c::days_macro(netkit::b(args, 0), netkit::b(args, 1), f(&args[2]), f(&args[3]))),
        "travel" => travel(args),
        _ => panic!("unknown case {name}"),
    });
}
