//! The core family of the wire's laws, ported from the JS one function at a time (see law/mod.rs): poses, looks,
//! names and a player's words, with the word filter (`nameFilter.js`) they all run through.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use super::num;
use crate::relay::limits::{
    CHAT_MAX, CLIMB_MOVE_RISE_MAX, CLIMB_MOVE_TIME_MAX, FOOT_SKINS, HORSE_LOOK_MAX,
    KILL_FX_HEIGHT_MAX, MAX_LOOK_ITEMS, NAME_MAX, POSE_ABOARD_LOCAL_MAX, POSE_ABOARD_OWNER_MAX,
    POSE_ABOARD_SLOTS, POSE_BOUND, POSE_CAST_ELEMENTS, POSE_CAST_RANGES, POSE_GATHER_ACTS,
    POSE_GATHER_BEAT_MAX, POSE_GATHER_BEAT_MIN, POSE_GATHER_THROW_MAX, POSE_RIDE_OFF_MAX,
    POSE_RIDE_SPRITES, POSE_SEAT_TOP_MAX, POSE_TS_MOD, POSE_Y_BOUND,
};
use crate::relay::{finite, integer, js_len};

// ---------------------------------------------------------------------------------------------------------------
// JavaScript's own semantics, as the laws lean on them.

/// JavaScript's truthiness of a JSON value (`undefined` is `None`).
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|f| f != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `Number.prototype.toString()`: the shortest digits that read back, laid out as ECMAScript's Number::toString.
pub fn js_number_string(f: f64) -> String {
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if f == 0.0 {
        return "0".into();
    }
    let sign = if f < 0.0 { "-" } else { "" };
    let sci = format!("{:e}", f.abs());
    let (mant, exp) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i64;
    let n = exp.parse::<i64>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        let (a, b) = digits.split_at(n as usize);
        format!("{a}.{b}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let (a, b) = digits.split_at(1);
        let e = n - 1;
        let frac = if b.is_empty() {
            String::new()
        } else {
            format!(".{b}")
        };
        format!("{a}{frac}e{}{}", if e >= 0 { "+" } else { "-" }, e.abs())
    };
    format!("{sign}{body}")
}

/// `String(v)` on a JSON value (an array joins its items, `null` inside it as '').
pub fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_number_string(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

/// `String(v ?? '')`.
fn js_string_or_empty(v: &Value) -> String {
    if v.is_null() {
        String::new()
    } else {
        js_string(v)
    }
}

/// JavaScript's whitespace (`\s` and `.trim()`): WhiteSpace and LineTerminator.
fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(js_space)
}

/// `s.slice(0, n)` on UTF-16 units, a pair the bound would split dropped whole (the callers drop its half anyway).
fn js_slice_to(s: &str, n: usize) -> &str {
    let mut units = 0;
    for (i, c) in s.char_indices() {
        units += c.len_utf16();
        if units > n {
            return &s[..i];
        }
    }
    s
}

/// `Math.round`: halves round up.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// One character as a `&str`, to test against a regex.
fn is_char(re: &Regex, c: char) -> bool {
    let mut buf = [0u8; 4];
    re.is_match(c.encode_utf8(&mut buf))
}

fn re(src: &str) -> Regex {
    Regex::new(src).unwrap_or_else(|e| panic!("core.rs regex {src}: {e}"))
}

// ---------------------------------------------------------------------------------------------------------------
// validPose (wire.js) and the parts it assembles.

/// `wire.js` the number of `POSE_STRIKES`.
const POSE_STRIKES_LEN: f64 = 7.0;
/// `wire.js` the number of `CLIMB_MOVE_KINDS`.
const CLIMB_MOVE_KINDS_LEN: f64 = 8.0;
/// `wire.js` POSE_RIDE.Dragon.
const POSE_RIDE_DRAGON: f64 = 3.0;
/// `realm/stepLaw.js` bounds.
const STEP_PLACED_MAX: f64 = 255.0;
const STEP_PACE_MAX: f64 = 100.0;

/// `wire.js` uint: a finite number at or over 0, floored, clamped to `max`.
fn uint(v: Option<&Value>, max: f64) -> Option<f64> {
    finite(v).filter(|f| *f >= 0.0).map(|f| max.min(f.floor()))
}

/// `world/mat4.js` wrapAngle: an angle into (-PI, PI].
fn wrap_angle(a: f64) -> f64 {
    use std::f64::consts::PI;
    let mut r = a % (2.0 * PI);
    if r > PI {
        r -= 2.0 * PI;
    }
    if r <= -PI {
        r += 2.0 * PI;
    }
    r
}

fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> Option<f64> {
    integer(v).filter(|f| *f >= lo && *f <= hi)
}

/// A point `[x, y, z]` in the pose's bounds.
fn pose_point(v: Option<&Value>) -> Option<Value> {
    let a = v?.as_array()?;
    if a.len() != 3 {
        return None;
    }
    let f: Vec<f64> = a.iter().filter_map(|x| finite(Some(x))).collect();
    if f.len() != 3
        || f[0].abs() > POSE_BOUND as f64
        || f[2].abs() > POSE_BOUND as f64
        || f[1].abs() > POSE_Y_BOUND as f64
    {
        return None;
    }
    Some(Value::Array(a.clone()))
}

fn ride_of(out: &mut Map<String, Value>, p: &Map<String, Value>) {
    let r = uint(p.get("rd"), POSE_RIDE_DRAGON).unwrap_or(0.0);
    if r == 0.0 {
        return;
    }
    out.insert("rd".into(), num(r));
    out.insert(
        "rv".into(),
        num(uint(p.get("rv"), (POSE_RIDE_SPRITES - 1) as f64).unwrap_or(0.0)),
    );
    if uint(p.get("hs"), 1.0).is_some_and(|f| f != 0.0) {
        out.insert("hs".into(), num(1.0));
    }
    if let Some(c) = int_in(p.get("rc"), 1.0, HORSE_LOOK_MAX as f64) {
        out.insert("rc".into(), num(c));
    }
}

fn peer_fx_of(out: &mut Map<String, Value>, p: &Map<String, Value>) {
    let k = uint(p.get("hk"), 65535.0).unwrap_or(0.0);
    if let (true, Some(pt)) = (k != 0.0, pose_point(p.get("hp"))) {
        out.insert("hk".into(), num(k));
        out.insert("hp".into(), pt);
        out.insert("hb".into(), num(uint(p.get("hb"), 63.0).unwrap_or(0.0)));
        out.insert("hq".into(), num(uint(p.get("hq"), 100.0).unwrap_or(0.0)));
    }
    let u = uint(p.get("hu"), 65535.0).unwrap_or(0.0);
    if u != 0.0 {
        out.insert("hu".into(), num(u));
        out.insert("uq".into(), num(uint(p.get("uq"), 100.0).unwrap_or(20.0)));
    }
}

