//! The page's link to the ship it stands on, ported from `src/net/ketch/ketchLink.js`: the empty state, the words a
//! voyage says, a body's place on its said walk, the fold of every ship word into the state, and the link itself
//! (`createKetchLink`): its turns said once, my place in the bridge's fight, and the whole-bridge blows owed. The
//! state is the wire's JSON, so it is kept as JSON.

use std::collections::{HashSet, VecDeque};

use serde_json::{json, Map, Value};

use super::kit::{fill, hypot};
use super::law::kt_stage;
use super::warden::{kw_blow, KW_FORK_ID0, KW_ID};
use super::words::{ketch_phase_name, kt_word, KT_CABIN_OPEN};
use crate::js::{num_str, JsMath};

/// How long the page waits for the room's answer to its `in` before it says it again.
pub const KT_IN_RETRY_MS: f64 = 2000.0;
/// A ship silent this long has left me behind: three of its beats' whole states (`src/net/gate/gateBrain.js STATE_SEND_MS`).
pub const KT_HEARD_MS: f64 = 3.0 * 5000.0;
/// The whole bridge's blows a link keeps owed at most.
pub const KT_OWED_MAX: usize = 32;

/// `KT_EMPTY`: no ship heard.
pub fn kt_empty() -> Value {
    json!({ "n": -1, "sg": 0, "sga": 0, "crew": [], "bodies": [], "blows": [], "wv": 0, "cl": null, "br": null,
            "ws": null, "fell": null, "heardAt": 0 })
}

/// JS truthiness of a JSON value (a missing one is falsy).
pub fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// A JSON number as JS reads it in arithmetic (`undefined` NaN, `null` 0).
fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    }
}
fn nv(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}
/// `a ?? b` for numbers.
fn num_or(v: Option<&Value>, or: f64) -> f64 {
    match v {
        None | Some(Value::Null) => or,
        _ => num(v),
    }
}
fn arr(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}
fn with(s: &Value, pairs: Vec<(&str, Value)>) -> Value {
    let mut m = obj(s);
    for (k, v) in pairs {
        m.insert(k.into(), v);
    }
    Value::Object(m)
}
/// Strict equality of two JSON numbers (or strings).
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x), Some(y)) => x == y,
        (None, None) => true,
        _ => false,
    }
}

/// Is this blow over the whole bridge (a stamp `a`)?
pub fn kt_whole_bridge(b: &Value) -> bool {
    arr(b.get("s")).iter().any(|s| s.get(0).and_then(Value::as_str) == Some("a"))
}

/// Where a body stands at `now` on its said walk (`mv`).
pub fn kt_body_at(b: &Value, now: f64) -> [f64; 2] {
    let m = b.get("mv").filter(|m| truthy(Some(m)));
    let Some(m) = m.filter(|m| num(m.get("v")) > 0.0) else {
        return [num_or(b.get("x"), 0.0), num_or(b.get("z"), 0.0)];
    };
    let (x, z, tx, tz) = (num(m.get("x")), num(m.get("z")), num(m.get("tx")), num(m.get("tz")));
    let (lx, lz) = (tx - x, tz - z);
    let len = (lx * lx + lz * lz).sqrt();
    if len < 1e-6 {
        return [tx, tz];
    }
    let along = len.js_min(((now - num(m.get("at"))).js_max(0.0) / 1000.0) * num(m.get("v")));
    [x + (lx / len) * along, z + (lz / len) * along]
}

/// Is a blow done by `now`: landed, its span spent?
pub fn kt_blow_done(b: &Value, now: f64) -> bool {
    now >= num(b.get("at")) + 1f64.js_max(num_or(b.get("sp"), 0.0)) + 1500.0
}

/// Is a body number the Warden's or a fork's?
pub fn kt_boss_id(o: f64) -> bool {
    o == KW_ID || (KW_FORK_ID0..KW_FORK_ID0 + 16.0).contains(&o)
}

