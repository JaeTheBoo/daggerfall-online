//! Quest sharing with the party (`questShare.js`, `shareActions.js` and the machine's share methods).
//!
//! The sender hands over one quest's save envelope; the receiver checks it against its own parse of the quest by name
//! and builds its own copy from it, or, for a copy it already keeps in step with the party, merges it into that copy.
//! Each copy pays its own rewards: what an envelope can make this client pay is held to what turned complete in it
//! since the copy last saw it. The relay frame (`{t:'quest', ...}`) is built here as JSON: `dfo-wire` does not model it.

use serde_json::{json, Map, Value};

use crate::action::Kind;
use crate::machine::push_once;
use crate::quest::{Quest, TaskType};
use crate::resource::{Foe, Resource};
use crate::save::{link_item, shift_quest_stamps};
use crate::text::Symbol;
use crate::{parser, Machine, World};

/// The relay's cap on a quest frame (`QUEST_FRAME_MAX`).
pub const QUEST_FRAME_MAX: usize = 64 * 1024;
/// The most a share's envelope may run (`QUEST_SHARE_MAX_BYTES`): the frame's cap less room for the frame around it.
pub const QUEST_SHARE_MAX_BYTES: usize = QUEST_FRAME_MAX - 512;
/// The longest quest name a frame carries (`QUEST_NAME_MAX`, UTF-16 units).
pub const QUEST_NAME_MAX: usize = 80;
/// The questlines stamp this crate reads (`QL_STAMP`).
pub const QL_STAMP: i64 = 1;
/// The actions a copy runs again when they turned complete in a partner's envelope (`REPLAYABLE_ONE_TIME_ACTIONS`).
pub const REPLAYABLE_ONE_TIME_ACTIONS: [&str; 5] = [
    "TeleportPc",
    "GivePc",
    "TrainPc",
    "GetItem",
    "RevealLocation",
];
/// The two guild quests online waits on a standing for (`ONLINE_REPUTE_GATES`).
pub const ONLINE_REPUTE_GATES: [(&str, i32); 2] = [("N0B10Y03", 10), ("N0B20Y02", 20)];

/// The four guilds a guild quest's list row can name (`GUILDS`): name, guild group, faction.
const GUILDS: [(&str, i32, i32); 4] = [
    ("FightersGuild", 11, 41),
    ("MagesGuild", 10, 40),
    ("ThievesGuild", 4, 42),
    ("DarkBrotherhood", 3, 108),
];

/// Which list holds a quest (`findQuestMeta`'s `scope`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaScope {
    /// The lists started with the game.
    Init,
    /// A guild's pool.
    Guild,
    /// A social group's pool.
    Social,
}

/// A quest's row in the quest lists (`findQuestMeta`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestMeta {
    /// Which list.
    pub scope: MetaScope,
    /// The pool's guild group (-1 for the init list).
    pub group: i32,
    /// Taken once only (`oneTime`).
    pub one_time: bool,
    /// The membership the row asks (`N`onmember, `M`ember, `P`rospect or a deity's letter).
    pub membership: char,
}

/// `onlineRepute.js` `reputeGated`: the guild pool as the shared world offers it - online, without a gated quest
/// whose standing `rep` has not reached.
pub fn repute_gated(pool: Vec<String>, rep: i32, online: bool) -> Vec<String> {
    if !online {
        return pool;
    }
    pool.into_iter()
        .filter(|n| online_repute_gate(n).is_none_or(|need| rep >= need))
        .collect()
}

/// The standing a gated quest waits on online, `None` for a quest with no gate.
pub fn online_repute_gate(name: &str) -> Option<i32> {
    ONLINE_REPUTE_GATES
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, r)| *r)
}

/// `isMainQuestName`: the main story's quests and the starts, never shared.
pub fn is_main_quest_name(name: &str) -> bool {
    let up = name.to_uppercase();
    name.starts_with("S0000")
        || name == "_BRISIEN"
        || crate::machine::PROTECTED_QUESTS[3..].contains(&up.as_str())
}

// ---- JSON helpers: the JS's own reading of a value ----

/// A number as JSON.stringify writes it: a whole value without a point.
fn canon(v: &Value) -> String {
    match v {
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            let fields: Vec<String> = keys
                .into_iter()
                .map(|k| format!("{}:{}", Value::String(k.clone()), canon(&o[k])))
                .collect();
            format!("{{{}}}", fields.join(","))
        }
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.007_199_254_740_992e15 => {
                format!("{}", f as i64)
            }
            _ => n.to_string(),
        },
        other => other.to_string(),
    }
}

/// `same` (shareActions.js): equal as canonical JSON; a missing value is equal only to a missing one.
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => canon(a) == canon(b),
        (None, None) => true,
        _ => false,
    }
}

/// `===` between two JSON values (a number by value).
fn js_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::Object(_)), _) | (_, Some(Value::Object(_))) => false,
        (Some(Value::Array(_)), _) | (_, Some(Value::Array(_))) => false,
        (a, b) => a == b,
    }
}

fn is_finite(v: Option<&Value>) -> bool {
    v.is_some_and(Value::is_number)
}
fn is_count(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64)
        .is_some_and(|f| f.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&f))
}
fn is_bool(v: Option<&Value>) -> bool {
    v.is_some_and(Value::is_boolean)
}
fn is_null(v: Option<&Value>) -> bool {
    v.is_some_and(Value::is_null)
}
fn obj(v: &Value) -> Option<&Map<String, Value>> {
    v.as_object()
}
fn inner_name(original: &str) -> String {
    Symbol::new(original).name
}

// ---- shareActions.js ----

/// One progress field's check: the partner's value and the local parse's.
type Check = fn(Option<&Value>, Option<&Value>) -> bool;

/// The progress a shared envelope may carry, by action type and field (`progress`).
fn progress_law(kind: &str, key: &str) -> Option<Check> {
    Some(match (kind, key) {
        ("PlaySound", "lastTimePlayed") => |v, _| is_finite(v),
        ("PcAt" | "DroppedItemAtPlace", "textShown") => |v, _| is_bool(v),
        ("CreateFoe", "lastSpawnTime") => |v, _| is_finite(v),
        ("CreateFoe", "spawnCounter") => |v, _| is_count(v),
        ("CreateFoe", "msgMessageID") => {
            |v, own| js_eq(v, own) || v.and_then(Value::as_f64) == Some(-1.0)
        }
        ("WhenPcEntersExits", "currentLocationType" | "previousLocationType") => |v, _| {
            v.and_then(Value::as_f64)
                .is_some_and(|f| f.fract() == 0.0 && (0.0..=65535.0).contains(&f))
        },
        ("RunQuest", "questStarted") => |v, _| is_bool(v),
        ("RunQuest", "questUId") => |v, _| is_null(v) || is_count(v),
        _ => return None,
    })
}
const PROGRESS_KEYS: [(&str, &[&str]); 6] = [
    ("PlaySound", &["lastTimePlayed"]),
    ("PcAt", &["textShown"]),
    ("DroppedItemAtPlace", &["textShown"]),
    (
        "CreateFoe",
        &["lastSpawnTime", "spawnCounter", "msgMessageID"],
    ),
    (
        "WhenPcEntersExits",
        &["currentLocationType", "previousLocationType"],
    ),
    ("RunQuest", &["questStarted", "questUId"]),
];

/// The progress that is the holder's own, never taken from the partner (`holders`).
fn holder_law(kind: &str, key: &str) -> Option<Check> {
    Some(match (kind, key) {
        ("QlAct", "from") => |v, _| is_null(v) || is_count(v),
        ("DailyFrom", "guardAnchor") => |v, _| is_null(v) || is_finite(v),
        ("DailyFrom", "guardAway") => |v, _| is_bool(v),
        ("CastSpellDo", "classicEffects") => |v, own| {
            if own.is_none_or(Value::is_null) {
                is_null(v) || v.is_some_and(Value::is_array)
            } else {
                same(v, own)
            }
        },
        _ => return None,
    })
}
const HOLDER_KEYS: [(&str, &[&str]); 3] = [
    ("QlAct", &["from"]),
    ("DailyFrom", &["guardAnchor", "guardAway"]),
    ("CastSpellDo", &["classicEffects"]),
];

