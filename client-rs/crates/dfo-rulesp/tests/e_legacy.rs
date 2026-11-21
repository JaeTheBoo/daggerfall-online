//! src/scenes/legacyHost.js createLegacyHost against the JS (conformance/dfo-rulesp/e_legacy.mjs): the death at the
//! door, the Resurrect, the tombstone, the Succession and the birth (e_legacy.json), and children and the talk
//! (f_kin.json), and the tick's deeds, remains, rest, wedding and an elder's mantle (g_rest.json,
//! conformance/dfo-rulesp/g_rest.mjs). Each step's answer, its lines, the deps it called, the dice it drew, the line's record by its print and
//! the birth left in the tab are the JS's.
mod common;

use std::collections::{HashMap, VecDeque};

use common::{canon, cases, f, fnv_text, same};
use serde_json::{json, Value};

use dfo_rulesp::legacy::{LegacyDeps, LegacyHost, Relations};
use dfo_tail::legacy::store::{Storage, BIRTH_KEY};

#[derive(Default)]
struct Mem(Vec<(String, String)>);

impl Storage for Mem {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
        Ok(self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
    }
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value.to_string(),
            None => self.0.push((key.to_string(), value.to_string())),
        }
        Ok(())
    }
    fn remove_item(&mut self, key: &str) -> Result<(), ()> {
        self.0.retain(|(k, _)| k != key);
        Ok(())
    }
    fn keys(&self) -> Result<Vec<String>, ()> {
        Ok(self.0.iter().map(|(k, _)| k.clone()).collect())
    }
}

#[derive(Default)]
struct Rel {
    day: f64,
    regards: HashMap<String, f64>,
    deeds: HashMap<String, f64>,
    calls: Vec<Value>,
}

impl Relations for Rel {
    fn today(&self) -> Option<f64> {
        Some(self.day)
    }
    fn regard(&self, id: &str, _day: f64) -> f64 {
        self.regards.get(id).copied().unwrap_or(0.0)
    }
    fn note(&mut self, id: &str, kind: &str, day: f64, delta: f64) -> f64 {
        let r = self.regard(id, day) + delta;
        self.regards.insert(id.into(), r);
        self.deeds.insert(format!("{id}:{kind}"), day);
        self.calls.push(json!(["note", id, kind, day, delta]));
        r
    }
    fn deed_day(&self, id: &str, kind: &str) -> Option<f64> {
        self.deeds.get(&format!("{id}:{kind}")).copied()
    }
}

#[derive(Default)]
struct World {
    online: bool,
    now: f64,
    own: f64,
    wall: f64,
    sky: f64,
    gold: Value,
    killer: Value,
    load_ok: bool,
    has_save: bool,
    save_ok: bool,
    entity: Value,
    storage: Mem,
    tab: Mem,
    said: Vec<String>,
    calls: Vec<Value>,
    rolls: VecDeque<f64>,
    drew_past: bool,
    rel: Option<Rel>,
    /// g_rest's doors: the houses held, the deeds' answer, the keeping, the remains' place, the rest, the temple.
    rest_doors: bool,
    held: Vec<Value>,
    inherit: Value,
    carried: Vec<Value>,
    at_place: bool,
    at_rest: bool,
    temple: Option<f64>,
    rest_row: Option<Value>,
    wed_asked: bool,
}

const HERE: &str =
    r#"{"pixel":{"x":10,"y":20},"region":"Daggerfall","mode":"exterior","loc":"Gothway Garden","mapId":1234}"#;

