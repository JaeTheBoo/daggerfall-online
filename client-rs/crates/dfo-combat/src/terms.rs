//! What a blow says of itself on the wire: `src/net/gsSwingTerms.js` (the terms of a swing or a technique's shaft a
//! page sends with a `hit` at a foe the game server rolls) and `src/net/bossBlowLaw.js` (the terms a blow at a big
//! boss carries, and how the relay and the game server read a boss room's asks and answers).
//!
//! The readers take and give `serde_json::Value`, as the JS reads frames: the answer is the object the JS builds, so the
//! conformance test compares it whole.

use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// The ways a swing strikes, a `hit` frame's `sw` by place (src/net/gsWire.js GS_SWING_WAYS).
pub const GS_SWING_WAYS: [&str; 6] =
    ["StrikeLeft", "StrikeRight", "StrikeDown", "StrikeUp", "StrikeDownLeft", "StrikeDownRight"];
/// The highest press number (src/net/gsWire.js GS_PRESS_MAX).
pub const GS_PRESS_MAX: u32 = 0xffff;

/// A swing's terms: its way `sw`, the off hand of a pair `oh`, and a technique `tc` with its press's number `tu`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SwingTerms {
    /// The way it struck, by its place in GS_SWING_WAYS.
    pub sw: Option<u8>,
    /// The off hand of a pair struck it.
    pub oh: bool,
    /// The technique it was.
    pub tc: Option<String>,
    /// The number of the technique's press.
    pub tu: Option<u32>,
}

impl SwingTerms {
    /// The terms as the frame carries them.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        if let Some(sw) = self.sw {
            m.insert("sw".into(), json!(sw));
        }
        if self.oh {
            m.insert("oh".into(), json!(1));
        }
        if let Some(tc) = &self.tc {
            m.insert("tc".into(), json!(tc));
        }
        if let Some(tu) = self.tu {
            m.insert("tu".into(), json!(tu));
        }
        Value::Object(m)
    }
}

/// A technique's blow as the swing holds it: its id, and the press token its blows share (the JS object `use`, or
/// the blow itself where it has none), named here by a key the caller keeps for the press's life.
#[derive(Clone, Debug, PartialEq)]
pub struct TechniqueBlow<'a> {
    /// The technique's id; a blow whose id is no string names nothing (None).
    pub id: Option<&'a str>,
    /// The press token's key.
    pub press: u64,
}

/// The press numbers: each press token numbered the first time it is seen, 1..=GS_PRESS_MAX and round again (the
/// JS's WeakMap and its counter). The JS forgets a token when it is collected; drop a press here with [`Self::forget`].
#[derive(Clone, Debug, Default)]
pub struct Presses {
    numbers: HashMap<u64, u32>,
    pressed: u32,
}

impl Presses {
    /// A fresh count.
    pub fn new() -> Self {
        Self::default()
    }

    /// pressOf: the number of press `key`, numbered now if new.
    pub fn press_of(&mut self, key: u64) -> u32 {
        if let Some(n) = self.numbers.get(&key) {
            return *n;
        }
        self.pressed = (self.pressed % GS_PRESS_MAX) + 1;
        self.numbers.insert(key, self.pressed);
        self.pressed
    }

    /// Forget a press whose token is gone.
    pub fn forget(&mut self, key: u64) {
        self.numbers.remove(&key);
    }

    /// gsSwingTerms: the terms of the swing striking now, its way `way` (the machine's state at the hit), its
    /// technique's blow if one, and whether the off hand of a pair strikes it. A technique's blow is its lead hand's,
    /// so it names no off hand.
    pub fn swing_terms(&mut self, way: Option<&str>, blow: Option<&TechniqueBlow>, off_strike: bool) -> SwingTerms {
        let mut out = SwingTerms {
            sw: way.and_then(|w| GS_SWING_WAYS.iter().position(|x| *x == w)).map(|i| i as u8),
            ..SwingTerms::default()
        };
        match blow {
            Some(TechniqueBlow { id: Some(id), press }) => {
                out.tc = Some((*id).to_string());
                out.tu = Some(self.press_of(*press));
            }
            _ if off_strike => out.oh = true,
            _ => {}
        }
        out
    }

