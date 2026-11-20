//! The dungeon sense (`src/systems/dungeon/dungeonSense.js`): what a pulse lights round the eye - things to work, ways
//! through, finds, secrets - and how long it stays lit. Targets and objects are loose JSON (the press's list, the action
//! system's objects).

use super::{aabb, vec3, Aabb, Raycast};
use dfo_motor::jsmath;
use serde_json::Value;

/// `SENSE_M`: how far a pulse reaches, to the nearest point of a box.
pub const SENSE_M: f64 = 8.0;
/// `SENSE_HOLD_S`.
pub const SENSE_HOLD_S: f64 = 6.0;
/// `SENSE_FADE_S`.
pub const SENSE_FADE_S: f64 = 1.5;
/// `SENSE_MAX` (render/nodeGlow.js NODE_GLOW_MAX).
// shortcut: private copy of render/nodeGlow.js:NODE_GLOW_MAX, dedupe at merge.
pub const SENSE_MAX: usize = 16;
/// `SENSE_PREF`.
pub const SENSE_PREF: &str = "dungeonSense";
/// `SENSE_CSS`.
pub const SENSE_CSS: &[(&str, &str)] =
    &[("use", "#ffe9a8"), ("door", "#9cc8ff"), ("find", "#7dff9a"), ("secret", "#c48cff")];
/// `SENSE_FORM`: each kind's halo, shimmer and motes.
pub const SENSE_FORM: &[(&str, [f64; 3])] =
    &[("use", [1.0, 1.0, 0.0]), ("door", [1.2, 0.0, 0.0]), ("find", [0.4, 0.0, 1.0]), ("secret", [0.25, 1.6, 0.35])];
/// `SENSE_CARD_MIN`, `SENSE_CARD_W_MAX`, `SENSE_CARD_H_MAX`.
pub const SENSE_CARD_MIN: f64 = 0.5;
/// One of the table above, as the JS names it.
pub const SENSE_CARD_W_MAX: f64 = 2.4;
/// One of the table above, as the JS names it.
pub const SENSE_CARD_H_MAX: f64 = 2.8;
// shortcut: private copy of player/activate.js:PICK_PARDON_M, dedupe at merge.
const PICK_PARDON_M: f64 = 0.15;

/// `SENSE_RGB`: each kind's colour as floats.
pub fn sense_rgb(kind: &str) -> [f64; 3] {
    let hex = SENSE_CSS.iter().find(|(k, _)| *k == kind).map_or("#ffe9a8", |(_, h)| *h);
    let n = i64::from_str_radix(&hex[1..], 16).unwrap_or(0);
    [((n >> 16) & 255) as f64 / 255.0, ((n >> 8) & 255) as f64 / 255.0, (n & 255) as f64 / 255.0]
}

/// A kind's form, `use`'s for an unknown one.
pub fn sense_form(kind: &str) -> [f64; 3] {
    SENSE_FORM.iter().find(|(k, _)| *k == kind).map_or([1.0, 1.0, 0.0], |(_, f)| *f)
}

/// `senseTier(v)`: off, secrets, else on.
pub fn sense_tier(v: Option<&Value>) -> &'static str {
    match v.and_then(Value::as_str) {
        Some("off") => "off",
        Some("secrets") => "secrets",
        _ => "on",
    }
}

const FIND_PREFIXES: &[&str] = &["loot:", "corpse:", "search:", "droppedLoot:", "srch:", "delve:"];
const FLAT_PREFIXES: &[&str] = &["loot:", "corpse:", "droppedLoot:"];

/// `senseKind(key, title)`.
pub fn sense_kind(key: &str, title: Option<&str>) -> &'static str {
    if FIND_PREFIXES.iter().any(|p| key.starts_with(p)) {
        return "find";
    }
    if key.starts_with("exit:") {
        return "door";
    }
    if (key.starts_with("act:") || key.starts_with("door:")) && title == Some("Door") {
        return "door";
    }
    "use"
}