impl LegacyDeps for World {
    fn on(&self) -> bool {
        true
    }
    fn online(&self) -> bool {
        self.online
    }
    fn now(&self) -> f64 {
        self.now
    }
    fn own(&self) -> f64 {
        self.own
    }
    fn wall(&self) -> f64 {
        self.wall
    }
    fn date_now(&self) -> f64 {
        1.8e12
    }
    fn sky(&self) -> Option<f64> {
        Some(self.sky)
    }
    fn here(&mut self, height: bool) -> Value {
        let mut h: Value = serde_json::from_str(HERE).unwrap();
        if height {
            h["height"] = json!(3);
        }
        h
    }
    fn town(&mut self, h: &Value) -> Value {
        if h.is_null() {
            return Value::Null;
        }
        json!({ "region": h["region"], "loc": h["loc"], "mapId": h["mapId"] })
    }
    fn nearest_town(&mut self, _h: &Value) -> Value {
        json!({ "region": "Daggerfall", "loc": "Gothway Garden" })
    }
    fn gold(&mut self) -> Value {
        self.gold.clone()
    }
    fn killer(&mut self) -> Value {
        self.killer.clone()
    }
    fn say(&mut self, line: String) {
        self.said.push(line);
    }
    fn boot(&mut self, search: String) {
        self.calls.push(json!(["boot", search]));
    }
    fn search(&mut self) -> String {
        "?world".into()
    }
    fn load_character(&mut self, cid: &str) -> bool {
        self.calls.push(json!(["load", cid]));
        self.load_ok
    }
    fn has_save(&mut self, cid: &str) -> Option<bool> {
        self.calls.push(json!(["hasSave", cid]));
        Some(self.has_save)
    }
    fn save_now(&mut self) -> bool {
        self.calls.push(json!(["save"]));
        self.save_ok
    }
    fn in_fight(&mut self) -> bool {
        false
    }
    fn pay_estate(&mut self, gold: f64) {
        self.calls.push(json!(["estate", gold]));
    }
    fn give_items(&mut self, items: Vec<Value>) {
        self.calls.push(json!(["give", items]));
    }
    fn rng(&mut self) -> f64 {
        self.rolls.pop_front().unwrap_or_else(|| {
            self.drew_past = true;
            0.5
        })
    }
    fn entity(&mut self) -> &mut Value {
        &mut self.entity
    }
    fn storage(&mut self) -> &mut dyn Storage {
        &mut self.storage
    }
    fn tab(&mut self) -> &mut dyn Storage {
        &mut self.tab
    }
    fn realm(&self) -> bool {
        self.online
    }
    fn tombstone(&mut self, why: &str, keepalive: bool, hold: bool) {
        let o = if hold { json!({ "keepalive": keepalive, "hold": true }) } else { json!({ "keepalive": keepalive }) };
        self.calls.push(json!(["tomb", why, o]));
    }
    fn raise_death(&mut self, at: f64) {
        self.calls.push(json!(["raiseDeath", at]));
    }
    fn regards(&mut self) -> Option<&mut dyn Relations> {
        self.rel.as_mut().map(|r| r as &mut dyn Relations)
    }
    fn regard_day(&mut self) -> f64 {
        self.rel.as_ref().map_or(0.0, |r| r.day)
    }
    fn held_houses(&mut self) -> Option<(Vec<Value>, bool)> {
        self.rest_doors.then(|| (self.held.clone(), false))
    }
    fn carried(&mut self) -> Option<&mut Vec<Value>> {
        self.rest_doors.then_some(&mut self.carried)
    }
    fn inherit_house(&mut self, h: &Value, fallen: &Value) -> Option<Option<String>> {
        if !self.rest_doors {
            return None;
        }
        let key = format!("{}:{}", h["mapId"], h["buildingKey"]);
        self.calls.push(json!(["inherit", key, fallen.get("given").cloned().unwrap_or(Value::Null)]));
        Some(self.inherit.as_str().map(String::from))
    }
    fn at_place(&mut self, _place: &Value) -> bool {
        self.at_place
    }
    fn open_remains(&mut self, r: &Value) -> bool {
        self.calls.push(json!(["open", r["id"]]));
        true
    }
    fn at_rest(&mut self) -> bool {
        self.at_rest
    }
    fn ask_rest(&mut self, name: &str, row: &Value) -> bool {
        self.calls.push(json!(["askRest", name]));
        self.rest_row = Some(row.clone());
        true
    }
    fn take_item(&mut self, it: &Value) {
        self.calls.push(json!(["takeItem", it.get("name").cloned().unwrap_or(Value::Null)]));
        if let Some(i) = self.carried.iter().position(|x| x == it) {
            self.carried.remove(i);
        }
    }
    fn temple_of(&mut self) -> Option<f64> {
        self.temple
    }
    fn ask_wed(&mut self, name: &str, house: &Value) -> bool {
        self.calls.push(json!(["askWed", name, house]));
        self.wed_asked = true;
        true
    }
}