fn keys_of<'a>(table: &[(&str, &'a [&'a str])], kind: &str) -> &'a [&'a str] {
    table
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or(&[], |(_, v)| v)
}

/// What a copy parsed by an earlier build writes otherwise: accepted, never taken (`legacy`).
fn legacy_law(kind: &str, key: &str) -> Option<Check> {
    match (kind, key) {
        ("Climate", "climate") => Some(|v, own| {
            let want = match own.and_then(Value::as_i64) {
                Some(225) => 224,
                Some(230) => 226,
                _ => return false,
            };
            v.and_then(Value::as_f64) == Some(want as f64)
        }),
        _ => None,
    }
}

/// `sharedActionMatches`: the partner's action is the local parse's, with only bounded progress of its own.
pub fn shared_action_matches(own: &Value, incoming: &Value) -> bool {
    let kind = own.get("type").and_then(Value::as_str).unwrap_or("");
    if !incoming.is_object()
        || incoming.get("type").and_then(Value::as_str) != Some(kind)
        || !is_bool(incoming.get("isComplete"))
        || !js_eq(
            incoming.get("isTriggerCondition"),
            own.get("isTriggerCondition"),
        )
        || !js_eq(
            incoming.get("isAlwaysOnTriggerCondition"),
            own.get("isAlwaysOnTriggerCondition"),
        )
    {
        return false;
    }
    let got = incoming.get("actionSpecific").filter(|v| !v.is_null());
    let Some(expected) = own.get("actionSpecific").and_then(obj) else {
        return got.is_none();
    };
    let Some(got) = got.and_then(obj) else {
        return false;
    };
    if got.keys().any(|k| !expected.contains_key(k)) {
        return false;
    }
    for (key, value) in expected {
        let received = got.get(key);
        if same(Some(value), received) {
            continue;
        }
        if kind == "StartQuest" && key == "questName" && value.as_str() == Some("") {
            let index = expected
                .get("questIndex1")
                .and_then(Value::as_i64)
                .unwrap_or(0);
            if index > 0 && received.and_then(Value::as_str) == Some(&format!("S{index:07}")) {
                continue;
            }
        }
        if kind == "WorldUpdate"
            && key == "variant"
            && value.as_str() == Some("-")
            && received.and_then(Value::as_str) == Some("")
        {
            continue;
        }
        let law = progress_law(kind, key)
            .or_else(|| holder_law(kind, key))
            .or_else(|| legacy_law(kind, key));
        if !law.is_some_and(|f| f(received, Some(value))) {
            return false;
        }
    }
    true
}

/// `takeLocalActions`: the local parse's actions with the partner's checked progress over them; the holder's own
/// progress is `live`'s (the copy a resync lands on) or, for a fresh copy, the local parse's.
pub fn take_local_actions(local: &Value, data: &Value, live: Option<&Value>) -> Value {
    let mut out = data.clone();
    let empty = Vec::new();
    let tasks = data
        .get("tasks")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let new_tasks: Vec<Value> = tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let mut t = task.clone();
            let actions = task
                .get("actions")
                .and_then(Value::as_array)
                .unwrap_or(&empty);
            let new_actions: Vec<Value> = actions
                .iter()
                .enumerate()
                .map(|(j, action)| {
                    let own = &local["tasks"][i]["actions"][j];
                    let kind = own.get("type").and_then(Value::as_str).unwrap_or("");
                    let mut specific = own.get("actionSpecific").and_then(obj).cloned();
                    if let Some(sp) = specific.as_mut() {
                        if let Some(theirs) = action.get("actionSpecific").and_then(obj) {
                            for key in keys_of(&PROGRESS_KEYS, kind) {
                                if let Some(v) = theirs.get(*key) {
                                    sp.insert((*key).into(), v.clone());
                                }
                            }
                        }
                        let kept = live.map(|l| &l["tasks"][i]["actions"][j]);
                        if let Some(kept_sp) = kept
                            .filter(|k| k.get("type").and_then(Value::as_str) == Some(kind))
                            .and_then(|k| k.get("actionSpecific"))
                            .and_then(obj)
                        {
                            for key in keys_of(&HOLDER_KEYS, kind) {
                                if let Some(v) = kept_sp.get(*key) {
                                    sp.insert((*key).into(), v.clone());
                                }
                            }
                        }
                    }
                    let mut a = own.as_object().cloned().unwrap_or_default();
                    a.insert(
                        "isComplete".into(),
                        action.get("isComplete").cloned().unwrap_or(Value::Null),
                    );
                    a.insert(
                        "actionSpecific".into(),
                        specific.map_or(Value::Null, Value::Object),
                    );
                    Value::Object(a)
                })
                .collect();
            t["actions"] = Value::Array(new_actions);
            t
        })
        .collect();
    out["tasks"] = Value::Array(new_tasks);
    out
}

// ---- questShare.js: the envelope ----

/// The task types whose symbol is minted at parse (`MINTED_TASK_TYPES`): the same task by its place, not its number.
fn minted_task_type(t: &str) -> bool {
    t == TaskType::Headless.name() || t == TaskType::PersistUntil.name()
}

/// `shapeMismatch`: does the envelope's shape match `local` (the receiver's own parse's save)? The word for the
/// first thing that differs, or `None`.
pub fn shape_mismatch(local: &Value, data: &Value) -> Option<&'static str> {
    let empty = Vec::new();
    let ref_tasks = local
        .get("tasks")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let Some(tasks) = data.get("tasks").and_then(Value::as_array) else {
        return Some("tasks");
    };
    if tasks.len() != ref_tasks.len() {
        return Some("tasks");
    }
    let mut task_names: Vec<String> = Vec::new();
    for (t, r) in tasks.iter().zip(ref_tasks) {
        let rtype = r.get("type").and_then(Value::as_str).unwrap_or("");
        let Some(original) = t
            .get("symbol")
            .and_then(|s| s.get("original"))
            .and_then(Value::as_str)
            .filter(|_| t.is_object() && t.get("type").and_then(Value::as_str) == Some(rtype))
        else {
            return Some("task");
        };
        if minted_task_type(rtype) {
            if original.is_empty() || !original.bytes().all(|b| b.is_ascii_digit()) {
                return Some("task");
            }
            if rtype == TaskType::PersistUntil.name()
                && !js_eq(
                    t.get("targetSymbol").and_then(|s| s.get("original")),
                    r.get("targetSymbol").and_then(|s| s.get("original")),
                )
            {
                return Some("task");
            }
        } else if r
            .get("symbol")
            .and_then(|s| s.get("original"))
            .and_then(Value::as_str)
            != Some(original)
        {
            return Some("task");
        }
        let name = inner_name(original);
        if task_names.contains(&name) {
            return Some("task");
        }
        task_names.push(name);
        let ref_acts = r.get("actions").and_then(Value::as_array).unwrap_or(&empty);
        let Some(acts) = t.get("actions").and_then(Value::as_array) else {
            return Some("actions");
        };
        if acts.len() != ref_acts.len() {
            return Some("actions");
        }
        if !ref_acts
            .iter()
            .zip(acts)
            .all(|(o, a)| shared_action_matches(o, a))
        {
            return Some("action");
        }
    }
    let Some(res) = data.get("resources").and_then(Value::as_array) else {
        return Some("resources");
    };
    let ref_res = local
        .get("resources")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let sym_of = |r: &Value| -> Option<String> {
        r.get("symbol")
            .and_then(|s| s.get("original"))
            .and_then(Value::as_str)
            .map(str::to_string)
    };
    let want: Vec<(Option<String>, Option<&str>)> = ref_res
        .iter()
        .map(|r| (sym_of(r), r.get("type").and_then(Value::as_str)))
        .collect();
    let persons: Vec<String> = ref_res
        .iter()
        .filter(|r| r.get("type").and_then(Value::as_str) == Some("Person"))
        .map(|r| inner_name(&sym_of(r).unwrap_or_default()))
        .collect();
    let mut seen: Vec<String> = Vec::new();
    for r in res {
        let Some(sym) = r.is_object().then(|| sym_of(r)).flatten() else {
            return Some("resource");
        };
        if seen.contains(&sym) {
            return Some("resource");
        }
        seen.push(sym.clone());
        let rtype = r.get("type").and_then(Value::as_str);
        // a Map keyed by symbol: the last of a repeated one answers
        if let Some((_, t)) = want.iter().rev().find(|(s, _)| s.as_deref() == Some(&sym)) {
            if *t != rtype {
                return Some("resource");
            }
            continue;
        }
        let home = sym
            .strip_prefix('_')
            .and_then(|s| s.strip_suffix("_home_"))
            .filter(|s| !s.is_empty());
        if !home.is_some_and(|h| rtype == Some("Place") && persons.iter().any(|p| p == h)) {
            return Some("resource");
        }
    }
    if want
        .iter()
        .any(|(s, _)| !s.as_ref().is_some_and(|s| seen.contains(s)))
    {
        return Some("resources");
    }
    None
}

