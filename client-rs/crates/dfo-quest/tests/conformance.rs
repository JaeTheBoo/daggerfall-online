//! The JS quest engine's fixtures (`conformance/quest.fixture.mjs`) replayed through the Rust engine: every quest's
//! parse, and a scripted run's state, popups and effects tick by tick.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::action::Action;
use dfo_quest::resource::{Marker, Resource, ResourceKind, Scope, Site};
use dfo_quest::{Dice, Machine, Quest, QuestTables, Token, World};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fixture(name: &str) -> Value {
    let path = root()
        .join("client-rs/conformance/fixtures/quest")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (run `node conformance/run-all.mjs` in client-rs first)",
            path.display()
        )
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A vendored quest's lines as the harness reads them: BOM dropped, split on `\r?\n`.
fn vendor_lines(name: &str) -> Vec<String> {
    let path = root().join(format!("vendor/dfu-quests/Quests/{name}.txt"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let text = String::from_utf8_lossy(&bytes);
    text.strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect()
}

/// The draws the parts this engine leaves to others make (the item mint, NPC names, macro gods): skipped.
const UNMODELLED: [&str; 3] = ["item._createItem", "item._templateItem", "questMacros.god"];

#[derive(Default)]
struct TapeState {
    queues: HashMap<String, VecDeque<f64>>,
    used: Vec<String>,
}

#[derive(Clone, Default)]
struct Tape(Rc<RefCell<TapeState>>);

impl Dice for Tape {
    fn draw(&mut self, site: &str) -> f64 {
        let mut s = self.0.borrow_mut();
        s.used.push(site.to_string());
        s.queues
            .get_mut(site)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }
}

struct Recorder {
    now: f64,
    events: Vec<Value>,
    name: String,
    lines: Vec<String>,
}

impl World for Recorder {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn message_shown(
        &mut self,
        _: u64,
        id: i32,
        immediate: bool,
        once: bool,
        variant: Option<usize>,
    ) {
        self.events.push(json!(["message", id, immediate, once]));
        if let Some(v) = variant {
            self.events.push(json!(["variant", id, v]));
        }
    }
    fn show_popup(&mut self, _: u64, tokens: &[Token]) {
        self.events.push(json!(["popup", tokens.len()]));
    }
    fn show_prompt(&mut self, _: u64, id: i32, _: &str, _: usize) -> bool {
        self.events.push(json!(["prompt", id]));
        false
    }
    fn change_reputation(&mut self, f: i32, a: i32, p: bool) {
        self.events.push(json!(["rep", f, a, p]));
    }
    fn change_legal_rep(&mut self, a: i32) {
        self.events.push(json!(["legal", a]));
    }
    fn add_gold(&mut self, a: i32) {
        self.events.push(json!(["addGold", a]));
    }
    fn deduct_gold(&mut self, a: i32) {
        self.events.push(json!(["deductGold", a]));
    }
    fn deduct_gold_pieces(&mut self, a: i32) {
        self.events.push(json!(["deductGoldPieces", a]));
    }
    fn play_sound(&mut self, id: i32) -> bool {
        self.events.push(json!(["sound", id]));
        true
    }
    fn play_video(&mut self, n: &str) {
        self.events.push(json!(["video", n]));
    }
    fn play_song(&mut self, n: &str) {
        self.events.push(json!(["song", n]));
    }
    fn set_player_crime(&mut self, c: i32) {
        self.events.push(json!(["crime", c]));
    }
    fn raise_time(&mut self, s: i64) {
        self.events.push(json!(["raiseTime", s]));
    }
    fn add_hud_text(&mut self, t: &str) {
        self.events.push(json!(["hud", t]));
    }
    fn give_item_to_player(&mut self, _: u64, s: &str, front: bool) {
        self.events.push(json!(["giveItem", s, front]));
    }
    fn release_quest_item(&mut self, _: u64, s: &str) {
        self.events.push(json!(["releaseItem", s]));
    }
    fn offer_reward(&mut self, _: u64, s: &str) {
        self.events.push(json!(["offerReward", s]));
    }
    fn make_held_items_permanent(&mut self, _: u64, s: &str) {
        self.events.push(json!(["permanent", s]));
    }
    fn make_pc_diseased(&mut self, d: i32) {
        self.events.push(json!(["disease", d]));
    }
    fn cure_disease(&mut self, d: i32) {
        self.events.push(json!(["cure", d]));
    }
    fn end_vampirism(&mut self) {
        self.events.push(json!(["endVampirism"]));
    }
    fn end_lycanthropy(&mut self) {
        self.events.push(json!(["endLycanthropy"]));
    }
    fn spawn_city_guards(&mut self, i: bool) {
        self.events.push(json!(["guards", i]));
    }
    fn make_enemies_hostile(&mut self) {
        self.events.push(json!(["hostile"]));
    }
    fn clear_enemies(&mut self) {
        self.events.push(json!(["clearEnemies"]));
    }
    fn add_quest_rumor(&mut self, _: u64, id: Option<i32>) {
        self.events.push(json!(["rumor", id]));
    }
    fn dialog_link(&mut self, _: u64, a: &str, ta: i32, b: Option<(&str, i32)>) {
        self.events
            .push(json!(["dialogLink", a, ta, b.map(|b| b.0), b.map(|b| b.1)]));
    }
    fn add_dialog(&mut self, _: u64, a: &str, t: i32) {
        self.events.push(json!(["addDialog", a, t]));
    }
    fn reveal_dialog(&mut self, _: u64, a: &str, t: i32) {
        let kind = ["", "Location", "Person", "Thing"][t as usize];
        self.events.push(json!(["addDialog", a, kind]));
    }
    fn add_face(&mut self, _: u64, s: &str) {
        self.events.push(json!(["addFace", s]));
    }
    fn drop_face(&mut self, _: u64, s: &str) {
        self.events.push(json!(["dropFace", s]));
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        self.events.push(json!(["startQuest", name]));
        (name == self.name).then(|| self.lines.clone())
    }
}

fn kind(r: &Resource) -> &'static str {
    match r.kind {
        ResourceKind::Clock(_) => "clock",
        ResourceKind::Item(_) => "item",
        ResourceKind::Person(_) => "person",
        ResourceKind::Foe(_) => "foe",
        ResourceKind::Place(_) => "place",
    }
}

fn resource_shape(r: &Resource) -> Value {
    let mut v = json!({"kind": kind(r), "symbol": r.symbol.original, "info": r.info_message_id, "used": r.used_message_id, "rumors": r.rumors_message_id});
    let extra = match &r.kind {
        ResourceKind::Clock(c) => {
            json!({"flag": c.flag, "minRange": c.min_range, "maxRange": c.max_range, "starting": c.starting_seconds, "atOnce": c.declared_at_once, "travelArm": c.travel_arm, "travelPending": c.travel_pending})
        }
        ResourceKind::Place(p) => {
            let scope = match p.scope {
                Scope::Local => "local",
                Scope::Remote => "remote",
                Scope::Fixed => "fixed",
                Scope::None => "none",
            };
            json!({"scope": scope, "name": p.name, "p1": p.p1, "p2": p.p2, "p3": p.p3})
        }
        ResourceKind::Foe(f) => {
            json!({"foeName": f.foe_name, "foeType": f.foe_type, "spawnCount": f.spawn_count})
        }
        ResourceKind::Person(p) => {
            json!({"individual": p.individual_name, "faction": p.faction_name, "factionType": p.faction_type_name, "group": p.group_name, "gender": p.gender_name, "scopeName": p.scope_name, "atHome": p.at_home, "face": p.face_index})
        }
        ResourceKind::Item(i) => {
            json!({"itemName": i.item_name, "itemClass": i.item_class, "itemSubClass": i.item_sub_class, "itemTemplate": i.item_template, "artifact": i.artifact, "itemKey": i.item_key, "isGold": i.is_gold, "rangeLow": i.range_low, "rangeHigh": i.range_high, "gold": i.gold})
        }
    };
    if let (Some(v), Some(extra)) = (v.as_object_mut(), extra.as_object()) {
        v.extend(extra.clone());
    }
    v
}

fn action_shape(a: &Action) -> Value {
    let data = a.save_data();
    json!([
        a.type_name(),
        if data.as_object().is_some_and(|o| o.is_empty()) {
            Value::Null
        } else {
            data
        },
        a.is_trigger_condition(),
        a.is_always_on()
    ])
}

fn shape_of(q: &Quest) -> Value {
    json!({
        "name": q.name,
        "displayName": q.display_name,
        "messages": q.messages.iter().map(|m| json!({"id": m.id, "lines": m.source_lines()})).collect::<Vec<_>>(),
        "resources": q.resources.iter().map(resource_shape).collect::<Vec<_>>(),
        "tasks": q.tasks.iter().map(|t| json!({
            "symbol": t.symbol.original,
            "target": t.target.as_ref().map(|s| s.original.clone()),
            "type": t.kind.name(),
            "triggered": t.triggered,
            "globalVarName": t.global_var_name,
            "globalVarLink": t.global_var_link,
            "actions": t.actions.iter().map(action_shape).collect::<Vec<_>>(),
            "pending": t.pending_lines,
        })).collect::<Vec<_>>(),
    })
}

fn state_of(q: &Quest) -> String {
    let tasks: Vec<String> = q
        .tasks
        .iter()
        .map(|t| {
            let flag = if t.dropped {
                "D"
            } else if t.triggered {
                "1"
            } else {
                "0"
            };
            let acts: String = t
                .actions
                .iter()
                .map(|a| if a.is_complete { '+' } else { '.' })
                .collect();
            format!("{}={flag}{acts}", t.symbol.name)
        })
        .collect();
    let clocks: Vec<String> = q
        .resources
        .iter()
        .filter_map(|r| {
            r.clock().map(|c| {
                format!(
                    "{}:{}{}{}",
                    r.symbol.name,
                    if c.enabled { "on" } else { "off" },
                    if c.finished { "!" } else { "" },
                    c.remaining_seconds
                )
            })
        })
        .collect();
    let res: Vec<String> = q
        .resources
        .iter()
        .filter(|r| r.clock().is_none())
        .map(|r| {
            let mut f = String::new();
            let p = r.person();
            let foe = r.foe();
            let item = r.item();
            for (on, c) in [
                (r.hidden, "h"),
                (p.is_some_and(|p| p.is_questor), "q"),
                (p.is_some_and(|p| p.muted), "m"),
                (p.is_some_and(|p| p.destroyed), "x"),
                (foe.is_some_and(|f| f.restrained), "r"),
                (item.is_some_and(|i| i.made_permanent), "p"),
                (item.is_some_and(|i| i.action_watching), "w"),
            ] {
                if on {
                    f.push_str(c);
                }
            }
            if let Some(k) = foe.map(|f| f.kill_count).filter(|&k| k != 0) {
                f.push_str(&format!("k{k}"));
            }
            format!("{}:{f}", r.symbol.name)
        })
        .collect();
    let log: Vec<String> = q
        .log
        .iter()
        .map(|e| format!("{}:{}@{}", e.step, e.message, e.time))
        .collect();
    let questors: Vec<&str> = q.questors.iter().map(|x| x.symbol.name.as_str()).collect();
    [
        format!(
            "q {}{}{} end{}",
            if q.complete { "C" } else { "" },
            if q.success { "S" } else { "" },
            if q.tombstoned { "T" } else { "" },
            q.ticks_to_end
        ),
        format!("t {}", tasks.join(" ")),
        format!("c {}", clocks.join(" ")),
        format!("r {}", res.join(" ")),
        format!("l {}", log.join(" ")),
        format!("qs {}", questors.join(" ")),
    ]
    .join("\n")
}

/// The harness's FNV-1a 64 digest of a value: a string as itself, anything else as JSON with sorted keys.
fn digest(v: &Value) -> String {
    // Keys sorted by hand: a workspace crate turning on serde_json's preserve_order must not change the digest.
    fn canonical(v: &Value) -> String {
        match v {
            Value::Array(a) => format!(
                "[{}]",
                a.iter().map(canonical).collect::<Vec<_>>().join(",")
            ),
            Value::Object(o) => {
                let mut keys: Vec<&String> = o.keys().collect();
                keys.sort();
                let fields: Vec<String> = keys
                    .into_iter()
                    .map(|k| format!("{}:{}", Value::String(k.clone()), canonical(&o[k])))
                    .collect();
                format!("{{{}}}", fields.join(","))
            }
            _ => v.to_string(),
        }
    }
    let text = match v {
        Value::String(s) => s.clone(),
        _ => canonical(v),
    };
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("fnv:{h:016x}")
}

/// The first place two JSON values differ. A JS side written as a digest is matched by the Rust side's digest.
fn diff(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (_, Value::String(h)) if h.starts_with("fnv:") && a != b => (digest(a) != *h).then(|| {
            format!("{path}: rust {a} js {h} (QUEST_FIXTURE_FULL=1 writes the JS side in full)")
        }),
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys()) {
                if let Some(d) = diff(
                    &format!("{path}.{k}"),
                    x.get(k).unwrap_or(&Value::Null),
                    y.get(k).unwrap_or(&Value::Null),
                ) {
                    return Some(d);
                }
            }
            None
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(i, (a, b))| diff(&format!("{path}[{i}]"), a, b)),
        _ if a == b => None,
        _ => Some(format!("{path}: rust {a} js {b}")),
    }
}