/// The line as the JS host founded it, stored where the page found it.
fn host_over(family: &Value, settings: &Value, w: &mut World) -> LegacyHost {
    let mut fam = family.clone();
    dfo_tail::legacy::store::store_family(&mut w.storage, &mut fam, None, &|v: &Value| {
        dfo_wire::relay::law::core::valid_look(v)
    });
    LegacyHost::new(fam, settings.clone())
}

/// The record as the fixture keeps it: its print, or whole where the fixture was written with RULESP_FULL=1.
fn print(family: &Value, want: &Value) -> Value {
    if want.is_string() {
        json!(fnv_text(&canon(family)))
    } else {
        family.clone()
    }
}

fn birth(w: &World) -> Value {
    let Some(text) = w.tab.get_item(BIRTH_KEY).unwrap() else { return Value::Null };
    let mut b: Value = serde_json::from_str(&text).unwrap();
    if let Some(m) = b.as_object_mut() {
        m.remove("at");
    }
    b
}

/// One step's comparison: the first part that parts, or none.
fn parted(got: &[Value], want: &[Value], names: &[&str]) -> Option<String> {
    for (i, n) in names.iter().enumerate() {
        if !same(&got[i], &want[i]) {
            return Some(format!("{n}\n    js:   {}\n    rust: {}", want[i], got[i]));
        }
    }
    None
}

fn take(w: &mut World) -> (Value, Value) {
    let mut calls = std::mem::take(&mut w.calls);
    if let Some(r) = w.rel.as_mut() {
        calls.append(&mut r.calls);
    }
    (json!(std::mem::take(&mut w.said)), Value::Array(calls))
}

#[test]
fn deaths_and_successions() {
    let all = cases("e_legacy.json");
    assert!(all.len() >= 30, "e_legacy shrank: {}", all.len());
    let mut failed = Vec::new();
    for (n, c) in all.iter().enumerate() {
        let a = c[1].as_array().unwrap();
        let (online, entity, family, settings, ops) = (a[0].as_bool().unwrap(), &a[1], &a[2], &a[3], &a[5]);
        let steps = c[2].as_array().unwrap();
        let mut w = World { online, entity: entity.clone(), ..World::default() };
        let mut host = host_over(family, settings, &mut w);
        let mut bad = None;
        for (s, op) in ops.as_array().unwrap().iter().enumerate() {
            let op = op.as_array().unwrap();
            let clocks = op.last().unwrap();
            (w.now, w.own, w.wall, w.sky) = (f(&clocks[0]), f(&clocks[1]), f(&clocks[2]), f(&clocks[3]));
            let want = steps[s].as_array().unwrap();
            w.rolls = want[3].as_array().unwrap().iter().map(f).collect();
            let kind = op[0].as_str().unwrap();
            let ret = match kind {
                "death" => {
                    w.gold = op[1]["gold"].clone();
                    w.killer = op[1]["killer"].clone();
                    host.on_death(&mut w)
                }
                "outcome" => host.death_outcome(&mut w),
                "raise" => json!(host.raise(&op[1], &mut w)),
                "raiseAns" => {
                    if op[1] != json!("none") {
                        let r = (op[1] != json!("throw")).then_some(&op[1]);
                        host.raise_answered(r, &mut w);
                    }
                    Value::Null
                }
                "tombAns" => {
                    if op[1] != json!("none") {
                        host.tomb_answered(op[1] == json!(true), &mut w);
                    }
                    Value::Null
                }
                "wall" | "pageGone" => {
                    if kind == "pageGone" {
                        host.page_gone(&mut w);
                    }
                    Value::Null
                }
                "succeed" => {
                    w.load_ok = op[2]["loadOk"] == json!(true);
                    w.has_save = op[2]["hasSave"] == json!(true);
                    json!(host.succeed(&op[1], &mut w))
                }
                "born" => {
                    w.save_ok = op[2]["saveOk"] == json!(true);
                    w.has_save = op[2]["hasSave"] == json!(true);
                    if host.take_born(&op[1], &mut w) {
                        json!([true, host.on_born(&mut w)])
                    } else {
                        json!([false, null])
                    }
                }
                k => panic!("an op the fixture never makes: {k}"),
            };
            let (said, calls) = take(&mut w);
            let got = [ret, said, calls, print(&host.family, &want[4]), birth(&w)];
            let want5 = [want[0].clone(), want[1].clone(), want[2].clone(), want[4].clone(), want[5].clone()];
            let left = w.rolls.len();
            bad = parted(&got, &want5, &["answer", "said", "calls", "record", "birth"])
                .or_else(|| (left > 0 || w.drew_past).then(|| format!("dice: {left} left, drew past: {}", w.drew_past)))
                .map(|m| format!("case {n} step {s} {op:?}: {m}"));
            if bad.is_some() {
                break;
            }
        }
        if bad.is_none() && !same(&host.family, steps.last().unwrap()) {
            bad = Some(format!(
                "case {n}: the record at the end\n    js:   {}\n    rust: {}",
                steps.last().unwrap(),
                host.family
            ));
        }
        if let Some(b) = bad {
            failed.push(b);
        }
    }
    assert!(failed.is_empty(), "{} of {} cases part:\n{}", failed.len(), all.len(), failed.join("\n"));
}