fn kill_fx_of(out: &mut Map<String, Value>, p: &Map<String, Value>) {
    let k = uint(p.get("xk"), 65535.0).unwrap_or(0.0);
    if let (true, Some(pt)) = (k != 0.0, pose_point(p.get("xp"))) {
        out.insert("xk".into(), num(k));
        out.insert("xp".into(), pt);
        let h = uint(p.get("xh"), KILL_FX_HEIGHT_MAX as f64).unwrap_or(18.0);
        out.insert("xh".into(), num(h.max(1.0)));
    }
}

fn climb_of(out: &mut Map<String, Value>, p: &Map<String, Value>) {
    let c = uint(p.get("cl"), 3.0).unwrap_or(0.0);
    if c == 0.0 {
        return;
    }
    out.insert("cl".into(), num(c));
    if let Some(cw) = finite(p.get("cw")) {
        out.insert("cw".into(), num(wrap_angle(cw)));
    }
    if c != 3.0 {
        return;
    }
    // a kind no move has is no move (never clamped into one); a lip or a time out of bounds is dropped, the move kept
    let Some(ck) = int_in(p.get("ck"), 1.0, CLIMB_MOVE_KINDS_LEN) else {
        return;
    };
    out.insert("ck".into(), num(ck));
    if let Some(cy) = integer(p.get("cy")).filter(|f| f.abs() <= CLIMB_MOVE_RISE_MAX as f64) {
        out.insert("cy".into(), num(cy));
    }
    if let Some(cd) = int_in(p.get("cd"), 1.0, CLIMB_MOVE_TIME_MAX as f64) {
        out.insert("cd".into(), num(cd));
    }
}

fn ridden_of(out: &mut Map<String, Value>, pl: Option<&Value>) {
    let Some(a) = pl.and_then(Value::as_array).filter(|a| a.len() == 4) else {
        return;
    };
    let Some(i) = int_in(a.first(), 0.0, 255.0) else {
        return;
    };
    let offs: Vec<f64> = a[1..]
        .iter()
        .filter_map(|v| finite(Some(v)))
        .filter(|f| f.abs() <= POSE_RIDE_OFF_MAX as f64)
        .collect();
    if offs.len() != 3 {
        return;
    }
    let mut w = vec![num(i)];
    w.extend(offs.iter().map(|f| num(js_round(f * 100.0) / 100.0)));
    out.insert("pl".into(), Value::Array(w));
}

/// `wire.js` validAboard: a pose aboard a boat - the owner, the boat's slot, the feet in her frame (to the cm).
pub fn valid_aboard(ab: &Value) -> Value {
    let Some(a) = ab.as_array().filter(|a| a.len() == 5) else {
        return Value::Null;
    };
    let Some(owner) = a[0]
        .as_str()
        .filter(|s| !s.is_empty() && js_len(s) <= POSE_ABOARD_OWNER_MAX as usize)
    else {
        return Value::Null;
    };
    let Some(slot) = integer(a.get(1)).filter(|f| *f >= 0.0 && *f < POSE_ABOARD_SLOTS as f64)
    else {
        return Value::Null;
    };
    let xyz: Vec<f64> = a[2..]
        .iter()
        .filter_map(|v| finite(Some(v)))
        .filter(|f| f.abs() <= POSE_ABOARD_LOCAL_MAX as f64)
        .collect();
    if xyz.len() != 3 {
        return Value::Null;
    }
    let mut w = vec![Value::String(owner.into()), num(slot)];
    w.extend(xyz.iter().map(|f| num(js_round(f * 100.0) / 100.0)));
    Value::Array(w)
}

fn gather_of(out: &mut Map<String, Value>, p: &Map<String, Value>) {
    let ga = int_in(p.get("ga"), 1.0, POSE_GATHER_ACTS as f64);
    if let Some(ga) = ga {
        out.insert("ga".into(), num(ga));
    }
    if let Some(gb) = int_in(
        p.get("gb"),
        POSE_GATHER_BEAT_MIN as f64,
        POSE_GATHER_BEAT_MAX as f64,
    ) {
        out.insert("gb".into(), num(gb));
    }
    if let (Some(_), Some(gm)) = (ga, int_in(p.get("gm"), 1.0, POSE_GATHER_THROW_MAX as f64)) {
        out.insert("gm".into(), num(gm));
    }
}

/// `wire.js` validPose: a pose the room relays - the place and turn checked, every other field clamped, defaulted, or
/// omitted when it says nothing.
pub fn valid_pose(v: &Value) -> Value {
    let Value::Object(p) = v else {
        return Value::Null;
    };
    let f = |k: &str| finite(p.get(k));
    let (Some(x), Some(y), Some(z), Some(yaw), Some(_)) =
        (f("x"), f("y"), f("z"), f("yaw"), f("pitch"))
    else {
        return Value::Null;
    };
    if x.abs() > POSE_BOUND as f64 || z.abs() > POSE_BOUND as f64 || y.abs() > POSE_Y_BOUND as f64 {
        return Value::Null;
    }
    let mut out = Map::new();
    for k in ["x", "y", "z"] {
        out.insert(k.into(), p[k].clone());
    }
    out.insert("yaw".into(), num(wrap_angle(yaw)));
    out.insert("pitch".into(), p["pitch"].clone());
    let two_one_zero = |k: &str| {
        if p.get(k).and_then(Value::as_f64) == Some(2.0) {
            2.0
        } else if truthy(p.get(k)) {
            1.0
        } else {
            0.0
        }
    };
    let flag = |k: &str| if truthy(p.get(k)) { 1.0 } else { 0.0 };
    let u = |k: &str, max: f64, d: f64| num(uint(p.get(k), max).unwrap_or(d));
    out.insert("mv".into(), num(two_one_zero("mv")));
    out.insert("wd".into(), num(two_one_zero("wd")));
    out.insert("an".into(), u("an", 65535.0, 0.0));
    out.insert("as".into(), u("as", POSE_STRIKES_LEN - 1.0, 0.0));
    out.insert("am".into(), num(flag("am")));
    out.insert("sr".into(), num(flag("sr")));
    out.insert("cn".into(), u("cn", 65535.0, 0.0));
    out.insert("cr".into(), u("cr", (POSE_CAST_RANGES - 1) as f64, 0.0));
    out.insert("ce".into(), u("ce", (POSE_CAST_ELEMENTS - 1) as f64, 4.0));
    out.insert("ar".into(), u("ar", 65535.0, 0.0));
    out.insert("fk".into(), u("fk", 5.0, 0.0));
    ride_of(&mut out, p);
    // the fields below are omitted at nothing, so a pose without them keeps the bytes it always had
    let bit = |out: &mut Map<String, Value>, k: &str, max: f64, keep: fn(f64) -> bool| {
        if let Some(n) = uint(p.get(k), max).filter(|n| keep(*n)) {
            out.insert(k.into(), num(n));
        }
    };
    bit(&mut out, "lh", 1.0, |n| n != 0.0);
    bit(&mut out, "ah", 1.0, |n| n != 0.0);
    bit(&mut out, "wb", 2.0, |n| n != 0.0);
    if p.get("dd").and_then(Value::as_f64) == Some(1.0) || p.get("dd") == Some(&Value::Bool(true)) {
        out.insert("dd".into(), num(1.0));
    }
    bit(&mut out, "hl", 1.0, |n| n != 0.0);
    bit(&mut out, "lt", 127.0, |n| n > 1.0);
    bit(&mut out, "lc", 1.0, |n| n != 0.0);
    peer_fx_of(&mut out, p);
    kill_fx_of(&mut out, p);
    if let Some(cv) = uint(p.get("cv"), 7.0).filter(|n| *n != 0.0) {
        out.insert("cv".into(), num(cv));
    }
    climb_of(&mut out, p);
    if let Some(st) = int_in(p.get("st"), 1.0, POSE_SEAT_TOP_MAX as f64) {
        out.insert("st".into(), num(st));
    }
    ridden_of(&mut out, p.get("pl"));
    if let Some(ab) = p.get("ab").map(valid_aboard).filter(|w| !w.is_null()) {
        out.insert("ab".into(), ab);
    }
    gather_of(&mut out, p);
    if integer(p.get("ts")).is_some_and(|t| t >= 0.0 && t < POSE_TS_MOD as f64) {
        out.insert("ts".into(), p["ts"].clone());
    }
    if f("fy").is_some_and(|fy| fy.abs() <= POSE_Y_BOUND as f64) {
        out.insert("fy".into(), p["fy"].clone());
    }
    if int_in(p.get("jp"), 1.0, STEP_PLACED_MAX).is_some() {
        out.insert("jp".into(), p["jp"].clone());
    }
    if int_in(p.get("tv"), 2.0, STEP_PACE_MAX).is_some() {
        out.insert("tv".into(), p["tv"].clone());
    }
    Value::Object(out)
}