fn body_of(b: &Value) -> Value {
    let at = |i: usize| b.get(i).cloned().unwrap_or(Value::Null);
    let or = |i: usize, d: f64| match b.get(i) {
        None | Some(Value::Null) => nv(d),
        Some(v) => v.clone(),
    };
    json!({ "id": at(0), "k": at(1), "x": at(2), "y": at(3), "z": at(4), "yw": at(5), "h": at(6), "m": at(7),
            "wake": or(8, 1.0), "up": or(9, 0.0), "mv": null, "down": if num(b.get(6)) > 0.0 { 0 } else { 1 },
            "hurtAt": null })
}
fn walk_of(w: &Value) -> Value {
    if num(w.get("v")) > 0.0 {
        let f = |k: &str| w.get(k).cloned().unwrap_or(Value::Null);
        json!({ "x": f("x"), "z": f("z"), "tx": f("tx"), "tz": f("tz"), "v": f("v"), "at": f("at") })
    } else {
        Value::Null
    }
}
fn walk_yaw(w: &Value, was: Option<&Value>) -> Value {
    let (x, z, tx, tz) = (num(w.get("x")), num(w.get("z")), num(w.get("tx")), num(w.get("tz")));
    if num(w.get("v")) > 0.0 && hypot(tx - x, tz - z) > 1e-6 {
        nv(dfo_motor::jsmath::atan2(tx - x, tz - z))
    } else {
        was.cloned().unwrap_or(Value::Null)
    }
}