    /// gsShaftTerms: a shaft loosed by a technique names it and its press; a plain shaft none.
    pub fn shaft_terms(&mut self, technique: Option<&TechniqueBlow>) -> SwingTerms {
        match technique {
            Some(TechniqueBlow { id: Some(id), press }) => {
                SwingTerms { tc: Some((*id).to_string()), tu: Some(self.press_of(*press)), ..SwingTerms::default() }
            }
            _ => SwingTerms::default(),
        }
    }
}

// ---- src/net/bossBlowLaw.js ---------------------------------------------------------------------------------------------------

/// The setting's modes, in the order they trust the page less.
pub const BOSS_BLOWS_MODES: [&str; 3] = ["page", "log", "server"];
/// The game server's door for a room's asks.
pub const BOSS_PATH: &str = "/v1/boss";
/// How long a room waits on one ask (ms).
pub const BOSS_WAIT_MS: f64 = 1500.0;
/// The most a body may carry (bytes).
pub const BOSS_BODY_MAX: usize = 4 * 1024 * 1024;
/// The most blows one ask carries.
pub const BOSS_BLOWS_MAX: usize = 256;
/// The most hurts one ask carries.
pub const BOSS_HURTS_MAX: usize = 256;
/// The most saves one ask carries.
pub const BOSS_SAVES_MAX: usize = 8;
/// The most one blow may land.
pub const BOSS_DMG_MAX: f64 = 100_000.0;
/// A blow's kinds: Melee 0, Shaft 1, Spell 2, Gun 3.
pub mod boss_kinds {
    /// A swing.
    pub const MELEE: i64 = 0;
    /// A shaft.
    pub const SHAFT: i64 = 1;
    /// A spell.
    pub const SPELL: i64 = 2;
    /// A ship's balls.
    pub const GUN: i64 = 3;
}
/// The most volleys one gun blow names.
pub const BOSS_GUN_VOLLEYS_MAX: usize = 8;
/// The most balls a volley.
pub const BOSS_GUN_BALLS_MAX: f64 = 64.0;
const GUN_SIDES: f64 = 4.0;
const GUN_LOADS: f64 = 8.0;
const GUN_STAR_MAX: f64 = 100.0;
/// The bodies a blow can be rolled against.
pub const BOSS_BODIES: [&str; 16] = ["b", "x", "a", "r", "e", "h", "d", "w", "f", "k", "p", "n", "s", "l", "g", "o"];
/// The highest mobile an add of a breach's legion wears.
pub const BOSS_MOBILE_MAX: f64 = 4095.0;
/// The highest number a fight gives one body of many.
pub const BOSS_BODY_ID_MAX: f64 = 2147483647.0;
/// The ways a swing strikes.
pub const BOSS_SWING_WAYS: f64 = 6.0;
/// The highest press number.
pub const BOSS_PRESS_MAX: f64 = 65535.0;
/// The highest template a swing's hand names.
pub const HAND_TEMPLATE_MAX: f64 = 1000.0;
const HAND_MATERIAL_MAX: f64 = 15.0;
const TECHNIQUE_ID_MAX: usize = 32;
const PACK_MAX: f64 = 65535.0;
const SPELL_INDEX_MAX: f64 = 4096.0;
const GS_BOOK_MAX: f64 = 1024.0;
const SAFE_MAX: f64 = 9007199254740991.0;
const Q_MAX: f64 = 2147483647.0;

/// bossBlowsModeOf: a setting's mode, `page` for anything else.
pub fn boss_blows_mode_of(raw: &Value) -> &'static str {
    BOSS_BLOWS_MODES.iter().copied().find(|m| raw.as_str() == Some(m)).unwrap_or("page")
}