// ---------------------------------------------------------------------------------------------------------------
// validLook (wire.js), validLookItem, and the appearance law (appearanceLaw.js) an item's `ap` answers to.

/// `wire.js` LOOK_GROUPS.
const LOOK_GROUPS: [&str; 5] = [
    "MensClothing",
    "WomensClothing",
    "Armor",
    "Weapons",
    "Jewellery",
];
/// `wire.js` LOOK_GLOW_RE, spelled out: the thirteen words a glow may be.
const LOOK_GLOWS: [&str; 13] = [
    "fire1", "fire2", "fire3", "frost1", "frost2", "frost3", "shock1", "shock2", "shock3",
    "arcane2", "brand2", "edge2", "gilded2",
];
/// `wire.js` LOOK_GLOW_SLOTS (`siege/siegeRef.js` SIEGE_HAND_SLOTS).
const LOOK_GLOW_SLOTS: [f64; 2] = [19.0, 21.0];

/// `appearanceLaw.js` APPEARANCE_KINDS.
const APPEARANCE_KINDS: [(i64, &str); 43] = [
    (102, "chest"),
    (103, "hands"),
    (104, "legs"),
    (105, "leftArm"),
    (106, "rightArm"),
    (107, "head"),
    (108, "feet"),
    (109, "shield"),
    (110, "shield"),
    (111, "shield"),
    (112, "shield"),
    (113, "dagger"),
    (114, "shortBlade"),
    (116, "shortBlade"),
    (117, "shortBlade"),
    (118, "longBlade"),
    (119, "longBlade"),
    (120, "longBlade"),
    (121, "longBlade"),
    (122, "greatBlade"),
    (123, "greatBlade"),
    (115, "staff"),
    (124, "mace"),
    (125, "flail"),
    (126, "warhammer"),
    (127, "axe"),
    (128, "greatAxe"),
    (129, "bow"),
    (130, "bow"),
    (513, "axe"),
    (514, "lightFlail"),
    (515, "chest"),
    (516, "legs"),
    (517, "leftArm"),
    (518, "rightArm"),
    (519, "feet"),
    (520, "chest"),
    (521, "legs"),
    (522, "head"),
    (523, "feet"),
    (524, "hands"),
    (525, "leftArm"),
    (526, "rightArm"),
];
/// `appearanceLaw.js` ARMOR_TEMPLATES.
const ARMOR_TEMPLATES: [i64; 23] = [
    102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 515, 516, 517, 518, 519, 520, 521, 522,
    523, 524, 525, 526,
];
/// `appearanceLaw.js` LOOK_VARIANTS.
const LOOK_VARIANTS: [(i64, i64); 7] = [
    (102, 5),
    (103, 2),
    (104, 7),
    (105, 5),
    (106, 5),
    (107, 6),
    (108, 3),
];
/// `systems/armorMaterials.js` ARMOR_MATERIAL's Leather, Chain and Iron.
const LEATHER: i64 = 0x0000;
const CHAIN: i64 = 0x0100;
const CHAIN2: i64 = 0x0103;
const IRON: i64 = 0x0200;

fn kind_of(t: i64) -> Option<&'static str> {
    APPEARANCE_KINDS
        .iter()
        .find(|(k, _)| *k == t)
        .map(|(_, v)| *v)
}

/// `appearanceLaw.js` groupOfTemplate.
fn group_of_template(t: i64) -> Option<&'static str> {
    kind_of(t)?;
    Some(if ARMOR_TEMPLATES.contains(&t) {
        "Armor"
    } else {
        "Weapons"
    })
}

/// `systems/armorMaterials.js` clampArmorVariant.
fn clamp_armor_variant(t: i64, m: i64, v: i64) -> i64 {
    let leather = m == LEATHER;
    let chain = m == CHAIN || m == CHAIN2;
    let clamp = |v: i64, lo: i64, hi: i64| lo.max(hi.min(v));
    match t {
        102 | 105 | 106 => {
            if leather {
                0
            } else if chain {
                4
            } else {
                clamp(v, 1, 3)
            }
        }
        104 => {
            if leather {
                clamp(v, 0, 1)
            } else if chain {
                6
            } else {
                clamp(v, 2, 5)
            }
        }
        103 => i64::from(!leather),
        108 => {
            if leather {
                0
            } else {
                clamp(v, 1, 2)
            }
        }
        _ => v,
    }
}

/// `appearanceLaw.js` lookVariant.
fn look_variant(t: i64, m: i64, v: i64) -> i64 {
    let n = LOOK_VARIANTS
        .iter()
        .find(|(k, _)| *k == t)
        .map_or(0, |(_, n)| *n);
    if n == 0 {
        return 0;
    }
    0.max((n - 1).min(clamp_armor_variant(t, m, v)))
}

/// `appearanceLaw.js` isLook: whether `t.m.v` is one of ALL_LOOKS (a template 102-130, a material its group mints,
/// a variant lookVariants gives it).
fn is_look(t: i64, m: i64, v: i64) -> bool {
    if !(102..=130).contains(&t) {
        return false;
    }
    let mat_ok = match group_of_template(t) {
        Some("Armor") => m == LEATHER || m == CHAIN || (IRON..IRON + 10).contains(&m),
        _ => (0..10).contains(&m),
    };
    if !mat_ok {
        return false;
    }
    let n = LOOK_VARIANTS
        .iter()
        .find(|(k, _)| *k == t)
        .map_or(0, |(_, n)| *n)
        .max(1);
    // neverMinted: the chain boots' only look is their variant 1 (Chain2 never reaches here: no list holds it)
    let never = |v: i64| t == 108 && m == CHAIN && v != 1;
    (0..n).any(|i| look_variant(t, m, i) == v) && !never(v)
}

