//! The JS quest engine's saves (`conformance/questsave.fixture.mjs`) replayed through the Rust engine: the machine's
//! save envelope at four points of a scripted run of every quest, the save after the clicks restored on a fresh
//! machine, saved again and run on in step with the JS; and the JS's own JSON restored and written back the same.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::resource::Site;
use dfo_quest::{Dice, Machine, Quest, QuestTables, World};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn fixture(dir: &str, name: &str) -> Value {
    let path = root()
        .join("client-rs/conformance/fixtures")
        .join(dir)
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{}: {e} (run `node conformance/run-all.mjs` in client-rs first)",
            path.display()
        )
    });
    serde_json::from_str(&text).expect("fixture JSON")
}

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

/// The harness's seeded uniform.
fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// The draws the item mint makes: the world's, skipped here.
const UNMODELLED: [&str; 2] = ["item._createItem", "item._templateItem"];

#[derive(Clone, Default)]
struct Tape(Rc<RefCell<HashMap<String, VecDeque<f64>>>>);

impl Tape {
    /// The JS run's draws: its sites in order (run-length coded), the values regenerated from the seed.
    fn of(seed: u32, rle: &Value) -> Tape {
        let mut next = mulberry32(seed);
        let tape = Tape::default();
        for e in rle.as_array().into_iter().flatten() {
            let (Some(site), Some(n)) = (e[0].as_str(), e[1].as_u64()) else {
                continue;
            };
            for _ in 0..n {
                let v = next();
                tape.0
                    .borrow_mut()
                    .entry(site.to_string())
                    .or_default()
                    .push_back(v);
            }
        }
        tape
    }
}

impl Dice for Tape {
    fn draw(&mut self, site: &str) -> f64 {
        debug_assert!(!UNMODELLED.contains(&site));
        self.0
            .borrow_mut()
            .get_mut(site)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }
}

struct Host {
    now: f64,
    name: String,
    lines: Vec<String>,
    items: Value,
}

impl World for Host {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        (name == self.name).then(|| self.lines.clone())
    }
    fn mint_item(
        &mut self,
        _: u64,
        symbol: &str,
        _: &dfo_quest::ItemMint,
        _: &mut dyn Dice,
    ) -> Option<dfo_quest::MintedItem> {
        let name = dfo_quest::Symbol::new(symbol).name;
        let data = self.items.get(&name)?.clone();
        Some(dfo_quest::MintedItem {
            name: None,
            parchment: false,
            data: Some(data),
        })
    }
}

/// Keys sorted, numbers as JSON.stringify writes them: the harness's canonical JSON.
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
        Value::Number(n) => match n.as_f64() {
            Some(x) if n.is_f64() && x.fract() == 0.0 && x.abs() < 1e21 => format!("{}", x as i64),
            _ => n.to_string(),
        },
        _ => v.to_string(),
    }
}

fn digest(v: &Value) -> String {
    let text = match v {
        Value::String(s) => s.clone(),
        _ => canonical(v),
    };
    let h = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("fnv:{h:016x}")
}

/// The first place two JSON values differ, for the failure message.
fn diff(path: &str, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut keys: Vec<&String> = x.keys().chain(y.keys()).collect();
            keys.sort();
            keys.dedup();
            keys.into_iter().find_map(|k| {
                diff(
                    &format!("{path}.{k}"),
                    x.get(k).unwrap_or(&Value::Null),
                    y.get(k).unwrap_or(&Value::Null),
                )
            })
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(i, (p, q))| diff(&format!("{path}[{i}]"), p, q)),
        _ if canonical(a) == canonical(b) => None,
        _ => Some(format!("{path}: rust {a} js {b}")),
    }
}

/// The JS stateOf, the quest fixture's.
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
            let (p, foe, item) = (r.person(), r.foe(), r.item());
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

/// A quest of the machine, or the one it removed.
struct Run {
    machine: Machine,
    uid: u64,
    gone: Option<Quest>,
}

