//! The captain's tree against the JS: conformance/fixtures/sysb/naval_captain.json.

mod common;

use common::{check, f, num};
use dfo_sysb::naval::captain_tree::*;
use serde_json::{json, Map, Value};

fn stats_of(v: &Value) -> Option<Stats> {
    v.as_object().map(|o| {
        let mut s = [0.0; 15];
        for (i, k) in CAPTAIN_STATS.iter().enumerate() {
            s[i] = o.get(*k).map_or(0.0, f);
        }
        s
    })
}
fn stats_json(s: &Stats) -> Value {
    Value::Object(CAPTAIN_STATS.iter().zip(s).map(|(k, v)| (k.to_string(), num(*v))).collect())
}
fn captain_json(c: Captain) -> Value {
    json!({ "xp": num(c.xp), "level": num(c.level), "points": num(c.points), "next": c.next.map(num) })
}

#[test]
fn naval_captain_matches_js() {
    check("naval_captain.json", 1500, |name, a| {
        match name {
        "captainXpOf" => num(captain_xp_of(&a[0])),
        "captainOf" => captain_json(captain_of(&a[0])),
        "xpForLevel" => num(xp_for_level(f(&a[0]))),
        "levelOf" => num(level_of(f(&a[0]))),
        "starPoints" => num(star_points(f(&a[0]))),
        "stars" => Value::Array(
            captain_stars()
                .iter()
                .map(|s| {
                    let st: Map<String, Value> = s.stats.iter().map(|(k, v)| (k.to_string(), num(*v))).collect();
                    json!({ "id": s.id, "sec": s.sec, "kind": s.kind, "stats": st, "pos": [num(s.pos[0]), num(s.pos[1])], "links": s.links })
                })
                .collect(),
        ),
        "edges" => Value::Array(captain_edges().iter().map(|(a, b)| json!([a, b])).collect()),
        "neighboursOf" => json!(neighbours_of(a[0].as_str().unwrap())),
        "heldStars" => json!(held_stars(&a[0], f(&a[1]))),
        "starStats" => stats_json(&star_stats(&a[0])),
        "takeable" => json!(takeable(&a[0], a[1].as_str().unwrap(), f(&a[2]))),
        "takesBack" => json!(takes_back(&a[0], a[1].as_str().unwrap())),
        "refundable" => json!(refundable(&a[0], a[1].as_str().unwrap())),
        "wayTo" => json!(way_to(&a[0], a[1].as_str().unwrap())),
        "statScale" => num(stat_scale(stats_of(&a[0]).as_ref(), a[1].as_str().unwrap())),
        "captainRefit" => {
            let r = a[0].as_object().map(|o| Refit {
                cargo: f(&o["cargo"]),
                speed: f(&o["speed"]),
                hull: f(&o["hull"]),
                guns: f(&o["guns"]),
                oars: 0.0,
                turn: 0.0,
            });
            match captain_refit(r, stats_of(&a[1]).as_ref()) {
                None => Value::Null,
                Some(r) => json!({ "cargo": num(r.cargo), "speed": num(r.speed), "hull": num(r.hull), "guns": num(r.guns), "oars": num(r.oars), "turn": num(r.turn) }),
            }
        }
        "captainWorth" => {
            let w = &a[0];
            let (r, m, h) = captain_worth(f(&w["reload"]), f(&w["mend"]), f(&w["hands"]), stats_of(&a[1]).as_ref());
            json!({ "reload": num(r), "mend": num(m), "hands": num(h) })
        }
        "struckGun" => {
            let gk = a[0].as_str().unwrap();
            let gun = dfo_sea::gunnery::gun_of(gk).unwrap();
            let g = struck_gun(gk, gun, a[1].as_str(), f(&a[2]), stats_of(&a[3]).as_ref());
            let x = g.gun;
            json!([num(x.speed), num(x.reload), num(x.radius), num(x.hull), num(x.sail), num(x.crew), g.fire_k.map(num)])
        }
        _ => panic!("unknown case {name}"),
    }
    });
}