/// `boxDistance(box, p)`: to the nearest point of the box (0 inside).
pub fn box_distance(b: &Aabb, p: [f64; 3]) -> f64 {
    let mut s = 0.0;
    for i in 0..3 {
        let v = if p[i] < b.min[i] {
            b.min[i] - p[i]
        } else if p[i] > b.max[i] {
            p[i] - b.max[i]
        } else {
            0.0
        };
        s += v * v;
    }
    jsmath::sqrt(s)
}

/// A glow card: its foot's middle, width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    /// The JS record's `at`.
    pub at: [f64; 3],
    /// The JS record's `w`.
    pub w: f64,
    /// The JS record's `h`.
    pub h: f64,
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    hi.min(lo.max(v))
}

/// `senseCard(box)`.
pub fn sense_card(b: &Aabb) -> Card {
    Card {
        at: [(b.min[0] + b.max[0]) / 2.0, b.min[1], (b.min[2] + b.max[2]) / 2.0],
        w: clamp((b.max[0] - b.min[0]).max(b.max[2] - b.min[2]), SENSE_CARD_MIN, SENSE_CARD_W_MAX),
        h: clamp(b.max[1] - b.min[1], SENSE_CARD_MIN, SENSE_CARD_H_MAX),
    }
}

/// `senseFlat(target, object)`: a target with no surface of its own.
pub fn sense_flat(target: Option<&Value>, object: Option<&Value>) -> bool {
    let t = |k: &str| target.and_then(|t| t.get(k));
    let o = |k: &str| object.and_then(|o| o.get(k));
    if t("noSurface") == Some(&Value::Bool(true))
        || o("isFlat") == Some(&Value::Bool(true))
        || o("kind").and_then(Value::as_str) == Some("moveFlat")
    {
        return true;
    }
    t("key").and_then(Value::as_str).is_some_and(|k| FLAT_PREFIXES.iter().any(|p| k.starts_with(p)))
}

/// `inPlainSight(collider, eye, box, { skip, noSurface })`: a clear line to the box's middle or its top's middle.
pub fn in_plain_sight(collider: &dyn Raycast, eye: [f64; 3], b: &Aabb, skip: Option<&str>, no_surface: bool) -> bool {
    let cx = (b.min[0] + b.max[0]) / 2.0;
    let cz = (b.min[2] + b.max[2]) / 2.0;
    for y in [(b.min[1] + b.max[1]) / 2.0, b.max[1] - 0.05] {
        let (dx, dy, dz) = (cx - eye[0], y - eye[1], cz - eye[2]);
        let len = jsmath::hypot3(dx, dy, dz);
        if !(len > 1e-3) {
            return true;
        }
        let dir = [dx / len, dy / len, dz / len];
        let Some(dist) = collider.raycast_hit(eye, dir, len, skip).filter(|d| d.is_finite()) else { return true };
        if no_surface {
            continue;
        }
        let at = [eye[0] + dir[0] * dist, eye[1] + dir[1] * dist, eye[2] + dir[2] * dist];
        if (0..3).all(|i| at[i] >= b.min[i] - PICK_PARDON_M && at[i] <= b.max[i] + PICK_PARDON_M) {
            return true;
        }
    }
    false
}

/// One find: its key, kind, distance and card.
#[derive(Clone, Debug, PartialEq)]
pub struct SenseFind {
    /// The JS record's `key`.
    pub key: String,
    /// The JS record's `kind`.
    pub kind: &'static str,
    /// The JS record's `d`.
    pub d: f64,
    /// The JS record's `card`.
    pub card: Card,
}

fn sort_cap(out: &mut Vec<SenseFind>, max: usize) {
    out.sort_by(|a, b| a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal));
    out.truncate(max);
}