impl Run {
    fn quest(&self) -> Option<&Quest> {
        self.machine.quest(self.uid).or(self.gone.as_ref())
    }
    fn with(&mut self, name: &str, f: impl FnOnce(&mut dfo_quest::resource::Resource)) {
        let q = match self.machine.quest_mut(self.uid) {
            Some(q) => q,
            None => match self.gone.as_mut() {
                Some(q) => q,
                None => return,
            },
        };
        if let Some(r) = q.resource_mut(name) {
            f(r);
        }
    }
    fn tick(&mut self, world: &mut Host) {
        for q in self.machine.tick(world) {
            if q.uid == self.uid {
                self.gone = Some(q);
            }
        }
    }
    fn names(&self) -> Vec<(String, &'static str)> {
        self.quest()
            .map(|q| {
                q.resources
                    .iter()
                    .map(|r| (r.symbol.name.clone(), r.kind_name()))
                    .collect()
            })
            .unwrap_or_default()
    }
    /// The script from the clicks on (the fixture's `useAndRun`), `each` after every tick.
    fn use_and_run(
        &mut self,
        world: &mut Host,
        each: &mut dyn FnMut(&Run) -> Result<(), String>,
    ) -> Result<(), String> {
        for (name, kind) in self.names() {
            match kind {
                "Item" => self.with(&name, |r| {
                    if let Some(i) = r.item_mut() {
                        i.use_clicked = true;
                    }
                }),
                "Foe" => {
                    self.with(&name, |r| {
                        if let Some(f) = r.foe_mut() {
                            f.injured = true;
                        }
                    });
                    self.tick(world);
                    each(self)?;
                    self.with(&name, |r| {
                        if let Some(f) = r.foe_mut() {
                            f.kill_count += 1;
                        }
                    });
                }
                _ => continue,
            }
            self.tick(world);
            each(self)?;
        }
        for i in 0..40 {
            if self.quest().is_none_or(|q| q.tombstoned) {
                break;
            }
            world.now += if i < 10 { 3600.0 } else { 86400.0 };
            self.tick(world);
            each(self)?;
        }
        Ok(())
    }
}

fn check_save(label: &str, machine: &Machine, world: &Host, want: &Value) -> Result<Value, String> {
    let ours = machine.save_data(world);
    let ok = match want {
        Value::String(d) => digest(&ours) == *d,
        full => canonical(&ours) == canonical(full),
    };
    if ok {
        return Ok(ours);
    }
    let detail = if want.is_string() {
        String::new()
    } else {
        diff("", &ours, want).unwrap_or_default()
    };
    Err(format!(
        "{label} save differs {detail}\nrust {}",
        canonical(&ours)
    ))
}

