//! src/systems/campEncounters.js: the anchor, the window, the rolls and the groups, against the JS.

mod common;
mod netkit;

use dfo_rulesd::systems::camp_encounters::*;
use dfo_sea::js::Mulberry32;
use dfo_sysa::encounters::EncounterCtx;
use netkit::{a, f};
use serde_json::{json, Value};

fn ctx_of(v: &Value) -> EncounterCtx {
    let o = |k: &str| v.get(k).filter(|x| !x.is_null()).map(common::f);
    let b = |k: &str| v.get(k).and_then(Value::as_bool).unwrap_or(false);
    EncounterCtx {
        climate_index: o("climateIndex"),
        player_level: o("playerLevel"),
        game_minutes: o("gameMinutes").unwrap_or(f64::NAN),
        sky_minutes: o("skyMinutes"),
        inside: b("inside"),
        in_location_rect: b("inLocationRect"),
        prevent_enemy_spawns: b("preventEnemySpawns"),
        underwater: b("underwater"),
        dungeon_type: o("dungeonType"),
        ..Default::default()
    }
}
fn group(g: Option<CampGroup>) -> Value {
    g.map_or(Value::Null, |g| {
        json!({ "kind": g.kind, "mobileTypes": g.mobile_types, "spacing": g.spacing, "alertRadius": g.alert_radius,
            "minDistance": g.min_distance, "maxDistance": g.max_distance, "bearingDegrees": g.bearing_degrees })
    })
}
fn die(seed: f64) -> impl FnMut() -> f64 {
    let mut m = Mulberry32::new(seed as u32);
    move || m.next_f64()
}

#[test]
fn camp_encounters() {
    common::check("sys_camp_encounters.json", 1000, |name, args| match name {
        "window" => json!(camp_window_minutes()),
        "factionOf" => json!(faction_of(f(args, 0) as i64)),
        "campWindowOpen" => json!(camp_window_open(f(args, 0))),
        "rollCampKind" => json!(roll_camp_kind(f(args, 0))),
        "campGroupBearings" => json!(camp_group_bearings(f(args, 0) as usize)),
        "campAnchorSpot" => {
            let p = &args[0];
            let ground =
                |x: f64, z: f64| if x > 1e4 { f64::NAN } else { dfo_motor::jsmath::sin(x / 50.0) * 3.0 + z / 100.0 };
            let spot = camp_anchor_spot(
                [common::f(&p[0]), common::f(&p[1]), common::f(&p[2])],
                f(args, 1),
                f(args, 2),
                &ground,
                MIN_CAMP_SPAWN_DISTANCE,
                MAX_CAMP_SPAWN_DISTANCE,
                &mut die(f(args, 4)),
                a(args, 3).filter(|v| !v.is_null()).map_or(f64::NAN, common::f),
            );
            json!(spot)
        }
        "rollGroupComposition" => {
            let size = a(args, 1).map(common::f);
            group(roll_group_composition(&ctx_of(&args[0]), size, &classic_table, &mut die(f(args, 2))))
        }
        "rollCampEncounter" => group(roll_camp_encounter(&ctx_of(&args[0]), &classic_table, &mut die(f(args, 1)))),
        "rollCampEncounterOnChunkLoad" => {
            group(roll_camp_encounter_on_chunk_load(&ctx_of(&args[0]), &classic_table, &mut die(f(args, 1))))
        }
        "rollCampEncountersOnChunkLoad" => {
            let out = roll_camp_encounters_on_chunk_load(
                &ctx_of(&args[0]),
                &classic_table,
                &mut die(f(args, 1)),
                f(args, 2) as usize,
            );
            out.map_or(Value::Null, |v| Value::Array(v.into_iter().map(|g| group(Some(g))).collect()))
        }
        _ => panic!("unknown case {name}"),
    });
}
