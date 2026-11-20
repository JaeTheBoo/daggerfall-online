//! The questlines layer (`conformance/questline.fixture.mjs`) replayed through the Rust engine: the same quests
//! started stamped and driven round by round - a task each sheet binds set, an act heard, a tick, the layer's look,
//! each `ask` answered, a line taken - and every round's `ql` states, news, offers, layer save and the world's
//! words (standing, gold, HUD) must be the JS's.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dfo_quest::questlines::layer::Layer;
use dfo_quest::questlines::rewards::{Piece, RewardRoll};
use dfo_quest::questlines::sheets::{questline_lines, sheet_for};
use dfo_quest::{Dice, Machine, QuestTables, World};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn lines_of(name: &str) -> Option<Vec<String>> {
    let path = [
        format!("vendor/dfu-quests/Quests/{name}.txt"),
        format!("src/systems/questlines/quests/{name}.txt"),
    ]
    .into_iter()
    .map(|p| root().join(p))
    .find(|p| p.exists())?;
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let lines = text
        .strip_prefix('\u{feff}')
        .unwrap_or(&text)
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    Some(questline_lines(name, lines, true))
}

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

#[derive(Clone, Default)]
struct Tape(Rc<RefCell<HashMap<String, VecDeque<f64>>>>);

impl Tape {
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
        self.0
            .borrow_mut()
            .get_mut(site)
            .and_then(VecDeque::pop_front)
            .unwrap_or(0.0)
    }
}

struct Page {
    now: f64,
    said: Vec<Value>,
    asks: Vec<(u64, String, usize)>,
    rolls: Value,
}

impl World for Page {
    fn now_seconds(&self) -> f64 {
        self.now
    }
    fn quest_source(&mut self, name: &str) -> Option<Vec<String>> {
        lines_of(name)
    }
    fn player_level(&self) -> i32 {
        8
    }
    fn questlines_on(&self) -> bool {
        true
    }
    fn has_reward_door(&self) -> bool {
        true
    }
    fn show_choice(
        &mut self,
        uid: u64,
        _: Option<i32>,
        _: &[i32],
        task: &str,
        index: usize,
    ) -> bool {
        self.asks.push((uid, task.to_string(), index));
        true
    }
    fn change_reputation(&mut self, f: i32, a: i32, p: bool) {
        self.said.push(json!(["rep", f, a, p]));
    }
    fn change_legal_rep(&mut self, a: i32) {
        self.said.push(json!(["legal", a]));
    }
    fn add_gold(&mut self, a: i32) {
        self.said.push(json!(["gold", a]));
    }
    fn add_hud_text(&mut self, t: &str) {
        self.said.push(json!(["hud", t]));
    }
    fn roll_reward_choice(&mut self, roll: &RewardRoll) -> Vec<Piece> {
        let r = &self.rolls[roll.seed.to_string()];
        assert_eq!(
            (r["level"].as_i64(), r["tier"].as_i64()),
            (Some(roll.level), Some(roll.tier)),
            "roll {roll:?}"
        );
        serde_json::from_value(r["pieces"].clone()).unwrap_or_default()
    }
}

fn canonical(v: &Value) -> String {
    match v {
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            let f: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", Value::String(k.clone()), canonical(&o[k])))
                .collect();
            format!("{{{}}}", f.join(","))
        }
        Value::Number(n)
            if n.as_f64()
                .is_some_and(|f| f.fract() == 0.0 && f.abs() < 9e15) =>
        {
            format!("{}", n.as_f64().unwrap_or(0.0) as i64)
        }
        _ => v.to_string(),
    }
}

fn digest(v: &Value) -> Value {
    if let Value::String(s) = v {
        return Value::String(s.clone());
    }
    let h = canonical(v)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    Value::String(format!("fnv:{h:016x}"))
}