fn replay(
    tables: &QuestTables,
    run: &Value,
    lines: &[String],
    items: &Value,
) -> Result<(), String> {
    let name = run["name"].as_str().unwrap_or("");
    let seed = run["seed"].as_u64().unwrap_or(0) as u32;
    let tape = Tape::of(seed, &run["draws"]);
    let dice = tape.clone();
    let mut world = Host {
        now: 0.0,
        name: name.to_string(),
        lines: lines.to_vec(),
        items: items.clone(),
    };
    let mut machine = Machine::new(tables.clone(), Box::new(move |_| Box::new(dice.clone())));
    let mut quest = machine
        .parse(lines, 0, &mut world, Box::new(tape.clone()))
        .map_err(|e| format!("parse failed: {e}"))?;
    let mut map_id = 1;
    let mut lists = std::mem::take(&mut quest.marker_lists);
    for r in &mut quest.resources {
        if let Some(p) = r.place_mut() {
            let standin = json!({
                "siteType": 2, "mapId": map_id, "buildingKey": 0, "magicNumberIndex": 0,
                "questSpawnMarkers": [{ "targetResources": null }],
                "questItemMarkers": [{ "targetResources": null }],
                "selectedMarker": { "targetResources": null },
            });
            p.site = Site::from_save(&standin, &mut lists);
            map_id += 1;
        }
    }
    quest.marker_lists = lists;
    let uid = machine
        .start(quest, &mut world)
        .map_err(|e| e.to_string())?;
    let saves = &run["saves"];
    check_save("start", &machine, &world, &saves["start"])?;
    let mut a = Run {
        machine,
        uid,
        gone: None,
    };
    check_deadlines("start", &a, &run["deadlines"]["start"])?;
    for _ in 0..4 {
        a.tick(&mut world);
    }
    check_save("ticked", &a.machine, &world, &saves["ticked"])?;
    for (name, kind) in a.names() {
        if kind == "Clock" || kind == "Place" {
            continue;
        }
        a.with(&name, |r| r.set_player_clicked());
        a.tick(&mut world);
        a.tick(&mut world);
    }
    let clicked = check_save("clicked", &a.machine, &world, &saves["clicked"])?;
    check_deadlines("clicked", &a, &run["deadlines"]["clicked"])?;
    let restore_at = world.now;
    a.use_and_run(&mut world, &mut |_| Ok(()))?;
    check_save("end", &a.machine, &world, &saves["end"])?;

    // The save after the clicks, on a fresh machine: written back the same, then run on in step with the JS.
    let b = &run["restored"];
    let tape_b = Tape::of(seed + 100_000, &b["draws"]);
    let mut world = Host {
        now: restore_at,
        ..world
    };
    let mut machine = Machine::new(tables.clone(), Box::new(move |_| Box::new(tape_b.clone())));
    machine.restore(&clicked, &mut world);
    check_save("restored", &machine, &world, &b["resaved"])?;
    let mut r = Run {
        machine,
        uid,
        gone: None,
    };
    if r.quest().is_some() {
        let states = b["states"].as_array().cloned().unwrap_or_default();
        let mut at = 0;
        let mut js = String::new();
        let mut each = |run: &Run| -> Result<(), String> {
            let want = states
                .get(at)
                .ok_or("more ticks than the JS ran after the restore")?;
            if let Some(d) = want.as_str() {
                js = d.to_string();
            }
            let state = run.quest().map_or_else(|| "gone".to_string(), state_of);
            at += 1;
            if digest(&Value::String(state.clone())) != js {
                return Err(format!("restored tick {} state differs:\n{state}", at - 1));
            }
            Ok(())
        };
        each(&r)?;
        r.use_and_run(&mut world, &mut each)?;
        if at != states.len() {
            return Err(format!(
                "restored run took {at} ticks, the JS {}",
                states.len()
            ));
        }
    }
    check_save("restored end", &r.machine, &world, &b["end"])?;
    Ok(())
}

/// Each clock's `isDeadline`, as the fixture writes them (`name:1,name:0`).
fn check_deadlines(at: &str, run: &Run, want: &Value) -> Result<(), String> {
    let Some(q) = run.quest() else {
        return Err(format!("{at}: no quest to read the clocks of"));
    };
    let got = (0..q.resources.len())
        .filter(|&ri| q.resources[ri].clock().is_some())
        .map(|ri| {
            let d = dfo_quest::deadline::is_deadline(q, ri, &run.machine.globals);
            format!("{}:{}", q.resources[ri].symbol.name, u8::from(d))
        })
        .collect::<Vec<_>>()
        .join(",");
    if want.as_str() != Some(got.as_str()) {
        return Err(format!("{at}: deadlines {got}, the JS {want}"));
    }
    Ok(())
}

fn tables() -> QuestTables {
    QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables")).expect("quest tables")
}

fn lines_of(name: &str) -> Vec<String> {
    if name == "PROBE01" {
        serde_json::from_value(fixture("quest", "probe.json")).expect("probe lines")
    } else {
        vendor_lines(name)
    }
}

#[test]
fn saves_match_the_js_engine_and_restore_in_step() {
    let tables = tables();
    let runs = fixture("questsave", "runs.json");
    let items = fixture("questsave", "items.json");
    let runs = runs.as_array().expect("runs");
    let mut failures = Vec::new();
    for run in runs {
        let name = run["name"].as_str().unwrap_or("");
        let lines = match run.get("lines") {
            Some(l) => serde_json::from_value(l.clone()).expect("a run's own lines"),
            None => lines_of(name),
        };
        if let Err(e) = replay(&tables, run, &lines, &items[name]) {
            failures.push(format!("{name}: {e}"));
        }
    }
    for f in failures.iter().take(6) {
        eprintln!("{}\n", &f[..f.len().min(4000)]);
    }
    assert!(
        failures.is_empty(),
        "{} of {} quest saves differ from the JS engine",
        failures.len(),
        runs.len()
    );
}