#[test]
fn children_and_the_talk() {
    let all = cases("f_kin.json");
    assert!(all.len() >= 30, "f_kin shrank: {}", all.len());
    let mut failed = Vec::new();
    for (n, c) in all.iter().enumerate() {
        let a = c[1].as_array().unwrap();
        let (entity, family, settings, res, ops) = (&a[0], &a[1], &a[2], &a[3], &a[5]);
        let steps = c[2].as_array().unwrap();
        let mut w =
            World { entity: entity.clone(), rel: Some(Rel { day: 10.0, ..Rel::default() }), ..World::default() };
        (w.now, w.wall, w.sky) = (1000.0, 1.7e12, 5_000_000.0);
        let mut host = host_over(family, settings, &mut w);
        let mut bad = None;
        for (s, op) in ops.as_array().unwrap().iter().enumerate() {
            let op = op.as_array().unwrap();
            let clocks = op.last().unwrap();
            (w.now, w.own) = (f(&clocks[0]), f(&clocks[1]));
            let want = steps[s].as_array().unwrap();
            w.rolls = want[3].as_array().unwrap().iter().map(f).collect();
            let ret = if op[0] == json!("tick") {
                host.tick(&mut w)
            } else {
                let (who, ctx, topic, tone, taste) = (&op[1], &op[2], &op[3], &op[4], f(&op[5]));
                if let Some(r) = w.rel.as_mut() {
                    r.day = f(&op[6]);
                }
                let rows = host.topic_rows(who, f(&ctx["regard"]), &mut w);
                match topic.as_str() {
                    None => {
                        assert!(rows.is_empty(), "case {n} step {s}: rows the JS had none of: {rows:?}");
                        Value::Null
                    }
                    Some(t) => {
                        assert!(rows.iter().any(|r| r == t), "case {n} step {s}: no {t} row in {rows:?}");
                        let label = LegacyHost::row_label(t);
                        let q = LegacyHost::row_question(t, Some(tone));
                        let mut heard = Vec::new();
                        let ans = host.answer_row(t, who, taste, ctx, &mut || heard.push(json!(["heard"])), &mut w);
                        w.calls.extend(heard);
                        json!([label, q, ans])
                    }
                }
            };
            let (said, calls) = take(&mut w);
            let got = [ret, said, calls, print(&host.family, &want[4])];
            let want4 = [want[0].clone(), want[1].clone(), want[2].clone(), want[4].clone()];
            let left = w.rolls.len();
            bad = parted(&got, &want4, &["answer", "said", "calls", "record"])
                .or_else(|| (left > 0 || w.drew_past).then(|| format!("dice: {left} left, drew past: {}", w.drew_past)))
                .map(|m| format!("case {n} step {s} {op:?}: {m}"));
            if bad.is_some() {
                break;
            }
        }
        let _ = res;
        if bad.is_none() && !same(&host.family, steps.last().unwrap()) {
            bad = Some(format!(
                "case {n}: the record at the end\n    js:   {}\n    rust: {}",
                steps.last().unwrap(),
                host.family
            ));
        }
        if let Some(b) = bad {
            failed.push(b);
        }
    }
    assert!(failed.is_empty(), "{} of {} cases part:\n{}", failed.len(), all.len(), failed.join("\n"));
}