/// Every task a sheet binds, sorted (the fixture's `boundTasks`).
fn bound_tasks(name: &str) -> Vec<String> {
    fn walk(b: &Value, out: &mut Vec<String>) {
        for k in ["all", "any"] {
            for x in b.get(k).and_then(Value::as_array).into_iter().flatten() {
                walk(x, out);
            }
        }
        if let Some(n) = b.get("not") {
            walk(n, out);
        }
        if let Some(t) = b.get("task").and_then(Value::as_str) {
            let t = t.trim_matches('_').to_string();
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(s) = sheet_for(name) {
        for o in &s.objectives {
            for b in [o.open.as_ref(), Some(&o.done), o.fail.as_ref()]
                .into_iter()
                .flatten()
            {
                walk(b, &mut out);
            }
        }
        for o in &s.outcomes {
            walk(&o.on, &mut out);
        }
    }
    out.sort();
    out
}

#[test]
fn questlines_layer_matches_the_js() {
    let path = root().join("client-rs/conformance/fixtures/questline/run.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        panic!("no fixture: run `node conformance/questline.fixture.mjs` in client-rs");
    };
    let fx: Value = serde_json::from_str(&text).unwrap_or_default();
    let tables = QuestTables::from_dir(&root().join("vendor/dfu-quests/Tables"))
        .unwrap_or_else(|e| panic!("{e:?}"));
    let tape = Tape::of(fx["seed"].as_u64().unwrap_or(0) as u32, &fx["draws"]);
    let t2 = tape.clone();
    let mut m = Machine::new(
        tables,
        Box::new(move |_| Box::new(t2.clone()) as Box<dyn Dice>),
    );
    m.questlines = Some(Layer::new());
    let mut w = Page {
        now: 1000.0,
        said: Vec::new(),
        asks: Vec::new(),
        rolls: fx["rolls"].clone(),
    };
    let quests: Vec<String> = fx["quests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let acts: Vec<String> = fx["acts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let mut got: Vec<Value> = Vec::new();
    let record = |label: &str, m: &Machine, w: &mut Page, news: Value| {
        let ql: Vec<Value> = m
            .quests()
            .iter()
            .map(|q| {
                json!([
                    q.uid,
                    q.name,
                    q.ql.as_ref().map(|s| s.to_value()),
                    q.complete,
                    q.success
                ])
            })
            .collect();
        let mut snap = m.questlines_snapshot().unwrap_or_default();
        let offers = snap.get("offers").cloned().unwrap_or_default();
        if let Some(o) = snap.as_object_mut() {
            o.remove("offers");
        }
        json!({ "label": label, "ql": digest(&json!(ql)), "news": news, "offers": digest(&offers),
                "layer": digest(&snap), "said": digest(&json!(std::mem::take(&mut w.said))) })
    };
    for name in &quests {
        if let Some(lines) = lines_of(name) {
            let dice = Box::new(tape.clone());
            if let Ok(q) = m.parse(&lines, 0, &mut w, dice) {
                let _ = m.start(q, &mut w);
            }
        }
    }
    got.push(record("started", &m, &mut w, json!([])));
    let take = m.questlines_take_line(fx["line"].as_str().unwrap_or(""), None, &mut w);
    got.push(json!({ "label": "take", "take": { "ok": take.is_ok(), "reason": take.err() } }));
    for r in 0..fx["rounds"].as_u64().unwrap_or(0) as usize {
        let live: Vec<(u64, String)> = m
            .quests()
            .iter()
            .filter(|q| !q.complete && !q.tombstoned)
            .map(|q| (q.uid, q.name.clone()))
            .collect();
        for (i, (uid, name)) in live.iter().enumerate() {
            let tasks: Vec<String> = bound_tasks(name)
                .into_iter()
                .filter(|t| m.quest(*uid).is_some_and(|q| q.task(t).is_some()))
                .collect();
            if !tasks.is_empty() && (r + i) % 2 == 0 {
                m.set_task(*uid, &tasks[(r * 3 + i) % tasks.len()], &mut w);
            }
        }
        m.questlines_act(&acts[r % acts.len()], (1 + r % 2) as f64);
        m.tick(&mut w);
        let news = m.questlines_look(&mut w);
        let news: Vec<Value> = news
            .iter()
            .map(|n| json!({ "uid": n.uid, "done": n.moved.done, "failed": n.moved.failed,
                              "chose": n.moved.chose.iter().map(|(b, c)| json!([b, c])).collect::<Vec<_>>(), "outcome": n.moved.outcome }))
            .collect();
        for (uid, task, index) in std::mem::take(&mut w.asks) {
            m.answer_choice(uid, &task, index, Some(r % 2), &mut w);
        }
        w.now += 2000.0;
        got.push(record(&format!("round {r}"), &m, &mut w, json!(news)));
    }
    let open: Vec<u64> = m
        .quests()
        .iter()
        .filter(|q| !q.complete && !q.tombstoned)
        .map(|q| q.uid)
        .collect();
    for uid in open {
        m.tombstone_quest_ended(uid, true, &mut w);
    }
    got.push(record("ended", &m, &mut w, json!([])));
    let want = fx["steps"].as_array().cloned().unwrap_or_default();
    assert_eq!(got.len(), want.len());
    for (g, e) in got.iter().zip(&want) {
        assert_eq!(g, e, "at {}", e["label"]);
    }
}
