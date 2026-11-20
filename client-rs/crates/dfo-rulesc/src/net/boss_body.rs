//! The body counted (`net/bossBody.js`): the relay's own count of each fighter's body in a boss fight and of each
//! ship's hull in a serpent's, kept beside the client's. A blow the relay judged takes a share off the count; the
//! client's word of its body claims a mend out of a budget a fighter fills with time. The page runs the same count for
//! the fights its own machine hosts, and says its body to the relay with a sayer (`BodySayer`).
//!
//! A fighter's record is the JSON the fight keeps (`p.bd` its count), moved in place as the JS moves it.

use serde_json::{json, Map, Value};

use crate::net::v::{n, num, round};
use dfo_motor::jsmath;

/// `BODY_MARGIN`: metres a pose must stand inside a blow's shape.
pub const BODY_MARGIN: f64 = 1.5;
/// `BODY_AFTER_MS`.
pub const BODY_AFTER_MS: f64 = 400.0;
/// `BODY_RISE_MS`.
pub const BODY_RISE_MS: f64 = 15_000.0;
/// `HULL_REFLOAT`.
pub const HULL_REFLOAT: f64 = 0.15;
/// `BODY_LINE_MAX`.
pub const BODY_LINE_MAX: f64 = 10.0;
/// `BODY_TELL_MS`.
pub const BODY_TELL_MS: f64 = 3000.0;
/// `BODY_TRAIL_MS`, `BODY_TRAIL_MAX`.
pub const BODY_TRAIL_MS: f64 = 2000.0;
pub const BODY_TRAIL_MAX: usize = 24;
/// `BODY_MEASURE_MAX`.
pub const BODY_MEASURE_MAX: f64 = 999_999.0;
/// `BODY_SAY_MS`, `BODY_SAY_KEEP_MS`, `BODY_SAY_WHOLE`.
pub const BODY_SAY_MS: f64 = 250.0;
pub const BODY_SAY_KEEP_MS: f64 = 3000.0;
pub const BODY_SAY_WHOLE: f64 = 1000.0;

/// A mend line: what the budget holds and fills a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub depth: f64,
    pub per_s: f64,
}

/// The relay's line (`bodyConfig`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyConfig {
    pub enforce: bool,
    pub body: Line,
    pub hull: Line,
}

/// `BODY_DEFAULT`.
pub const BODY_DEFAULT: BodyConfig = BodyConfig {
    enforce: false,
    body: Line { depth: 1.0, per_s: 0.05 },
    hull: Line { depth: 0.15, per_s: 0.012 },
};

fn line_of(v: &Value) -> Option<Line> {
    let m = v.as_object()?;
    let ok = |k: &str| m.get(k).and_then(Value::as_f64).filter(|x| x.is_finite() && *x >= 0.0 && *x <= BODY_LINE_MAX);
    Some(Line { depth: ok("depth")?, per_s: ok("perS")? })
}

/// `bodyConfig`: the line from the relay's BOSS_BODY var (JSON text or a record); the default whole for anything else.
pub fn body_config(raw: Option<&Value>) -> BodyConfig {
    let parsed;
    let c = match raw {
        None | Some(Value::Null) => return BODY_DEFAULT,
        Some(Value::String(s)) if s.is_empty() => return BODY_DEFAULT,
        Some(Value::String(s)) => match serde_json::from_str::<Value>(s) {
            Ok(v) => {
                parsed = v;
                &parsed
            }
            Err(_) => return BODY_DEFAULT,
        },
        Some(v) => v,
    };
    let Some(o) = c.as_object() else { return BODY_DEFAULT };
    let enforce = match o.get("enforce") {
        None => BODY_DEFAULT.enforce,
        Some(Value::Bool(b)) => *b,
        Some(_) => return BODY_DEFAULT,
    };
    let part = |k: &str, d: Line| match o.get(k) {
        None => Some(d),
        Some(v) => line_of(v),
    };
    match (part("body", BODY_DEFAULT.body), part("hull", BODY_DEFAULT.hull)) {
        (Some(body), Some(hull)) => BodyConfig { enforce, body, hull },
        _ => BODY_DEFAULT,
    }
}