/// `foldKetch`: one ship word folded into the state at `now`. A whole state (`st`) replaces the voyage; the rest
/// move their own fields; a word before any whole state changes nothing.
pub fn fold_ketch(s: &Value, w: &Value, now: f64) -> Value {
    if !truthy(Some(w)) {
        return s.clone();
    }
    let k = w.get("k").and_then(Value::as_str).unwrap_or("");
    let g = |key: &str| w.get(key).cloned().unwrap_or(Value::Null);
    let heard = ("heardAt", nv(now));
    let ws = s.get("ws").filter(|v| truthy(Some(v)));
    if k == "st" {
        let mvs = arr(w.get("mv"));
        let bodies: Vec<Value> = arr(w.get("bd"))
            .iter()
            .map(|b| {
                let body = body_of(b);
                match mvs.iter().find(|m| same(m.get("o"), body.get("id"))) {
                    Some(m) => with(&body, vec![("mv", walk_of(m))]),
                    None => body,
                }
            })
            .collect();
        let crew: Vec<Value> = arr(w.get("cr")).iter().map(|c| json!([c.get(0).cloned(), c.get(1).cloned()])).collect();
        let blows: Vec<Value> = arr(w.get("bl")).iter().filter(|b| !kt_blow_done(b, now)).cloned().collect();
        let new_ws = match w.get("ws") {
            Some(v) if truthy(Some(v)) => v.clone(),
            Some(Value::Null) if ws.is_some() => Value::Null,
            _ => s.get("ws").cloned().unwrap_or(Value::Null),
        };
        return json!({ "n": g("n"), "sg": g("sg"), "sga": g("sga"), "crew": crew, "bodies": bodies, "blows": blows,
                       "wv": g("wv"), "cl": g("cl"), "br": g("br"), "ws": new_ws, "fell": g("fell"), "heardAt": now });
    }
    if num(s.get("n")) < 0.0 {
        return s.clone();
    }
    let live =
        |list: Option<&Value>| -> Vec<Value> { arr(list).iter().filter(|b| !kt_blow_done(b, now)).cloned().collect() };
    let bodies = arr(s.get("bodies"));
    let map_bodies = |f: &dyn Fn(&Value) -> Value| -> Value { Value::Array(bodies.iter().map(f).collect()) };
    let is_o = |b: &Value| same(b.get("id"), w.get("o"));
    let set_ws = |pairs: Vec<(&str, Value)>| -> Value {
        match ws {
            Some(ws) => with(s, vec![("ws", with(ws, pairs)), heard.clone()]),
            None => s.clone(),
        }
    };
    let wd = || ws.and_then(|ws| ws.get("wd")).cloned().unwrap_or_else(|| json!({}));
    match k {
        "nb" => {
            let b = with(&body_of(&g("b")), vec![("up", g("up")), ("wake", g("wk"))]);
            let mut list: Vec<Value> = bodies.iter().filter(|q| !same(q.get("id"), b.get("id"))).cloned().collect();
            list.push(b);
            with(s, vec![("bodies", Value::Array(list)), heard])
        }
        "mv" if num(w.get("o")) == KW_ID => {
            let wd = wd();
            let moved =
                with(&wd, vec![("x", g("x")), ("z", g("z")), ("mv", walk_of(w)), ("yw", walk_yaw(w, wd.get("yw")))]);
            set_ws(vec![("wd", moved)])
        }
        "mv" => {
            let list = map_bodies(&|b| {
                if is_o(b) {
                    with(b, vec![("x", g("x")), ("z", g("z")), ("mv", walk_of(w)), ("yw", walk_yaw(w, b.get("yw")))])
                } else {
                    b.clone()
                }
            });
            with(s, vec![("bodies", list), heard])
        }
        "bl" => {
            let b = g("b");
            let o = num(b.get("o"));
            if o == KW_ID || o == 0.0 {
                let mut bl = live(ws.and_then(|ws| ws.get("bl")));
                bl.push(b);
                return set_ws(vec![("bl", Value::Array(bl))]);
            }
            let mut blows = live(s.get("blows"));
            blows.push(b.clone());
            let list = map_bodies(&|q| {
                if same(q.get("id"), b.get("o")) {
                    with(
                        q,
                        vec![
                            ("mv", Value::Null),
                            ("atkAt", b.get("at").cloned().unwrap_or(Value::Null)),
                            ("atkWu", b.get("wu").cloned().unwrap_or(Value::Null)),
                        ],
                    )
                } else {
                    q.clone()
                }
            });
            with(s, vec![("blows", Value::Array(blows)), ("bodies", list), heard])
        }
        "hp" => {
            let pairs = arr(w.get("h"));
            let list = map_bodies(&|b| match pairs.iter().rev().find(|p| same(p.get(0), b.get("id"))) {
                Some(p) => with(b, vec![("h", p.get(1).cloned().unwrap_or(Value::Null))]),
                None => b.clone(),
            });
            with(s, vec![("bodies", list), heard])
        }
        "dn" => {
            let list = map_bodies(&|b| {
                if !is_o(b) {
                    return b.clone();
                }
                let p = kt_body_at(b, num(w.get("at")));
                let sw = if num(w.get("sw")) == 1.0 { 1 } else { 0 };
                with(
                    b,
                    vec![
                        ("x", nv(p[0])),
                        ("z", nv(p[1])),
                        ("h", json!(0)),
                        ("down", g("at")),
                        ("mv", Value::Null),
                        ("sw", json!(sw)),
                    ],
                )
            });
            with(s, vec![("bodies", list), heard])
        }
        "wk" => {
            let list = map_bodies(&|b| if is_o(b) { with(b, vec![("wake", json!(1))]) } else { b.clone() });
            with(s, vec![("bodies", list), heard])
        }
        "sg" => {
            let br = if num(w.get("sg")) == kt_stage("bridge").unwrap_or(4.0) {
                let by = match w.get("by") {
                    None | Some(Value::Null) => json!(""),
                    Some(v) => v.clone(),
                };
                json!({ "at": g("at"), "by": by })
            } else {
                s.get("br").cloned().unwrap_or(Value::Null)
            };
            with(s, vec![("sg", g("sg")), ("sga", g("at")), ("br", br), heard])
        }
        "wave" => with(s, vec![("wv", g("w")), heard]),
        "cl" => {
            let cl = json!({ "cr": g("cr"), "br": g("br"), "lo": g("lo"), "ca": g("ca"), "bk": g("bk"), "nd": g("nd"), "sk": g("sk") });
            with(s, vec![("cl", cl), heard])
        }
        "wf" => with(s, vec![("ws", Value::Null), heard]),
        "ws" => {
            let mut m = obj(w);
            m.remove("me");
            with(s, vec![("ws", Value::Object(m)), heard])
        }
        "whp" => set_ws(vec![("h", g("h")), ("m", g("m"))]),
        "ph" => set_ws(vec![("ph", g("n")), ("ou", g("up")), ("wd", with(&wd(), vec![("mv", Value::Null)]))]),
        "ward" => {
            let mut pairs = vec![("ward", g("on"))];
            if truthy(w.get("stun")) {
                pairs.push(("su", g("stun")));
            }
            if num(w.get("on")) != 1.0 {
                let at = num(w.get("at"));
                let bl = arr(ws.and_then(|ws| ws.get("bl")))
                    .iter()
                    .filter(|b| num(b.get("o")) != KW_ID || num(b.get("at")) <= at)
                    .cloned()
                    .collect();
                pairs.push(("bl", Value::Array(bl)));
            }
            set_ws(pairs)
        }
        "rs" => set_ws(vec![("rs", g("rs"))]),
        "fk" => {
            let m = g("m");
            let c: Vec<Value> =
                arr(w.get("c")).iter().map(|q| json!([q.get(0).cloned(), q.get(1).cloned(), m])).collect();
            set_ws(vec![("fk", json!({ "i": g("i"), "at": g("at"), "m": m, "c": c }))])
        }
        "fkh" | "fkb" => {
            let Some(fk) = ws.and_then(|ws| ws.get("fk")).filter(|f| truthy(Some(f)) && same(f.get("i"), w.get("i")))
            else {
                return s.clone();
            };
            let cs = arr(fk.get("c"));
            let c: Vec<Value> = if k == "fkh" {
                let h = arr(w.get("h"));
                cs.iter()
                    .enumerate()
                    .map(|(j, q)| {
                        let hj = h.get(j).and_then(Value::as_f64).filter(|x| x.is_finite());
                        json!([
                            q.get(0).cloned(),
                            q.get(1).cloned(),
                            hj.map_or_else(|| q.get(2).cloned().unwrap_or(Value::Null), nv)
                        ])
                    })
                    .collect()
            } else {
                let ci = num(w.get("c"));
                if !(ci >= 0.0 && ci.trunc() == ci && truthy(cs.get(ci as usize))) {
                    return s.clone();
                }
                cs.iter()
                    .enumerate()
                    .map(
                        |(j, q)| {
                            if j as f64 == ci {
                                json!([q.get(0).cloned(), q.get(1).cloned(), 0])
                            } else {
                                q.clone()
                            }
                        },
                    )
                    .collect()
            };
            set_ws(vec![("fk", with(fk, vec![("c", Value::Array(c))]))])
        }
        "stun" => {
            let song = kw_blow("song").and_then(|b| b.a).unwrap_or(4.0);
            let bl = arr(ws.and_then(|ws| ws.get("bl"))).iter().filter(|b| num(b.get("a")) != song).cloned().collect();
            set_ws(vec![
                ("su", g("until")),
                ("fk", Value::Null),
                ("bl", Value::Array(bl)),
                ("wd", with(&wd(), vec![("mv", Value::Null)])),
            ])
        }
        "sec" => {
            let sec = arr(w.get("s"))
                .iter()
                .map(|e| json!([e.get(0).cloned(), e.get(1).cloned(), e.get(2).cloned()]))
                .collect();
            set_ws(vec![("sec", Value::Array(sec))])
        }
        "lost" => set_ws(vec![("lost", g("at"))]),
        "wl" => {
            let list = bodies
                .iter()
                .filter(|b| !(num(b.get("h")) > 0.0) || num(b.get("k")) != 1.0 || num(b.get("z")) < 170.0)
                .cloned()
                .collect();
            with(s, vec![("ws", Value::Null), ("bodies", Value::Array(list)), heard])
        }
        "fell" => {
            let fell = json!({ "at": g("at"), "top": g("top"), "n": g("n") });
            let new_ws = match ws {
                Some(ws) => with(
                    ws,
                    vec![
                        ("fell", fell.clone()),
                        ("bl", json!([])),
                        ("fk", Value::Null),
                        ("sec", json!([])),
                        ("h", json!(0)),
                    ],
                ),
                None => s.get("ws").cloned().unwrap_or(Value::Null),
            };
            with(s, vec![("fell", fell), ("ws", new_ws), heard])
        }
        _ => s.clone(),
    }
}