/// `senseFinds(targets, eye, { nameOf, sees, reach, max })`: the targets within reach that answer a title and are seen,
/// nearest first, at most `max`.
pub fn sense_finds(
    targets: Option<&Value>,
    eye: Option<&Value>,
    name_of: &dyn Fn(&str) -> Option<String>,
    sees: &dyn Fn(&Value) -> bool,
    reach: f64,
    max: usize,
) -> Vec<SenseFind> {
    let mut out = Vec::new();
    let (Some(list), Some(eye)) = (targets.and_then(Value::as_array), vec3(eye)) else { return out };
    let mut seen: Vec<String> = Vec::new();
    for t in list {
        let Some(key) = t.get("key").and_then(Value::as_str) else { continue };
        let Some(b) = aabb(t.get("aabb")) else { continue };
        if seen.iter().any(|k| k == key) {
            continue;
        }
        let d = box_distance(&b, eye);
        if !(d <= reach) {
            continue;
        }
        let Some(title) = name_of(key).filter(|s| !s.is_empty()) else { continue };
        if !sees(t) {
            continue;
        }
        seen.push(key.into());
        out.push(SenseFind { key: key.into(), kind: sense_kind(key, Some(&title)), d, card: sense_card(&b) });
    }
    sort_cap(&mut out, max);
    out
}

// shortcut: private copy of world/actionSystem.js:TRIGGER_GATE (by world/rdbLayout.js TRIGGER_FLAGS), dedupe at merge.
const TRIGGER_GATE: &[(i64, &[&str])] = &[
    (0, &[]),
    (1, &["WalkOn"]),
    (2, &["Direct"]),
    (3, &["WalkInto"]),
    (5, &["Attack"]),
    (6, &["Direct"]),
    (8, &["Direct", "Attack", "WalkInto"]),
    (9, &["Direct", "WalkInto"]),
    (10, &["Door"]),
];

/// `isActionDoorObject(o)` (actionSystem.js): a door that is not special.
pub fn is_action_door_object(o: Option<&Value>) -> bool {
    o.is_some_and(|o| o.get("kind").and_then(Value::as_str) == Some("door") && !crate::js::truthy(o.get("special")))
}

/// `playerTriggers(o)`: some trigger of the player's reaches the object.
pub fn player_triggers(o: Option<&Value>) -> bool {
    let flag = o.and_then(|o| o.get("triggerFlag")).filter(|v| !v.is_null());
    let gate: &[&str] = match flag {
        None => &[],
        Some(v) => {
            let key = crate::js::to_js_string(Some(v));
            TRIGGER_GATE.iter().find(|(k, _)| k.to_string() == key).map_or(&[], |(_, g)| *g)
        }
    };
    gate.iter().any(|t| *t != "Door" || is_action_door_object(o))
}

/// `isSecretMover(o, chainTargets)`: a mover only a chain moves, still at rest.
pub fn is_secret_mover(o: Option<&Value>, chain_targets: &[String]) -> bool {
    let Some(obj) = o else { return false };
    let Some(key) = obj.get("key").and_then(Value::as_str) else { return false };
    if !chain_targets.iter().any(|k| k == key) {
        return false;
    }
    let kind = obj.get("kind").and_then(Value::as_str);
    let mover = kind == Some("action")
        || kind == Some("moveFlat")
        || (kind == Some("door") && obj.get("special") == Some(&Value::Bool(true)));
    mover && !player_triggers(o) && obj.get("state").and_then(Value::as_str) == Some("start")
}

/// `senseSecrets(objects, chainTargets, eye, { boxOf, sees, reach, max })`.
pub fn sense_secrets(
    objects: &[Value],
    chain_targets: &[String],
    eye: Option<&Value>,
    box_of: &dyn Fn(&Value) -> Option<Aabb>,
    sees: &dyn Fn(&Value, &Aabb) -> bool,
    reach: f64,
    max: usize,
) -> Vec<SenseFind> {
    let mut out = Vec::new();
    let Some(eye) = vec3(eye) else { return out };
    for o in objects {
        if !is_secret_mover(Some(o), chain_targets) {
            continue;
        }
        let Some(b) = box_of(o) else { continue };
        let d = box_distance(&b, eye);
        if !(d <= reach) || !sees(o, &b) {
            continue;
        }
        let key = crate::js::to_js_string(o.get("key"));
        out.push(SenseFind { key, kind: "secret", d, card: sense_card(&b) });
    }
    sort_cap(&mut out, max);
    out
}