/// `newBody`: a fighter's count, whole, its budget full.
pub fn new_body(now: f64, line: Line) -> Value {
    json!({ "v": 1, "m": num(line.depth), "mAt": num(now), "u": 0, "dn": false, "t": 0, "h": 0, "o": 0, "w": 0,
        "fs": null, "fd": null, "dd": null, "sd": false })
}

/// `p.bd ??= newBody(now, line)`; None when `p` is no record.
fn body_of(p: &mut Value, now: f64, line: Line) -> Option<&mut Map<String, Value>> {
    let m = p.as_object_mut()?;
    if m.get("bd").is_none_or(Value::is_null) {
        m.insert("bd".into(), new_body(now, line));
    }
    m.get_mut("bd")?.as_object_mut()
}

fn g(b: &Map<String, Value>, k: &str) -> f64 {
    n(b.get(k)).unwrap_or(f64::NAN)
}

fn set(b: &mut Map<String, Value>, k: &str, x: f64) {
    b.insert(k.into(), num(x));
}

fn fill(b: &mut Map<String, Value>, now: f64, line: Line) {
    if now > g(b, "mAt") {
        let m = jsmath::min(line.depth, g(b, "m") + (line.per_s * (now - g(b, "mAt"))) / 1000.0);
        set(b, "m", m);
        set(b, "mAt", now);
    } else if g(b, "m") > line.depth {
        set(b, "m", line.depth);
    }
}

fn truthy(b: &Map<String, Value>, k: &str) -> bool {
    crate::js::truthy(b.get(k))
}

/// `bodyDown`: fallen by the count.
pub fn body_down(p: &Value) -> bool {
    crate::js::truthy(p.get("bd").and_then(|b| b.get("dn")))
}

/// `bodyOut`: fallen by the count, or dead and not yet risen, while `enforce` holds.
pub fn body_out(p: &Value, enforce: bool) -> bool {
    let Some(b) = p.get("bd").filter(|b| crate::js::truthy(Some(b))) else { return false };
    enforce && (crate::js::truthy(b.get("dn")) || !crate::net::v::nullish(b.get("dd")))
}

/// `bodyTellOwed`: whether the count's fall is owed its game again (stamps `ta` when it answers true).
pub fn body_tell_owed(p: &mut Value, now: f64, enforce: bool) -> bool {
    let Some(b) = p.get_mut("bd").and_then(Value::as_object_mut) else { return false };
    let ta = n(b.get("ta")).unwrap_or(f64::NEG_INFINITY);
    if !enforce || !truthy(b, "dn") || !crate::net::v::nullish(b.get("dd")) || now - ta < BODY_TELL_MS {
        return false;
    }
    set(b, "ta", now);
    true
}

/// `bodyStruck`: a blow the relay judged landed, `share` of the whole off the count; true when it took the count to
/// nothing.
pub fn body_struck(p: &mut Value, share: f64, now: f64, line: Line) -> bool {
    if !crate::js::truthy(Some(p)) || !(share > 0.0) {
        return false;
    }
    let stood = p.get("stoodMs").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
    let dealt = p.get("dealt").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0));
    let Some(b) = body_of(p, now, line) else { return false };
    if truthy(b, "dn") || !(g(b, "v") > 0.0) {
        return false;
    }
    set(b, "t", g(b, "t") + share);
    let v = jsmath::max(0.0, g(b, "v") - share);
    set(b, "v", v);
    if v > 0.0 {
        return false;
    }
    b.insert("dn".into(), Value::Bool(true));
    set(b, "w", g(b, "w") + 1.0);
    if b.get("fs").is_none_or(Value::is_null) {
        b.insert("fs".into(), stood);
        b.insert("fd".into(), dealt);
    }
    true
}

/// The options of `bodySaid` and `bodyHealed`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SaidOpts {
    pub enforce: bool,
    pub up: f64,
    pub hull: bool,
}