#[test]
fn a_js_save_restores_and_writes_back_the_same() {
    let tables = tables();
    let full = fixture("questsave", "full.json");
    for (name, save) in full.as_object().expect("full saves") {
        let mut world = Host {
            now: save["quests"][0]["ownSecondsAt"].as_f64().unwrap_or(0.0),
            name: name.clone(),
            lines: lines_of(name),
            items: Value::Null,
        };
        let mut machine = Machine::new(tables.clone(), Box::new(|_| Box::new(Tape::default())));
        machine.restore(save, &mut world);
        assert_eq!(
            machine.quests().len(),
            save["quests"].as_array().map_or(0, Vec::len),
            "{name}"
        );
        let again = machine.save_data(&world);
        assert!(
            canonical(&again) == canonical(save),
            "{name}: {}",
            diff("", &again, save).unwrap_or_default()
        );
    }
}

/// The machine scenario's world: its scripts (two broken until fixed), the vendored main story, the items the JS
/// minted (by quest uid and symbol), and what the pack carries.
struct Scenario {
    now: f64,
    scripts: Value,
    fixed: Vec<String>,
    carried: Vec<String>,
    items: Value,
}

impl World for Scenario {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        let key =
            if (name == "CHILD01" || name == "S0000999") && !self.fixed.iter().any(|f| f == name) {
                format!("{name}_BAD")
            } else {
                name.to_string()
            };
        if let Some(text) = self.scripts[&key].as_str() {
            return Some(text.split('\n').map(str::to_string).collect());
        }
        let story = name.len() == 8
            && name.starts_with("S00000")
            && name[6..].bytes().all(|b| b.is_ascii_digit());
        story.then(|| vendor_lines(name))
    }
    fn carries_quest_item(&self, _: u64, symbol: &str) -> bool {
        self.carried.iter().any(|c| c == symbol)
    }
    fn mint_item(
        &mut self,
        uid: u64,
        symbol: &str,
        _: &dfo_quest::ItemMint,
        _: &mut dyn Dice,
    ) -> Option<dfo_quest::MintedItem> {
        let key = format!("{uid}:{}", dfo_quest::Symbol::new(symbol).name);
        let data = self.items.get(&key)?.clone();
        Some(dfo_quest::MintedItem {
            name: None,
            parchment: false,
            data: Some(data),
        })
    }
}

fn named(m: &Machine, name: &str) -> Option<u64> {
    let live = |q: &&Quest| q.name == name && !q.tombstoned;
    m.quests()
        .iter()
        .filter(live)
        .find(|q| q.shelved_at.is_none())
        .or_else(|| m.quests().iter().find(live))
        .or_else(|| m.scheduled().iter().find(|q| q.name == name))
        .map(|q| q.uid)
}

