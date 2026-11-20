//! The page's link to the serpent's fight, ported from `src/net/serpent/serpentLink.js`: the fold of the relay's
//! words into the state the host draws (`foldSerpent`), the refusals' words, and the link that keeps the kills heard,
//! the receipts handed over and the hub's told site. Works on the wire's JSON as the JS does.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Map, Value};

use super::body::{on_timeline, same_leg, same_mode, Leg, Mode, LEGS_KEPT, MODES_KEPT};
use super::brain::prune_legs;
use super::law::{same_serpent_site, serpent_site_key};
use super::receipt::read_serpent_receipt;
use crate::js::{is_safe_integer, num_str};
use crate::ketch::link::truthy;

/// The state before any word.
pub fn serpent_state_empty() -> Value {
    json!({
        "day": null, "boss": null, "sx": 0, "sz": 0, "ph": 1, "hp": 0, "max": 0, "legs": [], "modes": [],
        "coil": null, "mael": null, "atk": null, "sh": 0, "su": 0, "sa": 0, "n": 0, "op": 0, "fell": null,
        "gone": null, "heardAt": 0, "broke": null, "crushed": 0,
    })
}

/// `===` on two wire values: numbers by value, absent the same as absent.
fn js_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x), Some(y)) => x == y && !x.is_object() && !x.is_array(),
        _ => false,
    }
}
fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn val(w: &Value, k: &str) -> Value {
    w.get(k).cloned().unwrap_or(Value::Null)
}
/// A wire leg as the body reads it.
pub fn leg_of(v: &Value) -> Leg {
    let n = |k: &str| num(v.get(k));
    let z = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    Leg {
        k: n("k"),
        at: n("at"),
        x: n("x"),
        z: n("z"),
        yw: n("yw"),
        v: n("v"),
        r: z("r"),
        sd: z("sd"),
        j: truthy(v.get("j")),
    }
}
/// A wire mode word as the body reads it.
pub fn mode_of(v: &Value) -> Mode {
    Mode { at: num(v.get("at")), m: num(v.get("m")) }
}
fn with(s: &Value, pairs: &[(&str, Value)]) -> Value {
    let mut m = s.as_object().cloned().unwrap_or_default();
    for (k, v) in pairs {
        m.insert((*k).into(), v.clone());
    }
    Value::Object(m)
}
fn coil_off(c: &Value) -> bool {
    c.get("off").and_then(Value::as_f64).is_some_and(|o| o > 0.0)
}
/// The coil let go at `at`, unless it was already.
fn let_go(c: &Value, at: &Value) -> Value {
    if truthy(Some(c)) && !coil_off(c) {
        with(c, &[("off", at.clone())])
    } else {
        c.clone()
    }
}
fn arr(v: Option<&Value>) -> Vec<Value> {
    v.and_then(Value::as_array).cloned().unwrap_or_default()
}