/// `appearanceLaw.js` validWireAppearance: an item's `ap` - a look of the item's own kind, or none.
fn valid_wire_appearance(t_item: f64, group: &str, ap: Option<&Value>) -> Option<Value> {
    let a = ap?.as_array().filter(|a| a.len() == 3)?;
    let (t, m, v) = (integer(a.first())?, integer(a.get(1))?, integer(a.get(2))?);
    let (t, m, v) = (t as i64, m as i64, v as i64);
    if !is_look(t, m, v) {
        return None;
    }
    let ti = t_item as i64;
    let kind = if group_of_template(ti) == Some(group) {
        kind_of(ti)
    } else {
        None
    };
    (kind.is_some() && kind == kind_of(t))
        .then(|| Value::Array(vec![num(t as f64), num(m as f64), num(v as f64)]))
}

/// `wire.js` validLookItem: one equipped item as the doll art reads it, or nothing.
pub fn valid_look_item(it: &Value) -> Value {
    let Value::Object(it) = it else {
        return Value::Null;
    };
    let (Some(ti), Some(slot)) = (
        uint(it.get("templateIndex"), 65535.0),
        uint(it.get("equipSlot"), 1e6),
    ) else {
        return Value::Null;
    };
    let Some(group) = it
        .get("group")
        .and_then(Value::as_str)
        .filter(|g| LOOK_GROUPS.contains(g))
    else {
        return Value::Null;
    };
    if slot >= MAX_LOOK_ITEMS as f64 {
        return Value::Null;
    }
    let mut out = Map::new();
    out.insert("templateIndex".into(), num(ti));
    out.insert("group".into(), Value::String(group.into()));
    out.insert("equipSlot".into(), num(slot));
    for k in ["material", "dye", "variant"] {
        if let Some(n) = uint(it.get(k), 4095.0) {
            out.insert(k.into(), num(n));
        }
    }
    if let Some(g) = it.get("glow").and_then(Value::as_str) {
        if group == "Weapons" && LOOK_GLOW_SLOTS.contains(&slot) && LOOK_GLOWS.contains(&g) {
            out.insert("glow".into(), Value::String(g.into()));
        }
    }
    if let Some(ap) = valid_wire_appearance(ti, group, it.get("ap")) {
        out.insert("ap".into(), ap);
    }
    Value::Object(out)
}

/// `wire.js` validLook: a player's look - race, gender, face, a class the filter allows, the chosen skins, the items.
pub fn valid_look(v: &Value) -> Value {
    // an array is an object to the JS: every field it reads is absent, so it is the default look
    let empty = Map::new();
    let look = match v {
        Value::Object(look) => look,
        Value::Array(_) => &empty,
        _ => return Value::Null,
    };
    let race = match look.get("race").and_then(Value::as_str) {
        Some(r) if (1..=16).contains(&r.len()) && r.bytes().all(|b| b.is_ascii_alphabetic()) => r,
        _ => "Breton",
    };
    let gender = if look.get("gender").and_then(Value::as_str) == Some("female") {
        "female"
    } else {
        "male"
    };
    let mut out = Map::new();
    out.insert("race".into(), Value::String(race.into()));
    out.insert("gender".into(), Value::String(gender.into()));
    out.insert(
        "faceIndex".into(),
        num(uint(look.get("faceIndex"), 9.0).unwrap_or(0.0)),
    );
    if let Some(c) = look.get("class").and_then(Value::as_str) {
        let t = js_trim(c);
        let shaped = (1..=32).contains(&t.len())
            && t.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'\'' || b == b' ' || b == b'-');
        if shaped && caught_words(c).1.is_empty() {
            out.insert("class".into(), Value::String(t.into()));
        }
    }
    if let Some(eo) = uint(look.get("eo"), (FOOT_SKINS - 1) as f64) {
        out.insert("eo".into(), num(eo));
    }
    if let Some(lg) = uint(look.get("lg"), 2.0).filter(|n| *n != 0.0) {
        out.insert("lg".into(), num(lg));
    }
    if look.get("hc").and_then(Value::as_f64) == Some(1.0) {
        out.insert("hc".into(), num(1.0));
    }
    let items: Vec<Value> = match look.get("items") {
        Some(Value::Array(a)) => a
            .iter()
            .map(valid_look_item)
            .filter(|i| !i.is_null())
            .take(MAX_LOOK_ITEMS as usize)
            .collect(),
        _ => Vec::new(),
    };
    out.insert("items".into(), Value::Array(items));
    Value::Object(out)
}

// ---------------------------------------------------------------------------------------------------------------
// A name and a player's words (wire.js sanitizeName, visibleText, sanitizeChat).

/// `wire.js` FALLBACK_NAME.
const FALLBACK_NAME: &str = "Traveller";

/// `wire.js` sanitizeName: printable ASCII, trimmed, bounded, never empty, never one the filter refuses.
pub fn sanitize_name(v: &Value) -> Value {
    Value::String(sanitize_name_str(&js_string_or_empty(v)))
}

/// `wire.js` sanitizeName on a string.
pub fn sanitize_name_str(name: &str) -> String {
    let s: String = name.chars().filter(|c| (' '..='~').contains(c)).collect();
    let s = js_slice_to(js_trim(&s), NAME_MAX as usize);
    if s.is_empty() || !check_name(s) {
        FALLBACK_NAME.into()
    } else {
        s.into()
    }
}

static INVISIBLE: LazyLock<Regex> =
    LazyLock::new(|| re(r"[\p{Cf}\x{FE00}-\x{FE0E}\x{E0100}-\x{E01EF}]"));
static EMOJI_PICTO: LazyLock<Regex> = LazyLock::new(|| re(r"\p{Extended_Pictographic}"));
static MARK_STACK: LazyLock<Regex> = LazyLock::new(|| re(r"(\p{M}{3})\p{M}+"));

fn emoji_tail(c: char) -> bool {
    matches!(c, '\u{fe0f}' | '\u{20e3}' | '\u{1f3fb}'..='\u{1f3ff}')
}

/// `wire.js` visibleText: what a player's words may carry - no control or format characters, a stack of combining
/// marks cut to three, a joiner kept only between two pictographs.
pub fn visible_text(v: &Value) -> Value {
    Value::String(visible_text_str(&js_string_or_empty(v)))
}

/// `wire.js` visibleText on a string.
pub fn visible_text_str(text: &str) -> String {
    let cps: Vec<char> = text.chars().collect();
    let mut s = String::new();
    let mut in_emoji = false; // the last thing kept was a pictograph, or its selector or skin tone
    for (i, &ch) in cps.iter().enumerate() {
        let c = ch as u32;
        if c == 0x200d {
            if in_emoji && cps.get(i + 1).is_some_and(|n| is_char(&EMOJI_PICTO, *n)) {
                s.push(ch);
            }
            continue;
        }
        if c < 32 || (0x7f..=0x9f).contains(&c) || is_char(&INVISIBLE, ch) {
            continue;
        }
        s.push(ch);
        in_emoji = is_char(&EMOJI_PICTO, ch) || (in_emoji && emoji_tail(ch));
    }
    MARK_STACK.replace_all(&s, "$1").into_owned()
}

