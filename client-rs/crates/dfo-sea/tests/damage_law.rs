//! Holds `dfo_sea::damage`, `dfo_sea::law` and the battery weights to src/systems/naval/navalDamage.js, src/net/sea/seaBountyLaw.js, src/net/sea/seaSeasonLaw.js
//! and src/systems/naval/navalShips.js (`fixtures/sea/damage.json`, `boards.json`).
mod common;

use common::*;
use dfo_sea::damage::*;
use dfo_sea::gunnery::{gun_of, load_of, ship_battery_weight, shot_gun};
use dfo_sea::law::*;
use serde_json::{json, Value};

#[test]
fn the_damage_matches_the_js() {
    let t = load("tables.json");
    let tough = t["toughness"].as_array().unwrap();
    for (k, r) in [SHIP_TOUGHNESS, PLAYER_CREW_TOUGHNESS, BARREL_BURN_PER_SECOND, BARREL_BURN].iter().enumerate() {
        bits(*r, &tough[k], "toughness");
    }
    for (i, c) in load("damage.json").as_array().unwrap().iter().enumerate() {
        let x = &c["in"];
        let what = format!("damage {i}");
        let kind = x["gunKind"].as_str().unwrap();
        let shot = x["shot"].as_str();
        let gun = shot_gun(kind, gun_of(kind).unwrap(), shot);
        let row = [
            gun.speed,
            gun.min_el,
            gun.max_el,
            gun.reload,
            gun.yaw_spread,
            gun.pitch_spread,
            gun.radius,
            gun.hull,
            gun.sail,
            gun.crew,
        ];
        for (k, r) in row.iter().enumerate() {
            bits(*r, &c["gun"][k], &format!("{what} gun[{k}]"));
        }
        assert_eq!(json!(load_of(kind, shot)), c["load"], "{what}");
        assert_eq!(json!(hit_zone(dec(&x["over"]))), c["zoneOf"]);
        let (roll, pitch) = sink_angles(dec(&x["seed"]) as i64, dec(&x["k"]));
        bits(roll, &c["sink"]["roll"], &what);
        bits(pitch, &c["sink"]["pitch"], &what);
        bits(sink_depth(dec(&x["under"]), dec(&x["k"])), &c["depth"], &what);
        let (hp, s) = fire_of(true);
        bits(hp, &c["fire"][0]["hp"], &what);
        bits(s, &c["fire"][0]["t"], &what);
        let (hp, s) = fire_of(false);
        bits(hp, &c["fire"][1]["hp"], &what);
        bits(s, &c["fire"][1]["t"], &what);
        let (h, sl, cr) = shot_damage(
            &gun,
            x["zone"].as_str().unwrap(),
            x["braced"].as_bool().unwrap(),
            dec(&x["roll"]),
            dec(&x["tough"]),
            dec(&x["weight"]),
        );
        bits(h, &c["shotDamage"]["hull"], &format!("{what} hull"));
        bits(sl, &c["shotDamage"]["sail"], &format!("{what} sail"));
        bits(cr, &c["shotDamage"]["crew"], &format!("{what} crew"));
    }
}

#[test]
fn the_battery_weights_match_the_js() {
    // src/systems/naval/navalShips.js shipBatteryWeight for hulls 0..5, each side, a player's and a captain's (the fixture's own run)
    let js = [
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        [1.2, 1.0, 1.2, 1.0, 1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        [1.4, 1.4, 1.4, 1.4, 1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    ];
    for (h, row) in js.iter().enumerate() {
        let mut k = 0;
        for side in ["starboard", "port", "bow", "stern"] {
            for player in [true, false] {
                assert_eq!(ship_battery_weight(h as i64, side, player), row[k], "hull {h} {side} {player}");
                k += 1;
            }
        }
    }
}

#[test]
fn the_boards_match_the_js() {
    for (i, c) in load("boards.json").as_array().unwrap().iter().enumerate() {
        let to = |v: Option<Value>| v.unwrap_or(Value::Null);
        assert_same(
            &to(read_sea_board(&c["board"]).map(|b| serde_json::to_value(b).unwrap())),
            &c["read"],
            &format!("board {i}"),
        );
        assert_same(
            &to(read_sea_season_board(&c["season"]).map(|b| serde_json::to_value(b).unwrap())),
            &c["seasonRead"],
            &format!("season board {i}: {}", c["season"]),
        );
        assert_eq!(sea_bounty_gold_ok(&c["gold"]), c["goldOk"].as_bool().unwrap(), "gold {}", c["gold"]);
        assert_eq!(sea_bounty_rid_ok(c["rid"].as_str().unwrap()), c["ridOk"].as_bool().unwrap(), "rid {}", c["rid"]);
    }
}
