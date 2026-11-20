//! Holds the board's rules to the JS: conformance/fixtures/events/board.json, written by conformance/events/board.mjs.

mod common;

use std::collections::HashMap;

use common::{cases, check, f};
use serde_json::{json, Value};

use dfo_events::board::{chapter, ground, kill_law, kinds, model, timers, toasts, way};

fn to(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap()
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn pair(v: &Value, a: &str, b: &str) -> Option<(f64, f64)> {
    let o = v.as_object()?;
    Some((o.get(a).map_or(f64::NAN, f), o.get(b).map_or(f64::NAN, f)))
}
fn p3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

/// The candidates' names the JS drew, by seed, region and gender.
struct Names(HashMap<String, String>);
impl chapter::ResidentNames for Names {
    fn resident_name(&self, seed: u32, region: f64, female: bool) -> String {
        let key = format!("{seed}:{region}:{}", u8::from(female));
        self.0.get(&key).cloned().unwrap_or_else(|| panic!("no name drawn for {key}"))
    }
}

/// The host's facts as the fixture handed them: the kills' words by day, the boards' door, the provinces' names.
struct Host {
    gate: Value,
    serpent: Value,
    door: bool,
    provinces: Vec<String>,
}
impl Host {
    fn new(h: &Value) -> Self {
        static PROVINCES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
        let provinces = PROVINCES
            .get_or_init(|| {
                let all = cases("board.json");
                let row = all.iter().find(|c| c[0] == "provinceNames").unwrap();
                row[2].as_array().unwrap().iter().map(|n| s(n).to_string()).collect()
            })
            .clone();
        Self { gate: h["gateFell"].clone(), serpent: h["serpentFell"].clone(), door: h["door"] == true, provinces }
    }
}
fn fell(m: &Value, day: f64) -> Option<f64> {
    m.get(dfo_events::js::num_str(day)).and_then(Value::as_f64)
}
impl timers::TimerHost for Host {
    fn gate_fell_at(&self, day: f64) -> Option<f64> {
        fell(&self.gate, day)
    }
    fn serpent_fell_at(&self, day: f64) -> Option<f64> {
        fell(&self.serpent, day)
    }
    fn board_door(&self) -> bool {
        self.door
    }
    fn ketch_station_here(&self, _x: f64, _y: f64) -> Option<f64> {
        None
    }
    // The fixture runs with no localized region list, so the JS answers the fallback.
    fn province_name(&self, lane: f64, fallback: Option<&str>) -> String {
        fallback.map_or_else(|| self.provinces.get(lane as usize).cloned().unwrap_or_default(), String::from)
    }
}

#[test]
fn board() {
    let names = Names(
        cases("board.json").iter().find(|c| c[0] == "names").unwrap()[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (s(&e[0]).to_string(), s(&e[1]).to_string()))
            .collect(),
    );
    check("board.json", 1000, |name, a| match name {
        "kinds" => to(kinds::EVENT_KINDS
            .iter()
            .map(|k| {
                json!([k.id, k.label, k.row, k.single, kinds::event_kind_pref(k.id), kinds::event_kind_text(k.id)])
            })
            .collect::<Vec<_>>()),
        "boardKinds" => to(kinds::event_board_kinds()),
        "singleKinds" => to(kinds::event_single_kinds()),
        "consts" => json!([
            900_000.0,
            3,
            2,
            25_000.0,
            toasts::EVENT_TOAST_MS,
            toasts::EVENT_NOTE_MIN_MS,
            toasts::EVENT_TOASTS_SHOWN,
            toasts::EVENT_TOASTS_KEPT,
            toasts::EVENT_TOAST_NOTES,
            toasts::EVENT_NOTE_SAME_MS,
            toasts::EVENT_SEED_GRACE_MS,
            ground::EVENT_GROUND_M
        ]),
        "party" => to(way::party_text(s(&a[0]))),
        "more" => to(way::board_text::more(f(&a[0]))),
        "raidCount" => to(way::board_text::raid_count(f(&a[0]), f(&a[1]))),
        "eventWay" => to(way::event_way(pair(&a[0], "x", "y"), pair(&a[1], "px", "py"))),
        "announce" => announce_run(a),
        "toasts" => toast_run(&a[0]),
        "groundNear" => {
            let feet: Vec<[f64; 3]> = a[0].as_array().unwrap().iter().map(p3).collect();
            to(ground::ground_near(&feet, p3(&a[1]), f(&a[2])))
        }
        "groundAt" => {
            let mut g = ground::EventGround::default();
            g.set("a", Some(vec![[0.0, 0.0, 0.0]]));
            for e in a[0].as_array().unwrap() {
                g.set(s(&e[0]), Some(e[1].as_array().unwrap().iter().map(p3).collect()));
            }
            to(g.at(p3(&a[1]), ground::EVENT_GROUND_M))
        }
        "killConsts" => json!([
            kill_law::EVENT_ROLES,
            kill_law::EVENT_ROOM_MAX,
            kill_law::EVENT_ACCOUNT_MAX,
            kill_law::EVENT_HEALTH_MAX,
            kill_law::EVENT_STRIKERS_MAX,
            kill_law::EVENT_STANDING_MAX,
            kill_law::EVENT_ASKS_PER_WINDOW,
            kill_law::EVENT_ASKS_WINDOW_MS
        ]),
        "tagOk" => to(kill_law::event_tag_value_ok(Some(&a[0]))),
        "killFieldsOk" => to(kill_law::event_kill_fields_ok(&a[0])),
        "rollFactions" => {
            let mut ids: Vec<f64> = (0..500).map(f64::from).filter(|&i| chapter::is_roll_faction(i)).collect();
            ids.sort_by(f64::total_cmp);
            to(ids)
        }
        "seasonLines" => to(chapter::chapter_season_lines(&names, f(&a[0]), f(&a[1]), &a[2])),
        "backChoices" => to(chapter::chapter_back_choices(&names, f(&a[0]), f(&a[1]), &a[2])),
        "backedLine" => to(chapter::chapter_backed_line(&names, f(&a[0]), f(&a[1]), &a[2], f(&a[3]))),
        "provinceNames" => cases("board.json").iter().find(|c| c[0] == "provinceNames").unwrap()[2].clone(),
        "timerText" => to(timers::timer_text(f(&a[0]))),
        "groupOf" => to(timers::timer_group_of(s(&a[0]))),
        "timerRows" => to(timers::event_timer_rows(&a[0], &Host::new(&a[1]))),
        "timerGroups" => to(timers::timer_groups(&timers::event_timer_rows(&a[0], &Host::new(&a[1])))),
        "boardModel" => {
            let o = &a[2];
            let off: Vec<String> =
                o["off"].as_array().map(|v| v.iter().map(|k| s(k).to_string()).collect()).unwrap_or_default();
            let mut opts = model::BoardOptions::default();
            if o.is_object() {
                opts = model::BoardOptions {
                    soon_ms: f(&o["soonMs"]),
                    max: f(&o["max"]) as usize,
                    raids: f(&o["raids"]) as usize,
                };
            }
            to(model::event_board_model(&a[0], &Host::new(&a[1]), opts, &|k| !off.iter().any(|x| x == k)))
        }
        "localWhen" => to(timers::local_when_text(f(&a[0]), f(&a[1]), f(&a[2]))),
        "names" => cases("board.json").iter().find(|c| c[0] == "names").unwrap()[2].clone(),
        _ => panic!("unknown case {name}"),
    });
}

fn announce_rows(v: &Value) -> Vec<toasts::AnnounceRow> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|r| toasts::AnnounceRow {
            id: s(&r["id"]).into(),
            kind: s(&r["kind"]).into(),
            live: r["live"].as_bool().unwrap_or(false),
            since: f(&r["since"]),
            announce: r["announce"].as_bool().unwrap_or(false),
        })
        .collect()
}