/// `wire.js` sanitizeChat: a chat line the room relays - visible, whitespace collapsed, trimmed, bounded, starred.
pub fn sanitize_chat(v: &Value) -> Value {
    Value::String(sanitize_chat_str(&js_string_or_empty(v)))
}

/// `wire.js` sanitizeChat on a string.
pub fn sanitize_chat_str(text: &str) -> String {
    let mut collapsed = String::new();
    for c in visible_text_str(text).chars() {
        if js_space(c) {
            if !collapsed.ends_with(' ') {
                collapsed.push(' ');
            }
        } else {
            collapsed.push(c);
        }
    }
    // the bound cuts no pair in half (js_slice_to drops it whole); a joiner left with nothing after it goes
    let mut s = js_slice_to(js_trim(&collapsed), CHAT_MAX as usize);
    while let Some(t) = s.strip_suffix('\u{200d}') {
        s = t;
    }
    mask_text_str(js_trim(s))
}

// ---------------------------------------------------------------------------------------------------------------
// The word filter (nameFilter.js): its lists verbatim, and the reading of a name and of a line of words.

/// `nameFilter.js` LEET: the stand-ins a name spells a letter with.
const LEET: [(char, char); 17] = [
    ('0', 'o'),
    ('1', 'i'),
    ('3', 'e'),
    ('4', 'a'),
    ('5', 's'),
    ('6', 'g'),
    ('7', 't'),
    ('8', 'b'),
    ('9', 'g'),
    ('@', 'a'),
    ('$', 's'),
    ('!', 'i'),
    ('|', 'i'),
    ('+', 't'),
    ('(', 'c'),
    ('<', 'c'),
    ('£', 'l'),
];

/// `nameFilter.js` TAILS.
const TAILS: [&str; 10] = ["s", "es", "z", "er", "ers", "ed", "ing", "y", "ie", "ies"];

/// `nameFilter.js` CRUDE.
pub const CRUDE: [&str; 42] = [
    "anus", "arse", "arsehole", "ass", "asshole", "bastard", "bitch", "bollock", "boner", "boob",
    "bullshit", "clit", "cock", "cum", "cunt", "dick", "dickhead", "dildo", "dipshit", "dumbass",
    "fuck", "jizz", "knob", "minge", "nonce", "penis", "piss", "prick", "pussy", "scrotum",
    "semen", "shit", "shithead", "slut", "smegma", "spunk", "testicle", "tit", "twat", "vagina",
    "wank", "whore",
];

/// `nameFilter.js` SLURS.
pub const SLURS: [&str; 17] = [
    "chink", "coon", "dyke", "fag", "faggot", "gook", "kike", "nig", "nigga", "nigger", "paki",
    "raghead", "retard", "spic", "tard", "tranny", "wetback",
];

/// `nameFilter.js` IMPERSONATION.
pub const IMPERSONATION: [&str; 7] = [
    "admin",
    "moderator",
    "mod",
    "staf",
    "sistem",
    "ofical",
    "server",
];

/// `nameFilter.js` ANYWHERE: the words caught inside any other, slurs first.
const ANYWHERE: [&[&str]; 2] = [
    &["faggot", "nigga", "nigger"],
    &["cocksuck", "fuck", "prostitute", "strangler"],
];

/// `nameFilter.js` INNOCENT.
const INNOCENT: [&str; 20] = [
    "snigger", "niggard", "spicy", "spiced", "spices", "titter", "titters", "titer", "titers",
    "booby", "cocky", "cocked", "cocking", "dicker", "dickers", "knobby", "knobbed", "pricked",
    "pricking", "spunky",
];

/// `nameFilter.js` SPELLED_MAX.
const SPELLED_MAX: usize = 12;

/// What `normaliseName` (NFKD, lower case, LEET, a-z kept) makes of one character past ASCII, as Node's ICU makes it.
/// Each row is a run of code points from its first, one output letter each ('.' for none).
#[rustfmt::skip]
const NFKD_RUNS: &[(u32, &str)] = &[
    (0xA3, "l......a........e.....io..i..aaaaaa.ceeeeiiii.nooooo..uuuuy..aaaaaa.ceeeeiiii.nooooo..uuuuy.yaaa"),
    (0x103, "aaaccccccccdd..eeeeeeeeeegggggggghh..iiiiiiiii...jjkk.llllllll..nnnnnnn..oooooo..rrrrrrsssssssst"),
    (0x163, "ttt..uuuuuuuuuuuuwwyyyzzzzzzs"),
    (0x1A0, "oo"),
    (0x1AF, "uu"),
    (0x1CD, "aaiioouuuuuuuuuu.aaaa....ggkkoooo..j...gg..nnaa....aaaaeeeeiiiioooorrrruuuusstt..hh......aaeeooo"),
    (0x22D, "oooooyy"),
    (0x2B0, "h.jr...wy"),
    (0x2E1, "lsx"),
    (0x1D2C, "a.b.de.ghijklmn.o.prtuwa...bde...g.km.o...ptu..v......iruv"),
    (0x1D9C, "c...f"),
    (0x1DBB, "z"),
    (0x1E00, "aabbbbbbccddddddddddeeeeeeeeeeffgghhhhhhhhhhiiiikkkkkkllllllllmmmmmmnnnnnnnnoooooooopppprrrrrrrr"),
    (0x1E60, "ssssssssssttttttttuuuuuuuuuuvvvvwwwwwwwwwwxxxxyyzzzzzzhtwyas....aaaaaaaaaaaaaaaaaaaaaaaaeeeeeeee"),
    (0x1EC0, "eeeeeeeeiiiioooooooooooooooooooooooouuuuuuuuuuuuuuyyyyyyyy"),
    (0x2048, "ii"),
    (0x2070, "oi..asgtbgt..c.noi.easgtbgt..c..aeox.hklmnpst"),
    (0x2102, "cc.....fghhhh.iill.n...pqrrr......z...z.kabc.eef.mo....i...........ddeij..........e.s........ii."),
    (0x2162, "..v....x..lcdmi...v....x..lcdm"),
    (0x226E, "c"),
    (0x2460, "i.easgtbg..i.......o.c"),
    (0x2488, "i.easgtbg..i.......o"),
    (0x24B6, "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzo"),
    (0x2C7C, "jv"),
    (0x3200, "ccccccccccccccccccccccccccccccc.cccccccccccccccccccccccccccccccccccc"),
    (0x3251, "i.easgtbg..e"),
    (0x32B7, "a........i.easgtbg..i"),
    (0x3358, "oi.easgtbg..i.......oi.ea"),
    (0x3382, "a.........fg.......l.....m.....m"),
    (0x33B2, "s...v.....w...km"),
    (0x33E0, "i.easgtbg..i.......oi.easgtbg"),
    (0xA7F1, "scfq"),
    (0xFB29, "t"),
    (0xFE15, "i"),
    (0xFE35, "c"),
    (0xFE57, "i.c........t.c....s.a"),
    (0xFF01, "i..s...c..t....oi.easgtbg..c...aabcdefghijklmnopqrstuvwxyz......abcdefghijklmnopqrstuvwxyz.i"),
    (0xFFE1, "l"),
    (0x107A5, "q"),
    (0x1CCD6, "abcdefghijklmnopqrstuvwxyzoi.easgtbg"),
    (0x1D400, "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefg.ijklmnopqr"),
    (0x1D460, "stuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyza.cd..g..jk..nopq.stuvwxyzabcd.f.hij"),
    (0x1D4C0, "klmn.pqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzab.defg..jklmnopq.stuvwxy.ab"),
    (0x1D520, "cdefghijklmnopqrstuvwxyzab.defg.ijklm.o...stuvwxy.abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrst"),
    (0x1D580, "uvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijkl"),
    (0x1D5E0, "mnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcd"),
    (0x1D640, "efghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuv"),
    (0x1D6A0, "wxyz"),
    (0x1D7CE, "oi.easgtbgoi.easgtbgoi.easgtbgoi.easgtbgoi.easgtbg"),
    (0x1F100, "ooi.easgtbg"),
    (0x1F12A, "scr...abcdefghijklmnopqrstuvwxyz"),
    (0x1FBF0, "oi.easgtbg"),
];