/// One relay word folded into the state at `now`.
pub fn fold_serpent(s: &Value, w: &Value, now: f64) -> Value {
    if !truthy(Some(w)) {
        return s.clone();
    }
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    let now_v = json!(now);
    let coil = val(s, "coil");
    let same_coil = truthy(Some(&coil)) && js_eq(coil.get("i"), w.get("i"));
    if k == "st" {
        let same = js_eq(s.get("day"), w.get("d"));
        let wc = val(w, "coil");
        return json!({
            "day": val(w, "d"), "boss": val(w, "b"), "sx": val(w, "sx"), "sz": val(w, "sz"), "ph": val(w, "ph"),
            "hp": val(w, "h"), "max": val(w, "m"), "legs": arr(w.get("legs")), "modes": arr(w.get("modes")),
            "coil": if truthy(Some(&wc)) { wc } else { Value::Null }, "mael": val(w, "mael"), "atk": val(w, "atk"),
            "sh": val(w, "sh"), "su": val(w, "su"), "sa": val(w, "sa"), "n": val(w, "n"), "op": val(w, "op"),
            "fell": val(w, "fell"), "gone": val(w, "gone"), "heardAt": now,
            "broke": if same { val(s, "broke") } else { Value::Null },
            "crushed": if same { val(s, "crushed") } else { json!(0) },
        });
    }
    if s.get("day").is_none_or(Value::is_null) {
        return s.clone();
    }
    match k {
        "sw" => {
            let mut legs = arr(s.get("legs"));
            let entry = val(w, "l");
            if !on_timeline(&mut legs, entry, |l| num(l.get("at")), |a, b| same_leg(&leg_of(a), &leg_of(b))) {
                return s.clone();
            }
            let parsed: Vec<Leg> = legs.iter().map(leg_of).collect();
            legs.drain(..prune_legs(&parsed, now));
            let extra = legs.len().saturating_sub(LEGS_KEPT * 2);
            legs.drain(..extra);
            with(s, &[("legs", Value::Array(legs)), ("heardAt", now_v)])
        }
        "dv" => {
            let mut modes = arr(s.get("modes"));
            let entry = json!({ "at": val(w, "at"), "m": val(w, "m") });
            if !on_timeline(&mut modes, entry, |m| num(m.get("at")), |a, b| same_mode(&mode_of(a), &mode_of(b))) {
                return s.clone();
            }
            let cut = modes.len().saturating_sub(MODES_KEPT);
            with(s, &[("modes", Value::Array(modes.split_off(cut))), ("heardAt", now_v)])
        }
        "atk" => {
            let mut a = Map::new();
            for key in ["i", "a", "at", "x", "z", "yw", "tg"] {
                a.insert(key.into(), val(w, key));
            }
            if truthy(w.get("s")) {
                a.insert("s".into(), val(w, "s"));
            }
            with(s, &[("atk", Value::Object(a)), ("heardAt", now_v)])
        }
        "hp" => {
            let mut p = vec![("hp", val(w, "h")), ("max", val(w, "m"))];
            if w.get("n").is_some() {
                p.push(("n", val(w, "n")));
            }
            p.push(("heardAt", now_v));
            with(s, &p)
        }
        "ph" => {
            let c = if truthy(Some(&coil)) && !coil_off(&coil) { with(&coil, &[("off", now_v.clone())]) } else { coil };
            with(s, &[("ph", val(w, "n")), ("sh", val(w, "until")), ("coil", c), ("heardAt", now_v)])
        }
        "coil" => {
            let mut c = Map::new();
            for key in ["i", "s", "x", "z", "th", "at"] {
                c.insert(key.into(), val(w, key));
            }
            if w.get("w").is_some() {
                c.insert("w".into(), val(w, "w"));
            }
            c.insert("until".into(), val(w, "until"));
            let off = if same_coil {
                val(&coil, "off")
            } else {
                w.get("off").filter(|o| !o.is_null()).cloned().unwrap_or(json!(0))
            };
            c.insert("off".into(), off);
            c.insert("h".into(), val(w, "h"));
            c.insert("m".into(), val(w, "m"));
            with(s, &[("coil", Value::Object(c)), ("heardAt", now_v)])
        }
        "ch" if same_coil => with(s, &[("coil", with(&coil, &[("h", val(w, "h"))])), ("heardAt", now_v)]),
        "cb" if same_coil => with(
            s,
            &[
                ("coil", with(&coil, &[("h", json!(0)), ("off", val(w, "at"))])),
                ("su", val(w, "su")),
                ("broke", json!({ "n": val(w, "n"), "at": val(w, "at") })),
                ("heardAt", now_v),
            ],
        ),
        "cb" => with(s, &[("su", val(w, "su")), ("heardAt", now_v)]),
        "cr" if same_coil => {
            with(s, &[("coil", with(&coil, &[("off", val(w, "at"))])), ("crushed", val(w, "at")), ("heardAt", now_v)])
        }
        "cx" if same_coil => with(s, &[("coil", with(&coil, &[("off", val(w, "at"))])), ("heardAt", now_v)]),
        "mael" => {
            let m = json!({ "at": val(w, "at"), "x": val(w, "x"), "z": val(w, "z") });
            with(s, &[("mael", m), ("heardAt", now_v)])
        }
        "fell" => {
            if w.get("d").is_some() && !js_eq(w.get("d"), s.get("day")) {
                return s.clone();
            }
            let fell = val(s, "fell");
            if truthy(Some(&fell)) {
                return if truthy(w.get("dm")) && !truthy(fell.get("dm")) {
                    with(s, &[("fell", with(&fell, &[("dm", val(w, "dm"))])), ("heardAt", now_v)])
                } else {
                    s.clone()
                };
            }
            let mut f = json!({ "at": val(w, "at"), "top": val(w, "top"), "n": val(w, "n") });
            if truthy(w.get("dm")) {
                f["dm"] = val(w, "dm");
            }
            let at = val(w, "at");
            with(
                s,
                &[
                    ("fell", f),
                    ("hp", json!(0)),
                    ("atk", Value::Null),
                    ("coil", let_go(&coil, &at)),
                    ("heardAt", now_v),
                ],
            )
        }
        "gone" => {
            let at = val(w, "at");
            with(s, &[("gone", at.clone()), ("atk", Value::Null), ("coil", let_go(&coil, &at)), ("heardAt", now_v)])
        }
        _ => s.clone(),
    }
}

/// The relay's refusals, as the player reads them.
pub const SERPENT_NO_TEXT: [(&str, &str); 6] = [
    ("the serpent is gone", "The serpent is gone into the deep."),
    (
        "the storm has closed its waters",
        "A storm has closed over the serpent's waters. No ship can join the fight now.",
    ),
    ("it is already slain", "The serpent is already slain."),
    ("too far from its waters", "Sail closer to the serpent's waters."),
    ("the waters are full", "There are too many ships in the serpent's waters."),
    ("reload", "Your game is out of date. Save, then reload (or update the app) to fight this serpent."),
];