/// `bodySaid`: the client's word of its body, `c` a share of the whole; true when a mend was believed.
pub fn body_said(p: &mut Value, c: Option<&Value>, now: f64, line: Line, o: SaidOpts) -> bool {
    let Some(c) = n(c).filter(|c| c.is_finite()) else { return false };
    if !crate::js::truthy(Some(p)) {
        return false;
    }
    let Some(b) = body_of(p, now, line) else { return false };
    b.insert("sd".into(), Value::Bool(true));
    fill(b, now, line);
    if truthy(b, "dn") && o.enforce && !o.hull {
        return false;
    }
    let s = jsmath::min(1.0, jsmath::max(0.0, c)) - g(b, "v");
    if !(s > 0.0) {
        set(b, "u", 0.0);
        return false;
    }
    let gv = jsmath::min(s, g(b, "m"));
    let u = s - gv;
    set(b, "m", g(b, "m") - gv);
    set(b, "h", g(b, "h") + gv);
    set(b, "v", g(b, "v") + gv);
    if u > g(b, "u") {
        set(b, "o", g(b, "o") + (u - g(b, "u")));
    }
    set(b, "u", u);
    if truthy(b, "dn") && g(b, "v") > o.up {
        b.insert("dn".into(), Value::Bool(false));
    }
    gv > 0.0
}

/// `bodyHealed`: an ally's heal the relay believed, `share` of the whole; answers the share it took.
pub fn body_healed(p: &mut Value, share: f64, now: f64, line: Line, o: SaidOpts) -> f64 {
    if !crate::js::truthy(Some(p)) || !(share > 0.0) || !share.is_finite() {
        return 0.0;
    }
    let Some(b) = body_of(p, now, line) else { return 0.0 };
    fill(b, now, line);
    if truthy(b, "dn") && o.enforce {
        return 0.0;
    }
    let k = jsmath::min(share, g(b, "u"));
    set(b, "u", g(b, "u") - k);
    set(b, "o", jsmath::max(0.0, g(b, "o") - k));
    set(b, "v", jsmath::min(1.0, g(b, "v") + k));
    let back = jsmath::min(jsmath::min(share - k, jsmath::max(0.0, line.depth - g(b, "m"))), g(b, "h"));
    set(b, "m", g(b, "m") + back);
    set(b, "h", g(b, "h") - back);
    set(b, "v", jsmath::min(1.0, g(b, "v") + (share - k - back)));
    if truthy(b, "dn") && g(b, "v") > o.up {
        b.insert("dn".into(), Value::Bool(false));
    }
    share
}

/// `bodyLife`: a new life in the fight: whole, its budget full, standing, its measure kept.
pub fn body_life(p: &mut Value, now: f64, line: Line) {
    if let Some(b) = body_of(p, now, line) {
        set(b, "v", 1.0);
        set(b, "m", line.depth);
        set(b, "mAt", now);
        set(b, "u", 0.0);
        b.insert("dn".into(), Value::Bool(false));
        b.insert("dd".into(), Value::Null);
    }
}

/// One body of a census: a fighter's id and whether the fight sees it dead.
#[derive(Debug, Clone, PartialEq)]
pub struct CensusBody {
    pub sub: String,
    pub dead: bool,
}

/// `bodyCensus`: each body's death noted on its count, a body alive again a new life (after BODY_RISE_MS once
/// `enforce` holds), a body the count has fallen dead while `enforce` holds. `lives` answers whether a body may rise.
pub fn body_census(
    f: &mut Value,
    bodies: &[CensusBody],
    now: f64,
    line: Line,
    enforce: bool,
    lives: &dyn Fn(&str) -> bool,
) -> Vec<CensusBody> {
    bodies
        .iter()
        .map(|x| {
            let Some(p) = f.get_mut("players").and_then(|ps| ps.get_mut(&x.sub)).filter(|p| crate::js::truthy(Some(p)))
            else {
                return x.clone();
            };
            let Some(b) = body_of(p, now, line) else { return x.clone() };
            let dead = || CensusBody { sub: x.sub.clone(), dead: true };
            if x.dead {
                if crate::net::v::nullish(b.get("dd")) {
                    set(b, "dd", now);
                }
                return x.clone();
            }
            if !crate::net::v::nullish(b.get("dd")) {
                if !lives(&x.sub) {
                    return if enforce { dead() } else { x.clone() };
                }
                if enforce && now - g(b, "dd") < BODY_RISE_MS {
                    return dead();
                }
                body_life(p, now, line);
            }
            let dn = p.get("bd").is_some_and(|b| crate::js::truthy(b.get("dn")));
            if enforce && dn {
                dead()
            } else {
                x.clone()
            }
        })
        .collect()
}

