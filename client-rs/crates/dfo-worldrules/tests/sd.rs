//! The Abyss's rules against the JS: conformance/fixtures/wrules/sd.json (src/world/superDungeon/sdDungeon.js, src/world/superDungeon/sdSteps.js,
//! src/world/superDungeon/sdHall.js).

mod common;

use common::{check, f, num};
use dfo_worldrules::sd::dungeon::{
    scale_super_foe, sd_border_block, sd_return_stands, sd_rift_count, sd_rift_word, sd_through_stands,
    super_foe_level, timer_text, SdRecord, SD_END_RET, SD_END_RET_TO, SD_END_RIFT, SD_END_RIFT_TO, SD_ENTERED_KEY,
    SD_ENTERED_MAX, SD_FALLEN_KEY, SD_NO_MARK, SD_THROUGH_OPENS, SD_THROUGH_TITLE, SD_THROUGH_TO, SUPER_LOOT_OPTS,
};
use dfo_worldrules::sd::hall::{before_stone, handle_box, plaque_box, Aabb, SD_HALL_FLOORS, SD_ORRERY_MODE_B};
use dfo_worldrules::sd::steps::{
    breath_seen, cast_back_to, crumble_after, in_breath, in_void, span_at, Floor, SD_CAST_BACK_LOSS, SD_CHECKPOINTS,
    SD_COURSE_END, SD_STEPS_FLOORS, SD_VOID_Y,
};
use serde_json::{json, Value};

fn floor_json(fl: &Floor) -> Value {
    match *fl {
        Floor::Band { x, z0, z1, half_w } => {
            json!({ "kind": "band", "x": num(x), "z0": num(z0), "z1": num(z1), "halfW": num(half_w) })
        }
        Floor::Disc { x, z, r } => json!({ "kind": "disc", "x": num(x), "z": num(z), "r": num(r) }),
    }
}
fn aabb(b: Option<Aabb>) -> Value {
    b.map_or(Value::Null, |b| json!({ "min": b.min.map(num), "max": b.max.map(num) }))
}
fn rec_of(v: &Value) -> Option<SdRecord> {
    (!v.is_null()).then(|| SdRecord {
        s: f(&v["s"]),
        ph: v["ph"].as_str().unwrap_or("").into(),
        until: v.get("until").map_or(f64::NAN, f),
        fell_at: v.get("fellAt").filter(|x| !x.is_null()).map(f),
        in_at: v.get("inAt").filter(|x| !x.is_null()).map(f),
    })
}
/// A fixture index as a stone or plaque number (-1 reads as none).
fn idx(v: &Value) -> usize {
    v.as_u64().map_or(usize::MAX, |i| i as usize)
}

#[test]
fn sd_matches_js() {
    check("sd.json", 250, |name, a| match name {
        "superFoeLevel" => num(super_foe_level(f(&a[0]))),
        "scaleSuperFoe" => {
            let had = !a[1].is_null();
            let e = scale_super_foe(f(&a[0]), had.then(|| f(&a[1])));
            json!({ "maxHealth": num(e.max_health), "healthMult": num(e.health_mult), "health": num(e.health),
                "damageScale": num(e.damage_scale), "elite": e.elite })
        }
        "consts" => json!({
            "loot": { "lootDropMult": SUPER_LOOT_OPTS.loot_drop_mult, "lootQualityMult": SUPER_LOOT_OPTS.loot_quality_mult },
            "end": { "rift": SD_END_RIFT, "riftTo": SD_END_RIFT_TO, "ret": SD_END_RET, "retTo": SD_END_RET_TO },
            "noMark": SD_NO_MARK,
            "through": { "title": SD_THROUGH_TITLE, "to": SD_THROUGH_TO, "opens": SD_THROUGH_OPENS },
            "keys": [SD_ENTERED_KEY, SD_ENTERED_MAX, SD_FALLEN_KEY],
            "voidY": SD_VOID_Y, "castBack": SD_CAST_BACK_LOSS,
            "checkpoints": SD_CHECKPOINTS.iter().map(|c| json!({ "x": c.x, "y": c.y, "z": c.z, "r": c.r })).collect::<Vec<_>>(),
            "end2": SD_COURSE_END,
            "steps": SD_STEPS_FLOORS.iter().map(floor_json).collect::<Vec<_>>(),
            "hall": SD_HALL_FLOORS.iter().map(floor_json).collect::<Vec<_>>(),
            "modeB": SD_ORRERY_MODE_B,
        }),
        "border" => json!(sd_border_block(a[0].as_str().unwrap())),
        "rift" => {
            let rec = rec_of(&a[0]);
            let (s, now) = (f(&a[1]), f(&a[2]));
            let (entered, fallen) = (a[3].as_bool().unwrap(), a[4].as_bool().unwrap());
            json!({
                "word": sd_rift_word(rec.as_ref(), s, now, entered, fallen),
                "count": sd_rift_count(rec.as_ref(), s, now),
                "ret": sd_return_stands(rec.as_ref(), s, now),
                "through": sd_through_stands(rec.as_ref(), s, now),
            })
        }
        "timerText" => json!(timer_text(f(&a[0]))),
        "steps" => {
            json!({ "span": span_at(f(&a[0]), &SD_CHECKPOINTS), "breath": in_breath(f(&a[0]), &SD_CHECKPOINTS, SD_COURSE_END) })
        }
        "crumbleAfter" => {
            let c = crumble_after((!a[0].is_null()).then(|| f(&a[0])));
            json!({ "drop": num(c.drop), "whole": c.whole, "shaking": c.shaking })
        }
        "breathSeen" => {
            let (dir, k) = breath_seen(f(&a[0]));
            json!({ "dir": num(dir), "k": num(k) })
        }
        "inVoid" => json!(in_void(f(&a[0]))),
        "castBackTo" => {
            let cps = if a.len() > 1 { &[][..] } else { &SD_CHECKPOINTS[..] };
            json!(cast_back_to(f(&a[0]), cps).map(|p| p.map(num)))
        }
        "handleBox" => aabb(handle_box(idx(&a[0]), f(&a[1]))),
        "plaqueBox" => aabb(Some(plaque_box(idx(&a[0])))),
        "beforeStone" => json!(before_stone(idx(&a[0]), f(&a[1]), f(&a[2]))),
        _ => panic!("unknown case {name}"),
    });
}