fn someone(who: Option<&Value>) -> String {
    match who {
        Some(v) if truthy(Some(v)) => v.as_str().map_or_else(|| v.to_string(), str::to_string),
        _ => "A crew member".into(),
    }
}
fn word_num(v: Option<&Value>) -> String {
    match v {
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(v) => v.to_string(),
        None => "undefined".into(),
    }
}

/// `KT_LINK_TEXT.no[m]`: a refusal of the bridge's fight.
pub fn kt_link_no(m: f64) -> &'static str {
    match m {
        0.0 => "The Ketch is gone.",
        1.0 => "The fight on the bridge is over.",
        2.0 => "Your game is out of date. Leave the Ketch and reload or update to fight.",
        _ => "",
    }
}
/// `KT_LINK_TEXT.wave[w]`: the Watch's wave's word ('' for none).
pub fn kt_link_wave(w: f64) -> &'static str {
    match w {
        1.0 => "The Watch sounds! Dwarven Spheres drop from the rigging.",
        2.0 => "Sentries march up from below with the second wave!",
        3.0 => "Wave 3 of the Watch climbs aboard!",
        4.0 => "Wave 4 of the Watch climbs aboard!",
        5.0 => "The Watch-Captain climbs onto the deck!",
        _ => "",
    }
}
pub const KT_LINK_WARDENS: &str = "Two Hammer Wardens guard the landing. They wake when you pass the last hammers.";
pub const KT_LINK_WOKE: &str = "The Hammer Wardens wake!";
pub const KT_LINK_DISCORD: &str = "The Warden throws the ship out of tune! Carry cells to the four resonators.";
pub const KT_LINK_LAST_NOTE: &str = "The Last Note! Break the tuning-forks before the song ends.";
pub const KT_LINK_SONG: &str = "The Warden sings the Keel-Song! Break the tuning-forks!";
pub const KT_LINK_STUNNED: &str = "The song breaks! The Warden reels!";
pub const KT_LINK_SECTIONS: &str = "The bridge's outer ring shudders - get onto the core!";
pub const KT_LINK_WEST: &str = "The Ketch turns west!";
pub const KT_LINK_LOST: &str = "The bridge is empty. The Warden returns to the helm.";