/// Number.isSafeInteger(n) && lo <= n <= hi.
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    match v.and_then(Value::as_f64) {
        Some(n) => n.is_finite() && n.fract() == 0.0 && n.abs() <= SAFE_MAX && n >= lo && n <= hi,
        None => false,
    }
}

/// A finite JS number.
fn finite(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite())
}

/// `x == null` in JS: missing or null.
fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

/// `!x || typeof x !== 'object'` passes: an object or an array.
fn objectish(v: &Value) -> bool {
    v.is_object() || v.is_array()
}

/// A field of an object (an array has none of the names read here).
fn field<'a>(v: &'a Value, k: &str) -> Option<&'a Value> {
    v.as_object().and_then(|o| o.get(k))
}

/// A JS string's length in UTF-16 units.
fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn all_bytes(s: &str, ok: impl Fn(u8) -> bool) -> bool {
    s.bytes().all(ok)
}
fn hex_lower(b: u8) -> bool {
    b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
}
/// /^r[0-9a-f]{20}$/
fn realm_character(s: &str) -> bool {
    s.len() == 21 && s.starts_with('r') && all_bytes(&s[1..], hex_lower)
}
/// /^[a-f0-9]{32}$/
fn rec_rev(s: &str) -> bool {
    s.len() == 32 && all_bytes(s, hex_lower)
}
/// /^[a-z][a-z0-9]{0,23}$/
fn boss_id(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=24).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b[1..].iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}
/// /^[\x21-\x7e]{1,128}$/
fn sub_ok(s: &str) -> bool {
    (1..=128).contains(&s.len()) && all_bytes(s, |b| (0x21..=0x7e).contains(&b))
}
/// /^[0-9a-f]{16}$/
fn item_id(s: &str) -> bool {
    s.len() == 16 && all_bytes(s, hex_lower)
}

