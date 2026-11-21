//! src/world/spawnedDungeons.js against the JS: conformance/fixtures/wrules/spawned.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::spawned::{self as s, SpawnLedger, SpawnRow};
use serde_json::{json, Value};

fn row(v: &Value) -> Option<SpawnRow> {
    let o = v.as_object()?;
    let n = |k: &str| o.get(k).map_or(f64::NAN, |x| if x.is_null() { f64::NAN } else { f(x) });
    Some(SpawnRow { seen: n("seen"), cleared: n("cleared") })
}

fn opt_row(r: Option<SpawnRow>) -> Value {
    r.map_or(Value::Null, |r| r.to_json())
}

fn ledger(script: &[Value]) -> Value {
    let mut l = SpawnLedger::new();
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    Value::Array(
        script
            .iter()
            .map(|step| {
                let a = step.as_array().unwrap();
                match a[0].as_str().unwrap() {
                    "note" => opt_row(l.note(&s(&a[1]), f(&a[2]))),
                    "clear" => opt_row(l.clear(&s(&a[1]), f(&a[2]))),
                    "has" => json!(l.has(&s(&a[1]), f(&a[2]))),
                    "expired" => json!(l.expired(&s(&a[1]), f(&a[2]))),
                    "merge" => json!(l.merge(&s(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
                    "wireRow" => l.wire_row(&s(&a[1])).map_or(Value::Null, |r| json!(r)),
                    "forget" => json!(l.forget(&s(&a[1]))),
                    "size" => json!(l.size()),
                    "toJSON" => l.to_json(),
                    "load" => json!(l.load(&a[1])),
                    op => panic!("unknown ledger op {op}"),
                }
            })
            .collect(),
    )
}

#[test]
fn spawned_dungeons_match_js() {
    check("spawned.json", 8870, |name, a| match name {
        "spawnRoll" => num(s::spawn_roll(f(&a[0]), f(&a[1]), f(&a[2]))),
        "spawnsDungeon" => json!(s::spawns_dungeon(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "isEliteSpawn" => json!(s::is_elite_spawn(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), f(&a[4]))),
        "spawnKept" => json!(s::spawn_kept(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]))),
        "pickTemplate" => json!(s::pick_template(f(&a[0]) as usize, f(&a[1]), f(&a[2]), f(&a[3]))),
        "spawnedMapId" => json!(s::spawned_map_id(f(&a[0]), f(&a[1]), f(&a[2]))),
        "spawnClearance" => num(s::spawn_clearance(f(&a[0]), f(&a[1]))),
        "dungeonSightLine" => json!(s::dungeon_sight_line(f(&a[0]), a[1].as_str().unwrap(), a[2].as_str().unwrap())),
        "mathRound" => num(dfo_worldrules::js::round(f(&a[0]))),
        "numText" => json!(dfo_worldrules::js::num_text(f(&a[0]))),
        "sightLineOf" => json!(s::sight_line_of(a[0].as_str().unwrap(), f(&a[1]), a[2].as_str().unwrap())),
        "consts" => json!([
            s::SPAWN_CHANCE,
            s::ELITE_CHANCE,
            s::ANY_SPAWN_CHANCE,
            s::SPAWN_KEEP,
            s::ELITE_FOE_MULTIPLIER,
            s::ELITE_HEALTH_SCALE,
            s::ELITE_DAMAGE_SCALE,
            s::ELITE_LOOT_DROP_MULT,
            s::ELITE_LOOT_QUALITY_MULT,
            s::ELITE_NAME_PREFIX,
            s::SALT_MAX,
            s::WORLD_SALT,
            s::BLOCK_M,
            s::SPAWN_CLEARANCE_M,
            s::CLEARED_TTL_MINUTES,
            s::GENERAL_TTL_MINUTES,
            s::REBIRTH_TTL_MINUTES
        ]),
        "spawnDeath" => num(s::spawn_death(row(&a[0]).as_ref())),
        "spawnTimes" => {
            let r = row(&a[0]);
            json!([s::spawn_reborn(r.as_ref(), f(&a[1])), s::spawn_expired(r.as_ref(), f(&a[1]))])
        }
        "spawnTemplates" => {
            let list = a[0].as_array().unwrap();
            json!(s::spawn_templates(list, &|id| id.as_f64() == Some(7.0)))
        }
        "ledger" => ledger(a[0].as_array().unwrap()),
        _ => panic!("unknown case {name}"),
    });
}