/// The engine's need.
pub fn kt_link_engine(n: &Value) -> String {
    fill("The engine needs {n} aether cells. Bring them from the cradles to its sockets.", &[("n", word_num(Some(n)))])
}
/// A cell set in the engine.
pub fn kt_link_banked(who: Option<&Value>, k: f64, n: f64) -> String {
    fill(
        "{who} sets a cell in the engine ({k} of {n}).",
        &[("who", someone(who)), ("k", num_str(k)), ("n", num_str(n))],
    )
}
/// A cell dropped, by why.
pub fn kt_link_dropped(who: Option<&Value>, why: Option<&str>) -> String {
    let en = match why {
        Some("struck") => "{who} is struck and drops their aether cell.",
        Some("fell") => "{who} falls and drops their aether cell.",
        Some("left") => "{who} leaves the deck with their aether cell. It is lost.",
        _ => "{who} lets go of their aether cell.",
    };
    fill(en, &[("who", someone(who))])
}
/// The bridge reached.
pub fn kt_link_bridge(by: Option<&Value>) -> String {
    fill("{who} reaches the bridge. {open}", &[("who", someone(by)), ("open", kt_word("bridgeOpen").into())])
}
/// A phase begun.
pub fn kt_link_phase(n: f64) -> String {
    format!("{}!", ketch_phase_name(n))
}
/// A resonator retuned, `left` still false.
pub fn kt_link_retuned(left: f64) -> String {
    if left > 0.0 {
        let verb = if left == 1.0 { "is" } else { "are" };
        format!("A resonator rings true. {} {verb} still false.", num_str(left))
    } else {
        "The last resonator rings true! The Warden's ward breaks!".into()
    }
}
/// A fork broken, `left` standing.
pub fn kt_link_fork_broken(who: Option<&Value>, left: f64) -> String {
    if left > 0.0 {
        let verb = if left == 1.0 { "stands" } else { "stand" };
        format!("{} breaks a fork. {} {verb}.", someone(who), num_str(left))
    } else {
        format!("{} breaks the last fork!", someone(who))
    }
}
/// The Warden fallen, with who struck hardest.
pub fn kt_link_fell(top: Option<&Value>) -> String {
    let names: Vec<String> = arr(top).iter().map(|v| word_num(Some(v))).collect();
    if names.is_empty() {
        fill("The Tonal Warden falls. {open}", &[("open", KT_CABIN_OPEN.into())])
    } else {
        fill(
            "The Tonal Warden falls - {top} struck the hardest. {open}",
            &[("top", names.join(", ")), ("open", KT_CABIN_OPEN.into())],
        )
    }
}