fn str_of(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn merge(mut a: Value, b: &Value) -> Value {
    if let (Some(a), Some(b)) = (a.as_object_mut(), b.as_object()) {
        for (k, v) in b {
            a.insert(k.clone(), v.clone());
        }
    }
    a
}

/// readBossBody: the body a blow is rolled against, or None when malformed.
pub fn read_boss_body(t: &Value) -> Option<Value> {
    if !objectish(t) {
        return None;
    }
    let k = str_of(field(t, "k")).filter(|k| BOSS_BODIES.contains(k))?;
    let b = str_of(field(t, "b")).filter(|b| boss_id(b))?;
    let i = field(t, "i");
    if i.is_some() && !int_in(i, 0.0, BOSS_BODY_ID_MAX) {
        return None;
    }
    let with_i = |mut pairs: Vec<(&str, Value)>| {
        if let Some(i) = i {
            pairs.push(("i", i.clone()));
        }
        Some(obj(pairs))
    };
    let m = field(t, "m");
    let mv = || m.cloned().unwrap_or(Value::Null);
    match k {
        "a" => {
            let ap = str_of(field(t, "ap")).filter(|ap| boss_id(ap));
            if int_in(m, 0.0, 63.0) && ap.is_some() {
                with_i(vec![("k", json!("a")), ("b", json!(b)), ("m", mv()), ("ap", json!(ap))])
            } else {
                None
            }
        }
        "e" | "h" | "f" | "k" => {
            int_in(m, 0.0, 63.0).then(|| with_i(vec![("k", json!(k)), ("b", json!(b)), ("m", mv())]))?
        }
        "p" => int_in(m, 0.0, 1.0).then(|| with_i(vec![("k", json!("p")), ("b", json!(b)), ("m", mv())]))?,
        "n" => int_in(m, 1.0, 3.0).then(|| with_i(vec![("k", json!("n")), ("b", json!(b)), ("m", mv())]))?,
        "l" | "g" => {
            let hi = if k == "l" { 63.0 } else { BOSS_MOBILE_MAX };
            int_in(m, 0.0, hi).then(|| with_i(vec![("k", json!(k)), ("b", json!(b)), ("m", mv())]))?
        }
        "x" if m.is_some() => {
            int_in(m, 0.0, 63.0).then(|| with_i(vec![("k", json!("x")), ("b", json!(b)), ("m", mv())]))?
        }
        _ => with_i(vec![("k", json!(k)), ("b", json!(b))]),
    }
}

/// readBossSpell: a spell named by its place in the book and its key, or None.
pub fn read_boss_spell(sp: Option<&Value>) -> Option<Value> {
    let a = sp?.as_array()?;
    (a.len() == 2 && int_in(a.first(), 0.0, GS_BOOK_MAX - 1.0) && int_in(a.get(1), 0.0, 4294967295.0))
        .then(|| json!([a[0], a[1]]))
}

fn read_boss_item(it: Option<&Value>) -> Option<Value> {
    let it = it.filter(|v| objectish(v))?;
    if !int_in(field(it, "s"), 0.0, SPELL_INDEX_MAX - 1.0) || nullish(field(it, "u")) == nullish(field(it, "p")) {
        return None;
    }
    let s = field(it, "s").cloned().unwrap_or(Value::Null);
    if !nullish(field(it, "u")) {
        let u = str_of(field(it, "u")).filter(|u| item_id(u))?;
        return Some(obj(vec![("u", json!(u)), ("s", s)]));
    }
    int_in(field(it, "p"), 0.0, PACK_MAX - 1.0)
        .then(|| obj(vec![("p", field(it, "p").cloned().unwrap_or_default()), ("s", s)]))
}

/// readBossHand's three answers.
enum Hand {
    Absent,
    Bad,
    Named(Value),
}

fn read_boss_hand(m: &Value) -> Hand {
    let (hw, hu, hb) = (field(m, "hw"), field(m, "hu"), field(m, "hb"));
    if nullish(hw) && nullish(hu) && nullish(hb) {
        return Hand::Absent;
    }
    if !nullish(hb) {
        return if hb.and_then(Value::as_f64) == Some(1.0) && nullish(hw) && nullish(hu) {
            Hand::Named(json!({ "hb": 1 }))
        } else {
            Hand::Bad
        };
    }
    let Some(w) = hw.and_then(Value::as_array) else { return Hand::Bad };
    if w.len() != 2 || !int_in(w.first(), 0.0, HAND_TEMPLATE_MAX) || !int_in(w.get(1), 0.0, HAND_MATERIAL_MAX) {
        return Hand::Bad;
    }
    let pair = json!([w[0], w[1]]);
    if nullish(hu) {
        return Hand::Named(json!({ "hw": pair }));
    }
    match str_of(hu).filter(|u| item_id(u)) {
        Some(u) => Hand::Named(json!({ "hw": pair, "hu": u })),
        None => Hand::Bad,
    }
}

fn read_boss_guns(m: &Value) -> Option<Value> {
    let gn = field(m, "gn")?.as_array()?;
    let gp = field(m, "gp")?.as_array()?;
    if gn.is_empty() || gn.len() > BOSS_GUN_VOLLEYS_MAX || gp.len() != 4 {
        return None;
    }
    let volley = |g: &Value| {
        g.as_array().is_some_and(|g| {
            g.len() == 5
                && int_in(g.first(), 0.0, SAFE_MAX)
                && int_in(g.get(1), 0.0, GUN_SIDES - 1.0)
                && int_in(g.get(2), 0.0, GUN_LOADS - 1.0)
                && int_in(g.get(3), 0.0, 4294967295.0)
                && int_in(g.get(4), 1.0, BOSS_GUN_BALLS_MAX)
        })
    };
    if !gn.iter().all(volley) || !gp.iter().all(|x| finite(Some(x)).is_some_and(|x| x.abs() <= GUN_STAR_MAX)) {
        return None;
    }
    Some(json!({ "gn": gn, "gp": gp }))
}

fn read_terms(m: &Value, r: i64) -> Option<Value> {
    let f = |k| field(m, k);
    let swing = !nullish(f("sw")) || !nullish(f("oh")) || !nullish(f("tc")) || !nullish(f("tu"));
    let spell = ["sp", "it", "rd"].iter().filter(|k| !nullish(f(k))).count();
    let gun = !nullish(f("gn")) || !nullish(f("gp"));
    if r == boss_kinds::GUN {
        return if swing || spell > 0 { None } else { read_boss_guns(m) };
    }
    if gun {
        return None;
    }
    if r == boss_kinds::SPELL {
        if swing || spell > 1 {
            return None;
        }
        if spell == 0 {
            return Some(json!({}));
        }
        if !nullish(f("rd")) {
            return (f("rd").and_then(Value::as_f64) == Some(1.0)).then(|| json!({ "rd": 1 }));
        }
        if !nullish(f("it")) {
            return read_boss_item(f("it")).map(|it| json!({ "it": it }));
        }
        return read_boss_spell(f("sp")).map(|sp| json!({ "sp": sp }));
    }
    if spell > 0 {
        return None;
    }
    if !swing {
        return Some(json!({}));
    }
    if r != boss_kinds::MELEE && !(r == boss_kinds::SHAFT && nullish(f("sw")) && nullish(f("oh"))) {
        return None;
    }
    if !nullish(f("sw")) && !int_in(f("sw"), 0.0, BOSS_SWING_WAYS - 1.0) {
        return None;
    }
    if !nullish(f("oh")) && f("oh").and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    if !nullish(f("tc")) && !str_of(f("tc")).is_some_and(|s| !s.is_empty() && js_len(s) <= TECHNIQUE_ID_MAX) {
        return None;
    }
    if !nullish(f("tu")) && !(!nullish(f("tc")) && int_in(f("tu"), 1.0, BOSS_PRESS_MAX)) {
        return None;
    }
    let mut out = Map::new();
    for k in ["sw", "oh", "tc", "tu"] {
        if k == "oh" {
            if f("oh").and_then(Value::as_f64) == Some(1.0) {
                out.insert("oh".into(), json!(1));
            }
        } else if !nullish(f(k)) {
            out.insert(k.into(), f(k).cloned().unwrap_or_default());
        }
    }
    Some(Value::Object(out))
}

/// readBossTerms: what a blow of kind `r` says of itself beside its number; `{}` for none, None when malformed.
pub fn read_boss_terms(m: &Value, r: i64) -> Option<Value> {
    if !objectish(m) {
        return None;
    }
    let hand = match read_boss_hand(m) {
        Hand::Bad => return None,
        Hand::Named(_) if r != boss_kinds::MELEE => return None,
        Hand::Named(h) => Some(h),
        Hand::Absent => None,
    };
    let terms = read_terms(m, r)?;
    Some(match hand {
        Some(h) => merge(terms, &h),
        None => terms,
    })
}

/// bodyShareOf: a body's share of its health for a blow's `hs`, `{}` where whole or unknown.
pub fn body_share_of(hp: Option<f64>, max: Option<f64>) -> Option<f64> {
    let (hp, max) = (hp?, max?);
    if !hp.is_finite() || !(max > 0.0) {
        return None;
    }
    let s = dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(1.0, hp / max));
    // JS Math.round of a non-negative number is f64::round (ties up either way)
    (s < 1.0).then(|| (s * 10_000.0).round() / 10_000.0)
}