/// `bodyMeasure`: a fighter's measure as its receipt carries it, or None for a count never seen or never said.
/// `kept` is the fight's earning law, asked of a copy of the fighter as it stood at its first fall.
pub fn body_measure(p: &Value, kept: &dyn Fn(&Value) -> bool) -> Option<[f64; 6]> {
    let b = p.get("bd")?;
    if !crate::js::truthy(b.get("sd")) {
        return None;
    }
    let k = if crate::net::v::nullish(b.get("fs")) {
        1.0
    } else {
        let mut q = p.as_object().cloned().unwrap_or_default();
        q.insert("stoodMs".into(), b.get("fs").cloned().unwrap_or(Value::Null));
        q.insert("dealt".into(), b.get("fd").cloned().unwrap_or(Value::Null));
        if kept(&Value::Object(q)) {
            1.0
        } else {
            0.0
        }
    };
    let gb = |key: &str| n(b.get(key)).unwrap_or(f64::NAN);
    let th = |x: f64| jsmath::max(0.0, jsmath::min(BODY_MEASURE_MAX, round(x * 1000.0)));
    let stood = match p.get("stoodMs") {
        None | Some(Value::Null) => 0.0,
        Some(v) => crate::js::to_number(Some(v)),
    };
    Some([
        th(gb("t")),
        th(gb("h")),
        th(gb("o")),
        jsmath::min(BODY_MEASURE_MAX, gb("w")),
        k,
        jsmath::min(BODY_MEASURE_MAX, round(stood / 1000.0)),
    ])
}

/// `bodyMeasureValid`: six whole numbers, each 0..BODY_MEASURE_MAX, the fifth 0 or 1.
pub fn body_measure_valid(m: Option<&Value>) -> bool {
    crate::net::v::arr(m).is_some_and(|a| {
        a.len() == 6
            && a.iter().all(|x| crate::net::v::whole(Some(x), 0.0, BODY_MEASURE_MAX))
            && n(a.get(4)).is_some_and(|x| x <= 1.0)
    })
}

/// `deepIn`: (x, z) inside `test` with every point `m` round it, eight ways, inside too.
pub fn deep_in(test: &dyn Fn(f64, f64) -> bool, x: f64, z: f64, m: f64) -> bool {
    if !x.is_finite() || !z.is_finite() || !test(x, z) {
        return false;
    }
    (0..8).all(|k| {
        let a = (f64::from(k) * std::f64::consts::PI) / 4.0;
        test(x + jsmath::sin(a) * m, z + jsmath::cos(a) * m)
    })
}

/// `bodySayer`: sends the body's share as the word's thousandths when the rule says so.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodySayer {
    last_v: f64,
    last_at: f64,
}

impl Default for BodySayer {
    fn default() -> Self {
        BodySayer { last_v: -1.0, last_at: f64::NEG_INFINITY }
    }
}

impl BodySayer {
    /// `say(share, t)`: true when it sent (`send` answers whether the word went).
    pub fn say(&mut self, share: f64, t: f64, send: &mut dyn FnMut(f64) -> bool) -> bool {
        if !share.is_finite() || !t.is_finite() || t - self.last_at < BODY_SAY_MS {
            return false;
        }
        let v = jsmath::max(0.0, jsmath::min(BODY_SAY_WHOLE, round(share * BODY_SAY_WHOLE)));
        if v == self.last_v && t - self.last_at < BODY_SAY_KEEP_MS {
            return false;
        }
        if !send(v) {
            return false;
        }
        self.last_v = v;
        self.last_at = t;
        true
    }
}