/// THE LINK (`createKetchLink`): the ship's state, its turns said once, my place in the bridge's fight, and the whole
/// bridge's blows owed. The relay's clock and the line said are the caller's: each call takes `now` and a `say`.
#[derive(Debug, Clone)]
pub struct KetchLink {
    state: Value,
    in_at: f64,
    mine: f64,
    refused: Option<(f64, f64)>,
    served: bool,
    owed: Vec<Value>,
    paid_keys: VecDeque<String>,
    said: HashSet<String>,
    broken: HashSet<String>,
}

impl Default for KetchLink {
    fn default() -> Self {
        Self::new()
    }
}

impl KetchLink {
    /// A link to no ship.
    pub fn new() -> Self {
        KetchLink {
            state: kt_empty(),
            in_at: f64::NEG_INFINITY,
            mine: 0.0,
            refused: None,
            served: false,
            owed: Vec::new(),
            paid_keys: VecDeque::new(),
            said: HashSet::new(),
            broken: HashSet::new(),
        }
    }
    fn ws(&self) -> Option<&Value> {
        self.state.get("ws").filter(|v| truthy(Some(v)))
    }
    fn ws_fi(&self) -> f64 {
        num_or(self.ws().and_then(|w| w.get("fi")), 0.0)
    }
    fn owe(&mut self, was: &Value) {
        let ws = self.ws().cloned();
        let fi = ws.as_ref().map(|w| num(w.get("fi")));
        let was_fi = was.get("ws").filter(|v| truthy(Some(v))).map(|w| num(w.get("fi")));
        if ws.is_none() || was_fi.is_some_and(|f| Some(f) != fi) {
            self.owed.retain(|b| fi.is_some_and(|f| num(b.get("fi")) == f));
            self.paid_keys.clear();
        }
        if let (Some(ws), Some(fi)) = (&ws, fi) {
            if self.mine == fi {
                for b in arr(ws.get("bl")) {
                    let i = num(b.get("i"));
                    let key = format!("{}:{}", num_str(fi), num_str(i));
                    if kt_whole_bridge(b)
                        && !self.paid_keys.contains(&key)
                        && !self.owed.iter().any(|o| num(o.get("i")) == i && num(o.get("fi")) == fi)
                    {
                        self.owed.push(with(b, vec![("fi", nv(fi))]));
                    }
                }
            }
        }
        if self.owed.len() > KT_OWED_MAX {
            self.owed.drain(..self.owed.len() - KT_OWED_MAX);
        }
        if let Some(ws) = &ws {
            if truthy(ws.get("fell")) || truthy(ws.get("lost")) {
                let fell_at = ws.get("fell").filter(|f| truthy(Some(f))).and_then(|f| f.get("at"));
                let until = match fell_at {
                    Some(v) if !v.is_null() => num(Some(v)),
                    _ => num_or(ws.get("lost"), f64::INFINITY),
                };
                self.owed.retain(|b| num(b.get("at")) <= until);
            }
        }
    }
    fn once(&mut self, key: String, text: &str, say: &mut dyn FnMut(String)) {
        if self.said.insert(key) && !text.is_empty() {
            say(text.to_string());
        }
    }