#[test]
fn deeds_remains_wedding_and_mantle() {
    let all = cases("g_rest.json");
    assert!(all.len() >= 16, "g_rest shrank: {}", all.len());
    let mut failed = Vec::new();
    for (n, c) in all.iter().enumerate() {
        let a = c[1].as_array().unwrap();
        let (entity, family, settings, held, ops) = (&a[1], &a[2], &a[3], &a[4], &a[5]);
        let steps = c[2].as_array().unwrap();
        let mut w = World {
            entity: entity.clone(),
            rest_doors: true,
            held: held.as_array().unwrap().clone(),
            inherit: json!("given"),
            save_ok: true,
            gold: json!(300),
            wall: 1.7e12,
            sky: 5_000_000.0,
            ..World::default()
        };
        let mut host = host_over(family, settings, &mut w);
        let mut bad = None;
        for (s, op) in ops.as_array().unwrap().iter().enumerate() {
            let op = op.as_array().unwrap();
            let clocks = op.last().unwrap();
            (w.now, w.own) = (f(&clocks[0]), f(&clocks[1]));
            let want = steps[s].as_array().unwrap();
            w.rolls = want[3].as_array().unwrap().iter().map(f).collect();
            let ret = match op[0].as_str().unwrap() {
                "tick" => host.tick(&mut w),
                "own" => Value::Null,
                "temple" => {
                    w.temple = op[1].as_f64();
                    Value::Null
                }
                "wed" => {
                    if w.wed_asked {
                        let s = host.wedding_now(op[1] == json!(true), &mut w);
                        s.map_or(Value::Null, |i| host.family["people"][i].clone())
                    } else {
                        json!("none")
                    }
                }
                "mantle" => {
                    w.save_ok = op[1] == json!(true);
                    let r = host.pass_mantle(&mut w);
                    w.save_ok = true;
                    r
                }
                "death" => host.on_death(&mut w),
                "outcome" => host.death_outcome(&mut w),
                "succeed" => json!(host.succeed(&op[1], &mut w)),
                "born" => {
                    if host.take_born(&op[1], &mut w) {
                        json!([true, host.on_born(&mut w)])
                    } else {
                        json!([false, null])
                    }
                }
                "inherit" => {
                    w.inherit = op[1].clone();
                    Value::Null
                }
                "at" => {
                    w.at_place = op[1] == json!(true);
                    Value::Null
                }
                "rest" => {
                    w.at_rest = op[1] == json!(true);
                    Value::Null
                }
                "take" => {
                    if let Some(i) = op[1].as_u64() {
                        if let Some(Value::Array(items)) = host.family["remains"][i as usize].get_mut("items") {
                            w.carried.append(items);
                        }
                    }
                    Value::Null
                }
                "drop" => {
                    if let Some(i) = op[1].as_u64() {
                        w.carried.remove(i as usize);
                    }
                    Value::Null
                }
                "lay" => match w.rest_row.clone() {
                    Some(id) => json!(host.lay_to_rest(&id, &mut w)),
                    None => json!("none"),
                },
                k => panic!("an op the fixture never makes: {k}"),
            };
            let (said, calls) = take(&mut w);
            let blessings = w.entity.get("legacyBlessings").cloned().unwrap_or(Value::Null);
            let got = [ret, said, calls, print(&host.family, &want[4]), birth(&w), json!(w.carried), blessings];
            let want7 = [&want[0], &want[1], &want[2], &want[4], &want[5], &want[6], &want[7]].map(Clone::clone);
            let left = w.rolls.len();
            bad = parted(&got, &want7, &["answer", "said", "calls", "record", "birth", "carried", "blessings"])
                .or_else(|| (left > 0 || w.drew_past).then(|| format!("dice: {left} left, drew past: {}", w.drew_past)))
                .map(|m| format!("case {n} step {s} {op:?}: {m}"));
            if bad.is_some() {
                break;
            }
        }
        if bad.is_none() && !same(&host.family, steps.last().unwrap()) {
            bad = Some(format!(
                "case {n}: the record at the end\n    js:   {}\n    rust: {}",
                steps.last().unwrap(),
                host.family
            ));
        }
        if let Some(b) = bad {
            failed.push(b);
        }
    }
    assert!(failed.is_empty(), "{} of {} cases part:\n{}", failed.len(), all.len(), failed.join("\n"));
}