fn read_blow(b: &Value) -> Option<Value> {
    if !objectish(b) || !int_in(field(b, "q"), 0.0, Q_MAX) || !str_of(field(b, "s")).is_some_and(sub_ok) {
        return None;
    }
    if !str_of(field(b, "ci")).is_some_and(realm_character)
        || !int_in(field(b, "r"), 0.0, boss_kinds::GUN as f64)
        || !int_in(field(b, "at"), 0.0, SAFE_MAX)
    {
        return None;
    }
    let t = read_boss_body(field(b, "t")?)?;
    let bk = field(b, "bk");
    if !nullish(bk) && bk.and_then(Value::as_f64) != Some(1.0) {
        return None;
    }
    let hs = field(b, "hs");
    if !nullish(hs) && !finite(hs).is_some_and(|x| (0.0..1.0).contains(&x)) {
        return None;
    }
    let r = field(b, "r").and_then(Value::as_f64).unwrap_or(0.0) as i64;
    let terms = read_boss_terms(b, r)?;
    if r == boss_kinds::SPELL && ["sp", "it", "rd"].iter().all(|k| terms.get(k).is_none()) {
        return None;
    }
    let get = |k| field(b, k).cloned().unwrap_or_default();
    let mut out =
        vec![("q", get("q")), ("s", get("s")), ("ci", get("ci")), ("r", get("r")), ("t", t), ("at", get("at"))];
    if bk.and_then(Value::as_f64) == Some(1.0) {
        out.push(("bk", json!(1)));
    }
    if !nullish(hs) {
        out.push(("hs", get("hs")));
    }
    Some(merge(obj(out), &terms))
}