    /// A word from the ship I stand on, heard at `now`: folded, its turns said once each.
    pub fn word(&mut self, w: &Value, now: f64, say: &mut dyn FnMut(String)) {
        if !truthy(Some(w)) {
            return;
        }
        let k = w.get("k").and_then(Value::as_str).unwrap_or("");
        if k == "no" {
            let m = num(w.get("m"));
            self.refused = Some((self.ws_fi(), m));
            say(kt_link_no(m).to_string());
            return;
        }
        let was = std::mem::replace(&mut self.state, Value::Null);
        self.state = fold_ketch(&was, w, now);
        if k == "st" && num(w.get("bb")) == 1.0 {
            self.served = true;
        }
        if k == "ws" && num(w.get("me")) == 1.0 {
            self.mine = num(w.get("fi"));
            self.refused = None;
        }
        self.owe(&was);
        let fresh = |at: f64| !at.is_finite() || now - at < 5000.0;
        let at = num(w.get("at"));
        let n = word_num(self.state.get("n"));
        let sg = num(self.state.get("sg"));
        let was_ws = was.get("ws").filter(|v| truthy(Some(v)));
        let stage = |key: &str| kt_stage(key).unwrap_or(-1.0);
        match k {
            "wave" if fresh(at) => {
                let wv = num(w.get("w"));
                self.once(format!("wave{n}.{}", word_num(w.get("w"))), kt_link_wave(wv), say);
            }
            "sg" if fresh(at) => {
                let to = num(w.get("sg"));
                if to == stage("gallery") {
                    self.once(format!("sg{n}.1"), kt_word("hatchOpen"), say);
                    self.once(format!("sg{n}.1b"), KT_LINK_WARDENS, say);
                } else if to == stage("engine") {
                    self.once(format!("sg{n}.2"), kt_word("holdOpen"), say);
                } else if to == stage("sailwalk") {
                    self.once(format!("sg{n}.3"), kt_word("engineFed"), say);
                } else if to == stage("bridge") {
                    self.once(format!("sg{n}.4"), &kt_link_bridge(w.get("by")), say);
                }
            }
            "cl" if sg == stage("engine")
                && !truthy(was.get("cl").and_then(|c| c.get("nd")))
                && truthy(w.get("nd")) =>
            {
                self.once(format!("eng{n}"), &kt_link_engine(&w["nd"]), say);
            }
            "wk" if fresh(at) => self.once(format!("wk{n}"), KT_LINK_WOKE, say),
            "bank" if fresh(at) => {
                if sg == stage("engine") {
                    let cl = self.state.get("cl");
                    let nd = num_or(cl.and_then(|c| c.get("nd")), 0.0);
                    let bk = num_or(cl.and_then(|c| c.get("bk")), 0.0);
                    say(kt_link_banked(w.get("n"), nd.js_min(bk + 1.0), nd));
                }
            }
            "drop" if fresh(at) && w.get("why").and_then(Value::as_str) != Some("lost") => {
                say(kt_link_dropped(w.get("n"), w.get("why").and_then(Value::as_str)));
            }
            "ph" if fresh(at) => {
                let p = num(w.get("n"));
                say(kt_link_phase(p));
                if p == 2.0 {
                    say(KT_LINK_DISCORD.into());
                }
                if p == 3.0 {
                    say(KT_LINK_LAST_NOTE.into());
                }
            }
            "rs" if was_ws.is_some_and(|ws| truthy(ws.get("rs"))) && fresh(at) => {
                let old = arr(was_ws.and_then(|ws| ws.get("rs")));
                let rs = arr(w.get("rs"));
                let up = rs
                    .iter()
                    .enumerate()
                    .filter(|(j, v)| num(Some(v)) == 1.0 && old.get(*j).is_some_and(|o| num(Some(o)) == 0.0))
                    .count();
                if up > 0 {
                    say(kt_link_retuned(rs.iter().filter(|v| num(Some(v)) == 0.0).count() as f64));
                }
            }
            "fk" if fresh(at - kw_blow("song").map_or(0.0, |b| b.wu)) => say(KT_LINK_SONG.into()),
            "fkb" if fresh(at) => {
                let fk = self.ws().and_then(|ws| ws.get("fk")).filter(|f| truthy(Some(f)));
                let left = fk.map_or(0, |f| arr(f.get("c")).iter().filter(|q| num(q.get(2)) > 0.0).count());
                say(kt_link_fork_broken(w.get("n"), left as f64));
            }
            "stun" if was_ws.and_then(|ws| ws.get("fk")).is_some_and(|f| truthy(Some(f))) => {
                let ws = was_ws.unwrap_or(&Value::Null);
                self.broken.insert(format!("{}:{}", word_num(ws.get("fi")), word_num(ws["fk"].get("i"))));
                if fresh(at) {
                    say(KT_LINK_STUNNED.into());
                }
            }
            "sec" if arr(w.get("s")).len() > arr(was_ws.and_then(|ws| ws.get("sec"))).len() => {
                say(KT_LINK_SECTIONS.into());
            }
            "bl" if num(w.get("b").and_then(|b| b.get("a"))) == kw_blow("west").and_then(|b| b.a).unwrap_or(5.0)
                && !truthy(was_ws.and_then(|ws| ws.get("ended")))
                && fresh(num(w.get("b").and_then(|b| b.get("at"))) - 3000.0) =>
            {
                let fi = word_num(self.ws().and_then(|ws| ws.get("fi")));
                self.once(format!("west{fi}"), KT_LINK_WEST, say);
            }
            "lost" | "wl" => {
                if fresh(at) {
                    let fi = word_num(Some(&nv(num_or(was_ws.and_then(|ws| ws.get("fi")), 0.0))));
                    self.once(format!("lost{fi}"), KT_LINK_LOST, say);
                }
                self.mine = 0.0;
            }
            "fell" if fresh(at) => self.once(format!("fell{n}"), &kt_link_fell(w.get("top")), say),
            _ => {}
        }
    }