/// `takeLocalItems`: each Item resource's item is the local parse's roll, never the partner's bytes.
pub fn take_local_items(local: &Quest, data: &Value) -> Value {
    let mut out = data.clone();
    if let Some(res) = out.get_mut("resources").and_then(Value::as_array_mut) {
        for r in res {
            if r.get("type").and_then(Value::as_str) != Some("Item") {
                continue;
            }
            let Some(sym) = r
                .get("symbol")
                .and_then(|s| s.get("original"))
                .and_then(Value::as_str)
            else {
                continue;
            };
            // the local Map is keyed by inner name, the lookup by the symbol as written
            let Some(own) = local
                .resources
                .iter()
                .rev()
                .find(|x| x.symbol.original == sym)
                .and_then(Resource::item)
            else {
                continue;
            };
            let mut specific = r
                .get("resourceSpecific")
                .and_then(obj)
                .cloned()
                .unwrap_or_default();
            specific.insert("artifact".into(), json!(own.artifact));
            specific.insert("item".into(), own.data.clone().unwrap_or(Value::Null));
            r["resourceSpecific"] = Value::Object(specific);
        }
    }
    out
}

const MARKER_LISTS: [&str; 2] = ["questSpawnMarkers", "questItemMarkers"];

fn map_place_markers(
    data: &Value,
    each: impl Fn(&Map<String, Value>, &Value, &Value) -> Value,
) -> Value {
    let mut out = data.clone();
    let Some(res) = out.get_mut("resources").and_then(Value::as_array_mut) else {
        return out;
    };
    for r in res {
        if r.get("type").and_then(Value::as_str) != Some("Place") {
            continue;
        }
        let symbol = r.get("symbol").cloned().unwrap_or(Value::Null);
        let Some(sd) = r
            .get("resourceSpecific")
            .and_then(|x| x.get("siteDetails"))
            .filter(|sd| sd.is_object())
            .cloned()
        else {
            continue;
        };
        if !MARKER_LISTS
            .iter()
            .any(|k| sd.get(*k).is_some_and(Value::is_array))
        {
            continue;
        }
        let mut new_sd = sd.clone();
        for k in MARKER_LISTS {
            if let Some(list) = sd.get(k).and_then(Value::as_array) {
                new_sd[k] = Value::Array(
                    list.iter()
                        .map(|m| {
                            m.as_object()
                                .map_or_else(|| m.clone(), |m| each(m, &sd, &symbol))
                        })
                        .collect(),
                );
            }
        }
        r["resourceSpecific"]["siteDetails"] = new_sd;
    }
    out
}

/// `ownSymbol`: the marker's Place symbol is the resource's own, with the name its original derives.
fn own_symbol(m: Option<&Value>, symbol: &Value) -> bool {
    let (Some(m), Some(s)) = (m.and_then(obj), symbol.as_object()) else {
        return false;
    };
    let original = m.get("original").and_then(Value::as_str).unwrap_or("");
    js_eq(m.get("original"), s.get("original"))
        && m.get("name").and_then(Value::as_str) == Some(&inner_name(original))
        && m.len() == 2
}

/// `slimShareMarkers`: each marker without the four fields its site already says.
pub fn slim_share_markers(data: &Value) -> Value {
    map_place_markers(data, |m, sd, symbol| {
        let mut out = m.clone();
        if js_eq(m.get("questUID"), sd.get("questUID")) {
            out.remove("questUID");
        }
        if own_symbol(m.get("placeSymbol"), symbol) {
            out.remove("placeSymbol");
        }
        if is_null(m.get("targetResources")) {
            out.remove("targetResources");
        }
        if m.get("buildingKey").and_then(Value::as_f64) == Some(0.0) {
            out.remove("buildingKey");
        }
        Value::Object(out)
    })
}

/// `fullShareMarkers`: each marker whole again.
pub fn full_share_markers(data: &Value) -> Value {
    map_place_markers(data, |m, sd, symbol| {
        let mut out = Map::new();
        if let Some(uid) = sd.get("questUID") {
            out.insert("questUID".into(), uid.clone());
        }
        let place = if symbol.is_null() {
            Value::Null
        } else {
            let original = symbol.get("original").cloned().unwrap_or(Value::Null);
            let name = inner_name(original.as_str().unwrap_or(""));
            json!({ "original": original, "name": name })
        };
        out.insert("placeSymbol".into(), place);
        out.insert("targetResources".into(), Value::Null);
        out.insert("buildingKey".into(), json!(0));
        for (k, v) in m {
            out.insert(k.clone(), v.clone());
        }
        Value::Object(out)
    })
}

/// `shareEnvelopeEnding`: an envelope whose `end quest` has run.
pub fn share_envelope_ending(data: &Value) -> bool {
    data.get("tasks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|t| t.get("actions").and_then(Value::as_array))
        .flatten()
        .any(|a| {
            a.get("type").and_then(Value::as_str) == Some("EndQuest")
                && a.get("isComplete") == Some(&Value::Bool(true))
        })
}

/// `shareSignature`: everything a partner's copy can take from this one - the journal's length, the end, every
/// task's flag and action's completion, each Foe's kills and injury - compared for change.
pub fn share_signature(q: &Quest) -> String {
    let mut parts: Vec<String> = vec![
        q.log.len().to_string(),
        u8::from(q.complete).to_string(),
        q.ticks_to_end.to_string(),
    ];
    for t in &q.tasks {
        parts.push(u8::from(t.triggered).to_string());
        parts.extend(
            t.actions
                .iter()
                .map(|a| u8::from(a.is_complete).to_string()),
        );
    }
    for r in &q.resources {
        if let Some(f) = r.foe() {
            parts.push(format!(
                "{}{}",
                f.kill_count,
                if f.injured { "i" } else { "" }
            ));
        }
    }
    parts.join(",")
}

/// A prepared share: the quest's name, its display name and its envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
    /// The quest's name.
    pub quest_name: String,
    /// Its display name (`null` where it has none).
    pub display_name: Value,
    /// The envelope.
    pub data: Value,
}

/// `prepareShareData`: an envelope ready to send, or the refusal's reason.
pub fn prepare_share_data(
    data: Option<Value>,
    world: &dyn World,
) -> Result<Prepared, &'static str> {
    let Some(mut data) = data else {
        return Err("gone");
    };
    let name = data
        .get("questName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if is_main_quest_name(&name) {
        return Err("mainQuest");
    }
    if world.questline_step(&name) {
        return Err("questline");
    }
    data["build"] = json!(world.build_tag());
    let slim = slim_share_markers(&data);
    let text = serde_json::to_string(&slim).unwrap_or_default();
    if text.encode_utf16().count() > QUEST_SHARE_MAX_BYTES {
        return Err("tooLarge");
    }
    Ok(Prepared {
        quest_name: name,
        display_name: slim.get("displayName").cloned().unwrap_or(Value::Null),
        data: slim,
    })
}

/// `syncBaselineAfter`: the host's sync baseline after a receipt. `Some(None)` keeps `prev`; `Some("")` sends next.
pub fn sync_baseline_after(
    q: &Quest,
    result: &ShareResult,
    prev: Option<String>,
) -> Option<String> {
    if result.held {
        return prev;
    }
    Some(if q.kept_local > 0 || !result.resync {
        String::new()
    } else {
        share_signature(q)
    })
}

/// The frame a share is sent in (`online.js shareQuest`): `{t:'quest', quest:{questName, displayName, data}}`.
pub fn quest_frame(p: &Prepared, extra: &[(&str, Value)]) -> Value {
    let mut data = p.data.clone();
    for (k, v) in extra {
        data[*k] = v.clone();
    }
    json!({
        "t": "quest",
        "quest": {
            "questName": p.quest_name,
            "displayName": p.display_name.as_str().unwrap_or(""),
            "data": data,
        },
    })
}

/// A party member's share as the hub hands it on (`wire.js validQuestFrame`).
#[derive(Clone, Debug, PartialEq)]
pub struct QuestFrame {
    /// The sender's account.
    pub acct: String,
    /// The sender's name as the relay said it, if it did (printable ASCII, trimmed).
    pub name: Option<String>,
    /// The quest's name.
    pub quest_name: String,
    /// Its display name.
    pub display_name: String,
    /// The envelope, opaque to the wire.
    pub data: Value,
}

fn utf16_prefix(s: &str, max: usize) -> String {
    let mut n = 0;
    s.chars()
        .take_while(|c| {
            n += c.len_utf16();
            n <= max
        })
        .collect()
}