/// `senseRound(finds, secrets, max)`: one list, a key once, nearest first.
pub fn sense_round(finds: &[SenseFind], secrets: &[SenseFind], max: usize) -> Vec<SenseFind> {
    let mut all: Vec<SenseFind> = finds.iter().chain(secrets).cloned().collect();
    all.sort_by(|a, b| a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<SenseFind> = Vec::new();
    for f in all {
        if out.iter().any(|o| o.key == f.key) {
            continue;
        }
        out.push(f);
        if out.len() >= max {
            break;
        }
    }
    out
}

/// `senseMarks(echo, sense, out, max)`: the echo's marks first, then the look round's, a key once, at most `max`.
pub fn sense_marks<T: Clone>(echo: &[T], sense: &[T], key: &dyn Fn(&T) -> &str, max: usize) -> Vec<T> {
    let mut out: Vec<T> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for m in echo.iter().chain(sense) {
        if out.len() >= max {
            return out;
        }
        let k = key(m);
        if seen.iter().any(|s| s == k) {
            continue;
        }
        seen.push(k.to_string());
        out.push(m.clone());
    }
    out
}

/// One mark the glow pass draws.
#[derive(Clone, Debug, PartialEq)]
pub struct SenseMark {
    /// The JS record's `key`.
    pub key: String,
    /// The JS record's `at`.
    pub at: [f64; 3],
    /// The JS record's `w`.
    pub w: f64,
    /// The JS record's `h`.
    pub h: f64,
    /// The JS record's `rgb`.
    pub rgb: [f64; 3],
    /// The JS record's `gain`.
    pub gain: f64,
    /// The JS record's `form`.
    pub form: [f64; 3],
}

/// `createSensePulse({ hold, fade })`: what a pulse lit and since when.
#[derive(Clone, Debug, PartialEq)]
pub struct SensePulse {
    /// The JS record's `hold`.
    pub hold: f64,
    /// The JS record's `fade`.
    pub fade: f64,
    at: f64,
    finds: Vec<SenseFind>,
}

impl Default for SensePulse {
    fn default() -> Self {
        SensePulse::new(SENSE_HOLD_S, SENSE_FADE_S)
    }
}

impl SensePulse {
    /// A pulse that holds `hold` seconds and fades over the last `fade`.
    pub fn new(hold: f64, fade: f64) -> Self {
        SensePulse { hold, fade, at: f64::NEG_INFINITY, finds: Vec::new() }
    }

    /// `pulse(nowS, finds)`: answers how many it lit.
    pub fn pulse(&mut self, now_s: f64, list: &[SenseFind]) -> usize {
        self.at = now_s;
        self.finds = list.to_vec();
        self.finds.len()
    }

    /// `lit(nowS)`.
    pub fn lit(&self, now_s: f64) -> bool {
        let age = now_s - self.at;
        age >= 0.0 && age < self.hold && !self.finds.is_empty()
    }

    /// `marks(nowS)`: the marks while the hold lasts, fading; none after (and the finds let go).
    pub fn marks(&mut self, now_s: f64) -> Vec<SenseMark> {
        let age = now_s - self.at;
        if !(age >= 0.0 && age < self.hold) {
            self.finds.clear();
            return Vec::new();
        }
        let gain = if age > self.hold - self.fade { 0f64.max((self.hold - age) / self.fade) } else { 1.0 };
        self.finds
            .iter()
            .map(|f| SenseMark {
                key: format!("sense:{}", f.key),
                at: f.card.at,
                w: f.card.w,
                h: f.card.h,
                rgb: sense_rgb(f.kind),
                gain,
                form: sense_form(f.kind),
            })
            .collect()
    }

    /// `clear()`.
    pub fn clear(&mut self) {
        self.at = f64::NEG_INFINITY;
        self.finds.clear();
    }
}