/// The characters past ASCII that `normaliseName` reads as more than one letter.
#[rustfmt::skip]
const NFKD_MULTI: &[(u32, &str)] = &[
    (0xBC, "ia"),
    (0xBE, "ea"),
    (0x132, "ij"),
    (0x133, "ij"),
    (0x1C4, "dz"),
    (0x1C5, "dz"),
    (0x1C6, "dz"),
    (0x1C7, "lj"),
    (0x1C8, "lj"),
    (0x1C9, "lj"),
    (0x1CA, "nj"),
    (0x1CB, "nj"),
    (0x1CC, "nj"),
    (0x1F1, "dz"),
    (0x1F2, "dz"),
    (0x1F3, "dz"),
    (0x203C, "ii"),
    (0x20A8, "rs"),
    (0x2100, "ac"),
    (0x2101, "as"),
    (0x2105, "co"),
    (0x2106, "cu"),
    (0x2116, "no"),
    (0x2120, "sm"),
    (0x2121, "tel"),
    (0x2122, "tm"),
    (0x213B, "fax"),
    (0x2150, "it"),
    (0x2151, "ig"),
    (0x2152, "iio"),
    (0x2153, "ie"),
    (0x2155, "is"),
    (0x2157, "es"),
    (0x2158, "as"),
    (0x2159, "ig"),
    (0x215A, "sg"),
    (0x215B, "ib"),
    (0x215C, "eb"),
    (0x215D, "sb"),
    (0x215E, "tb"),
    (0x2161, "ii"),
    (0x2162, "iii"),
    (0x2163, "iv"),
    (0x2165, "vi"),
    (0x2166, "vii"),
    (0x2167, "viii"),
    (0x2168, "ix"),
    (0x216A, "xi"),
    (0x216B, "xii"),
    (0x2171, "ii"),
    (0x2172, "iii"),
    (0x2173, "iv"),
    (0x2175, "vi"),
    (0x2176, "vii"),
    (0x2177, "viii"),
    (0x2178, "ix"),
    (0x217A, "xi"),
    (0x217B, "xii"),
    (0x2189, "oe"),
    (0x2469, "io"),
    (0x246A, "ii"),
    (0x246C, "ie"),
    (0x246D, "ia"),
    (0x246E, "is"),
    (0x246F, "ig"),
    (0x2470, "it"),
    (0x2471, "ib"),
    (0x2472, "ig"),
    (0x2474, "ci"),
    (0x2476, "ce"),
    (0x2477, "ca"),
    (0x2478, "cs"),
    (0x2479, "cg"),
    (0x247A, "ct"),
    (0x247B, "cb"),
    (0x247C, "cg"),
    (0x247D, "cio"),
    (0x247E, "cii"),
    (0x247F, "ci"),
    (0x2480, "cie"),
    (0x2481, "cia"),
    (0x2482, "cis"),
    (0x2483, "cig"),
    (0x2484, "cit"),
    (0x2485, "cib"),
    (0x2486, "cig"),
    (0x2487, "co"),
    (0x2491, "io"),
    (0x2492, "ii"),
    (0x2494, "ie"),
    (0x2495, "ia"),
    (0x2496, "is"),
    (0x2497, "ig"),
    (0x2498, "it"),
    (0x2499, "ib"),
    (0x249A, "ig"),
    (0x249C, "ca"),
    (0x249D, "cb"),
    (0x249E, "cc"),
    (0x249F, "cd"),
    (0x24A0, "ce"),
    (0x24A1, "cf"),
    (0x24A2, "cg"),
    (0x24A3, "ch"),
    (0x24A4, "ci"),
    (0x24A5, "cj"),
    (0x24A6, "ck"),
    (0x24A7, "cl"),
    (0x24A8, "cm"),
    (0x24A9, "cn"),
    (0x24AA, "co"),
    (0x24AB, "cp"),
    (0x24AC, "cq"),
    (0x24AD, "cr"),
    (0x24AE, "cs"),
    (0x24AF, "ct"),
    (0x24B0, "cu"),
    (0x24B1, "cv"),
    (0x24B2, "cw"),
    (0x24B3, "cx"),
    (0x24B4, "cy"),
    (0x24B5, "cz"),
    (0x3250, "pte"),
    (0x325A, "eo"),
    (0x325B, "ei"),
    (0x325D, "ee"),
    (0x325E, "ea"),
    (0x325F, "es"),
    (0x32B1, "eg"),
    (0x32B2, "et"),
    (0x32B3, "eb"),
    (0x32B4, "eg"),
    (0x32B5, "ao"),
    (0x32B6, "ai"),
    (0x32B8, "ae"),
    (0x32B9, "aa"),
    (0x32BA, "as"),
    (0x32BB, "ag"),
    (0x32BC, "at"),
    (0x32BD, "ab"),
    (0x32BE, "ag"),
    (0x32BF, "so"),
    (0x32C9, "io"),
    (0x32CA, "ii"),
    (0x32CC, "hg"),
    (0x32CD, "erg"),
    (0x32CE, "ev"),
    (0x32CF, "ltd"),
    (0x3362, "io"),
    (0x3363, "ii"),
    (0x3365, "ie"),
    (0x3366, "ia"),
    (0x3367, "is"),
    (0x3368, "ig"),
    (0x3369, "it"),
    (0x336A, "ib"),
    (0x336B, "ig"),
    (0x3371, "hpa"),
    (0x3372, "da"),
    (0x3373, "au"),
    (0x3374, "bar"),
    (0x3375, "ov"),
    (0x3376, "pc"),
    (0x3377, "dm"),
    (0x3378, "dm"),
    (0x3379, "dme"),
    (0x337A, "iu"),
    (0x3380, "pa"),
    (0x3381, "na"),
    (0x3383, "ma"),
    (0x3384, "ka"),
    (0x3385, "kb"),
    (0x3386, "mb"),
    (0x3387, "gb"),
    (0x3388, "cal"),
    (0x3389, "kcal"),
    (0x338A, "pf"),
    (0x338B, "nf"),
    (0x338E, "mg"),
    (0x338F, "kg"),
    (0x3390, "hz"),
    (0x3391, "khz"),
    (0x3392, "mhz"),
    (0x3393, "ghz"),
    (0x3394, "thz"),
    (0x3396, "ml"),
    (0x3397, "dl"),
    (0x3398, "kl"),
    (0x3399, "fm"),
    (0x339A, "nm"),
    (0x339C, "mm"),
    (0x339D, "cm"),
    (0x339E, "km"),
    (0x339F, "mm"),
    (0x33A0, "cm"),
    (0x33A2, "km"),
    (0x33A3, "mme"),
    (0x33A4, "cme"),
    (0x33A5, "me"),
    (0x33A6, "kme"),
    (0x33A7, "ms"),
    (0x33A8, "ms"),
    (0x33A9, "pa"),
    (0x33AA, "kpa"),
    (0x33AB, "mpa"),
    (0x33AC, "gpa"),
    (0x33AD, "rad"),
    (0x33AE, "rads"),
    (0x33AF, "rads"),
    (0x33B0, "ps"),
    (0x33B1, "ns"),
    (0x33B3, "ms"),
    (0x33B4, "pv"),
    (0x33B5, "nv"),
    (0x33B7, "mv"),
    (0x33B8, "kv"),
    (0x33B9, "mv"),
    (0x33BA, "pw"),
    (0x33BB, "nw"),
    (0x33BD, "mw"),
    (0x33BE, "kw"),
    (0x33BF, "mw"),
    (0x33C2, "am"),
    (0x33C3, "bq"),
    (0x33C4, "cc"),
    (0x33C5, "cd"),
    (0x33C6, "ckg"),
    (0x33C7, "co"),
    (0x33C8, "db"),
    (0x33C9, "gy"),
    (0x33CA, "ha"),
    (0x33CB, "hp"),
    (0x33CC, "in"),
    (0x33CD, "kk"),
    (0x33CE, "km"),
    (0x33CF, "kt"),
    (0x33D0, "lm"),
    (0x33D1, "ln"),
    (0x33D2, "log"),
    (0x33D3, "lx"),
    (0x33D4, "mb"),
    (0x33D5, "mil"),
    (0x33D6, "mol"),
    (0x33D7, "ph"),
    (0x33D8, "pm"),
    (0x33D9, "ppm"),
    (0x33DA, "pr"),
    (0x33DB, "sr"),
    (0x33DC, "sv"),
    (0x33DD, "wb"),
    (0x33DE, "vm"),
    (0x33DF, "am"),
    (0x33E9, "io"),
    (0x33EA, "ii"),
    (0x33EC, "ie"),
    (0x33ED, "ia"),
    (0x33EE, "is"),
    (0x33EF, "ig"),
    (0x33F0, "it"),
    (0x33F1, "ib"),
    (0x33F2, "ig"),
    (0x33FD, "eo"),
    (0x33FE, "ei"),
    (0x33FF, "gal"),
    (0xFB00, "ff"),
    (0xFB01, "fi"),
    (0xFB02, "fl"),
    (0xFB03, "ffi"),
    (0xFB04, "ffl"),
    (0xFB05, "st"),
    (0xFB06, "st"),
    (0x1F110, "ca"),
    (0x1F111, "cb"),
    (0x1F112, "cc"),
    (0x1F113, "cd"),
    (0x1F114, "ce"),
    (0x1F115, "cf"),
    (0x1F116, "cg"),
    (0x1F117, "ch"),
    (0x1F118, "ci"),
    (0x1F119, "cj"),
    (0x1F11A, "ck"),
    (0x1F11B, "cl"),
    (0x1F11C, "cm"),
    (0x1F11D, "cn"),
    (0x1F11E, "co"),
    (0x1F11F, "cp"),
    (0x1F120, "cq"),
    (0x1F121, "cr"),
    (0x1F122, "cs"),
    (0x1F123, "ct"),
    (0x1F124, "cu"),
    (0x1F125, "cv"),
    (0x1F126, "cw"),
    (0x1F127, "cx"),
    (0x1F128, "cy"),
    (0x1F129, "cz"),
    (0x1F12D, "cd"),
    (0x1F12E, "wz"),
    (0x1F14A, "hv"),
    (0x1F14B, "mv"),
    (0x1F14C, "sd"),
    (0x1F14D, "ss"),
    (0x1F14E, "ppv"),
    (0x1F14F, "wc"),
    (0x1F16A, "mc"),
    (0x1F16B, "md"),
    (0x1F16C, "mr"),
    (0x1F190, "dj"),
];