/// `validQuestFrame`: a hub's quest frame, checked, or `None`.
// shortcut: the name is not run through the wire's name filter (`nameAllowed`); dfo-wire owns it, upgrade when it does.
pub fn valid_quest_frame(m: &Value) -> Option<QuestFrame> {
    if m.get("t").and_then(Value::as_str) != Some("quest") {
        return None;
    }
    let acct = m.get("acct").and_then(Value::as_str).filter(|a| {
        (4..=40).contains(&a.len())
            && a.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })?;
    let name = match m.get("name") {
        None | Some(Value::Null) => None,
        Some(n) => {
            let raw = n.as_str().map_or_else(|| n.to_string(), str::to_string);
            let s: String = raw.chars().filter(|c| (' '..='~').contains(c)).collect();
            Some(s.trim().to_string())
        }
    };
    let q = m.get("quest").and_then(obj)?;
    let quest_name = utf16_prefix(
        q.get("questName").and_then(Value::as_str).unwrap_or(""),
        QUEST_NAME_MAX,
    );
    let display_name = utf16_prefix(
        q.get("displayName").and_then(Value::as_str).unwrap_or(""),
        QUEST_NAME_MAX,
    );
    let data = q.get("data").filter(|d| d.is_object())?;
    if quest_name.is_empty() {
        return None;
    }
    Some(QuestFrame {
        acct: acct.to_string(),
        name,
        quest_name,
        display_name,
        data: data.clone(),
    })
}

// ---- the questlines state of a shared copy (qlState.js) ----

fn id_list(v: Option<&Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for x in v.and_then(Value::as_array).into_iter().flatten() {
        if x.as_str().is_some_and(|s| !s.is_empty()) && !out.contains(x) {
            out.push(x.clone());
        }
    }
    out
}

/// `readState`: a save's `ql` read back, or null.
pub fn read_ql_state(data: &Value) -> Value {
    if data.get("stamp").and_then(Value::as_f64) != Some(QL_STAMP as f64) {
        return Value::Null;
    }
    let tier = data
        .get("tier")
        .filter(|t| is_count(Some(t)) || t.as_i64().is_some())
        .and_then(Value::as_i64)
        .map_or(1, |t| t.clamp(1, 4));
    let str_map: Map<String, Value> = data
        .get("choices")
        .and_then(obj)
        .into_iter()
        .flatten()
        .filter(|(_, x)| x.as_str().is_some_and(|s| !s.is_empty()))
        .map(|(k, x)| (k.clone(), x.clone()))
        .collect();
    let counts: Map<String, Value> = data
        .get("acts")
        .and_then(obj)
        .into_iter()
        .flatten()
        .filter(|(_, x)| is_count(Some(x)) && x.as_f64().is_some_and(|f| f > 0.0))
        .map(|(k, x)| (k.clone(), x.clone()))
        .collect();
    json!({
        "stamp": QL_STAMP,
        "tier": tier,
        "opened": id_list(data.get("opened")),
        "done": id_list(data.get("done")),
        "failed": id_list(data.get("failed")),
        "choices": str_map,
        "outcome": data.get("outcome").filter(|o| o.as_str().is_some_and(|s| !s.is_empty())).cloned().unwrap_or(Value::Null),
        "paid": data.get("paid") == Some(&Value::Bool(true)),
        "moved": data.get("moved") == Some(&Value::Bool(true)),
        "acts": counts,
        "received": data.get("received") == Some(&Value::Bool(true)),
        "reread": id_list(data.get("reread")),
    })
}

/// `receivedState`: a shared copy's questlines state - the party's progress, the holder's reward unpaid.
pub fn received_ql_state(data: &Value) -> Value {
    let mut st = read_ql_state(data);
    if let Some(o) = st.as_object_mut() {
        o.insert("tier".into(), json!(1));
        o.insert("paid".into(), json!(false));
        o.insert("moved".into(), json!(false));
        o.insert("acts".into(), json!({}));
        o.insert("received".into(), json!(true));
    }
    st
}

/// `mergeSharedState`: a resync's questlines state, monotonic; what is the holder's own stays.
pub fn merge_ql_state(local: &Value, incoming: &Value) -> Value {
    if local.is_null() {
        return Value::Null;
    }
    let inc = read_ql_state(incoming);
    if inc.is_null() {
        return local.clone();
    }
    let union = |k: &str| -> Vec<Value> {
        let mut out = id_list(local.get(k));
        for x in id_list(inc.get(k)) {
            if !out.contains(&x) {
                out.push(x);
            }
        }
        out
    };
    let done = union("done");
    let failed: Vec<Value> = union("failed")
        .into_iter()
        .filter(|x| !done.contains(x))
        .collect();
    let mut choices = inc
        .get("choices")
        .and_then(obj)
        .cloned()
        .unwrap_or_default();
    for (k, v) in local.get("choices").and_then(obj).into_iter().flatten() {
        choices.insert(k.clone(), v.clone());
    }
    let mut out = local.clone();
    out["opened"] = Value::Array(union("opened"));
    out["done"] = Value::Array(done);
    out["failed"] = Value::Array(failed);
    out["choices"] = Value::Object(choices);
    if out.get("outcome").is_none_or(Value::is_null) {
        out["outcome"] = inc.get("outcome").cloned().unwrap_or(Value::Null);
    }
    out
}

// ---- the stamps on a partner's envelope (questStamps.js) ----

/// `questDataOnThisClock`: a partner's envelope with its countdowns moved onto this character's clock.
pub fn quest_data_on_this_clock(data: &Value, now_seconds: f64, world_seconds: f64) -> Value {
    if !data.is_object() || !now_seconds.is_finite() {
        return data.clone();
    }
    let now = now_seconds.floor();
    let mut copy = data.clone();
    let from = copy
        .get("ownSecondsAt")
        .and_then(Value::as_f64)
        .unwrap_or_else(|| world_seconds.floor());
    if from.is_finite() {
        shift_quest_stamps(&mut copy, now - from, true, false);
    }
    copy["ownSecondsAt"] = crate::save::num(now);
    if let Some(o) = copy.as_object_mut() {
        o.remove("questRoll");
    }
    copy
}

// ---- the receiver's verdict ----

/// What came of a share (`receiveSharedQuest`'s answer): `ok` with the copy, or the refusal's reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShareResult {
    /// Taken.
    pub ok: bool,
    /// Why not (`gone`, `mainQuest`, `questline`, `active`, `done`, `guild`, `repute`, `shelved`, `mismatch`,
    /// `unknown`, `restore`, `finished`).
    pub reason: Option<&'static str>,
    /// The copy it landed on.
    pub quest: Option<u64>,
    /// It brought an existing copy up to date.
    pub resync: bool,
    /// A partner's word that it holds the copy.
    pub held: bool,
    /// A refusal not to be said (a partner's held answer).
    pub quiet: bool,
    /// The guild a `guild` refusal names.
    pub guild: Option<&'static str>,
    /// The standing a `repute` refusal asks.
    pub need: Option<i32>,
}

impl ShareResult {
    fn refused(reason: &'static str) -> ShareResult {
        ShareResult {
            reason: Some(reason),
            ..ShareResult::default()
        }
    }
    /// As the JS writes it (`{ok, reason, resync, ...}`), the copy by its uid.
    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("ok".into(), json!(self.ok));
        if let Some(r) = self.reason {
            o.insert("reason".into(), json!(r));
        }
        if let Some(q) = self.quest {
            o.insert("quest".into(), json!(q));
        }
        for (k, v) in [
            ("resync", self.resync),
            ("held", self.held),
            ("quiet", self.quiet),
        ] {
            if v {
                o.insert(k.into(), json!(true));
            }
        }
        if let Some(g) = self.guild {
            o.insert("guild".into(), json!(g));
        }
        if let Some(n) = self.need {
            o.insert("need".into(), json!(n));
        }
        Value::Object(o)
    }
}

/// What the receiver's host hands a receipt (`ctx`).
#[derive(Clone, Debug, Default)]
pub struct ReceiveCtx {
    /// The player's guild memberships: guild group and the guild's name (`memberships`).
    pub memberships: Vec<(i32, String)>,
    /// The sender's account (`from`).
    pub from: Option<String>,
    /// Lay the copy's dungeons on the online world's sizes (`online`); `None` reads the page.
    pub online: Option<bool>,
}

enum Gate {
    Refuse(ShareResult),
    Resync,
    Fresh(Option<QuestMeta>),
}

// ---- refusal words (English; the text core's) ----

fn refusal_text(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "gone" => "That quest is no longer active.",
        "tooLarge" => "This quest is too complex to share.",
        "mainQuest" => "The main quest cannot be shared.",
        "questline" => "A questline is your own road. Its steps cannot be shared.",
        "active" => "already have this quest.",
        "done" => "have already done this quest.",
        "mismatch" => "received a quest that did not match your own copy.",
        "unknown" => "do not know this quest.",
        "guild" => "are not a member of the guild this quest requires.",
        "repute" => "do not yet have the standing with its guild this quest asks for.",
        _ => return None,
    })
}

/// `SHARE_REFUSAL_TEXT`: the sender's word for a refusal.
pub fn sender_refusal_text(reason: &str) -> Option<&'static str> {
    refusal_text(reason)
}