/// What the link reads of the page and tells it.
pub trait LinkWorld {
    /// The site this game found, `(day, sx, sz)`.
    fn site(&self) -> Option<(f64, f64, f64)>;
    fn say(&mut self, _line: String) {}
    /// A kill heard: its day, `{at, top, n}`, and the site's native point.
    fn on_fell(&mut self, _day: f64, _fall: &Value, _at: (f64, f64)) {}
    fn on_receipt(&mut self, _r: &str) {}
}
/// The hub's told site of a day.
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    pub d: f64,
    pub sx: f64,
    pub sz: f64,
    pub pl: Value,
}

/// The link (`createSerpentLink`).
#[derive(Debug, Clone)]
pub struct SerpentLink {
    state: Value,
    falls: HashMap<String, Value>,
    receipts: HashMap<String, String>,
    refused: HashSet<String>,
    told: Option<Told>,
    served_d: Option<Value>,
}
impl Default for SerpentLink {
    fn default() -> Self {
        Self::new()
    }
}
fn fall_key(day: f64, sx: f64, sz: f64) -> String {
    format!("{}|{}", num_str(day), serpent_site_key(sx, sz))
}
impl SerpentLink {
    pub fn new() -> Self {
        SerpentLink {
            state: serpent_state_empty(),
            falls: HashMap::new(),
            receipts: HashMap::new(),
            refused: HashSet::new(),
            told: None,
            served_d: None,
        }
    }
    pub fn word(&mut self, w: &Value, now: f64, world: &mut dyn LinkWorld) {
        if !truthy(Some(w)) {
            return;
        }
        let k = w.get("k").and_then(Value::as_str).unwrap_or("");
        match k {
            "no" => {
                let m = match w.get("m") {
                    Some(Value::String(s)) => s.clone(),
                    Some(v) => v.to_string(),
                    None => "undefined".into(),
                };
                if self.refused.insert(m.clone()) {
                    let text = SERPENT_NO_TEXT.iter().find(|(key, _)| *key == m).map_or(m, |(_, t)| (*t).into());
                    world.say(text);
                }
                return;
            }
            "at" => {
                let d = num(w.get("d"));
                if self.told.as_ref().is_none_or(|t| d >= t.d) {
                    self.told = Some(Told { d, sx: num(w.get("sx")), sz: num(w.get("sz")), pl: val(w, "pl") });
                }
                return;
            }
            "rcpt" => {
                let r = val(w, "r");
                if let Some(c) = read_serpent_receipt(&r) {
                    let d = num_str(num(c.get("d")));
                    if let std::collections::hash_map::Entry::Vacant(e) = self.receipts.entry(d) {
                        let r = e.insert(r.as_str().unwrap_or("").to_string());
                        world.on_receipt(r);
                    }
                }
                return;
            }
            _ => {}
        }
        let mine = world.site();
        let (wsx, wsz) = (num(w.get("sx")), num(w.get("sz")));
        let same = mine.is_some_and(|(_, sx, sz)| same_serpent_site(Some((sx, sz)), Some((wsx, wsz))));
        if k == "fell" && w.get("sx").is_some() {
            let day = match w.get("d").filter(|d| !d.is_null()) {
                Some(d) => d.as_f64(),
                None if same => self.state.get("day").and_then(Value::as_f64).or(mine.map(|m| m.0)),
                None => None,
            };
            if let Some(day) = day.filter(|d| is_safe_integer(*d)) {
                let key = fall_key(day, wsx, wsz);
                if let std::collections::hash_map::Entry::Vacant(e) = self.falls.entry(key) {
                    let f = e.insert(json!({ "at": val(w, "at"), "top": val(w, "top"), "n": val(w, "n") }));
                    world.on_fell(day, f, (wsx, wsz));
                }
            }
        }
        if k == "st" && truthy(w.get("fell")) {
            let d = num(w.get("d"));
            let key = fall_key(d, wsx, wsz);
            if is_safe_integer(d) && !self.falls.contains_key(&key) {
                let f = &w["fell"];
                self.falls.insert(key, json!({ "at": val(f, "at"), "top": val(f, "top"), "n": val(f, "n") }));
            }
        }
        if !same {
            return;
        }
        self.state = fold_serpent(&self.state, w, now);
        if k == "st" && w.get("bb").and_then(Value::as_f64) == Some(1.0) {
            self.served_d = Some(val(w, "d"));
        }
    }
    pub fn state(&self) -> &Value {
        &self.state
    }
    pub fn served(&self) -> bool {
        self.served_d.as_ref().is_some_and(|d| js_eq(self.state.get("day"), Some(d)))
    }
    /// The kill's instant heard at a site of a day.
    pub fn fell_at(&self, day: f64, sx: f64, sz: f64) -> Option<f64> {
        if !sx.is_finite() || !sz.is_finite() {
            return None;
        }
        self.falls.get(&fall_key(day, sx, sz)).and_then(|f| f.get("at")).and_then(Value::as_f64)
    }
    pub fn receipt(&self, day: f64) -> Option<&str> {
        self.receipts.get(&num_str(day)).map(String::as_str)
    }
    pub fn told_at(&self, day: f64) -> Option<&Told> {
        self.told.as_ref().filter(|t| t.d == day)
    }
    pub fn leave(&mut self) {
        self.state = serpent_state_empty();
        self.refused.clear();
        self.served_d = None;
    }
}