/// `normaliseName` of one character: what letters it reads as.
fn normalise_char(c: char, out: &mut String) {
    if c.is_ascii() {
        let l = c.to_ascii_lowercase();
        let m = LEET.iter().find(|(k, _)| *k == l).map_or(l, |(_, v)| *v);
        if m.is_ascii_lowercase() {
            out.push(m);
        }
        return;
    }
    let cp = c as u32;
    let run = NFKD_RUNS.partition_point(|(start, _)| *start <= cp);
    if let Some((start, letters)) = run.checked_sub(1).and_then(|i| NFKD_RUNS.get(i)) {
        if let Some(b) = letters
            .as_bytes()
            .get((cp - start) as usize)
            .filter(|b| b.is_ascii_lowercase())
        {
            out.push(char::from(*b));
            return;
        }
    }
    if let Ok(i) = NFKD_MULTI.binary_search_by_key(&cp, |(k, _)| *k) {
        out.push_str(NFKD_MULTI[i].1);
    }
}

/// `nameFilter.js` normaliseName: a name as the filter reads it - accents and leet off, lower case, letters only.
pub fn normalise_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        normalise_char(c, &mut out);
    }
    out
}

/// `nameFilter.js` collapseRuns: a run of one letter read as one.
fn collapse_runs(flat: &str) -> String {
    let mut out = String::new();
    for c in flat.chars() {
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

/// `nameFilter.js` anywhereIn: an ANYWHERE word inside the letters, the INNOCENT words taken out first.
fn anywhere_in(flat: &str) -> Option<&'static str> {
    let holds = |plain: &str| {
        let stretched = collapse_runs(plain);
        ANYWHERE.iter().find_map(|words| {
            words
                .iter()
                .find(|w| plain.contains(*w) || stretched.contains(*w))
                .copied()
        })
    };
    holds(flat)?;
    let cleared = INNOCENT
        .iter()
        .fold(flat.to_string(), |s, w| s.replace(w, " "));
    holds(&cleared)
}

/// `nameFilter.js` PAD: nothing but padding (`x`, `_`, `-`, digits) around a word.
fn pad(s: &str) -> bool {
    s.bytes()
        .all(|b| matches!(b, b'x' | b'_' | b'-' | b'0'..=b'9'))
}

/// `nameFilter.js` standsAlone: the word stands in the letters with nothing but padding, `the`, or a tail around it.
fn stands_alone(flat: &str, word: &str) -> bool {
    let strip = |s: &str| -> String {
        let s = s.strip_prefix("the").unwrap_or(s);
        s.strip_suffix("the").unwrap_or(s).to_string()
    };
    let tail_ok = |s: &str| pad(s) || TAILS.iter().any(|t| s.strip_prefix(t).is_some_and(pad));
    // the letters are a-z alone, so a byte index is the JS index
    let mut from = 0;
    while let Some(i) = flat
        .get(from..)
        .and_then(|rest| rest.find(word))
        .map(|i| i + from)
    {
        let before = strip(&flat[..i]);
        let after = strip(&flat[i + word.len()..]);
        if pad(&before) && tail_ok(&after) {
            return true;
        }
        from = i + 1;
    }
    false
}

/// `nameFilter.js` checkName's verdict: whether a name is allowed.
fn check_name(name: &str) -> bool {
    let flat = normalise_name(js_trim(name));
    if flat.is_empty() || anywhere_in(&flat).is_some() {
        return false;
    }
    let stretched = collapse_runs(&flat);
    let lists: [&[&str]; 3] = [&SLURS, &CRUDE, &IMPERSONATION];
    !lists
        .iter()
        .flat_map(|l| l.iter())
        .any(|w| stands_alone(&flat, w) || stands_alone(&stretched, w))
}

/// `nameFilter.js` nameAllowed: whether the filter allows this name.
pub fn name_allowed(v: &Value) -> Value {
    Value::Bool(check_name(&js_string_or_empty(v)))
}

static WORD_CHAR: LazyLock<Regex> = LazyLock::new(|| re(r"[\p{L}\p{M}\p{N}]"));
static ALL_NUMBERS: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{N}+$"));
static ONE_LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{L}\p{M}*$"));

/// `nameFilter.js` isWordChar: a letter, mark or number, or a leet stand-in for one.
fn is_word_char(c: char) -> bool {
    is_char(&WORD_CHAR, c) || LEET.iter().any(|(k, _)| *k == c)
}

fn edge_head(c: char) -> bool {
    matches!(c, '!' | '|' | '(' | '<' | '+' | '@')
}

fn edge_tail(c: char) -> bool {
    matches!(c, '!' | '|' | '+')
}

/// `nameFilter.js` mayHold: whether the letters could hold a sentence word at all (the cheap test first).
fn may_hold(letters: &str) -> bool {
    let flat = normalise_name(letters);
    let stretched = collapse_runs(&flat);
    ANYWHERE
        .iter()
        .flat_map(|w| w.iter())
        .chain(SLURS.iter())
        .chain(CRUDE.iter())
        .any(|w| flat.contains(w) || stretched.contains(w))
}

/// `nameFilter.js` wordCaught: the listed word one word of a line reads as, or none.
fn word_caught(word: &str) -> Option<&'static str> {
    if ALL_NUMBERS.is_match(word) {
        return None;
    }
    let flat = normalise_name(word);
    if flat.is_empty() || INNOCENT.contains(&flat.as_str()) {
        return None;
    }
    if let Some(w) = anywhere_in(&flat) {
        return Some(w);
    }
    let stretched = collapse_runs(&flat);
    let lists: [&[&str]; 2] = [&SLURS, &CRUDE];
    lists
        .iter()
        .flat_map(|l| l.iter())
        .find(|w| stands_alone(&flat, w) || stands_alone(&stretched, w))
        .copied()
}