fn receiver_refusal_text(reason: &str) -> Option<&'static str> {
    Some(match reason {
        "gone" => "no longer have a copy of it to bring up to date.",
        "tooLarge" => "were sent a quest too large to read.",
        "mainQuest" => "cannot be given the main quest.",
        "questline" => "cannot be given a step of a questline. Each player walks their own.",
        "restore" => "could not rebuild it in your world.",
        "shelved" => "have abandoned it. Reclaim it from the Quests tab of the pause menu to take it up again.",
        _ => return None,
    })
}

fn guild_name_text(guild: &str) -> Option<&'static str> {
    Some(match guild {
        "FightersGuild" => "the Fighters Guild",
        "MagesGuild" => "the Mages Guild",
        "ThievesGuild" => "the Thieves Guild",
        "DarkBrotherhood" => "the Dark Brotherhood",
        _ => return None,
    })
}

/// `shareSkewText`: what a refusal that says the copies disagree adds, read off the sender's build.
pub fn share_skew_text(theirs: Option<&str>, mine: &str) -> String {
    match theirs {
        None | Some("") => " Their game is out of date. They should reload the page.".into(),
        Some(t) if t == mine => String::new(),
        Some(_) => {
            " You are on different versions of the game. Both of you should reload the page.".into()
        }
    }
}

/// `shareRefusalText`: the fragment a receiver reads after "... but you", naming the guild where the gate was one;
/// `their_build` (`Some`: the envelope's `build`) adds a skew to a refusal that says the copies disagree.
pub fn share_refusal_text(
    r: &ShareResult,
    their_build: Option<Option<&str>>,
    mine: &str,
) -> Option<String> {
    let reason = r.reason?;
    if reason == "guild" {
        if let Some(g) = r.guild.and_then(guild_name_text) {
            return Some(format!(
                "are not a member of {g}, which this quest requires."
            ));
        }
    }
    let base = receiver_refusal_text(reason).or_else(|| refusal_text(reason))?;
    match their_build {
        Some(b) if ["mismatch", "unknown", "restore"].contains(&reason) => {
            Some(format!("{base}{}", share_skew_text(b, mine)))
        }
        _ => Some(base.to_string()),
    }
}

/// `shareRefusedLine`: the receiver's whole line.
pub fn share_refused_line(
    r: &ShareResult,
    who: &str,
    quest: &str,
    their_build: Option<Option<&str>>,
    mine: &str,
) -> String {
    match share_refusal_text(r, their_build, mine) {
        Some(why) => format!("{who} tried to share \"{quest}\", but you {why}"),
        None => format!("Could not receive the quest \"{quest}\" from {who}."),
    }
}

/// `shareReceivedLine`.
pub fn share_received_line(who: &str, quest: &str) -> String {
    format!("{who} shared a quest: \"{quest}\".")
}

/// `shareSentLine`.
pub fn share_sent_line(sent: bool, quest: &str) -> String {
    if sent {
        format!("Shared \"{quest}\" with your party.")
    } else {
        "Could not share that quest right now.".into()
    }
}

/// `sayShareRefusal`: whether a refusal is to be said - a deliberate share's always, a sync's once per sharer,
/// quest, reason and copy. `said` is the host's set.
pub fn say_share_refusal(
    said: &mut Vec<String>,
    acct: &str,
    quest_name: &str,
    r: &ShareResult,
    sync: bool,
    copy: &str,
) -> bool {
    if r.quiet {
        return false;
    }
    let key = format!(
        "{acct}|{quest_name}|{}|{}|{copy}",
        r.reason.unwrap_or("undefined"),
        r.guild.unwrap_or("")
    );
    let fresh = !said.contains(&key);
    if fresh {
        said.push(key);
    }
    !sync || fresh
}

impl Foe {
    /// `creditPartnerKill`: a party member's kill of this Foe counts unless their envelope already brought it.
    /// Answers whether it counted.
    pub fn credit_partner_kill(&mut self, owner: Option<&str>) -> bool {
        let key = owner.unwrap_or("");
        if let Some(e) = self
            .learned_kills
            .iter_mut()
            .find(|(k, n)| k == key && *n > 0)
        {
            e.1 -= 1;
            return false;
        }
        self.kill_count += 1;
        true
    }
}

// ---- the machine's share moves ----

impl Machine {
    fn index_of(&self, uid: u64) -> Option<usize> {
        self.quests.iter().position(|q| q.uid == uid)
    }

    /// `hasActiveQuestNamed`.
    pub fn has_active_quest_named(&self, name: &str) -> bool {
        self.shared_candidate_named(name).is_some()
    }

    /// `hasSharedQuestNamed`: kept in step with the party.
    pub fn has_shared_quest_named(&self, name: &str) -> bool {
        self.shared_names.iter().any(|n| n == name)
    }

    /// `markQuestShared`: the sender's copy is kept in step from now on.
    pub fn mark_quest_shared(&mut self, name: &str) {
        push_once(&mut self.shared_names, name);
    }

    /// `noteShareHolder`: a partner holds the copy this name speaks to.
    pub fn note_share_holder(&mut self, name: &str, account: Option<&str>) {
        let Some(a) = account.filter(|a| !a.is_empty()) else {
            return;
        };
        if let Some(q) = self
            .shared_candidate_named(name)
            .and_then(|u| self.quest_mut(u))
        {
            push_once(&mut q.holders_heard, a);
        }
    }

    /// `hasFinishedSharedQuestNamed`.
    pub fn has_finished_shared_quest_named(&self, name: &str) -> bool {
        self.finished_shared_names.iter().any(|n| n == name)
    }

    /// `hasFinishedSharedCopy`: by the copy's identity, or by name for an envelope with none.
    pub fn has_finished_shared_copy(&self, name: &str, share_id: Option<&str>) -> bool {
        match share_id.filter(|s| !s.is_empty()) {
            Some(id) => self.finished_share_ids.iter().any(|x| x == id),
            None => self.has_finished_shared_quest_named(name),
        }
    }

    /// `nextFinishedShare`: the oldest finished copy's final envelope still to be sent.
    pub fn next_finished_share(&self) -> Option<&Value> {
        self.finished_shares.first()
    }

    /// `settleFinishedShare`: that envelope has left (or never can).
    pub fn settle_finished_share(&mut self, data: &Value) {
        if let Some(i) = self.finished_shares.iter().position(|d| d == data) {
            self.finished_shares.remove(i);
        }
    }

    /// `pendFinishedShare`: a final the hub refused as busy goes back to the head.
    pub fn pend_finished_share(&mut self, data: &Value) {
        let name = data.get("questName").and_then(Value::as_str).unwrap_or("");
        if self.has_finished_shared_quest_named(name) && !self.finished_shares.contains(data) {
            self.finished_shares.insert(0, data.clone());
        }
    }

    /// `questBusyAgain`: the hub refused a share as busy - a final goes back on the pending finals; an ordinary sync's
    /// baseline is let go (`seen` is the host's).
    pub fn quest_busy_again(&mut self, data: &Value, seen: &mut Vec<(String, String)>) {
        if data.get("final").and_then(Value::as_f64) == Some(1.0) {
            self.pend_finished_share(data);
            return;
        }
        if let Some(name) = data.get("questName").and_then(Value::as_str) {
            match seen.iter_mut().find(|(n, _)| n == name) {
                Some(e) => e.1 = String::new(),
                None => seen.push((name.to_string(), String::new())),
            }
        }
    }

    /// `getShareableQuestData`: one quest's envelope, its share identity stamped the first time; a prompt whose box
    /// is up is written answered. `None` for a quest not here or set aside.
    pub fn shareable_quest_data(&mut self, uid: u64, world: &mut dyn World) -> Option<Value> {
        let i = self.index_of(uid)?;
        if self.quests[i].shelved_at.is_some() {
            return None;
        }
        if self.quests[i].share_id.is_none() {
            self.quests[i].share_id = Some(world.mint_share_id());
        }
        let q = &self.quests[i];
        let mut data = q.save_data(world);
        for (task, index) in &q.prompts_up {
            if let Some(ti) = q.tasks.iter().position(|t| t.symbol.name == *task) {
                if let Some(a) = data
                    .get_mut("tasks")
                    .and_then(|t| t.get_mut(ti))
                    .and_then(|t| t.get_mut("actions"))
                    .and_then(|a| a.get_mut(*index))
                {
                    a["isComplete"] = json!(true);
                }
            }
        }
        Some(data)
    }