thread_local! {
    static SEEN: std::cell::RefCell<Vec<(String, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The announcement reads run in order, one memory across them, as the fixture ran them.
fn announce_run(a: &[Value]) -> Value {
    let rows = announce_rows(&a[0]);
    let watch = a[1].as_f64();
    let on: Vec<String> = a[2].as_array().unwrap().iter().map(|k| s(k).to_string()).collect();
    SEEN.with(|seen| {
        let mut seen = seen.borrow_mut();
        let out = toasts::event_announcements(&rows, &mut seen, watch, &|k| on.iter().any(|o| o == k));
        json!({ "out": out, "seen": seen.iter().map(|(id, l)| json!([id, l])).collect::<Vec<_>>() })
    })
}

fn toast_run(script: &Value) -> Value {
    let mut t = toasts::EventToasts::default();
    let mut out = Vec::new();
    for step in script.as_array().unwrap() {
        let op = s(&step[0]);
        let r = match op {
            "announce" => Some(t.announce(s(&step[1]), s(&step[2]), s(&step[3]))),
            "note" => t.note(s(&step[1]), s(&step[2]), f(&step[3]), step[4].as_str()),
            "step" => {
                t.step(f(&step[1]));
                None
            }
            "take" => {
                t.take(f(&step[1]) as u64);
                None
            }
            "drop" => {
                t.drop_kind(s(&step[1]));
                None
            }
            "clear" => {
                t.clear();
                None
            }
            _ => panic!("op {op}"),
        };
        out.push(json!({ "r": r, "cards": t.cards(), "waiting": t.waiting() }));
    }
    to(out)
}
