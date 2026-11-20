//! Holds part a's champions, building hours and ambient text to the JS: each case in
//! conformance/fixtures/sysa/a_misc.json is `[name, args, answer]`, written by conformance/sysa/a_misc.mjs.

mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_sysa::ambient_text::{self as at, AmbientHost, AmbientSettings, AmbientText, Where};
use dfo_sysa::building_locks::{self as locks, DoorAsk, Staffing};
use dfo_sysa::champions as champ;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
fn b(v: &Value) -> bool {
    v == &json!(true)
}
fn mulberry(seed: f64) -> impl FnMut() -> f64 {
    let mut a = seed as u32;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

fn where_of(v: &Value) -> Where {
    let d = Where::default();
    let n = |k: &str, x: f64| v.get(k).and_then(Value::as_f64).unwrap_or(x);
    let t = |k: &str, x: bool| v.get(k).and_then(Value::as_bool).unwrap_or(x);
    Where {
        inside_dungeon: t("insideDungeon", d.inside_dungeon),
        dungeon_type: n("dungeonType", d.dungeon_type),
        in_location_rect: t("inLocationRect", d.in_location_rect),
        location_type: n("locationType", d.location_type),
        is_day: t("isDay", d.is_day),
        climate_index: n("climateIndex", d.climate_index),
        weather: v.get("weather").and_then(Value::as_str).unwrap_or(&d.weather).to_string(),
    }
}

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "champ.on" => json!(true),
        "champ.mark" => {
            let mut r = arr(&a[0]);
            let n = champ::mark_dungeon_champions(&mut r, common::f(&a[1]), true);
            json!([n, r])
        }
        "champ.apply" => {
            let mut e = a[0].clone();
            let ok = champ::apply_champion(&mut e, f(&a[1]), true);
            json!([ok, e])
        }
        "champ.struck" => {
            let h = champ::champion_struck(&a[0], b(&a[1]), f(&a[2]));
            num(h.unwrap_or_else(|| f(&a[0]["health"])))
        }
        "champ.proper" => json!(champ::proper_name(&a[0])),
        "champ.index" => json!(champ::champion_index(s(&a[0]))),
        "locks.hours" => {
            let h = locks::building_hours_state(f(&a[0]), f(&a[1]), f(&a[2]), b(&a[3]));
            let staffing = match h.staffing {
                None => Value::Null,
                Some(Staffing::Closed) => json!("closed"),
                Some(Staffing::Classic) => json!("classic"),
                Some(Staffing::OnlineShift) => json!("online-shift"),
            };
            json!({ "open": h.open, "classicOpen": h.classic_open, "staffing": staffing })
        }
        "locks.unlocked" => {
            let bld = &a[0];
            let g = a[1].as_object().map(|g| (b(&g["hallAccessAnytime"]), b(&g["isMember"])));
            json!(locks::building_is_unlocked(&DoorAsk {
                building_type: bld.get("buildingType").and_then(Value::as_f64),
                hour: f(&a[2]),
                holiday_id: f(&a[3]),
                online: b(&a[4]),
                house_owned: b(&a[5]),
                quest_building: false,
                faction_id: bld.get("factionId").and_then(Value::as_f64).unwrap_or(0.0),
                guild: g,
                owns_ship: b(&a[6]),
            }))
        }
        "locks.closed" => json!(locks::building_closed_text(f(&a[0]), a[1].as_str())),
        "locks.lock" => num(locks::building_lock_value(f(&a[0]))),
        "at.key" => {
            let key = at::ambient_text_key(&where_of(&a[0]), f(&a[1]), f(&a[2]));
            let has = at::bundled_texts().contains_key(&key);
            json!([key, has])
        }
        "at.settings" => {
            let g = a[0].clone();
            let st = at::read_ambient_text_settings(|k| g.get(k).cloned());
            json!({
                "textChance": num(st.text_chance),
                "stdInterval": num(st.std_interval),
                "postTextInterval": num(st.post_text_interval),
                "textDisplayTime": num(st.text_display_time)
            })
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn a_misc_matches_the_js() {
    let replays = ["champ.street", "champ.lines", "at.run"];
    let all = common::cases("a_misc.json");
    assert!(all.len() >= 1500, "a_misc.json shrank: {}", all.len());
    let mut failed = Vec::new();
    for c in all.iter().filter(|c| !replays.contains(&s(&c[0]))) {
        let (name, a, want) = (s(&c[0]), arr(&c[1]), &c[2]);
        let got = run(name, &a);
        if !same(&got, want) && failed.len() < 15 {
            failed.push(format!("{name}({a:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
}

fn replayed(name: &str) -> Vec<(Vec<Value>, Value)> {
    common::cases("a_misc.json")
        .into_iter()
        .filter(|c| c[0] == json!(name))
        .map(|c| (arr(&c[1]), c[2].clone()))
        .collect()
}

#[test]
fn street_champions_match_the_js() {
    let (_, rows) = replayed("champ.street").remove(0);
    let mut st = champ::StreetChampions::default();
    let mut hits = 0;
    for r in arr(&rows) {
        let feet = r[0].as_array().map(|p| [common::f(&p[0]), common::f(&p[1]), common::f(&p[2])]);
        // `Number('x') || 0` is 0, as f() reads 'x' as NaN and the roll reads NaN as 0
        let got = st.roll(feet, f(&r[1]), true);
        hits += usize::from(got.is_some());
        assert_eq!(json!(got), r[2], "street {r}");
    }
    assert!(hits > 5, "the street rolled too few champions to prove anything: {hits}");
}

#[test]
fn champion_lines_match_the_js() {
    for (a, want) in replayed("champ.lines") {
        let title = want.get(0).and_then(Value::as_str).and_then(|l| l.strip_suffix(" stands as a champion."));
        let got = champ::champion_lines(&a[0], title).map(|l| json!(l)).unwrap_or(Value::Null);
        assert_eq!(got, want, "lines {a:?}");
    }
}

#[test]
fn ambient_text_matches_the_js() {
    let runs = replayed("at.run");
    assert!(runs.len() >= 30);
    let mut said = 0;
    for (a, frames) in runs {
        let st = &a[1];
        let settings = AmbientSettings {
            text_chance: f(&st["textChance"]),
            std_interval: f(&st["stdInterval"]),
            post_text_interval: f(&st["postTextInterval"]),
            text_display_time: f(&st["textDisplayTime"]),
        };
        let mut rolls = mulberry(f(&a[0]));
        let mut clock = AmbientText::new();
        for fr in arr(&frames) {
            let w = where_of(&fr[1]);
            let host = AmbientHost {
                ready: true,
                paused: false,
                enabled: true,
                inside_building: b(&fr[2]),
                settings,
                at: &w,
                texts: at::bundled_texts(),
            };
            let got = clock.update(f(&fr[0]), &host, &mut rolls).map(|(t, _)| t);
            said += usize::from(got.is_some());
            assert_eq!(json!(got), fr[3], "ambient frame {fr}");
        }
    }
    assert!(said > 20);
}