fn read_hurt(h: &Value) -> Option<Value> {
    if !objectish(h)
        || !str_of(field(h, "s")).is_some_and(sub_ok)
        || !str_of(field(h, "ci")).is_some_and(realm_character)
    {
        return None;
    }
    let (s, ci) = (field(h, "s").cloned()?, field(h, "ci").cloned()?);
    if field(h, "l").and_then(Value::as_f64) == Some(1.0) {
        return Some(json!({ "s": s, "ci": ci, "l": 1 }));
    }
    let share = finite(field(h, "h")).is_some_and(|x| x > 0.0 && x <= 1.0);
    let m = field(h, "m");
    if !share || (!nullish(m) && m.and_then(Value::as_f64) != Some(1.0)) {
        return None;
    }
    let mut out = json!({ "s": s, "ci": ci, "h": field(h, "h").cloned()? });
    if m.and_then(Value::as_f64) == Some(1.0) {
        out["m"] = json!(1);
    }
    Some(out)
}

fn read_save(v: &Value) -> Option<Value> {
    if !objectish(v)
        || !str_of(field(v, "ci")).is_some_and(realm_character)
        || !str_of(field(v, "rev")).is_some_and(rec_rev)
    {
        return None;
    }
    let firm = field(v, "firm");
    if !nullish(firm) && !str_of(firm).is_some_and(|s| !s.is_empty() && js_len(s) <= 4096) {
        return None;
    }
    let save = str_of(field(v, "save")).filter(|s| !s.is_empty())?;
    Some(json!({
        "ci": field(v, "ci")?, "rev": field(v, "rev")?, "save": save,
        "firm": if nullish(firm) { Value::Null } else { firm.cloned()? },
    }))
}

/// readBossAsk: a room's ask as the game server reads it, each list read whole or the ask refused.
pub fn read_boss_ask(m: &Value) -> Option<Value> {
    if !objectish(m) {
        return None;
    }
    let f = str_of(field(m, "f")).filter(|f| !f.is_empty() && js_len(f) <= 128)?;
    let list = |k: &str, most: usize, read: fn(&Value) -> Option<Value>| -> Option<Value> {
        let v = field(m, k);
        if nullish(v) {
            return Some(json!([]));
        }
        let a = v?.as_array().filter(|a| a.len() <= most)?;
        a.iter().map(read).collect::<Option<Vec<_>>>().map(Value::Array)
    };
    let saves = list("saves", BOSS_SAVES_MAX, read_save);
    let blows = list("blows", BOSS_BLOWS_MAX, read_blow);
    let hurts = list("hurts", BOSS_HURTS_MAX, read_hurt);
    Some(json!({ "f": f, "saves": saves?, "blows": blows?, "hurts": hurts? }))
}

/// One character's count in a boss room's answer.
#[derive(Clone, Debug, PartialEq)]
pub struct BossVit {
    /// The realm character.
    pub ci: String,
    /// Its health.
    pub hp: f64,
    /// Its most health.
    pub max: f64,
    /// Dead.
    pub dead: bool,
}