#[test]
fn the_machine_lifecycle_runs_in_step_with_the_js() {
    let tables = tables();
    let fx = fixture("questsave", "machine.json");
    let tape = Tape::of(424_242, &fx["draws"]);
    let maker = || {
        let t = tape.clone();
        Box::new(move |_: &str| Box::new(t.clone()) as Box<dyn Dice>)
            as dfo_quest::machine::DiceMaker
    };
    let mut world = Scenario {
        now: 0.0,
        scripts: fx["scripts"].clone(),
        fixed: Vec::new(),
        carried: Vec::new(),
        items: fx["items"].clone(),
    };
    let mut machine = Machine::new(tables.clone(), maker());
    let trace = fx["trace"].as_array().cloned().unwrap_or_default();
    let mut at = 0;
    let mut check = |label: &str, result: Value, machine: &Machine, world: &Scenario| {
        let want = &trace[at];
        let ours = machine.save_data(world);
        assert_eq!(want[0].as_str(), Some(label), "step {at}");
        assert_eq!(
            canonical(&result),
            canonical(&want[1]),
            "step {at} ({label}) result"
        );
        assert_eq!(
            digest(&ours),
            want[2].as_str().unwrap_or(""),
            "step {at} ({label}) save differs: {}",
            canonical(&ours)
        );
        at += 1;
    };
    for step in fx["steps"].as_array().expect("steps") {
        let op = step[0].as_str().unwrap_or("");
        let name = step[1].as_str().unwrap_or("");
        let uid = named(&machine, name).unwrap_or(u64::MAX);
        let reason = |r: Result<Value, String>| r.unwrap_or_else(Value::String);
        let result = match op {
            "startByName" => json!(machine.start_by_name(name, 0, &mut world)),
            "tick" => {
                for _ in 0..step[1].as_u64().unwrap_or(0) {
                    machine.tick(&mut world);
                    check("t", Value::Null, &machine, &world);
                }
                continue;
            }
            "advance" => {
                world.now += step[1].as_f64().unwrap_or(0.0);
                Value::Null
            }
            "fix" => {
                world.fixed.push(name.to_string());
                Value::Null
            }
            "carries" => {
                world.carried.push(name.to_string());
                Value::Null
            }
            "drops" => {
                world.carried.retain(|c| c != name);
                Value::Null
            }
            "end" => {
                machine.tombstone_quest_ended(uid, true, &mut world);
                Value::Null
            }
            "owe" => json!(machine.start_quest_owed(name, &mut world)),
            "shelve" => reason(
                machine
                    .shelve_quest(uid, None, &mut world)
                    .map(|()| json!("ok")),
            ),
            "reclaim" => reason(machine.reclaim_quest(uid, &mut world).map(|n| json!(n))),
            "restart" => reason(
                machine
                    .restart_quest(uid, None, &mut world)
                    .map(|u| json!(u)),
            ),
            "storyAgain" => reason(
                machine
                    .start_story_again(name, &mut world)
                    .map(|u| json!(u)),
            ),
            "storyAgainList" => json!(machine.story_again_quests(&mut world)),
            "saveRestore" | "legacyRestore" => {
                let mut data = machine.save_data(&world);
                if op == "legacyRestore" {
                    if let Some(o) = data.as_object_mut() {
                        o.remove("storyStarted");
                        o.remove("storyEnded");
                    }
                }
                machine.clear_state();
                machine.restore(&data, &mut world);
                if op == "legacyRestore" {
                    machine.seed_story(&[name]);
                    json!(machine.story_ended)
                } else {
                    Value::Null
                }
            }
            other => panic!("unknown step {other}"),
        };
        check(op, result, &machine, &world);
    }
    assert_eq!(at, trace.len(), "the JS took more steps");
}

/// A world whose trips take an hour, or two with the way home.
struct Trips;

impl World for Trips {
    fn quest_travel_seconds(&mut self, _: u64, _: Option<&str>, home: bool) -> Option<i64> {
        Some(if home { 7200 } else { 3600 })
    }
}

struct Zero;

impl Dice for Zero {
    fn draw(&mut self, _: &str) -> f64 {
        0.0
    }
}

/// The length a travel clock takes as the start-up block starts it, its end task's lines given.
fn travel_clock_length(end: &str) -> i64 {
    let script = format!(
        "Quest: TRIP0001\nQRC:\nQuestorOffer:  [1000]\n<ce>Offer.\n\nQBN:\nClock _t_ 00:00 flag 16 range 0 2\n\n\
         --\tQuest start-up:\n\tstart timer _t_\n\n_t_ task:\n\t{end}\n"
    );
    let lines: Vec<String> = script.lines().map(str::to_string).collect();
    let mut machine = Machine::new(tables(), Box::new(|_| Box::new(Zero)));
    let mut world = Trips;
    let quest = machine
        .parse(&lines, 0, &mut world, Box::new(Zero))
        .expect("the script parses");
    let uid = machine.start(quest, &mut world).expect("it starts");
    machine.tick(&mut world);
    let q = machine.quest(uid).expect("still running");
    let r = q.resource("t").expect("the clock");
    r.clock().expect("a clock").starting_seconds
}

#[test]
fn a_deadline_travel_clock_counts_the_way_home() {
    assert_eq!(travel_clock_length("end quest"), 7200);
    assert_eq!(travel_clock_length("say 1000"), 3600);
}