fn seed_tape(tape: &Tape, draws: &Value) {
    let mut s = tape.0.borrow_mut();
    for d in draws.as_array().into_iter().flatten() {
        if let (Some(site), Some(v)) = (d[0].as_str(), d[1].as_f64()) {
            s.queues.entry(site.to_string()).or_default().push_back(v);
        }
    }
}

fn modelled(draws: &Value) -> Vec<String> {
    draws
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d[0].as_str())
        .filter(|s| !UNMODELLED.contains(s))
        .map(str::to_string)
        .collect()
}

/// Replays one quest; the first divergence, if any.
fn replay(
    tables: &QuestTables,
    name: &str,
    lines: &[String],
    shape: &Value,
    run: Option<&Value>,
) -> Result<(), String> {
    let tape = Tape::default();
    seed_tape(&tape, &shape["draws"]);
    if let Some(run) = run {
        for t in run["ticks"].as_array().into_iter().flatten() {
            seed_tape(&tape, &t["draws"]);
        }
    }
    let mut machine = Machine::new(tables.clone(), Box::new(|_| Box::new(Tape::default())));
    let mut world = Recorder {
        now: 0.0,
        events: Vec::new(),
        name: name.to_string(),
        lines: lines.to_vec(),
    };
    let parsed = machine.parse(lines, 0, &mut world, Box::new(tape.clone()));
    let mut quest = match (parsed, shape["failed"].as_bool() == Some(true)) {
        (Err(_), true) => return Ok(()),
        (Err(e), false) => return Err(format!("parse failed: {e}")),
        (Ok(_), true) => return Err("parsed where the JS failed".into()),
        (Ok(q), false) => q,
    };
    let mut expected = shape.clone();
    if let Some(o) = expected.as_object_mut() {
        o.remove("file");
        o.remove("draws");
    }
    if let Some(d) = diff("shape", &shape_of(&quest), &expected) {
        return Err(d);
    }
    let parse_sites = std::mem::take(&mut tape.0.borrow_mut().used);
    let want: Vec<String> = modelled(&shape["draws"]);
    if parse_sites != want {
        return Err(format!("parse draws: rust {parse_sites:?} js {want:?}"));
    }
    let Some(run) = run else { return Ok(()) };
    let mut map_id = 1;
    for r in &mut quest.resources {
        if let Some(p) = r.place_mut() {
            p.site = Some(Site {
                site_type: 2,
                map_id,
                spawn_markers: vec![Marker::default()],
                item_markers: vec![Marker::default()],
                ..Site::default()
            });
            map_id += 1;
        }
    }
    let uid = machine
        .start(quest, &mut world)
        .map_err(|e| e.to_string())?;
    let ticks = run["ticks"].as_array().cloned().unwrap_or_default();
    let mut at = 0;
    let mut js_state = String::new();
    let mut gone: Option<Quest> = None;
    let mut check =
        |machine: &mut Machine, world: &mut Recorder, gone: &Option<Quest>| -> Result<(), String> {
            let t = ticks.get(at).ok_or("more ticks than the JS ran")?;
            if let Some(s) = t["state"].as_str() {
                js_state = s.to_string();
            }
            let q = machine.quest(uid).or(gone.as_ref()).ok_or("quest gone")?;
            let state = state_of(q);
            let events = Value::Array(std::mem::take(&mut world.events));
            let sites = std::mem::take(&mut tape.0.borrow_mut().used);
            let label = format!("tick {at} (now {})", world.now);
            at += 1;
            let empty = Value::Array(Vec::new());
            let js_events = t.get("events").unwrap_or(&empty);
            if let Some(d) = diff(&format!("{label} events"), &events, js_events) {
                return Err(d);
            }
            if sites != modelled(&t["draws"]) {
                return Err(format!("{label} draws: rust {sites:?} js {:?}", t["draws"]));
            }
            if state != js_state && digest(&Value::String(state.clone())) != js_state {
                return Err(format!("{label} state:\nrust {state}\njs   {js_state}"));
            }
            Ok(())
        };
    check(&mut machine, &mut world, &gone)?;
    let tick = |machine: &mut Machine, world: &mut Recorder, gone: &mut Option<Quest>| {
        for q in machine.tick(world) {
            if q.uid == uid {
                *gone = Some(q);
            }
        }
    };
    macro_rules! step {
        () => {{
            tick(&mut machine, &mut world, &mut gone);
            check(&mut machine, &mut world, &gone)?;
        }};
    }
    for _ in 0..4 {
        step!();
    }
    let names: Vec<(String, &'static str)> = machine
        .quest(uid)
        .map(|q| {
            q.resources
                .iter()
                .map(|r| (r.symbol.name.clone(), kind(r)))
                .collect()
        })
        .unwrap_or_default();
    let with =
        |machine: &mut Machine, gone: &mut Option<Quest>, name: &str, f: &dyn Fn(&mut Resource)| {
            let q = match machine.quest_mut(uid) {
                Some(q) => q,
                None => match gone.as_mut() {
                    Some(q) => q,
                    None => return,
                },
            };
            if let Some(r) = q.resource_mut(name) {
                f(r);
            }
        };
    for (name, k) in &names {
        if *k == "clock" || *k == "place" {
            continue;
        }
        with(&mut machine, &mut gone, name, &|r| r.set_player_clicked());
        world.events.push(json!(["click", name]));
        step!();
        step!();
    }
    for (name, k) in &names {
        match *k {
            "item" => {
                with(&mut machine, &mut gone, name, &|r| {
                    if let Some(i) = r.item_mut() {
                        i.use_clicked = true;
                    }
                });
                world.events.push(json!(["use", name]));
            }
            "foe" => {
                with(&mut machine, &mut gone, name, &|r| {
                    if let Some(f) = r.foe_mut() {
                        f.injured = true;
                    }
                });
                world.events.push(json!(["injure", name]));
                step!();
                with(&mut machine, &mut gone, name, &|r| {
                    if let Some(f) = r.foe_mut() {
                        f.kill_count += 1;
                    }
                });
                world.events.push(json!(["kill", name]));
            }
            _ => continue,
        }
        step!();
    }
    for i in 0..40 {
        if machine
            .quest(uid)
            .or(gone.as_ref())
            .is_none_or(|q| q.tombstoned)
        {
            break;
        }
        world.now += if i < 10 { 3600.0 } else { 86400.0 };
        step!();
    }
    if at != ticks.len() {
        return Err(format!("ran {at} ticks, the JS {}", ticks.len()));
    }
    Ok(())
}

#[test]
fn quests_match_the_js_engine() {
    let tables =
        QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables")).expect("quest tables");
    let probe = fixture("probe.json");
    let shapes = fixture("shapes.json");
    let runs = fixture("runs.json");
    let runs: HashMap<&str, &Value> = runs
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| Some((r["name"].as_str()?, r)))
        .collect();
    let mut failures = Vec::new();
    let shapes = shapes.as_array().expect("shapes");
    for shape in shapes {
        let name = shape["file"].as_str().unwrap_or("");
        let lines: Vec<String> = if name == "PROBE01" {
            serde_json::from_value(probe.clone()).expect("probe lines")
        } else {
            vendor_lines(name)
        };
        if let Err(e) = replay(&tables, name, &lines, shape, runs.get(name).copied()) {
            failures.push(format!("{name}: {e}"));
        }
    }
    for f in failures.iter().take(8) {
        eprintln!("{f}\n");
    }
    assert!(
        failures.is_empty(),
        "{} of {} quests differ from the JS engine",
        failures.len(),
        shapes.len()
    );
}
