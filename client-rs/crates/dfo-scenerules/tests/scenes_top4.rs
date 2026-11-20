//! A dungeon's identity, a kept copy's key, a vault as spoils, the arrival's set-down and the room base's place,
//! factors and piles against the JS: conformance/fixtures/scenerules/scenes_top4.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::js::round;
use dfo_scenerules::scenes::delve::delve_vault_served::vault_as_spoils;
use dfo_scenerules::scenes::super_dungeon::sd_copy_key_of;
use dfo_scenerules::scenes::top::arrival_set_down::ArrivalSetDown;
use dfo_scenerules::scenes::top::dungeon_identity::{dungeon_id_of, dungeon_identity, Ground};
use dfo_scenerules::scenes::top::room_base_roll::{elite_loot_options, loot_pile_markers, loot_place, LootPlace};
use dfo_scenerules::scenes::top::room_loot_host as rl;
use serde_json::{json, Value};

/// The fixture's fake collider: its hits read off the ray's numbers, as the .mjs writes it.
fn ray(from: [f64; 3], dir: [f64; 3], _max: f64) -> Option<(f64, bool)> {
    let s = from[0] * 7.0 + from[1] * 11.0 + from[2] * 3.0 + dir[0] * 13.0 + dir[1] * 17.0 + dir[2] * 19.0;
    let h = (round(s).abs() % 6.0) as i64;
    match h {
        0 => None,
        5 if from[0] < 0.0 => Some((f64::INFINITY, true)),
        _ => Some((1.0, h != 1)),
    }
}

fn set_down(script: &Value) -> Value {
    let mut a = ArrivalSetDown::default();
    let mut out = Vec::new();
    for op in script.as_array().unwrap() {
        match op[0].as_str().unwrap() {
            "reset" => {
                a.reset();
                out.push(Value::Null);
            }
            "hold" => {
                a.hold(op[1].as_array().unwrap(), op[2] == json!(true));
                out.push(Value::Null);
            }
            "unburied" => {
                let piles = op[1].as_array().unwrap().clone();
                let mut r = ray;
                let collider: Option<&mut dfo_scenerules::scenes::top::arrival_set_down::RayHit<'_>> =
                    if op[2] == json!(true) { Some(&mut r) } else { None };
                out.push(Value::Array(a.unburied(piles, collider)));
            }
            _ => {
                let feet = [f(&op[1][0]), f(&op[1][1]), f(&op[1][2])];
                let (mut drops, mut says) = (Vec::new(), Vec::new());
                let n = a
                    .land(feet, &mut |items, at| drops.push(json!([items, at.map(num)])), &mut |t| says.push(json!(t)));
                out.push(json!({ "n": n, "drops": drops, "says": says }));
            }
        }
    }
    Value::Array(out)
}

fn place_of(v: &Value) -> LootPlace {
    LootPlace {
        loot_key: v["lootKey"].as_str().unwrap().to_string(),
        super_tier: v["superTier"] == json!(true),
        elite: v["elite"] == json!(true),
        wild: v["wild"] == json!(true),
        ring: f(&v["ring"]),
    }
}

#[test]
fn scenes_top4_matches_js() {
    check("scenes_top4.json", 330, |name, a| match name {
        "dungeonIdOf" => num(dungeon_id_of(f(&a[0]))),
        "dungeonIdentity" => {
            let mut ground = |x: i64, y: i64| {
                (x != 5000).then(|| Ground { climate: ((x * 7 + y) % 13) as f64, region: (y.abs() % 71) as f64 })
            };
            // the fixture tags a NaN id: read it back as a number
            let mut loc = a[0].clone();
            loc["mapTableData"]["mapId"] = json!(f(&a[0]["mapTableData"]["mapId"]));
            if f(&a[0]["mapTableData"]["mapId"]).is_nan() {
                loc["mapTableData"]["mapId"] = json!("NaN");
            }
            let mut v = dungeon_identity(&loc, &mut ground).unwrap();
            v["id"] = num(f(&v["id"]));
            v
        }
        "sdCopyKeyOf" => json!(sd_copy_key_of(f(&a[0]))),
        "vaultAsSpoils" => json!(vault_as_spoils(a[0].as_array().unwrap())),
        "arrivalSetDown" => set_down(&a[0]),
        "lootPlace" => {
            let p =
                loot_place(Some(&a[0]).filter(|v| !v.is_null()), a[1] == json!(true), a[2] == json!(true), f(&a[3]));
            json!({ "lootKey": p.loot_key, "superTier": p.super_tier, "elite": p.elite, "wild": p.wild, "ring": num(p.ring) })
        }
        "eliteLootOptions" => elite_loot_options(Some(&a[0]).filter(|v| !v.is_null()), &place_of(&a[1])),
        "lootPileMarkers" => {
            let blocks = a[0].as_array().unwrap();
            json!(loot_pile_markers(blocks)
                .iter()
                .map(|p| {
                    let m = &blocks[p.block]["layout"]["markers"][p.marker];
                    json!({ "pos": p.pos.map(num), "isFixed": p.is_fixed, "stopKey": p.stop_key,
                        "position": m.get("position").cloned().unwrap_or(Value::Null) })
                })
                .collect::<Vec<_>>())
        }
        "roomLootWords" => json!([
            rl::ROOM_TAKEN_TEXT,
            rl::room_lapsed_text(),
            rl::loot_skew_text(),
            rl::ROOM_CLAIM_TIMEOUT_MS,
            rl::ROOM_PUT_RESAY_MS,
            rl::CLAIM_KEEP_MS,
            rl::CLAIMS_KEPT_MAX
        ]),
        _ => panic!("no case {name}"),
    });
}