/// One caught span of a line, in code points.
struct Caught {
    from: usize,
    to: usize,
    word: &'static str,
}

/// `nameFilter.js` caughtWords: the line's code points and every span the filter catches - each word on its own, and
/// a word spelled out one letter at a time.
fn caught_words(text: &str) -> (Vec<char>, Vec<Caught>) {
    let cps: Vec<char> = text.chars().collect();
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < cps.len() {
        if !is_word_char(cps[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < cps.len() && is_word_char(cps[j]) {
            j += 1;
        }
        words.push((i, j));
        i = j;
    }
    let text_of = |from: usize, to: usize| cps[from..to].iter().collect::<String>();
    let mut out = Vec::new();
    let mut taken = vec![false; words.len()];
    for (k, &(wf, wt)) in words.iter().enumerate() {
        let (mut from, mut to) = (wf, wt);
        while from < to && edge_head(cps[from]) {
            from += 1;
        }
        while to > from && edge_tail(cps[to - 1]) {
            to -= 1;
        }
        let mut word = if from < to {
            word_caught(&text_of(from, to))
        } else {
            None
        };
        if word.is_none() && (from != wf || to != wt) {
            (from, to) = (wf, wt);
            word = word_caught(&text_of(from, to));
        }
        if let Some(word) = word {
            out.push(Caught { from, to, word });
            taken[k] = true;
        }
    }
    let letter_of = |k: usize| text_of(words[k].0, words[k].1);
    let single = |k: usize| k < words.len() && !taken[k] && ONE_LETTER.is_match(&letter_of(k));
    let mut k = 0;
    while k < words.len() {
        if !single(k) {
            k += 1;
            continue;
        }
        let mut end = k;
        while single(end) {
            end += 1;
        }
        let mut i = k;
        while i < end {
            let mut hit = 0;
            let last = end.min(i + SPELLED_MAX);
            let joined = |a: usize, b: usize| (a..b).map(letter_of).collect::<String>();
            if may_hold(&joined(i, last)) {
                for j in i + 3..=last {
                    if let Some(word) = word_caught(&joined(i, j)) {
                        out.extend((i..j).map(|x| Caught {
                            from: words[x].0,
                            to: words[x].1,
                            word,
                        }));
                        hit = j;
                        break;
                    }
                }
            }
            i = if hit != 0 { hit } else { i + 1 };
        }
        k = end;
    }
    (cps, out)
}

/// `nameFilter.js` textCaught: the first word of a line the filter catches, or null.
pub fn text_caught(v: &Value) -> Value {
    let (_, out) = caught_words(&js_string_or_empty(v));
    let first = out.iter().fold(None::<&Caught>, |a, b| match a {
        Some(a) if b.from >= a.from => Some(a),
        _ => Some(b),
    });
    first.map_or(Value::Null, |c| Value::String(c.word.into()))
}

/// `nameFilter.js` maskText: a line with every caught word's letters starred, its punctuation kept.
pub fn mask_text(v: &Value) -> Value {
    Value::String(mask_text_str(&js_string_or_empty(v)))
}

/// `nameFilter.js` maskText on a string.
pub fn mask_text_str(text: &str) -> String {
    let (mut cps, out) = caught_words(text);
    if out.is_empty() {
        return text.into();
    }
    for c in &out {
        for ch in cps.iter_mut().take(c.to).skip(c.from) {
            if is_word_char(*ch) {
                *ch = '*';
            }
        }
    }
    cps.into_iter().collect()
}