    /// `prepareQuestShare`: one quest's envelope ready to send, or the refusal. A copy new here, unchanged since it
    /// came, answers "held".
    pub fn prepare_quest_share(
        &mut self,
        uid: u64,
        world: &mut dyn World,
    ) -> Result<Prepared, &'static str> {
        let data = self.shareable_quest_data(uid, world);
        let mut prepared = prepare_share_data(data, world)?;
        if let Some(q) = self.quest_mut(uid) {
            if let Some(sig) = q.held_sig.clone() {
                if sig == share_signature(q) {
                    prepared.data["held"] = json!(1);
                } else {
                    q.held_sig = None;
                }
            }
        }
        Ok(prepared)
    }

    /// `parseQuestShape`: the receiver's own parse of a quest by name, with no world bound; `None` without a script
    /// or where it will not parse.
    pub fn parse_quest_shape(
        &mut self,
        name: &str,
        faction_id: i32,
        questlines: Option<bool>,
        world: &mut dyn World,
    ) -> Option<Quest> {
        let lines = world.quest_source_for_share(name, questlines)?;
        let dice = (self.new_dice)(name);
        let seat = parser::Seat {
            active_sites: &[],
            last_npc: self.last_npc.as_ref(),
            headless: true,
        };
        parser::parse_seated(
            &lines,
            faction_id,
            &self.tables,
            world,
            dice,
            &mut self.next_uid,
            seat,
        )
        .ok()
    }

    fn can_receive(
        &self,
        name: &str,
        share_id: Option<&str>,
        faction_id: i32,
        ctx: &ReceiveCtx,
        world: &dyn World,
    ) -> Gate {
        if self.has_finished_shared_copy(name, share_id) {
            return Gate::Refuse(ShareResult::refused("done"));
        }
        if world.questline_step(name) {
            return Gate::Refuse(ShareResult::refused("questline"));
        }
        if is_main_quest_name(name) {
            return Gate::Refuse(ShareResult::refused("mainQuest"));
        }
        let candidate = self
            .shared_candidate_named(name)
            .and_then(|u| self.quest(u));
        if candidate.is_some_and(|q| q.shelved_at.is_some()) {
            return Gate::Refuse(ShareResult::refused("shelved"));
        }
        if let Some(q) = candidate {
            let own = q.share_id.as_deref().filter(|s| !s.is_empty());
            if let (Some(theirs), Some(own)) = (share_id.filter(|s| !s.is_empty()), own) {
                if theirs != own {
                    return Gate::Refuse(ShareResult::refused("active"));
                }
            }
            if self.has_shared_quest_named(name) {
                return Gate::Resync;
            }
            return Gate::Refuse(ShareResult::refused("active"));
        }
        let meta = world.quest_meta(name);
        if let Some(m) = &meta {
            if m.one_time && world.has_accepted_one_time(name) {
                return Gate::Refuse(ShareResult::refused("done"));
            }
            if m.scope == MetaScope::Guild && m.membership != 'N' {
                if let Some((g, group, _)) = GUILDS.iter().find(|(_, gg, _)| *gg == m.group) {
                    let joined = ctx.memberships.iter().any(|(k, n)| k == group && n == g);
                    if !joined {
                        return Gate::Refuse(ShareResult {
                            guild: Some(g),
                            ..ShareResult::refused("guild")
                        });
                    }
                }
            }
        }
        if let Some(need) = online_repute_gate(name) {
            let fid = meta
                .as_ref()
                .and_then(|m| GUILDS.iter().find(|(_, gg, _)| *gg == m.group))
                .map_or(faction_id, |(_, _, f)| *f);
            if world.is_online() && world.reputation(fid) < need {
                return Gate::Refuse(ShareResult {
                    need: Some(need),
                    ..ShareResult::refused("repute")
                });
            }
        }
        Gate::Fresh(meta)
    }

    /// `canReceiveSharedQuest`: the receiver's gates alone, with no side effects - `ok` (with `resync` for a copy
    /// kept in step) or the refusal.
    pub fn can_receive_shared_quest(
        &self,
        name: &str,
        share_id: Option<&str>,
        faction_id: i32,
        ctx: &ReceiveCtx,
        world: &dyn World,
    ) -> ShareResult {
        match self.can_receive(name, share_id, faction_id, ctx, world) {
            Gate::Refuse(r) => r,
            Gate::Resync => ShareResult {
                ok: true,
                resync: true,
                ..ShareResult::default()
            },
            Gate::Fresh(_) => ShareResult {
                ok: true,
                ..ShareResult::default()
            },
        }
    }

    /// `questShare.receiveSharedQuest`: the whole receipt - the gates, the envelope held to the receiver's own parse,
    /// then a fresh copy built or the copy kept in step brought up to date.
    pub fn receive_share(
        &mut self,
        name: &str,
        data: &Value,
        ctx: &ReceiveCtx,
        world: &mut dyn World,
    ) -> ShareResult {
        let share_id = data.get("shareId").and_then(Value::as_str);
        let faction_id = data.get("factionId").and_then(Value::as_f64).unwrap_or(0.0) as i32;
        let gate = self.can_receive(name, share_id, faction_id, ctx, world);
        let held = data.get("held").and_then(Value::as_f64) == Some(1.0);
        let sync = data.get("sync").and_then(Value::as_f64) == Some(1.0);
        let (resync, meta) = match gate {
            Gate::Refuse(mut r) => {
                if held && sync {
                    r.quiet = true;
                }
                return r;
            }
            Gate::Resync => (true, None),
            Gate::Fresh(m) => (false, m),
        };
        let from = ctx.from.as_deref();
        if held && resync {
            self.note_share_holder(name, from);
            return match self.shared_candidate_named(name) {
                Some(uid) => ShareResult {
                    ok: true,
                    quest: Some(uid),
                    resync: true,
                    held: true,
                    ..ShareResult::default()
                },
                None => ShareResult::refused("gone"),
            };
        }
        if !data.is_object() || data.get("questName").and_then(Value::as_str) != Some(name) {
            return ShareResult::refused("mismatch");
        }
        let stamped = data
            .get("ql")
            .and_then(|q| q.get("stamp"))
            .and_then(Value::as_f64)
            == Some(QL_STAMP as f64);
        let Some(local) = self.parse_quest_shape(name, faction_id, Some(stamped), world) else {
            return ShareResult::refused("unknown");
        };
        let local_save = local.save_data(world);
        if shape_mismatch(&local_save, data).is_some() {
            return ShareResult::refused("mismatch");
        }
        let live = if resync {
            self.shared_candidate_named(name)
                .and_then(|u| self.quest(u))
                .map(|q| q.save_data(world))
        } else {
            None
        };
        let safe = take_local_items(
            &local,
            &take_local_actions(&local_save, &full_share_markers(data), live.as_ref()),
        );
        let online = ctx.online.unwrap_or_else(|| world.is_online());
        if resync {
            if let Some(uid) = self.update_shared_quest(name, safe, from, world) {
                self.relay(uid, online, world);
                self.note_share_holder(name, from);
                return ShareResult {
                    ok: true,
                    quest: Some(uid),
                    resync: true,
                    ..ShareResult::default()
                };
            }
            let still = self
                .shared_candidate_named(name)
                .and_then(|u| self.quest(u))
                .is_some_and(|q| !q.complete && !q.tombstoned);
            return ShareResult::refused(if still { "restore" } else { "gone" });
        }
        if safe.get("questComplete") == Some(&Value::Bool(true)) || share_envelope_ending(&safe) {
            return ShareResult::refused("finished");
        }
        let Some(uid) = self.receive_shared_quest(safe, world) else {
            return ShareResult::refused("restore");
        };
        self.relay(uid, online, world);
        self.note_share_holder(name, from);
        if let Some(q) = self.quest_mut(uid) {
            q.sent_by = from.map(str::to_string);
            q.held_sig = Some(share_signature(q));
        }
        if meta.is_some_and(|m| m.one_time) {
            world.mark_one_time_accepted(name);
        }
        ShareResult {
            ok: true,
            quest: Some(uid),
            ..ShareResult::default()
        }
    }

    fn relay(&mut self, uid: u64, online: bool, world: &mut dyn World) {
        if let Some(q) = self.quest_mut(uid) {
            world.relay_shared_copy(q, online);
        }
    }

    fn on_this_clock(&self, data: &Value, world: &dyn World) -> Value {
        quest_data_on_this_clock(data, world.now_seconds(), world.world_seconds())
    }

    /// `_relinkQuestItems`: a shared copy's quest items name this quest.
    fn relink_quest_items(q: &mut Quest) {
        let uid = q.uid;
        for r in &mut q.resources {
            let symbol = r.symbol.clone();
            if let Some(d) = r.item_mut().and_then(|i| i.data.as_mut()) {
                if d.get("questItem")
                    .is_some_and(|x| x.as_bool() != Some(false) && !x.is_null())
                {
                    link_item(d, uid, &symbol);
                }
            }
        }
    }

    /// Each action's completion, by its task and place (`_snapshotActionCompletion`).
    fn snapshot_completion(q: &Quest) -> Vec<Vec<bool>> {
        q.tasks
            .iter()
            .map(|t| t.actions.iter().map(|a| a.is_complete).collect())
            .collect()
    }

    /// `_rearmNewlyCompletedEffects`: a replayable action complete in the envelope, and not before here, runs here.
    fn rearm_newly_completed(q: &mut Quest, before: Option<&[Vec<bool>]>) {
        for (t, task) in q.tasks.iter_mut().enumerate() {
            for (a, action) in task.actions.iter_mut().enumerate() {
                let was = before
                    .and_then(|b| b.get(t))
                    .and_then(|x| x.get(a))
                    .copied()
                    .unwrap_or(false);
                if !was
                    && action.is_complete
                    && REPLAYABLE_ONE_TIME_ACTIONS.contains(&action.kind.type_name())
                {
                    action.is_complete = false;
                }
            }
        }
    }

    /// The machine's `receiveSharedQuest`: a fresh copy built from the envelope as a save's load builds a quest,
    /// under a uid of this machine's; its site links made again. `None` where the envelope will not restore.
    pub fn receive_shared_quest(&mut self, data: Value, world: &mut dyn World) -> Option<u64> {
        let mut data = self.on_this_clock(&data, world);
        data["shelvedAt"] = Value::Null;
        data["shelvedSites"] = Value::Null;
        data["instanceEpoch"] = Value::Null;
        data["ql"] = received_ql_state(data.get("ql").unwrap_or(&Value::Null));
        // the bare quest takes a uid, and the copy the next
        self.next_uid += 2;
        let uid = self.next_uid;
        data["uid"] = json!(uid);
        let name = data
            .get("questName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut q = match Quest::from_save(&data, (self.new_dice)(&name), world) {
            Ok(q) => q,
            Err(e) => {
                self.faults.push((name, e));
                return None;
            }
        };
        if q.ql.is_object() {
            q.ql["tier"] = json!(world.questlines_tier(uid).unwrap_or(1));
        }
        for r in &mut q.resources {
            if let Some(i) = r.item_mut() {
                i.gold_paid = false;
            }
        }
        Self::relink_quest_items(&mut q);
        world.add_quest_topics(uid);
        push_once(&mut self.shared_names, &name);
        self.quests.push(q);
        self.reseat_arrived(uid, world);
        world.quest_took(uid);
        if let Some(q) = self.quest_mut(uid) {
            let places: Vec<Symbol> = q
                .resources
                .iter()
                .filter(|r| r.place().is_some_and(|p| p.site.is_some()))
                .map(|r| r.symbol.clone())
                .collect();
            for p in places {
                let _ = q.create_site_link(&p);
            }
            Self::rearm_newly_completed(q, None);
        }
        Some(uid)
    }

    /// `updateSharedQuest`: a fresher copy of a partner's progress merged into the copy kept in step, under this
    /// machine's uid. What is this world's - its clocks' remainder, its waves, its items, its clicks and pickups, its
    /// kills, its sites where the partner's name none here - is kept; completion is monotonic; a replayable action
    /// that turned complete only now runs here. A partner's final ends this copy too. `None` for no live copy or an
    /// envelope that will not restore.
    pub fn update_shared_quest(
        &mut self,
        name: &str,
        data: Value,
        from: Option<&str>,
        world: &mut dyn World,
    ) -> Option<u64> {
        let from = from.unwrap_or("").to_string();
        let uid = self.shared_candidate_named(name)?;
        let i = self.index_of(uid)?;
        {
            let q = &self.quests[i];
            if q.shelved_at.is_some() || q.complete || q.tombstoned {
                return None;
            }
            if q.ticks_to_end > 0 {
                return Some(uid);
            }
        }
        let mut data = data;
        let finishing = data.get("questComplete") == Some(&Value::Bool(true));
        if finishing {
            data["questComplete"] = json!(false);
            data["questTombstoned"] = json!(false);
        }
        let mut data = self.on_this_clock(&data, world);
        data["shelvedAt"] = Value::Null;
        data["shelvedSites"] = Value::Null;
        data["uid"] = json!(uid);
        // the dry run's scratch takes a uid; it is the copy restored
        self.next_uid += 1;
        let mut fresh = match Quest::from_save(&data, (self.new_dice)(name), world) {
            Ok(q) => q,
            Err(e) => {
                self.faults.push((name.to_string(), e));
                return None;
            }
        };
        let live = &mut self.quests[i];
        let before = Self::snapshot_completion(live);
        let tasks_before: Vec<(String, bool, bool)> = live
            .tasks
            .iter()
            .filter(|t| matches!(t.kind, TaskType::Standard | TaskType::Variable))
            .map(|t| (t.symbol.name.clone(), t.triggered, t.prev_triggered))
            .collect();
        let logs_before = live.log.clone();
        let foes_before: Vec<(String, Foe)> = live
            .resources
            .iter()
            .filter_map(|r| r.foe().map(|f| (r.symbol.name.clone(), f.clone())))
            .collect();
        let items_before: Vec<(String, crate::resource::Item)> = live
            .resources
            .iter()
            .filter_map(|r| {
                r.item()
                    .filter(|i| i.data.is_some())
                    .map(|i| (r.symbol.name.clone(), i.clone()))
            })
            .collect();
        let paid_before: Vec<(String, bool)> = live
            .resources
            .iter()
            .filter_map(|r| r.item().map(|i| (r.symbol.name.clone(), i.gold_paid)))
            .collect();
        let acts_before: Vec<(String, bool, bool)> = live
            .resources
            .iter()
            .map(|r| {
                (
                    r.symbol.name.clone(),
                    r.player_clicked,
                    r.item().is_some() && r.hidden,
                )
            })
            .filter(|(_, c, h)| *c || *h)
            .collect();
        let mut clocks_before = Vec::new();
        let mut finished_before = Vec::new();
        for r in &live.resources {
            let Some(c) = r.clock() else { continue };
            if c.enabled && !c.finished {
                clocks_before.push((
                    r.symbol.name.clone(),
                    c.remaining_seconds,
                    c.last_sample,
                    c.last_raised,
                ));
            }
            if c.finished {
                let task = live
                    .task(&r.symbol.name)
                    .map(|t| (t.triggered, t.prev_triggered));
                finished_before.push((r.symbol.name.clone(), task));
            }
        }
        let mut waves_before = Vec::new();
        for (t, task) in live.tasks.iter().enumerate() {
            for (a, action) in task.actions.iter().enumerate() {
                if let Kind::CreateFoe(c) = &action.kind {
                    waves_before.push(((t, a), c.last_spawn_time, c.last_tick, c.spawn_counter));
                }
            }
        }
        let sites_before: Vec<(String, crate::resource::Site, Vec<Vec<Symbol>>)> = live
            .resources
            .iter()
            .filter_map(|r| r.place()?.site.clone().map(|s| (r.symbol.name.clone(), s)))
            .map(|(n, s)| (n, s, live.marker_lists.clone()))
            .collect();
        let ql_before = read_ql_state(&live.ql);

        fresh.instance_epoch = live.instance_epoch.clone();
        fresh.take_transient_from(live);
        fresh.ql = merge_ql_state(&ql_before, data.get("ql").unwrap_or(&Value::Null));
        for (n, own, lists) in &sites_before {
            crate::reseat::keep_own_site(&mut fresh, n, own, lists, world);
        }
        for (n, task) in &finished_before {
            let Some(ri) = fresh.resource_index(n) else {
                continue;
            };
            let Some(c) = fresh.resources[ri].clock_mut() else {
                continue;
            };
            if c.finished {
                continue;
            }
            c.enabled = false;
            c.finished = true;
            c.remaining_seconds = 0;
            if let (Some((true, prev)), Some(ti)) = (task, fresh.task_index(n)) {
                fresh.tasks[ti].triggered = true;
                fresh.tasks[ti].prev_triggered = *prev;
            }
        }
        for (n, remaining, sample, raised) in &clocks_before {
            if let Some(c) = fresh.resource_mut(n).and_then(Resource::clock_mut) {
                if c.enabled && !c.finished {
                    c.remaining_seconds = *remaining;
                    c.last_sample = *sample;
                    c.last_raised = *raised;
                }
            }
        }
        for ((t, a), last, tick, count) in &waves_before {
            if let Some(Kind::CreateFoe(c)) = fresh
                .tasks
                .get_mut(*t)
                .and_then(|x| x.actions.get_mut(*a))
                .map(|x| &mut x.kind)
            {
                if *last != 0 {
                    c.last_spawn_time = *last;
                    c.last_tick = *tick;
                    c.spawn_counter = *count;
                }
            }
        }
        for (n, it) in &items_before {
            if let Some(i) = fresh.resource_mut(n).and_then(Resource::item_mut) {
                i.data.clone_from(&it.data);
                i.minted.clone_from(&it.minted);
            }
        }
        for r in &mut fresh.resources {
            let paid = paid_before
                .iter()
                .find(|(n, _)| *n == r.symbol.name)
                .is_some_and(|(_, p)| *p);
            if let Some(i) = r.item_mut() {
                i.gold_paid = paid;
            }
        }
        for (n, clicked, hidden) in &acts_before {
            if let Some(r) = fresh.resource_mut(n) {
                if *clicked && !r.player_clicked {
                    r.set_player_clicked();
                }
                if *hidden && r.item().is_some() {
                    r.hidden = true;
                }
            }
        }
        Self::relink_quest_items(&mut fresh);
        for (n, was) in &foes_before {
            let Some(f) = fresh.resource_mut(n).and_then(Resource::foe_mut) else {
                continue;
            };
            let brought = f.kill_count;
            f.kill_count = brought.max(was.kill_count);
            f.learned_kills.clone_from(&was.learned_kills);
            if brought > was.kill_count {
                match f.learned_kills.iter_mut().find(|(k, _)| *k == from) {
                    Some(e) => e.1 += brought - was.kill_count,
                    None => f
                        .learned_kills
                        .push((from.clone(), brought - was.kill_count)),
                }
            }
            if was.injured {
                f.injured = true;
            }
            if was.death_trigger {
                f.death_trigger = true;
            }
            if was.spell_queue.len() > f.spell_queue.len() {
                f.spell_queue.clone_from(&was.spell_queue);
            }
            if was.item_queue.len() > f.item_queue.len() {
                f.item_queue.clone_from(&was.item_queue);
            }
        }
        let was_complete =
            |t: usize, a: usize| before.get(t).and_then(|x| x.get(a)).copied() == Some(true);
        let mut cleared: Vec<String> = Vec::new();
        let mut unlogged: Vec<i32> = Vec::new();
        for (t, task) in fresh.tasks.iter_mut().enumerate() {
            for (a, action) in task.actions.iter_mut().enumerate() {
                if was_complete(t, a) {
                    action.is_complete = true;
                } else if action.is_complete {
                    match &action.kind {
                        Kind::ClearTask(c) => {
                            cleared.extend(c.task_symbols.iter().map(|s| s.name.clone()))
                        }
                        Kind::UnsetTask(c) => {
                            cleared.extend(c.task_symbols.iter().map(|s| s.name.clone()))
                        }
                        Kind::RemoveLogMessage(r) => unlogged.push(r.step_id),
                        _ => {}
                    }
                }
            }
        }
        let mut kept = 0;
        for task in &mut fresh.tasks {
            let Some((_, true, prev)) =
                tasks_before.iter().find(|(n, _, _)| *n == task.symbol.name)
            else {
                continue;
            };
            if task.triggered || task.dropped || cleared.contains(&task.symbol.name) {
                continue;
            }
            task.triggered = true;
            task.prev_triggered = *prev;
            kept += 1;
        }
        for log in logs_before {
            if fresh.log.iter().any(|e| e.step == log.step) || unlogged.contains(&log.step) {
                continue;
            }
            fresh.log.push(log);
            kept += 1;
        }
        fresh.kept_local = kept;
        self.quests[i] = fresh;
        self.reseat_arrived(uid, world);
        let q = &mut self.quests[i];
        q.site_links.clear();
        let places: Vec<Symbol> = q
            .resources
            .iter()
            .filter(|r| r.place().is_some_and(|p| p.site.is_some()))
            .map(|r| r.symbol.clone())
            .collect();
        for p in places {
            let _ = q.create_site_link(&p);
        }
        world.relink_quest_topics(uid);
        Self::rearm_newly_completed(q, Some(&before));
        if finishing {
            q.finished_by_sync = true;
            q.end_quest(world);
        }
        Some(uid)
    }

    /// The final envelope a shared copy that ended leaves for the party (`tombstoneQuest`), taken before
    /// its tombstone disposes anything.
    pub(crate) fn leave_finished_share(&mut self, uid: u64, world: &mut dyn World) {
        let Some(q) = self.quest(uid) else { return };
        if q.complete
            && !q.tombstoned
            && !q.finished_by_sync
            && self.has_shared_quest_named(&q.name)
        {
            if let Some(data) = self.shareable_quest_data(uid, world) {
                self.finished_shares.push(data);
            }
        }
    }
}