/// readBossAnswer's answer: each blow's roll by its number (a JS Map: a number seen twice keeps its first place and
/// its last roll), the characters whose save it lacks and the blows the record may be too old for (JS Sets, in
/// first-seen order), and each character's count.
#[derive(Clone, Debug, PartialEq)]
pub struct BossAnswer {
    /// `[q, dmg]` by blow number.
    pub d: Vec<(i64, f64)>,
    /// Characters whose save the server holds no fold of.
    pub need: Vec<String>,
    /// Each character's count.
    pub v: Vec<BossVit>,
    /// Blows to ask the home again for.
    pub st: Vec<i64>,
}

fn list_or_empty(v: Option<&Value>) -> Option<&[Value]> {
    match v {
        None | Some(Value::Null) => Some(&[]),
        Some(v) => v.as_array().map(Vec::as_slice),
    }
}

/// readBossAnswer: the game server's answer as the room reads it, or None when malformed.
pub fn read_boss_answer(a: &Value) -> Option<BossAnswer> {
    if !objectish(a) || field(a, "ok") != Some(&Value::Bool(true)) {
        return None;
    }
    let d = list_or_empty(field(a, "d"))?;
    let need = list_or_empty(field(a, "need"))?;
    let v = list_or_empty(field(a, "v"))?;
    let roll_ok = |x: &Value| {
        x.as_array().is_some_and(|x| {
            x.len() == 2
                && int_in(x.first(), 0.0, Q_MAX)
                && finite(x.get(1)).is_some_and(|n| (0.0..=BOSS_DMG_MAX).contains(&n))
        })
    };
    if d.len() > BOSS_BLOWS_MAX || !d.iter().all(roll_ok) {
        return None;
    }
    if need.len() > BOSS_BLOWS_MAX || !need.iter().all(|c| c.as_str().is_some_and(realm_character)) {
        return None;
    }
    let vit_ok = |x: &Value| {
        x.as_array().is_some_and(|x| {
            x.len() == 4
                && x[0].as_str().is_some_and(realm_character)
                && [&x[1], &x[2]].iter().all(|n| finite(Some(n)).is_some_and(|n| n >= 0.0))
                && (x[3].as_f64() == Some(0.0) || x[3].as_f64() == Some(1.0))
        })
    };
    if v.len() > BOSS_HURTS_MAX || !v.iter().all(vit_ok) {
        return None;
    }
    let st = list_or_empty(field(a, "st"))?;
    if st.len() > BOSS_BLOWS_MAX || !st.iter().all(|q| int_in(Some(q), 0.0, Q_MAX)) {
        return None;
    }
    let mut rolls: Vec<(i64, f64)> = Vec::new();
    for x in d {
        let (q, n) = (x[0].as_f64().unwrap_or(0.0) as i64, x[1].as_f64().unwrap_or(0.0));
        match rolls.iter_mut().find(|(k, _)| *k == q) {
            Some(slot) => slot.1 = n,
            None => rolls.push((q, n)),
        }
    }
    let mut needs: Vec<String> = Vec::new();
    for c in need.iter().filter_map(Value::as_str) {
        if !needs.iter().any(|n| n == c) {
            needs.push(c.to_string());
        }
    }
    let mut stale: Vec<i64> = Vec::new();
    for q in st.iter().filter_map(Value::as_f64).map(|q| q as i64) {
        if !stale.contains(&q) {
            stale.push(q);
        }
    }
    Some(BossAnswer {
        d: rolls,
        need: needs,
        v: v.iter()
            .map(|x| BossVit {
                ci: x[0].as_str().unwrap_or_default().to_string(),
                hp: x[1].as_f64().unwrap_or(0.0),
                max: x[2].as_f64().unwrap_or(0.0),
                dead: x[3].as_f64() == Some(1.0),
            })
            .collect(),
        st: stale,
    })
}