    /// The ship's state now.
    pub fn state(&self) -> &Value {
        &self.state
    }
    /// Whether the game server rolls my blows aboard.
    pub fn served(&self) -> bool {
        self.served && num(self.state.get("n")) >= 0.0
    }
    /// Whether the room counts me in the bridge's fight.
    pub fn joined(&self) -> bool {
        self.ws().is_some_and(|ws| {
            let fi = num(ws.get("fi"));
            fi > 0.0 && self.mine == fi && !truthy(ws.get("lost")) && !truthy(ws.get("fell"))
        })
    }
    /// Whether my `in` is due at `t`.
    pub fn in_due(&self, t: f64) -> bool {
        if num(self.state.get("sg")) != kt_stage("bridge").unwrap_or(4.0) || truthy(self.state.get("fell")) {
            return false;
        }
        let heard = num(self.state.get("heardAt"));
        if let Some((fi, m)) = self.refused {
            if m == 2.0 || (fi == self.ws_fi() && t - heard < KT_HEARD_MS) {
                return false;
            }
        }
        if let Some(ws) = self.ws() {
            if self.mine == num(ws.get("fi")) && !truthy(ws.get("lost")) && t - heard < KT_HEARD_MS {
                return false;
            }
        }
        t - self.in_at >= KT_IN_RETRY_MS
    }
    /// My `in` left the socket at `t`.
    pub fn sent_in(&mut self, t: f64) {
        self.in_at = t;
    }
    /// The whole bridge's blows owed a verdict.
    pub fn owed(&self) -> &[Value] {
        &self.owed
    }
    /// Whether song `i` of the fight in hand was broken before it landed.
    pub fn song_broken(&self, i: f64) -> bool {
        self.broken.contains(&format!("{}:{}", num_str(self.ws_fi()), num_str(i)))
    }
    /// Blow `i` judged: owed no more, and remembered.
    pub fn paid(&mut self, i: f64) {
        for o in &self.owed {
            if num(o.get("i")) == i {
                let key = format!("{}:{}", word_num(o.get("fi")), num_str(i));
                if !self.paid_keys.contains(&key) {
                    self.paid_keys.push_back(key);
                }
            }
        }
        while self.paid_keys.len() > 2 * KT_OWED_MAX {
            self.paid_keys.pop_front();
        }
        self.owed.retain(|o| num(o.get("i")) != i);
    }
    /// Who carries a cell (accounts).
    pub fn carriers(&self) -> Vec<Value> {
        arr(self.state.get("cl").and_then(|c| c.get("ca")))
            .iter()
            .map(|c| c.get(0).cloned().unwrap_or(Value::Null))
            .collect()
    }
    /// Whether account `me` carries a cell.
    pub fn carrying(&self, me: Option<&str>) -> bool {
        me.is_some_and(|m| !m.is_empty() && self.carriers().iter().any(|c| c.as_str() == Some(m)))
    }
    /// Off the ship: everything forgotten.
    pub fn leave(&mut self) {
        *self = KetchLink::new();
    }
}