/// `sharedPickRoll`: a shared copy's `pick one of` draws one die per share, task and action (VERMIN-SHARED).
pub fn shared_pick_roll(share_id: &str, task: &str, index: usize) -> f64 {
    seeded_first(string_hash(&format!("{share_id}|{task}|{index}")))
}

/// `netRuntime.js stringHash`: Java's string hash over UTF-16 units.
pub fn string_hash(s: &str) -> i32 {
    s.encode_utf16().fold(0i32, |h, c| {
        h.wrapping_shl(5).wrapping_sub(h).wrapping_add(i32::from(c))
    })
}

/// `wind.js seededFirst`: mulberry32's first draw of a seed.
pub fn seeded_first(seed: i32) -> f64 {
    let mut t = (seed as u32).wrapping_add(0x6d2b_79f5);
    t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seeded_die_is_the_js() {
        // stringHash('abc') = 96354; seededFirst(1) as wind.js draws it
        assert_eq!(string_hash("abc"), 96354);
        assert_eq!(string_hash("hello world, the hash wraps"), {
            let mut h: i32 = 0;
            for c in "hello world, the hash wraps".encode_utf16() {
                h = h.wrapping_mul(31).wrapping_add(i32::from(c));
            }
            h
        });
        assert!((0.0..1.0).contains(&seeded_first(-5)));
    }

    #[test]
    fn markers_slim_and_full_round_trip() {
        let data = json!({"resources": [{"type": "Place", "symbol": {"original": "_p_"},
            "resourceSpecific": {"siteDetails": {"questUID": 7, "questSpawnMarkers": [
                {"questUID": 7, "placeSymbol": {"original": "_p_", "name": "p"}, "targetResources": null, "buildingKey": 0, "x": 1}],
                "questItemMarkers": null}}}]});
        let slim = slim_share_markers(&data);
        assert_eq!(
            slim["resources"][0]["resourceSpecific"]["siteDetails"]["questSpawnMarkers"][0],
            json!({"x": 1})
        );
        assert_eq!(canon(&full_share_markers(&slim)), canon(&data));
    }

    #[test]
    fn an_action_takes_only_bounded_progress() {
        let own = json!({"type": "CreateFoe", "isComplete": false, "isTriggerCondition": false,
            "isAlwaysOnTriggerCondition": false, "actionSpecific": {"spawnCounter": 0, "msgMessageID": 1020, "foeSymbol": {"original": "_f_"}}});
        let mut inc = own.clone();
        inc["actionSpecific"]["spawnCounter"] = json!(3);
        inc["isComplete"] = json!(true);
        assert!(shared_action_matches(&own, &inc));
        inc["actionSpecific"]["msgMessageID"] = json!(-1);
        assert!(shared_action_matches(&own, &inc));
        inc["actionSpecific"]["msgMessageID"] = json!(5);
        assert!(!shared_action_matches(&own, &inc));
        let mut forged = own.clone();
        forged["actionSpecific"]["foeSymbol"] = json!({"original": "_g_"});
        assert!(!shared_action_matches(&own, &forged));
        let mut extra = own.clone();
        extra["actionSpecific"]["gold"] = json!(1);
        assert!(!shared_action_matches(&own, &extra));
    }

    #[test]
    fn refusals_name_the_guild_and_the_skew() {
        let g = ShareResult {
            guild: Some("MagesGuild"),
            ..ShareResult::refused("guild")
        };
        assert_eq!(
            share_refusal_text(&g, None, "b").as_deref(),
            Some("are not a member of the Mages Guild, which this quest requires.")
        );
        let m = ShareResult::refused("mismatch");
        assert!(share_refusal_text(&m, Some(Some("a")), "b")
            .unwrap()
            .ends_with("Both of you should reload the page."));
        assert!(share_refusal_text(&m, Some(None), "b")
            .unwrap()
            .ends_with("They should reload the page."));
        assert_eq!(
            share_refusal_text(&m, Some(Some("b")), "b").as_deref(),
            Some("received a quest that did not match your own copy.")
        );
        let mut said = Vec::new();
        assert!(say_share_refusal(&mut said, "acct1", "Q", &m, true, ""));
        assert!(!say_share_refusal(&mut said, "acct1", "Q", &m, true, ""));
        assert!(say_share_refusal(&mut said, "acct1", "Q", &m, false, ""));
    }

    #[test]
    fn the_repute_gate_holds_two_quests_online() {
        let pool = vec!["N0B10Y03".to_string(), "N0B20Y02".into(), "X".into()];
        assert_eq!(
            repute_gated(pool.clone(), 10, true),
            vec!["N0B10Y03".to_string(), "X".into()]
        );
        assert_eq!(repute_gated(pool.clone(), 0, false), pool);
    }
}
