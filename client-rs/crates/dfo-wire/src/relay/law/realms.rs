//! The realms family of the wire's laws: the Delve's, the Sky-Ketch's, the Elite Breach's and the Super Dungeon's
//! words both ways (`src/net/wire.js`), with the helpers they lean on from `bossBlowLaw.js`,
//! `eliteGates/egShape.js` and `superDungeon/sdMarks.js`.

use crate::relay::limits as L;
use crate::relay::{finite, integer, js_len, safe_int};
use serde_json::{json, Map, Value};

type V<'a> = Option<&'a Value>;
type Obj = Map<String, Value>;
/// A field's own test.
type Check<'a> = dyn Fn(V) -> bool + 'a;

// ── JS semantics on JSON values ─────────────────────────────────────────────────────────────────────────────────

/// `m.k`: a field of an object (an array, a string or a number has none of the wire's fields).
fn get<'a>(m: &'a Value, k: &str) -> V<'a> {
    m.as_object().and_then(|o| o.get(k))
}
fn gv<'a>(m: V<'a>, k: &str) -> V<'a> {
    m.and_then(|m| get(m, k))
}
fn at(v: V, i: usize) -> V {
    v.and_then(Value::as_array).and_then(|a| a.get(i))
}
fn arr(v: V<'_>) -> Option<&Vec<Value>> {
    v.and_then(Value::as_array)
}
fn text(v: V<'_>) -> Option<&str> {
    v.and_then(Value::as_str)
}
/// `v == null`.
fn nullish(v: V) -> bool {
    matches!(v, None | Some(Value::Null))
}
fn truthy(v: V) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}
/// `v && typeof v === 'object'` (an array passes).
fn obj_like(v: V) -> bool {
    matches!(v, Some(Value::Object(_) | Value::Array(_)))
}
/// `v === x` for a number.
fn is_n(v: V, x: f64) -> bool {
    v.and_then(Value::as_f64) == Some(x)
}
fn is_s(v: V, s: &str) -> bool {
    text(v) == Some(s)
}
/// `list.includes(v)` for a list of strings.
fn one_of(v: V, list: &[&str]) -> bool {
    text(v).is_some_and(|s| list.contains(&s))
}
/// wire.js `intIn` (Number.isInteger within the bounds).
fn int_in(v: V, lo: f64, hi: f64) -> bool {
    integer(v).is_some_and(|x| x >= lo && x <= hi)
}
fn num_in(v: V, lo: f64, hi: f64) -> bool {
    finite(v).is_some_and(|x| x >= lo && x <= hi)
}
fn abs_le(v: V, b: f64) -> bool {
    finite(v).is_some_and(|x| x.abs() <= b)
}
/// The number a validated field holds (NaN where none, so every comparison with it is false, as in JS).
fn n(v: V) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn flag(v: V) -> bool {
    is_n(v, 0.0) || is_n(v, 1.0)
}
fn cp(v: V) -> Value {
    v.cloned().unwrap_or(Value::Null)
}
fn every(v: V, f: impl Fn(&Value) -> bool) -> bool {
    arr(v).is_some_and(|a| a.iter().all(f))
}
fn len_le(v: V, max: usize) -> bool {
    arr(v).is_some_and(|a| a.len() <= max)
}
fn len_is(v: V, l: usize) -> bool {
    arr(v).is_some_and(|a| a.len() == l)
}
fn unique<T: PartialEq>(xs: &[T]) -> bool {
    xs.iter().enumerate().all(|(i, x)| !xs[..i].contains(x))
}
/// `{ k, f: m.f, ... }`, each field copied as it came.
fn with(k: &str, m: &Value, keys: &[&str]) -> Obj {
    let mut o = Obj::new();
    o.insert("k".into(), json!(k));
    for f in keys {
        o.insert((*f).into(), cp(get(m, f)));
    }
    o
}
fn put(o: &mut Obj, k: &str, v: Value) {
    o.insert(k.into(), v);
}
fn merge(mut o: Obj, more: Obj) -> Obj {
    o.extend(more);
    o
}
/// The object with its keys in `keys`' order (as the JS's literal writes them; JSON text keeps that order).
fn order(mut o: Obj, keys: &[&str]) -> Obj {
    let mut out = Obj::new();
    for k in keys {
        if let Some(v) = o.shift_remove(*k) {
            out.insert((*k).to_string(), v);
        }
    }
    out.extend(o);
    out
}
fn sanitize(v: &Value) -> Value {
    super::core::sanitize_name(v)
}
/// `String(v)`, as a regex's `.test` reads a value that is not a string.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(x) => x.to_string(),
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
/// `Object.entries` order: the array-index keys first, ascending, then the rest as they came.
fn js_entries(o: &Obj) -> Vec<(&String, &Value)> {
    let idx = |k: &str| {
        (k == "0"
            || (!k.starts_with('0') && !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit())))
        .then(|| k.parse::<u64>().ok())
        .flatten()
        .filter(|&x| x < 4_294_967_295)
    };
    let mut ix: Vec<_> = o
        .iter()
        .filter_map(|(k, v)| idx(k).map(|i| (i, k, v)))
        .collect();
    ix.sort_by_key(|t| t.0);
    let mut out: Vec<_> = ix.into_iter().map(|(_, k, v)| (k, v)).collect();
    out.extend(o.iter().filter(|(k, _)| idx(k).is_none()));
    out
}

// ── the regexes, by hand ────────────────────────────────────────────────────────────────────────────────────────

fn b64u(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-'
}
fn run(s: &str, min: usize, max: usize, f: impl Fn(u8) -> bool) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(f)
}
/// `ID_RE`: `/^[A-Za-z0-9_-]{4,40}$/`.
fn id_ok(v: V) -> bool {
    text(v).is_some_and(|s| run(s, 4, 40, b64u))
}
/// `/^[a-z]{lo,hi}$/` (and with `:` when `colon`).
fn lower(s: &str, lo: usize, hi: usize, colon: bool) -> bool {
    run(s, lo, hi, |c| {
        c.is_ascii_lowercase() || (colon && c == b':')
    })
}
fn hex16(s: &str) -> bool {
    run(s, 16, 16, |c| {
        c.is_ascii_digit() || (b'a'..=b'f').contains(&c)
    })
}
/// `/^<p>\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]{last,}$/`: a signed token's shape.
fn token(s: &str, p: &str, last: usize) -> bool {
    let Some(rest) = s.strip_prefix(p).and_then(|r| r.strip_prefix('.')) else {
        return false;
    };
    let Some((a, b)) = rest.split_once('.') else {
        return false;
    };
    !a.is_empty() && a.bytes().all(b64u) && b.len() >= last && b.bytes().all(b64u)
}
/// A receipt on the wire: a string within `max` of the `p` token's shape.
fn receipt(v: V, p: &str, max: usize) -> bool {
    text(v).is_some_and(|s| js_len(s) <= max && token(s, p, 0))
}

// ── bossBlowLaw.js: a blow's terms ──────────────────────────────────────────────────────────────────────────────

/// bossBlowLaw.js `readBossSpell`.
fn read_boss_spell(sp: V) -> Option<Value> {
    (len_is(sp, 2) && int_in(at(sp, 0), 0.0, 1023.0) && int_in(at(sp, 1), 0.0, 4_294_967_295.0))
        .then(|| cp(sp))
}

/// bossBlowLaw.js `readBossItem`.
fn read_boss_item(it: V) -> Option<Obj> {
    if !obj_like(it)
        || !int_in(gv(it, "s"), 0.0, 4095.0)
        || nullish(gv(it, "u")) == nullish(gv(it, "p"))
    {
        return None;
    }
    let mut o = Obj::new();
    if !nullish(gv(it, "u")) {
        if !text(gv(it, "u")).is_some_and(hex16) {
            return None;
        }
        put(&mut o, "u", cp(gv(it, "u")));
    } else {
        if !int_in(gv(it, "p"), 0.0, 65534.0) {
            return None;
        }
        put(&mut o, "p", cp(gv(it, "p")));
    }
    put(&mut o, "s", cp(gv(it, "s")));
    Some(o)
}

/// bossBlowLaw.js `readBossHand`: `Ok(None)` names no hand, `Err` a malformed one.
fn read_boss_hand(m: &Value) -> Result<Option<Obj>, ()> {
    let (hw, hu, hb) = (get(m, "hw"), get(m, "hu"), get(m, "hb"));
    if nullish(hw) && nullish(hu) && nullish(hb) {
        return Ok(None);
    }
    if !nullish(hb) {
        return if is_n(hb, 1.0) && nullish(hw) && nullish(hu) {
            Ok(Some(Obj::from_iter([("hb".to_string(), json!(1))])))
        } else {
            Err(())
        };
    }
    if !len_is(hw, 2) || !int_in(at(hw, 0), 0.0, 1000.0) || !int_in(at(hw, 1), 0.0, 15.0) {
        return Err(());
    }
    let mut o = Obj::new();
    put(&mut o, "hw", cp(hw));
    if !nullish(hu) {
        if !text(hu).is_some_and(hex16) {
            return Err(());
        }
        put(&mut o, "hu", cp(hu));
    }
    Ok(Some(o))
}

/// bossBlowLaw.js `readBossGuns`.
fn read_boss_guns(m: &Value) -> Option<Obj> {
    let (gn, gp) = (get(m, "gn"), get(m, "gp"));
    if !arr(gn).is_some_and(|a| (1..=8).contains(&a.len())) || !len_is(gp, 4) {
        return None;
    }
    let volley = |g: &Value| {
        let g = Some(g);
        len_is(g, 5)
            && int_in(at(g, 0), 0.0, 9_007_199_254_740_991.0)
            && int_in(at(g, 1), 0.0, 3.0)
            && int_in(at(g, 2), 0.0, 7.0)
            && int_in(at(g, 3), 0.0, 4_294_967_295.0)
            && int_in(at(g, 4), 1.0, 64.0)
    };
    if !every(gn, volley) || !every(gp, |x| abs_le(Some(x), 100.0)) {
        return None;
    }
    let mut o = Obj::new();
    put(&mut o, "gn", cp(gn));
    put(&mut o, "gp", cp(gp));
    Some(o)
}

/// bossBlowLaw.js `readTerms`.
fn read_terms(m: &Value, r: f64) -> Option<Obj> {
    let nn = |k: &str| !nullish(get(m, k));
    let swing = nn("sw") || nn("oh") || nn("tc") || nn("tu");
    let spell = ["sp", "it", "rd"].iter().filter(|k| nn(k)).count();
    let gun = nn("gn") || nn("gp");
    if r == 3.0 {
        return if swing || spell > 0 {
            None
        } else {
            read_boss_guns(m)
        };
    }
    if gun {
        return None;
    }
    let mut o = Obj::new();
    if r == 2.0 {
        if swing || spell > 1 {
            return None;
        }
        if spell == 0 {
            return Some(o);
        }
        if nn("rd") {
            return is_n(get(m, "rd"), 1.0).then(|| {
                put(&mut o, "rd", json!(1));
                o
            });
        }
        if nn("it") {
            let it = read_boss_item(get(m, "it"))?;
            put(&mut o, "it", Value::Object(it));
            return Some(o);
        }
        put(&mut o, "sp", read_boss_spell(get(m, "sp"))?);
        return Some(o);
    }
    if spell > 0 {
        return None;
    }
    if !swing {
        return Some(o);
    }
    // a shaft names its bow's technique and press alone: no way, no hand
    if r != 0.0 && !(r == 1.0 && !nn("sw") && !nn("oh")) {
        return None;
    }
    if nn("sw") && !int_in(get(m, "sw"), 0.0, 5.0) {
        return None;
    }
    if nn("oh") && !is_n(get(m, "oh"), 1.0) {
        return None;
    }
    if nn("tc") && !text(get(m, "tc")).is_some_and(|s| (1..=32).contains(&js_len(s))) {
        return None;
    }
    if nn("tu") && !(nn("tc") && int_in(get(m, "tu"), 1.0, 65535.0)) {
        return None;
    }
    for f in ["sw", "oh", "tc", "tu"] {
        if f == "oh" {
            if is_n(get(m, "oh"), 1.0) {
                put(&mut o, "oh", json!(1));
            }
        } else if nn(f) {
            put(&mut o, f, cp(get(m, f)));
        }
    }
    Some(o)
}

/// bossBlowLaw.js `readBossTerms`: the terms a blow of kind `r` names, or None for a malformed one.
fn read_boss_terms(m: &Value, r: f64) -> Option<Obj> {
    if !obj_like(Some(m)) {
        return None;
    }
    let hand = read_boss_hand(m).ok()?;
    if hand.is_some() && r != 0.0 {
        return None;
    }
    let terms = read_terms(m, r)?;
    Some(match hand {
        Some(h) => merge(terms, h),
        None => terms,
    })
}

// ── shared bounds ───────────────────────────────────────────────────────────────────────────────────────────────

fn gate_ms(v: V) -> bool {
    safe_int(v).is_some_and(|x| x > 0)
}
fn gate_hp(v: V) -> bool {
    safe_int(v).is_some_and(|x| (0..=L::GATE_HP_MAX).contains(&x))
}
fn ms_or_none(v: V) -> bool {
    is_n(v, 0.0) || gate_ms(v)
}
fn world_pixel_ok(v: V) -> bool {
    integer(v).is_some_and(|x| x.abs() < L::WORLD_PIXEL_BOUND as f64)
}
/// wire.js `siteEventPixelOk`: a lane that stands, and its pixel (the Bay's map on lane 0, a world pixel off it past).
fn site_event_pixel_ok(lane: f64, px: V, py: V) -> bool {
    if !(0.0..=8.0).contains(&lane) || lane.fract() != 0.0 {
        return false;
    }
    let bay = int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0);
    if lane == 0.0 {
        bay
    } else {
        !bay && world_pixel_ok(px) && world_pixel_ok(py)
    }
}
const ELEMENTS: &[&str] = &["fire", "frost", "shock", "poison", "magic"];

// ── DELVE ───────────────────────────────────────────────────────────────────────────────────────────────────────

const DELVE_AT_MAX: f64 = 100_000.0;
fn at_ok(v: V) -> bool {
    abs_le(v, DELVE_AT_MAX)
}
fn hash_ok(v: V) -> bool {
    int_in(v, 0.0, 4_294_967_295.0)
}
fn site_i_ok(v: V) -> bool {
    int_in(v, 0.0, L::DELVE_SITE_I_MAX as f64)
}
const PIECE_MAX: f64 = (L::DELVE_PIECES_MAX - 1) as f64;

/// wire.js `delveSiteWire`.
fn delve_site_ok(q: &Value) -> bool {
    let q = Some(q);
    len_is(q, 9)
        && site_i_ok(at(q, 0))
        && int_in(at(q, 1), 1.0, L::DELVE_KINDS_WIRE as f64)
        && [2, 3, 4, 6, 7, 8].iter().all(|&k| at_ok(at(q, k)))
        && at(q, 5)
            .and_then(Value::as_f64)
            .is_some_and(|r| r > 0.0 && r <= L::DELVE_R_MAX as f64)
}

/// `validDelveIn` (net/wire.js): a client's `dv` word, projected.
pub fn valid_delve_in(m: &Value) -> Value {
    let g = |k: &str| get(m, k);
    if !obj_like(Some(m)) || !hash_ok(g("h")) {
        return Value::Null;
    }
    if is_s(g("k"), "pl") {
        let Some(s) =
            arr(g("s")).filter(|s| (1..=L::DELVE_SITES_WIRE_MAX as usize).contains(&s.len()))
        else {
            return Value::Null;
        };
        if !flag(g("e")) || !s.iter().all(delve_site_ok) {
            return Value::Null;
        }
        let ids: Vec<f64> = s.iter().map(|q| n(at(Some(q), 0))).collect();
        return if unique(&ids) {
            Value::Object(with("pl", m, &["h", "e", "s"]))
        } else {
            Value::Null
        };
    }
    if !site_i_ok(g("i")) {
        return Value::Null;
    }
    let (waves, wave) = (L::DELVE_WAVES_WIRE as f64, L::DELVE_WAVE_WIRE_MAX as f64);
    match text(g("k")) {
        Some("w") => {
            let ok = int_in(g("lv"), 1.0, L::DELVE_LEVEL_MAX as f64)
                && flag(g("o"))
                && int_in(g("kw"), 0.0, waves)
                && int_in(g("kn"), 0.0, wave)
                && int_in(g("wc"), 0.0, waves)
                && flag(g("cf"))
                && int_in(g("st"), -1.0, PIECE_MAX)
                && int_in(g("hb"), 0.0, L::DELVE_BLOWS_WIRE_MAX as f64)
                && flag(g("iw"));
            if !ok {
                return Value::Null;
            }
            let keys = [
                "h", "i", "lv", "o", "kw", "kn", "wc", "cf", "st", "hb", "iw",
            ];
            Value::Object(with("w", m, &keys))
        }
        Some("a") => {
            if int_in(g("a"), 0.0, 3.0) && int_in(g("j"), -1.0, PIECE_MAX) {
                Value::Object(with("a", m, &["h", "i", "a", "j"]))
            } else {
                Value::Null
            }
        }
        Some("x") => {
            let ok = int_in(g("j"), 0.0, PIECE_MAX)
                && g("d")
                    .and_then(Value::as_f64)
                    .is_some_and(|d| (0.0..=L::DELVE_HIT_MAX as f64).contains(&d))
                && int_in(g("r"), 0.0, 2.0)
                && int_in(g("q"), 0.0, 2_147_483_647.0);
            if !ok {
                return Value::Null;
            }
            // a miss and the blow's terms go out where the game server rolls it
            match read_boss_terms(m, n(g("r"))) {
                Some(t) => Value::Object(merge(with("x", m, &["h", "i", "j", "d", "r", "q"]), t)),
                None => Value::Null,
            }
        }
        Some("v") => Value::Object(with("v", m, &["h", "i"])),
        _ => Value::Null,
    }
}

/// wire.js `delveEventWire`: an event the room says moved a site, or None.
fn delve_event(e: &Value) -> Option<Value> {
    let mut o = Obj::new();
    put(&mut o, "k", cp(get(e, "k")));
    for f in ["w", "wz", "n", "h", "j", "p", "next", "wl", "rest"] {
        if let Some(v) = get(e, f) {
            if !safe_int(Some(v)).is_some_and(|x| x.abs() as f64 <= DELVE_AT_MAX) {
                return None;
            }
            put(&mut o, f, v.clone());
        }
    }
    if let Some(v) = get(e, "order") {
        if !(len_le(Some(v), L::DELVE_PIECES_MAX as usize)
            && every(Some(v), |x| int_in(Some(x), 0.0, PIECE_MAX)))
        {
            return None;
        }
        put(&mut o, "order", v.clone());
    }
    if let Some(v) = get(e, "traits") {
        if !int_in(Some(v), 0.0, 4.0) {
            return None;
        }
        put(&mut o, "traits", v.clone());
    }
    for f in ["outlasted", "springs", "dark"] {
        if let Some(v) = get(e, f) {
            if !v.is_boolean() {
                return None;
            }
            put(&mut o, f, v.clone());
        }
    }
    Some(Value::Object(o))
}

/// A weight on the wire: `[where, plate, x, z]`.
fn weight_ok(t: &Value) -> bool {
    let t = Some(t);
    len_is(t, 4)
        && int_in(at(t, 0), 0.0, 3.0)
        && int_in(at(t, 1), -1.0, 2.0)
        && at_ok(at(t, 2))
        && at_ok(at(t, 3))
}

/// `validDelveOut` (net/wire.js): the room's `dv` word, projected for the client.
pub fn valid_delve_out(m: &Value) -> Value {
    let g = |k: &str| get(m, k);
    if !obj_like(Some(m)) || !is_s(g("t"), "dv") {
        return Value::Null;
    }
    match text(g("k")) {
        Some("pl?") => return json!({ "k": "pl?" }),
        Some("no") => {
            if !int_in(g("m"), 0.0, 3.0) || !(g("i").is_none() || site_i_ok(g("i"))) {
                return Value::Null;
            }
            let keys: &[&str] = if g("i").is_none() {
                &["m"]
            } else {
                &["m", "i"]
            };
            return Value::Object(with("no", m, keys));
        }
        _ => {}
    }
    if !site_i_ok(g("i")) || !hash_ok(g("ph")) {
        return Value::Null;
    }
    match text(g("k")) {
        Some("v") => {
            if !flag(g("ok")) {
                return Value::Null;
            }
            let mut o = with("v", m, &["ph", "i", "ok"]);
            if text(g("r")).is_some_and(|r| js_len(r) <= 640) {
                put(&mut o, "r", cp(g("r")));
            }
            return Value::Object(o);
        }
        Some("ev") => {
            let ok = len_le(g("ev"), 16)
                && every(g("ev"), |e| {
                    obj_like(Some(e)) && text(get(e, "k")).is_some_and(|k| js_len(k) <= 12)
                });
            if !ok {
                return Value::Null;
            }
            let ev: Vec<Value> = arr(g("ev"))
                .into_iter()
                .flatten()
                .filter_map(delve_event)
                .collect();
            let mut o = with("ev", m, &["ph", "i"]);
            put(&mut o, "ev", Value::Array(ev));
            return Value::Object(o);
        }
        Some("dl") => {}
        _ => return Value::Null,
    }
    let (waves, wave, pieces) = (
        L::DELVE_WAVES_WIRE as f64,
        L::DELVE_WAVE_WIRE_MAX as f64,
        L::DELVE_PIECES_MAX as f64,
    );
    let ok = int_in(g("kd"), 1.0, L::DELVE_KINDS_WIRE as f64)
        && int_in(g("p"), 0.0, L::DELVE_PHASE_WIRE_MAX as f64)
        && int_in(g("w"), 0.0, waves)
        && int_in(g("wz"), 0.0, wave)
        && int_in(g("kn"), 0.0, wave)
        && safe_int(g("wl")).is_some_and(|x| x >= -1)
        && int_in(g("nd"), 0.0, 16.0)
        && flag(g("fo"))
        && int_in(g("nx"), 0.0, pieces);
    let me = g("me");
    let me_ok = obj_like(me)
        && flag(gv(me, "fm"))
        && int_in(gv(me, "hd"), -2.0, 2.0)
        && flag(gv(me, "ea"))
        && flag(gv(me, "pa"))
        && safe_int(g("rs")).is_some_and(|x| x >= 0);
    if !ok || !me_ok {
        return Value::Null;
    }
    let mut o = with(
        "dl",
        m,
        &[
            "ph", "i", "kd", "p", "w", "wz", "kn", "wl", "nd", "fo", "nx", "rs",
        ],
    );
    let me_out: Obj = ["fm", "hd", "ea", "pa"]
        .iter()
        .map(|f| ((*f).to_string(), cp(gv(me, f))))
        .collect();
    put(&mut o, "me", Value::Object(me_out));
    let hit = L::DELVE_HIT_MAX as f64;
    let checks: [(&str, &Check<'_>); 11] = [
        ("n", &|v| int_in(v, 0.0, pieces)),
        ("h", &|v| {
            len_le(v, L::DELVE_PIECES_MAX as usize) && every(v, |x| int_in(Some(x), 0.0, hit))
        }),
        ("hx", &|v| int_in(v, 0.0, hit)),
        ("lt", &|v| int_in(v, 0.0, 100.0)),
        ("lb", &|v| int_in(v, 0.0, 15.0)),
        ("fl", &|v| int_in(v, 0.0, 2.0)),
        ("fx", &|v| {
            arr(v)
                .is_some_and(|a| a.is_empty() || (a.len() == 3 && a.iter().all(|x| at_ok(Some(x)))))
        }),
        ("wt", &|v| len_le(v, 3) && every(v, weight_ok)),
        ("hd", &|v| safe_int(v).is_some_and(|x| x >= -1)),
        ("or", &|v| {
            len_le(v, L::DELVE_PIECES_MAX as usize) && every(v, |x| int_in(Some(x), 0.0, PIECE_MAX))
        }),
        ("bb", &|v| is_n(v, 1.0)),
    ];
    for (f, ok) in checks {
        if let Some(v) = g(f) {
            if !ok(Some(v)) {
                return Value::Null;
            }
            put(&mut o, f, v.clone());
        }
    }
    Value::Object(o)
}

// ── SUPER DUNGEON ───────────────────────────────────────────────────────────────────────────────────────────────

const SD_KINDS: &[&str] = &[
    "found", "pz", "in", "hit", "ehit", "xhit", "spent", "vt", "rz",
];
const SD_OUT_KINDS: &[&str] = &[
    "ev", "pz", "st", "mv", "atk", "hp", "ph", "ec", "cx", "cxh", "cxb", "stun", "fell", "lost",
    "no", "rcpt", "bd", "ln",
];
const SD_PHASES: &[&str] = &["risen", "found", "fell", "gone"];
const SD_NO_WORDS: &[&str] = &[
    "the Hour has closed",
    "the fight is over",
    "the arena is full",
    "an older Hour",
];
const SD_FIGHTERS_MAX: f64 = 256.0;
/// superDungeon/sdMarks.js: the Endings' ids and the omens'.
const SD_ENDINGS: &[&str] = &[
    "daggerfall",
    "sentinel",
    "wayrest",
    "orsinium",
    "underking",
    "blades",
];
const SD_OMENS: &[&str] = &[
    "brazen",
    "quickened",
    "short",
    "hardened",
    "burning",
    "fraying",
    "restless",
    "unending",
    "twin",
];
const SPAN: f64 = L::SD_LANE_SPAN as f64;
const SLOT_MAX: f64 = L::SD_SLOT_MAX as f64;

fn sd_lane(s: f64) -> f64 {
    (s / SPAN).floor()
}
/// wire.js `sdSlotOk`.
fn sd_slot_ok(s: V) -> bool {
    int_in(s, 1.0, SLOT_MAX) && n(s) % SPAN != 0.0 && (0.0..=8.0).contains(&sd_lane(n(s)))
}

/// sdMarks.js `validSdMarks`: one known Ending, then two distinct known omens.
fn valid_sd_marks(mk: V) -> bool {
    len_is(mk, 3)
        && one_of(at(mk, 0), SD_ENDINGS)
        && one_of(at(mk, 1), SD_OMENS)
        && one_of(at(mk, 2), SD_OMENS)
        && at(mk, 1) != at(mk, 2)
}

/// wire.js `validSdRecord`: a Hollow's record, projected (names sanitized), or None.
fn valid_sd_record(r: &Value) -> Option<Obj> {
    let g = |k: &str| get(r, k);
    let sd_ms = |v: V| safe_int(v).is_some_and(|x| x >= 0);
    let s = safe_int(g("s")).filter(|&s| (0..=L::SD_SLOT_MAX).contains(&s))? as f64;
    if !one_of(g("ph"), SD_PHASES) {
        return None;
    }
    let lane = sd_lane(s);
    let regions = L::CHAT_BAY_REGIONS as f64;
    let region_ok = safe_int(g("r")).is_some_and(|r| {
        let r = r as f64;
        r == -1.0
            || if lane == 0.0 {
                r >= 0.0 && r < regions
            } else {
                r == regions - 1.0 + lane
            }
    });
    if !(0.0..=8.0).contains(&lane)
        || !region_ok
        || !sd_ms(g("at"))
        || !sd_ms(g("until"))
        || !sd_ms(g("next"))
    {
        return None;
    }
    let mut o = Obj::new();
    for f in ["s", "ph", "r", "at", "until", "next"] {
        put(&mut o, f, cp(g(f)));
    }
    if s % SPAN == 0.0 && !is_s(g("ph"), "gone") {
        return None;
    }
    for f in ["foundAt", "inAt", "fellAt"] {
        if !nullish(g(f)) {
            if !sd_ms(g(f)) {
                return None;
            }
            put(&mut o, f, cp(g(f)));
        }
    }
    for f in ["fb", "top"] {
        if let Some(v) = g(f).filter(|v| !v.is_null()) {
            put(&mut o, f, sanitize(v));
        }
    }
    if !nullish(g("n")) {
        if !int_in(g("n"), 0.0, SD_FIGHTERS_MAX) {
            return None;
        }
        put(&mut o, "n", cp(g("n")));
    }
    let found = o.contains_key("foundAt");
    if (is_s(g("ph"), "found") || is_s(g("ph"), "fell")) && !found {
        return None;
    }
    if o.contains_key("inAt") && !found {
        return None;
    }
    if is_s(g("ph"), "fell") && !o.contains_key("fellAt") {
        return None;
    }
    let keys = [
        "s", "ph", "r", "at", "until", "next", "foundAt", "fb", "inAt", "fellAt", "top", "n",
    ];
    Some(order(o, &keys))
}

/// `validSdIn` (net/wire.js): a client's sd word, projected.
pub fn valid_sd_in(m: &Value) -> Value {
    let g = |k: &str| get(m, k);
    if !obj_like(Some(m)) || !one_of(g("k"), SD_KINDS) {
        return Value::Null;
    }
    let k = text(g("k")).unwrap_or_default();
    let ok = match k {
        "pz" => Some((
            int_in(g("i"), 0.0, (L::SD_PZ_STONES - 1) as f64)
                && (is_n(g("a"), 1.0) || is_n(g("a"), -1.0))
                && int_in(g("q"), 0.0, L::SD_PZ_Q_MAX as f64),
            vec!["i", "a", "q"],
        )),
        "found" => Some((
            sd_slot_ok(g("s")) && site_event_pixel_ok(sd_lane(n(g("s"))), g("px"), g("py")),
            vec!["s", "px", "py"],
        )),
        "spent" => Some((int_in(g("s"), 1.0, SLOT_MAX), vec!["s"])),
        "vt" => Some((int_in(g("v"), 0.0, L::BODY_WORD_MAX as f64), vec!["v"])),
        "rz" => Some((id_ok(g("to")), vec!["to"])),
        "in" => {
            if !int_in(g("lv"), 1.0, L::GATE_LV_WIRE_MAX as f64) {
                return Value::Null;
            }
            let mut o = with("in", m, &["lv"]);
            if int_in(g("bv"), 0.0, 999.0) {
                put(&mut o, "bv", cp(g("bv")));
            }
            return Value::Object(o);
        }
        _ => None,
    };
    if let Some((ok, keys)) = ok {
        return if ok {
            Value::Object(with(k, m, &keys))
        } else {
            Value::Null
        };
    }
    // a blow that reached its body for nothing is told where the game server rolls, with its terms
    let r = g("r");
    let blow = int_in(g("q"), 0.0, L::GATE_SEQ_MAX as f64)
        && num_in(g("d"), 0.0, L::GATE_DMG_WIRE_MAX as f64)
        && (is_n(r, 0.0) || is_n(r, 1.0) || is_n(r, 2.0));
    let Some(named) = blow.then(|| read_boss_terms(m, n(r))).flatten() else {
        return Value::Null;
    };
    let out = match k {
        "ehit" if int_in(g("e"), 0.0, (L::SD_ECHOES - 1) as f64) => {
            with("ehit", m, &["e", "q", "d", "r"])
        }
        "xhit" if int_in(g("c"), 0.0, (L::SD_HEARTS_MAX - 1) as f64) => {
            with("xhit", m, &["c", "q", "d", "r"])
        }
        "hit" => with("hit", m, &["d", "q", "r"]),
        _ => return Value::Null,
    };
    Value::Object(merge(out, named))
}

fn sd_xz(v: V) -> bool {
    abs_le(v, L::SD_ARENA_BOUND as f64)
}
/// wire.js `sdMove`.
fn sd_move(mv: V) -> Option<Obj> {
    let ok = obj_like(mv)
        && ["x", "z", "tx", "tz"].iter().all(|f| sd_xz(gv(mv, f)))
        && num_in(gv(mv, "v"), 0.0, 20.0)
        && gate_ms(gv(mv, "at"));
    ok.then(|| {
        ["x", "z", "tx", "tz", "v", "at"]
            .iter()
            .map(|f| ((*f).to_string(), cp(gv(mv, f))))
            .collect()
    })
}
/// wire.js `SD_SHAPE_BOUNDS`.
fn sd_shape_bound(k: &str) -> Option<(f64, f64)> {
    Some(match k {
        "r" => (1.0, 15.0),
        "r1" | "wave" => (1.0, 40.0),
        "arc" => (0.1, 2.0 * std::f64::consts::PI),
        "active" | "w" => (0.0, 20_000.0),
        "pr" => (0.5, 10.0),
        "pm" => (0.0, 60_000.0),
        "ps" => (0.0, 0.2),
        _ => return None,
    })
}
/// Object.prototype's own names: the JS's bounds lookup finds a function there, so any finite number passes.
const PROTO_KEYS: &[&str] = &[
    "constructor",
    "toString",
    "toLocaleString",
    "valueOf",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "__proto__",
];
/// wire.js `sdShape`: a blow's shape as its Hollow's marks changed it, or None.
fn sd_shape(sh: V) -> Option<Obj> {
    let Some(Value::Object(sh)) = sh else {
        return None;
    };
    let mut o = Obj::new();
    for (k, v) in sh {
        let v = Some(v);
        if k == "el" {
            if !one_of(v, ELEMENTS) {
                return None;
            }
        } else if let Some((lo, hi)) = sd_shape_bound(k) {
            if !num_in(v, lo, hi) {
                return None;
            }
        } else if !(PROTO_KEYS.contains(&k.as_str()) && finite(v).is_some()) {
            return None;
        }
        // `out.__proto__ = number` sets nothing
        if k != "__proto__" {
            put(&mut o, k, cp(v));
        }
    }
    (!o.is_empty()).then_some(o)
}
/// wire.js `sdAtk`.
fn sd_atk(a: V) -> Option<Obj> {
    let g = |k: &str| gv(a, k);
    let ok = obj_like(a)
        && int_in(g("b"), 0.0, (L::SD_BODIES - 1) as f64)
        && safe_int(g("i")).is_some_and(|i| i >= 1)
        && int_in(g("a"), 0.0, (L::SD_FIGHT_BLOWS - 1) as f64)
        && gate_ms(g("at"))
        && sd_xz(g("x"))
        && sd_xz(g("z"))
        && abs_le(g("yw"), 8.0)
        && len_le(g("tg"), L::SD_TARGETS_MAX as usize)
        && every(g("tg"), |p| {
            len_is(Some(p), 2) && sd_xz(at(Some(p), 0)) && sd_xz(at(Some(p), 1))
        });
    if !ok {
        return None;
    }
    if (!nullish(g("sw")) && !is_n(g("sw"), 1.0) && !is_n(g("sw"), -1.0))
        || (!nullish(g("n")) && !int_in(g("n"), 0.0, 9999.0))
    {
        return None;
    }
    let sh = if nullish(g("sh")) {
        None
    } else {
        Some(sd_shape(g("sh"))?)
    };
    let mut o: Obj = ["b", "i", "a", "at", "x", "z", "yw", "tg"]
        .iter()
        .map(|f| ((*f).to_string(), cp(g(f))))
        .collect();
    for f in ["sw", "n"] {
        if !nullish(g(f)) {
            put(&mut o, f, cp(g(f)));
        }
    }
    if let Some(sh) = sh {
        put(&mut o, "sh", Value::Object(sh));
    }
    Some(o)
}
/// wire.js `sdBody`: a body as the state says it, its blow its own.
fn sd_body(body: V, b: f64) -> Option<Obj> {
    let g = |k: &str| gv(body, k);
    if !obj_like(body) || !sd_xz(g("x")) || !sd_xz(g("z")) || !abs_le(g("yw"), 8.0) {
        return None;
    }
    let mv = if nullish(g("mv")) {
        None
    } else {
        Some(sd_move(g("mv"))?)
    };
    let atk = if nullish(g("atk")) {
        None
    } else {
        Some(sd_atk(g("atk")).filter(|a| is_n(a.get("b"), b))?)
    };
    let mut o: Obj = ["x", "z", "yw"]
        .iter()
        .map(|f| ((*f).to_string(), cp(g(f))))
        .collect();
    put(&mut o, "mv", mv.map_or(Value::Null, Value::Object));
    put(&mut o, "atk", atk.map_or(Value::Null, Value::Object));
    Some(o)
}
/// wire.js `sdEchoes`.
fn sd_echoes(e: V) -> Option<Value> {
    let ok = len_is(e, L::SD_ECHOES as usize)
        && every(e, |t| {
            let t = Some(t);
            len_is(t, 4)
                && gate_hp(at(t, 0))
                && gate_hp(at(t, 1))
                && n(at(t, 0)) <= n(at(t, 1))
                && ms_or_none(at(t, 2))
                && ms_or_none(at(t, 3))
        });
    ok.then(|| cp(e))
}
/// wire.js `sdCx` (and the gate's `gateCx` shape): a Reset's Hearts.
fn sd_cx(cx: V, with_hp: bool) -> Option<Obj> {
    let g = |k: &str| gv(cx, k);
    let max = n(g("m"));
    let ok = obj_like(cx)
        && safe_int(g("i")).is_some_and(|i| i >= 1)
        && gate_hp(g("m"))
        && arr(g("c")).is_some_and(|c| (1..=L::SD_HEARTS_MAX as usize).contains(&c.len()))
        && every(g("c"), |q| {
            let q = Some(q);
            len_is(q, if with_hp { 3 } else { 2 })
                && sd_xz(at(q, 0))
                && sd_xz(at(q, 1))
                && (!with_hp || (gate_hp(at(q, 2)) && n(at(q, 2)) <= max))
        });
    ok.then(|| {
        ["i", "m", "c"]
            .iter()
            .map(|f| ((*f).to_string(), cp(g(f))))
            .collect()
    })
}
/// wire.js `gateTop`.
fn gate_top(top: V) -> Value {
    let Some(a) = arr(top) else {
        return json!([]);
    };
    let take = L::GATE_TOP_MAX as usize;
    Value::Array(
        a.iter()
            .take(take)
            .filter(|x| x.as_str().is_some_and(|s| !s.is_empty()))
            .map(sanitize)
            .collect(),
    )
}
/// wire.js `gateChartRow`.
fn gate_chart_row(r: &Value) -> Option<Obj> {
    let g = |k: &str| get(r, k);
    let d = n(g("d"));
    let count = L::GATE_CHART_COUNT_MAX as f64;
    let ok = obj_like(Some(r))
        && text(g("n")).is_some()
        && int_in(g("l"), 1.0, L::GATE_LV_WIRE_MAX as f64)
        && gate_hp(g("d"))
        && gate_hp(g("x"))
        && n(g("x")) <= d
        && int_in(g("h"), 0.0, count)
        && gate_hp(g("b"))
        && n(g("b")) <= d
        && int_in(g("f"), 0.0, count)
        && (g("a").is_none() || (gate_hp(g("a")) && n(g("a")) <= d))
        && (g("hl").is_none() || gate_hp(g("hl")));
    if !ok {
        return None;
    }
    let mut o = Obj::new();
    put(&mut o, "n", sanitize(&cp(g("n"))));
    for f in ["l", "d", "x", "h", "b", "f"] {
        put(&mut o, f, cp(g(f)));
    }
    for f in ["a", "hl"] {
        if let Some(v) = g(f) {
            put(&mut o, f, v.clone());
        }
    }
    Some(o)
}
/// wire.js `gateChart`: rows most dealt first, or None.
fn gate_chart(dm: V) -> Option<Value> {
    let a = arr(dm).filter(|a| a.len() <= L::GATE_CHART_MAX as usize)?;
    let rows: Vec<Obj> = a.iter().map(gate_chart_row).collect::<Option<_>>()?;
    let sorted = rows
        .windows(2)
        .all(|w| n(w[1].get("d")) <= n(w[0].get("d")));
    sorted.then(|| Value::Array(rows.into_iter().map(Value::Object).collect()))
}
/// wire.js `gateFell`.
fn gate_fell(x: V) -> Option<Obj> {
    if !(obj_like(x)
        && gate_ms(gv(x, "at"))
        && safe_int(gv(x, "n")).is_some_and(|n| (0..=4096).contains(&n)))
    {
        return None;
    }
    let mut o = Obj::new();
    put(&mut o, "at", cp(gv(x, "at")));
    put(&mut o, "top", gate_top(gv(x, "top")));
    put(&mut o, "n", cp(gv(x, "n")));
    if !nullish(gv(x, "dm")) {
        if let Some(dm) = gate_chart(gv(x, "dm")) {
            put(&mut o, "dm", dm);
        }
    }
    Some(o)
}
fn obj_or_null(o: Option<Obj>) -> Value {
    o.map_or(Value::Null, Value::Object)
}

/// wire.js `validSdFightOut`: the realm's fight word, projected.
fn valid_sd_fight_out(m: &Value) -> Option<Obj> {
    let g = |k: &str| get(m, k);
    let hp_pair = || gate_hp(g("h")) && gate_hp(g("m")) && n(g("h")) <= n(g("m"));
    Some(match text(g("k"))? {
        "st" => {
            let ok = int_in(g("s"), 1.0, SLOT_MAX)
                && safe_int(g("fi")).is_some_and(|x| x >= 1)
                && int_in(g("ph"), 1.0, 3.0)
                && hp_pair()
                && gate_ms(g("op"))
                && ms_or_none(g("ou"))
                && int_in(g("pu"), 0.0, 9999.0)
                && gate_ms(g("pa"))
                && gate_ms(g("ends"))
                && ms_or_none(g("ended"))
                && ms_or_none(g("su"))
                && ms_or_none(g("rk"))
                && int_in(g("n"), 0.0, SD_FIGHTERS_MAX)
                && ms_or_none(g("lost"));
            if !ok {
                return None;
            }
            let rem = sd_body(g("rem"), 0.0)?;
            let ec = if nullish(g("ec")) {
                Value::Null
            } else {
                let a = arr(g("ec")).filter(|a| a.len() == L::SD_ECHOES as usize)?;
                let mut out = Vec::new();
                for (k, e) in a.iter().enumerate() {
                    let e = Some(e);
                    let body = sd_body(e, (k + 1) as f64)?;
                    let ok = gate_hp(gv(e, "h"))
                        && gate_hp(gv(e, "m"))
                        && n(gv(e, "h")) <= n(gv(e, "m"))
                        && ms_or_none(gv(e, "up"))
                        && ms_or_none(gv(e, "dn"));
                    if !ok {
                        return None;
                    }
                    let o: Obj = ["h", "m", "up", "dn"]
                        .iter()
                        .map(|f| ((*f).to_string(), cp(gv(e, f))))
                        .collect();
                    out.push(Value::Object(merge(o, body)));
                }
                Value::Array(out)
            };
            let clk = if nullish(g("clk")) {
                None
            } else {
                Some(sd_atk(g("clk")).filter(|a| is_n(a.get("b"), (L::SD_BODIES - 1) as f64))?)
            };
            let cx = if nullish(g("cx")) {
                None
            } else {
                Some(sd_cx(g("cx"), true)?)
            };
            let fell = if nullish(g("fell")) {
                None
            } else {
                Some(gate_fell(g("fell"))?)
            };
            let mut o = with(
                "st",
                m,
                &[
                    "s", "fi", "ph", "h", "m", "op", "ou", "pu", "pa", "ends", "ended", "su", "rk",
                    "n", "lost",
                ],
            );
            put(&mut o, "rem", Value::Object(rem));
            put(&mut o, "ec", ec);
            put(&mut o, "clk", obj_or_null(clk));
            put(&mut o, "cx", obj_or_null(cx));
            put(&mut o, "fell", obj_or_null(fell));
            for f in ["me", "bb"] {
                if is_n(g(f), 1.0) {
                    put(&mut o, f, json!(1));
                }
            }
            if valid_sd_marks(g("mk")) {
                put(&mut o, "mk", cp(g("mk")));
            }
            o
        }
        "mv" => {
            let mv = if int_in(g("b"), 0.0, (L::SD_BODIES - 2) as f64) {
                sd_move(Some(m))
            } else {
                None
            }?;
            merge(with("mv", m, &["b"]), mv)
        }
        "atk" => merge(with("atk", m, &[]), sd_atk(Some(m))?),
        "hp" => hp_pair().then(|| with("hp", m, &["h", "m"]))?,
        "ph" => (int_in(g("n"), 2.0, 3.0) && gate_ms(g("at")) && gate_ms(g("up")))
            .then(|| with("ph", m, &["n", "at", "up"]))?,
        "ec" => {
            let e = sd_echoes(g("e"))?;
            let bad = !gate_ms(g("at"))
                || (!nullish(g("d")) && !int_in(g("d"), 0.0, (L::SD_ECHOES - 1) as f64))
                || (!nullish(g("r")) && !int_in(g("r"), 0.0, (L::SD_ECHOES - 1) as f64))
                || (!nullish(g("n")) && text(g("n")).is_none());
            if bad {
                return None;
            }
            let mut o = with("ec", m, &["at"]);
            put(&mut o, "e", e);
            for f in ["d", "r"] {
                if !nullish(g(f)) {
                    put(&mut o, f, cp(g(f)));
                }
            }
            if let Some(v) = g("n").filter(|v| !v.is_null()) {
                put(&mut o, "n", sanitize(v));
            }
            o
        }
        "cx" => merge(with("cx", m, &[]), sd_cx(Some(m), false)?),
        "cxh" => {
            let ok = safe_int(g("i")).is_some_and(|i| i >= 1)
                && arr(g("h")).is_some_and(|h| (1..=L::SD_HEARTS_MAX as usize).contains(&h.len()))
                && every(g("h"), |x| gate_hp(Some(x)));
            ok.then(|| with("cxh", m, &["i", "h"]))?
        }
        "cxb" => {
            let ok = safe_int(g("i")).is_some_and(|i| i >= 1)
                && int_in(g("c"), 0.0, (L::SD_HEARTS_MAX - 1) as f64)
                && text(g("n")).is_some()
                && gate_ms(g("at"));
            if !ok {
                return None;
            }
            let mut o = with("cxb", m, &["i", "c", "at"]);
            put(&mut o, "n", sanitize(&cp(g("n"))));
            o
        }
        "stun" => (gate_ms(g("at")) && gate_ms(g("until")) && n(g("until")) > n(g("at")))
            .then(|| with("stun", m, &["until", "at"]))?,
        "fell" => merge(with("fell", m, &[]), gate_fell(Some(m))?),
        "lost" => gate_ms(g("at")).then(|| with("lost", m, &["at"]))?,
        "no" => one_of(g("m"), SD_NO_WORDS).then(|| with("no", m, &["m"]))?,
        "rcpt" => receipt(g("r"), "h1", L::SD_RECEIPT_WIRE_MAX as usize)
            .then(|| with("rcpt", m, &["r"]))?,
        _ => return None,
    })
}

/// `validSdOut` (net/wire.js): the relay's sd word, projected for the client.
pub fn valid_sd_out(m: &Value) -> Value {
    let g = |k: &str| get(m, k);
    if !obj_like(Some(m)) || !one_of(g("k"), SD_OUT_KINDS) {
        return Value::Null;
    }
    match text(g("k")).unwrap_or_default() {
        "bd" => json!({ "k": "bd" }),
        "pz" => {
            let stones = L::SD_PZ_STONES as f64;
            let ok = int_in(g("s"), 1.0, SLOT_MAX)
                && len_is(g("st"), L::SD_PZ_STONES as usize)
                && every(g("st"), |h| {
                    int_in(Some(h), 0.0, (L::SD_PZ_HOURS - 1) as f64)
                })
                && int_in(g("f"), 0.0, L::SD_PZ_FRAY_MAX as f64)
                && int_in(g("lit"), 0.0, stones)
                && g("ok").is_some_and(Value::is_boolean);
            if !ok {
                return Value::Null;
            }
            let mut o = with("pz", m, &["s", "st", "f", "lit", "ok"]);
            if !nullish(g("i")) {
                if !int_in(g("i"), 0.0, stones - 1.0) || !(is_n(g("a"), 1.0) || is_n(g("a"), -1.0))
                {
                    return Value::Null;
                }
                put(&mut o, "i", cp(g("i")));
                put(&mut o, "a", cp(g("a")));
            }
            if !nullish(g("id")) {
                if !id_ok(g("id")) {
                    return Value::Null;
                }
                put(&mut o, "id", cp(g("id")));
            }
            if !nullish(g("q")) {
                if !int_in(g("q"), 0.0, L::SD_PZ_Q_MAX as f64) {
                    return Value::Null;
                }
                put(&mut o, "q", cp(g("q")));
            }
            if is_n(g("x"), 1.0) {
                put(&mut o, "x", json!(1));
                // the snap's lash names its peers: a snap word without a list lashes nobody
                let ls: Vec<Value> = arr(g("ls"))
                    .into_iter()
                    .flatten()
                    .filter(|x| id_ok(Some(x)))
                    .take(SD_FIGHTERS_MAX as usize)
                    .cloned()
                    .collect();
                put(&mut o, "ls", Value::Array(ls));
            }
            if is_n(g("w"), 1.0) {
                put(&mut o, "w", json!(1));
            }
            Value::Object(o)
        }
        k @ ("ev" | "ln") => {
            let Some(r) = valid_sd_record(m) else {
                return Value::Null;
            };
            let s = n(r.get("s"));
            if s % SPAN == 0.0 || (k == "ev") != (sd_lane(s) == 0.0) {
                return Value::Null;
            }
            Value::Object(merge(with(k, m, &[]), r))
        }
        k => {
            let keys: &[&str] = match k {
                "st" => &[
                    "k", "s", "fi", "ph", "h", "m", "op", "ou", "rem", "ec", "clk", "pu", "pa",
                    "ends", "ended", "cx", "su", "rk", "n", "fell", "lost",
                ],
                "ec" => &["k", "e", "at", "d", "n", "r"],
                "cxb" => &["k", "i", "c", "n", "at"],
                _ => &[],
            };
            obj_or_null(valid_sd_fight_out(m).map(|o| order(o, keys)))
        }
    }
}

// ── SKY-KETCH ───────────────────────────────────────────────────────────────────────────────────────────────────

const KT_IN_KINDS: &[&str] = &[
    "in", "hit", "pick", "bank", "drop", "hurt", "vt", "spent", "rz",
];
const KT_OUT_KINDS: &[&str] = &[
    "st", "nb", "mv", "bl", "hp", "dn", "sg", "cl", "wave", "wk", "drop", "pick", "bank", "wf",
    "ws", "whp", "ph", "ward", "rs", "fk", "fkh", "fkb", "stun", "sec", "lost", "wl", "fell",
    "rcpt", "no", "bd", "rez",
];
/// ketch/ketchLaw.js `KT_WATCH_WAVES`.
const KT_WATCH_WAVES: f64 = 5.0;
const KT_NO_WORDS: usize = 3;
const KT_HP: f64 = L::KT_HP_MAX as f64;
const KT_ID: f64 = L::KT_BODY_ID_MAX as f64;
const KT_CREW: f64 = L::KT_CREW_WIRE_MAX as f64;

/// `validKetchIn` (net/wire.js): a member's word, projected.
pub fn valid_ketch_in(m: &Value) -> Value {
    let g = |k: &str| get(m, k);
    if !obj_like(Some(m)) || !one_of(g("k"), KT_IN_KINDS) {
        return Value::Null;
    }
    let spot = L::KT_CELL_SPOT_MAX as f64;
    let k = text(g("k")).unwrap_or_default();
    let (ok, keys): (bool, &[&str]) = match k {
        "vt" => (int_in(g("v"), 0.0, L::BODY_WORD_MAX as f64), &["v"]),
        "in" => {
            if !int_in(g("lv"), 1.0, L::GATE_LV_WIRE_MAX as f64) {
                return Value::Null;
            }
            let mut o = with("in", m, &["lv"]);
            if int_in(g("bv"), 0.0, 999.0) {
                put(&mut o, "bv", cp(g("bv")));
            }
            return Value::Object(o);
        }
        "drop" | "hurt" => (true, &[]),
        "pick" if int_in(g("c"), 0.0, spot) => (true, &["c"]),
        "pick" => (int_in(g("l"), 1.0, 1e9), &["l"]),
        "bank" => (int_in(g("s"), 0.0, spot), &["s"]),
        "spent" => (int_in(g("n"), 0.0, L::KT_VOYAGE_N_MAX as f64), &["n"]),
        "rz" => (id_ok(g("to")), &["to"]),
        _ => {
            // a blow that reached a body for nothing is told where the game server rolls, with its terms
            let r = g("r");
            let named = if is_n(r, 0.0) || is_n(r, 1.0) || is_n(r, 2.0) {
                read_boss_terms(m, n(r))
            } else {
                None
            };
            let ok = int_in(g("o"), 1.0, KT_ID)
                && int_in(g("q"), 0.0, L::GATE_SEQ_MAX as f64)
                && num_in(g("d"), 0.0, L::GATE_DMG_WIRE_MAX as f64);
            return match named.filter(|_| ok) {
                Some(t) => Value::Object(merge(with("hit", m, &["o", "q", "d", "r"]), t)),
                None => Value::Null,
            };
        }
    };
    if ok {
        Value::Object(with(k, m, keys))
    } else {
        Value::Null
    }
}

fn kt_xz(v: V) -> bool {
    abs_le(v, L::KT_XZ_MAX as f64)
}
fn kt_ms(v: V) -> bool {
    safe_int(v).is_some_and(|x| x >= 0)
}
/// The value when `ok`, else 0.
fn or0(v: V, ok: bool) -> Value {
    if ok {
        cp(v)
    } else {
        json!(0)
    }
}
/// The `name` helper of validKetchOut: a short string sanitized, else ''.
fn kt_name(v: V) -> Value {
    match v {
        Some(s @ Value::String(t)) if js_len(t) <= 48 => sanitize(s),
        _ => json!(""),
    }
}
/// wire.js `ktMv`.
fn kt_mv(m: V) -> Option<Obj> {
    let ok = obj_like(m)
        && int_in(gv(m, "o"), 1.0, KT_ID)
        && ["x", "z", "tx", "tz"].iter().all(|f| kt_xz(gv(m, f)))
        && num_in(gv(m, "v"), 0.0, 20.0)
        && kt_ms(gv(m, "at"));
    ok.then(|| {
        let mut o = Obj::new();
        put(&mut o, "k", json!("mv"));
        for f in ["o", "x", "z", "tx", "tz", "v", "at"] {
            put(&mut o, f, cp(gv(m, f)));
        }
        o
    })
}
/// wire.js `ktBlow`: the Spire's blow, with the Warden's blow number and a jump's pass.
fn kt_blow(m: V) -> Option<Obj> {
    let mut b = eg_blow(m)?;
    if !nullish(gv(m, "a")) {
        if !int_in(gv(m, "a"), 0.0, 15.0) {
            return None;
        }
        put(&mut b, "a", cp(gv(m, "a")));
    }
    if is_n(gv(m, "jp"), 1.0) {
        put(&mut b, "jp", json!(1));
    }
    Some(b)
}
/// wire.js `ktBody`.
fn kt_body(b: V) -> Option<Value> {
    let ok = arr(b).is_some_and(|a| a.len() >= 8)
        && int_in(at(b, 0), 1.0, KT_ID)
        && int_in(at(b, 1), 0.0, L::KT_KIND_MAX as f64)
        && kt_xz(at(b, 2))
        && kt_xz(at(b, 3))
        && kt_xz(at(b, 4))
        && abs_le(at(b, 5), 8.0)
        && int_in(at(b, 6), 0.0, KT_HP)
        && int_in(at(b, 7), 0.0, KT_HP);
    ok.then(|| {
        let mut out: Vec<Value> = (0..8).map(|i| cp(at(b, i))).collect();
        out.push(json!(if is_n(at(b, 8), 0.0) { 0 } else { 1 }));
        out.push(or0(at(b, 9), kt_ms(at(b, 9))));
        Value::Array(out)
    })
}
/// wire.js `ktCells`.
fn kt_cells(m: V) -> Option<Obj> {
    let g = |k: &str| gv(m, k);
    let spots = |a: V, l: usize| len_is(a, l) && every(a, |v| is_n(Some(v), 1.0) || kt_ms(Some(v)));
    let ok = obj_like(m)
        && spots(g("cr"), 6)
        && spots(g("br"), 2)
        && len_le(g("lo"), 32)
        && len_le(g("ca"), L::KT_CREW_WIRE_MAX as usize)
        && every(g("lo"), |l| {
            let l = Some(l);
            len_is(l, 5)
                && int_in(at(l, 0), 1.0, 1e9)
                && kt_xz(at(l, 1))
                && kt_xz(at(l, 2))
                && kt_xz(at(l, 3))
                && kt_ms(at(l, 4))
        })
        && every(g("ca"), |c| {
            let c = Some(c);
            arr(c).is_some() && id_ok(at(c, 0)) && int_in(at(c, 1), 1.0, 1e9)
        })
        && int_in(g("bk"), 0.0, 7.0)
        && int_in(g("nd"), 0.0, 7.0)
        && len_is(g("sk"), 7)
        && every(g("sk"), |v| flag(Some(v)));
    ok.then(|| {
        let mut o = Obj::new();
        put(&mut o, "k", json!("cl"));
        for f in ["cr", "br", "lo", "bk", "nd", "sk"] {
            put(&mut o, f, cp(g(f)));
        }
        let ca = arr(g("ca"))
            .into_iter()
            .flatten()
            .map(|c| json!([cp(at(Some(c), 0)), cp(at(Some(c), 1))]));
        put(&mut o, "ca", Value::Array(ca.collect()));
        order(o, &["k", "cr", "br", "lo", "ca"])
    })
}
/// A sec list: `[section, from, until]` each.
fn kt_sec(s: V) -> Option<Value> {
    let ok = len_le(s, 8)
        && every(s, |x| {
            let x = Some(x);
            arr(x).is_some() && int_in(at(x, 0), 0.0, 7.0) && kt_ms(at(x, 1)) && kt_ms(at(x, 2))
        });
    ok.then(|| {
        Value::Array(
            arr(s)
                .into_iter()
                .flatten()
                .map(|x| json!([cp(at(Some(x), 0)), cp(at(Some(x), 1)), cp(at(Some(x), 2))]))
                .collect(),
        )
    })
}
/// The fall's word as a state carries it, or null.
fn kt_fell(f: V) -> Value {
    if !(truthy(f) && kt_ms(gv(f, "at"))) {
        return Value::Null;
    }
    let mut o = Obj::new();
    put(&mut o, "at", cp(gv(f, "at")));
    put(&mut o, "top", kt_top(gv(f, "top")));
    put(
        &mut o,
        "n",
        or0(gv(f, "n"), int_in(gv(f, "n"), 0.0, KT_CREW)),
    );
    Value::Object(o)
}
/// `top.filter(string).slice(0, 3).map(sanitizeName)`, or [].
fn kt_top(top: V) -> Value {
    Value::Array(
        arr(top)
            .into_iter()
            .flatten()
            .filter(|x| x.is_string())
            .take(3)
            .map(sanitize)
            .collect(),
    )
}
/// A list of `f`'s projections, each one taken, or None.
fn all_of(v: V, max: usize, f: impl Fn(V) -> Option<Value>) -> Option<Value> {
    let a = arr(v).filter(|a| a.len() <= max)?;
    a.iter()
        .map(|x| f(Some(x)))
        .collect::<Option<Vec<_>>>()
        .map(Value::Array)
}
/// wire.js `ktWardenState`.
fn kt_warden_state(m: V) -> Option<Obj> {
    let g = |k: &str| gv(m, k);
    let ok = obj_like(m)
        && int_in(g("fi"), 1.0, 1e9)
        && int_in(g("ph"), 1.0, 3.0)
        && int_in(g("h"), 0.0, KT_HP)
        && int_in(g("m"), 0.0, KT_HP)
        && kt_ms(g("op"));
    let w = g("wd");
    if !ok
        || !truthy(w)
        || !kt_xz(gv(w, "x"))
        || !kt_xz(gv(w, "z"))
        || finite(gv(w, "yw")).is_none()
    {
        return None;
    }
    // `{...W.mv, o: 1}`: anything but an object spreads to no fields the walk reads
    let mv = match gv(w, "mv") {
        Some(Value::Object(o)) => {
            let mut o = o.clone();
            put(&mut o, "o", json!(1));
            obj_or_null(kt_mv(Some(&Value::Object(o))))
        }
        _ => Value::Null,
    };
    let bl = all_of(g("bl"), 32, |b| kt_blow(b).map(Value::Object))?;
    if !len_is(g("rs"), 4) || !every(g("rs"), |v| flag(Some(v))) {
        return None;
    }
    let fk = if nullish(g("fk")) {
        Value::Null
    } else {
        let fk = g("fk");
        let ok = int_in(gv(fk, "i"), 1.0, 1e9)
            && kt_ms(gv(fk, "at"))
            && int_in(gv(fk, "m"), 0.0, KT_HP)
            && len_le(gv(fk, "c"), 7)
            && every(gv(fk, "c"), |q| {
                let q = Some(q);
                arr(q).is_some()
                    && kt_xz(at(q, 0))
                    && kt_xz(at(q, 1))
                    && int_in(at(q, 2), 0.0, KT_HP)
            });
        if !ok {
            return None;
        }
        let c = arr(gv(fk, "c"))
            .into_iter()
            .flatten()
            .map(|q| json!([cp(at(Some(q), 0)), cp(at(Some(q), 1)), cp(at(Some(q), 2))]));
        json!({ "i": cp(gv(fk, "i")), "at": cp(gv(fk, "at")), "m": cp(gv(fk, "m")), "c": c.collect::<Vec<_>>() })
    };
    let sec = kt_sec(g("sec"))?;
    let mut o = with("ws", m?, &["fi", "ph", "h", "m", "op"]);
    let ms = |f: &str| or0(g(f), kt_ms(g(f)));
    put(&mut o, "ou", ms("ou"));
    let wd = json!({ "x": cp(gv(w, "x")), "z": cp(gv(w, "z")), "yw": cp(gv(w, "yw")), "mv": mv });
    put(&mut o, "wd", wd);
    put(&mut o, "bl", bl);
    put(
        &mut o,
        "ward",
        json!(if is_n(g("ward"), 1.0) { 1 } else { 0 }),
    );
    put(&mut o, "rs", cp(g("rs")));
    for f in ["da", "su", "sa"] {
        put(&mut o, f, ms(f));
    }
    put(&mut o, "fk", fk);
    put(&mut o, "sec", sec);
    for f in ["ends", "ended"] {
        put(&mut o, f, ms(f));
    }
    put(&mut o, "n", or0(g("n"), int_in(g("n"), 0.0, KT_CREW)));
    put(&mut o, "fell", kt_fell(g("fell")));
    put(&mut o, "lost", ms("lost"));
    if is_n(g("me"), 1.0) {
        put(&mut o, "me", json!(1));
    }
    Some(o)
}

/// `validKetchOut` (net/wire.js): the room's word, projected for the page.
pub fn valid_ketch_out(m: &Value) -> Value {
    if !obj_like(Some(m)) || !one_of(get(m, "k"), KT_OUT_KINDS) {
        return Value::Null;
    }
    let keys: &[&str] = match text(get(m, "k")) {
        Some("rez") => &["k", "s", "n", "by", "at"],
        Some("nb") => &["k", "b", "up", "wk"],
        Some("dn") => &["k", "o", "n", "at"],
        Some("drop" | "pick" | "bank") => &["k", "s", "n", "at"],
        Some("fkb") => &["k", "i", "c", "n", "at"],
        _ => &[],
    };
    obj_or_null(ketch_out(m).map(|o| order(o, keys)))
}

fn ketch_out(m: &Value) -> Option<Obj> {
    let g = |k: &str| get(m, k);
    let k = text(g("k"))?;
    let named = |mut o: Obj, f: &str| {
        put(&mut o, f, kt_name(g(f)));
        o
    };
    let pairs = |v: V, max: usize, a: f64, b: f64, c: f64| {
        len_le(v, max)
            && every(v, |e| {
                let e = Some(e);
                arr(e).is_some() && int_in(at(e, 0), a, b) && int_in(at(e, 1), 0.0, c)
            })
    };
    Some(match k {
        "bd" => with("bd", m, &[]),
        "rez" => (id_ok(g("s")) && kt_ms(g("at")))
            .then(|| named(named(with("rez", m, &["s", "at"]), "n"), "by"))?,
        "no" => int_in(g("m"), 0.0, (KT_NO_WORDS - 1) as f64).then(|| with("no", m, &["m"]))?,
        "rcpt" => receipt(g("r"), "y1", L::KT_RECEIPT_WIRE_MAX as usize)
            .then(|| with("rcpt", m, &["r"]))?,
        "nb" => {
            let b = kt_body(g("b"))?;
            if !kt_ms(g("up")) {
                return None;
            }
            let mut o = with("nb", m, &["up"]);
            put(&mut o, "b", b);
            put(&mut o, "wk", json!(if is_n(g("wk"), 0.0) { 0 } else { 1 }));
            o
        }
        "mv" => kt_mv(Some(m))?,
        "bl" => {
            let mut o = with("bl", m, &[]);
            put(&mut o, "b", Value::Object(kt_blow(g("b"))?));
            o
        }
        "hp" => {
            if !pairs(g("h"), 64, 1.0, KT_ID, KT_HP) {
                return None;
            }
            let h = arr(g("h"))
                .into_iter()
                .flatten()
                .map(|e| json!([cp(at(Some(e), 0)), cp(at(Some(e), 1))]));
            let mut o = with("hp", m, &[]);
            put(&mut o, "h", Value::Array(h.collect()));
            o
        }
        "dn" => {
            if !(int_in(g("o"), 1.0, KT_ID) && kt_ms(g("at"))) {
                return None;
            }
            let mut o = named(with("dn", m, &["o", "at"]), "n");
            if is_n(g("sw"), 1.0) {
                put(&mut o, "sw", json!(1));
            }
            o
        }
        "wk" => {
            (int_in(g("o"), 1.0, KT_ID) && kt_ms(g("at"))).then(|| with("wk", m, &["o", "at"]))?
        }
        "sg" => {
            if !(int_in(g("sg"), 0.0, 5.0) && kt_ms(g("at"))) {
                return None;
            }
            let o = with("sg", m, &["sg", "at"]);
            if nullish(g("by")) {
                o
            } else {
                named(o, "by")
            }
        }
        "wave" => (int_in(g("w"), 1.0, KT_WATCH_WAVES) && kt_ms(g("at")))
            .then(|| with("wave", m, &["w", "at"]))?,
        "cl" => kt_cells(Some(m))?,
        "drop" | "pick" | "bank" => {
            if !(id_ok(g("s")) && kt_ms(g("at"))) {
                return None;
            }
            let mut o = named(with(k, m, &["s", "at"]), "n");
            if k == "drop" && text(g("why")).is_some_and(|w| lower(w, 1, 8, false)) {
                put(&mut o, "why", cp(g("why")));
            }
            if k == "bank" && int_in(g("sk"), 0.0, L::KT_CELL_SPOT_MAX as f64) {
                put(&mut o, "sk", cp(g("sk")));
            }
            o
        }
        "wf" => {
            (int_in(g("fi"), 1.0, 1e9) && kt_ms(g("at"))).then(|| with("wf", m, &["fi", "at"]))?
        }
        "ws" => kt_warden_state(Some(m))?,
        "whp" => (int_in(g("h"), 0.0, KT_HP) && int_in(g("m"), 0.0, KT_HP))
            .then(|| with("whp", m, &["h", "m"]))?,
        "ph" => (int_in(g("n"), 2.0, 3.0) && kt_ms(g("at")) && kt_ms(g("up")))
            .then(|| with("ph", m, &["n", "at", "up"]))?,
        "ward" => {
            if !(flag(g("on")) && kt_ms(g("at"))) {
                return None;
            }
            let mut o = with("ward", m, &["on", "at"]);
            if kt_ms(g("stun")) {
                put(&mut o, "stun", cp(g("stun")));
            }
            o
        }
        "rs" => (len_is(g("rs"), 4) && every(g("rs"), |v| flag(Some(v))) && kt_ms(g("at")))
            .then(|| with("rs", m, &["rs", "at"]))?,
        "fk" => {
            let ok = int_in(g("i"), 1.0, 1e9)
                && kt_ms(g("at"))
                && int_in(g("m"), 0.0, KT_HP)
                && len_le(g("c"), 7)
                && every(g("c"), |q| {
                    let q = Some(q);
                    arr(q).is_some() && kt_xz(at(q, 0)) && kt_xz(at(q, 1))
                });
            if !ok {
                return None;
            }
            let c = arr(g("c"))
                .into_iter()
                .flatten()
                .map(|q| json!([cp(at(Some(q), 0)), cp(at(Some(q), 1))]));
            let mut o = with("fk", m, &["i", "at", "m"]);
            put(&mut o, "c", Value::Array(c.collect()));
            o
        }
        "fkh" => (int_in(g("i"), 1.0, 1e9)
            && len_le(g("h"), 7)
            && every(g("h"), |v| int_in(Some(v), 0.0, KT_HP)))
        .then(|| with("fkh", m, &["i", "h"]))?,
        "fkb" => (int_in(g("i"), 1.0, 1e9) && int_in(g("c"), 0.0, 6.0) && kt_ms(g("at")))
            .then(|| named(with("fkb", m, &["i", "c", "at"]), "n"))?,
        "stun" => {
            (kt_ms(g("until")) && kt_ms(g("at"))).then(|| with("stun", m, &["until", "at"]))?
        }
        "sec" => {
            let s = kt_sec(g("s"))?;
            let mut o = with("sec", m, &[]);
            put(&mut o, "s", s);
            o
        }
        "lost" | "wl" => kt_ms(g("at")).then(|| with(k, m, &["at"]))?,
        "fell" => {
            if !kt_ms(g("at")) {
                return None;
            }
            let mut o = with("fell", m, &["at"]);
            put(&mut o, "top", kt_top(g("top")));
            put(&mut o, "n", or0(g("n"), int_in(g("n"), 0.0, KT_CREW)));
            o
        }
        "st" => {
            let ok = int_in(g("n"), 0.0, 4_294_967_295.0)
                && int_in(g("sg"), 0.0, 5.0)
                && kt_ms(g("sga"))
                && len_le(g("cr"), L::KT_CREW_WIRE_MAX as usize)
                && every(g("cr"), |c| arr(Some(c)).is_some() && id_ok(at(Some(c), 0)));
            if !ok {
                return None;
            }
            let bd = all_of(g("bd"), 64, kt_body)?;
            let mv = all_of(g("mv"), 64, |x| kt_mv(x).map(Value::Object))?;
            let bl = all_of(g("bl"), 64, |x| kt_blow(x).map(Value::Object))?;
            let cl = kt_cells(g("cl"))?;
            let ws = if nullish(g("ws")) {
                Value::Null
            } else {
                Value::Object(kt_warden_state(g("ws"))?)
            };
            let mut o = with("st", m, &["n", "sg", "sga"]);
            let cr = arr(g("cr"))
                .into_iter()
                .flatten()
                .map(|c| json!([cp(at(Some(c), 0)), kt_name(at(Some(c), 1))]));
            put(&mut o, "cr", Value::Array(cr.collect()));
            put(&mut o, "bd", bd);
            put(&mut o, "mv", mv);
            put(&mut o, "bl", bl);
            put(
                &mut o,
                "wv",
                or0(g("wv"), int_in(g("wv"), 0.0, KT_WATCH_WAVES)),
            );
            put(&mut o, "cl", Value::Object(cl));
            let br = g("br");
            let br = if truthy(br) && kt_ms(gv(br, "at")) {
                json!({ "at": cp(gv(br, "at")), "by": kt_name(gv(br, "by")) })
            } else {
                Value::Null
            };
            put(&mut o, "br", br);
            put(&mut o, "ws", ws);
            put(&mut o, "fell", kt_fell(g("fell")));
            if is_n(g("bb"), 1.0) {
                put(&mut o, "bb", json!(1));
            }
            o
        }
        _ => return None,
    })
}

// ── ELITE BREACH ────────────────────────────────────────────────────────────────────────────────────────────────

const EG_KINDS: &[&str] = &[
    "open", "in", "down", "home", "hit", "pick", "surplus", "vote", "cant", "buy", "lping", "ping",
    "bequest", "forsake", "pz", "fell", "use", "vt", "clk", "spec", "void", "claimed", "heal",
    "tonic", "mast", "wkpaid", "yield", "rz", "pot",
];
const EG_OUT_KINDS: &[&str] = &[
    "call", "st", "sg", "co", "fall", "down", "rd", "rcpt", "end", "no", "bd", "clk", "spec",
    "efs", "ead", "emv", "ehp", "edie", "efl", "eb", "ecut", "etx", "emk", "eph", "efell", "eob",
    "ez", "esay", "egust", "edark", "erail", "tell", "untell", "ebridge", "offer", "ask", "asked",
    "tally", "egot", "run", "rise", "eping", "pz", "eheal", "toll", "eland", "efair",
];
const EG_FAIR_WIRE_WORDS: &[&str] = &["blind", "speed", "air", "void"];
const EG_STAGES: &[&str] = &["wait", "arrive", "trial", "closing", "rest", "end"];
const EG_END_WORDS: &[&str] = &[
    "tear",
    "wipe",
    "gone",
    "last",
    "empty",
    "rehearsal",
    "void",
    "home",
    "seal",
];
const EG_NO_WORDS: &[&str] = &[
    "the breach is closed",
    "the breach answers only to its company",
    "the order is spent",
    "you have fallen",
    "you went home",
    "the order is not yours",
    "the road is shut",
    "the breach took the key",
    "the void is too old",
];
const EG_SAY_KEYS: &[&str] = &[
    "wake",
    "fury",
    "covenant",
    "covenantrest",
    "stunned",
    "scent",
    "scorched",
    "phase",
    "images",
    "examination",
    "cage",
    "passed",
    "failed",
    "challenge",
    "challengewon",
    "challengeend",
    "conquest",
    "muster",
    "tithe",
    "bare",
    "twinfell",
    "twinraised",
    "crossing",
    "chaining",
    "grounded",
    "anchors",
    "vanish",
    "tether",
    "tetherbroken",
    "eclipse",
    "mirrors",
    "relit",
    "landed",
    "broken",
    "stirs",
    "raised",
    "raisebroken",
    "door",
    "recalled",
    "home",
    "goldrun",
    "mimic",
    "memento",
    "relicbroken",
    "silenced",
    "orrerytrue",
    "chamberdone",
    "freed",
    "desertertook",
    "sapperfed",
    "reopened",
    "cantrip",
    "bargain",
    "respite",
    "ready",
    "rezzed",
    "seam",
    "engine",
    "horn",
    "hornwon",
    "hornfoul",
    "niche",
    "hcache",
    "lowroad",
    "storm",
    "deadeye",
    "gateheld",
    "perches",
];
const EG_GOT_WORDS: &[&str] = &["shard", "tonic", "cant", "lumen", "rel", "longstep", "page"];
const EG_ZONE_KINDS: &[&str] = &["burn", "void", "soul", "haven"];
const EG_ORDER_MAX: usize = 1024;
const EG_RECEIPT_WIRE_MAX: usize = 640;
const EG_COUNT_WIRE_MAX: f64 = 4.0 * 3600.0 * 1000.0;
const EG_COMPANY_MAX: f64 = 8.0;
const EG_XZ_MAX: f64 = 400.0;
const EG_HP_MAX: f64 = 1e8;
const EG_WIRE_BODIES_MAX: usize = 64;
const EG_WIRE_BLOWS_MAX: usize = 40;
const EG_WIRE_LIST_MAX: usize = 32;
const EG_RUN_REL_MAX: usize = 64;
const EG_TALLY_WIRE_MAX: f64 = 1e9;
const EG_SPEC_WIRE_MAX: usize = 32_768;
const EG_HALL: f64 = L::EG_HALL_WIRE_MAX as f64;

fn eg_order(z: V) -> bool {
    text(z).is_some_and(|s| js_len(s) <= EG_ORDER_MAX && token(s, "v1", 1))
}
fn eg_ms(v: V) -> bool {
    is_n(v, 0.0) || gate_ms(v)
}
fn eg_xz(v: V) -> bool {
    abs_le(v, EG_XZ_MAX)
}
fn eg_yaw(v: V) -> bool {
    abs_le(v, 7.0)
}
fn eg_b(v: V) -> bool {
    text(v).is_some_and(hex16)
}
/// `egText(s ?? '', max) ?? ''`: a short string sanitized, else ''.
fn eg_text(v: V, max: usize) -> Value {
    let s = if nullish(v) { json!("") } else { cp(v) };
    match &s {
        Value::String(t) if js_len(t) <= max => match sanitize(&s) {
            Value::Null => json!(""),
            x => x,
        },
        _ => json!(""),
    }
}

/// eliteGates/egShape.js `egStampOk`.
fn eg_stamp_ok(s: V, b: f64) -> bool {
    let Some(a) = arr(s) else {
        return false;
    };
    let nn = |i: usize, lo: f64, hi: f64| num_in(a.get(i), lo, hi);
    let c = |i: usize| nn(i, -b, b);
    match a.first().and_then(Value::as_str) {
        Some("d") => a.len() == 4 && c(1) && c(2) && nn(3, 0.1, 80.0),
        Some("l") => a.len() == 6 && c(1) && c(2) && c(3) && c(4) && nn(5, 0.1, 80.0),
        Some("c") => {
            a.len() == 6
                && c(1)
                && c(2)
                && nn(3, -4.0, 4.0)
                && nn(4, 0.1, 80.0)
                && nn(5, 1.0, 360.0)
        }
        Some("r") => {
            a.len() == 5
                && c(1)
                && c(2)
                && nn(3, 0.0, 80.0)
                && nn(4, 0.1, 120.0)
                && n(a.get(3)) < n(a.get(4))
        }
        Some("a") => a.len() == 1,
        Some("h") => {
            a.len() >= 4
                && (a.len() - 1) % 3 == 0
                && a.len() <= 1 + 3 * 8
                && (1..a.len()).all(|i| {
                    if (i - 1) % 3 == 2 {
                        nn(i, 0.1, 40.0)
                    } else {
                        c(i)
                    }
                })
        }
        _ => false,
    }
}

/// wire.js `egSite`: where a member answered from.
fn eg_site(s: V) -> Option<Value> {
    let ok = obj_like(s)
        && world_pixel_ok(gv(s, "px"))
        && world_pixel_ok(gv(s, "py"))
        && ["x", "y", "z"].iter().all(|f| abs_le(gv(s, f), 1e7))
        && abs_le(gv(s, "yaw"), 8.0);
    ok.then(|| {
        Value::Object(
            ["px", "py", "x", "y", "z", "yaw"]
                .iter()
                .map(|f| ((*f).to_string(), cp(gv(s, f))))
                .collect(),
        )
    })
}

/// wire.js `egCompany`: the company, unique by account.
fn eg_company(co: V, full: bool) -> Option<Value> {
    let a = arr(co).filter(|a| (1..=EG_COMPANY_MAX as usize).contains(&a.len()))?;
    let mut out = Vec::new();
    for t in a {
        let tv = Some(t);
        let row = arr(tv)?;
        let len_ok = if full {
            row.len() == 10 || row.len() == 11
        } else {
            row.len() == 3
        };
        if !len_ok
            || !id_ok(at(tv, 0))
            || text(at(tv, 1)).is_none()
            || !int_in(at(tv, 2), 1.0, EG_COMPANY_MAX)
        {
            return None;
        }
        if full {
            let ok = (3..8).all(|i| flag(at(tv, i)))
                && int_in(at(tv, 8), 0.0, 2.0)
                && flag(at(tv, 9))
                && (row.len() == 10 || flag(at(tv, 10)));
            if !ok {
                return None;
            }
        }
        let mut r = vec![cp(at(tv, 0)), sanitize(&cp(at(tv, 1)))];
        r.extend(
            row.iter()
                .skip(2)
                .take(if full { usize::MAX } else { 1 })
                .cloned(),
        );
        out.push(Value::Array(r));
    }
    let subs: Vec<V> = out.iter().map(|t| at(Some(t), 0)).collect();
    unique(&subs).then_some(Value::Array(out))
}

/// wire.js `egStage`.
fn eg_stage(m: &Value) -> Option<Obj> {
    let g = |k: &str| get(m, k);
    let ok = int_in(g("h"), 0.0, EG_HALL)
        && one_of(g("sg"), EG_STAGES)
        && eg_ms(g("sa"))
        && eg_ms(g("su"))
        && int_in(g("cl"), 0.0, EG_COUNT_WIRE_MAX)
        && eg_ms(g("ca"))
        && eg_ms(g("hw"))
        && eg_ms(g("dn"));
    if !ok {
        return None;
    }
    let mut o: Obj = ["h", "sg", "sa", "su", "cl", "ca", "hw", "dn"]
        .iter()
        .map(|f| ((*f).to_string(), cp(g(f))))
        .collect();
    if gate_ms(g("tm")) {
        put(&mut o, "tm", cp(g("tm")));
    }
    Some(o)
}

/// wire.js `egBody`: a body's row of 19.
fn eg_body(t: V) -> Option<Value> {
    let i = |k: usize| at(t, k);
    let ok = len_is(t, 19)
        && int_in(i(0), 1.0, 1e9)
        && int_in(i(1), 0.0, 2.0)
        && int_in(i(2), 0.0, 99.0)
        && int_in(i(3), 0.0, 99.0)
        && eg_xz(i(4))
        && eg_xz(i(5))
        && int_in(i(6), 0.0, EG_HP_MAX)
        && int_in(i(7), 1.0, EG_HP_MAX)
        && int_in(i(8), 0.0, 65535.0)
        && eg_xz(i(9))
        && eg_xz(i(10))
        && num_in(i(11), 0.0, 30.0)
        && eg_ms(i(12))
        && eg_xz(i(13))
        && eg_xz(i(14))
        && int_in(i(15), 0.0, 99.0)
        && eg_ms(i(16))
        && (is_n(i(17), 0.0)
            || int_in(
                i(17),
                L::EG_SIZE_WIRE_MIN as f64,
                L::EG_SIZE_WIRE_MAX as f64,
            ))
        && eg_yaw(i(18));
    ok.then(|| cp(t))
}

/// wire.js `egRadii`: `Ok(None)` for none, `Err` for a malformed list.
fn eg_radii(r: V, len: usize) -> Result<Option<Value>, ()> {
    match r {
        None => Ok(None),
        Some(_) if len_is(r, len) && every(r, |v| num_in(Some(v), 0.0, EG_XZ_MAX)) => {
            Ok(Some(cp(r)))
        }
        _ => Err(()),
    }
}

/// wire.js `egBlowW`: a blow with its FULL shape stamp.
const BLOW_KEYS: &[&str] = &[
    "i", "o", "s", "at", "wu", "p", "b", "el", "nm", "ch", "pu", "sp", "on", "ol", "y",
];
fn eg_blow(m: V) -> Option<Obj> {
    let g = |k: &str| gv(m, k);
    let ok = truthy(m)
        && int_in(g("i"), 1.0, 1e9)
        && int_in(g("o"), 0.0, 1e9)
        && arr(g("s")).is_some_and(|s| (1..=10).contains(&s.len()))
        && every(g("s"), |s| eg_stamp_ok(Some(s), EG_XZ_MAX))
        && gate_ms(g("at"))
        && int_in(g("wu"), 0.0, 30_000.0)
        && num_in(g("p"), 0.0, 10.0)
        && num_in(g("b"), 0.0, 999.0)
        && (nullish(g("el")) || one_of(g("el"), ELEMENTS))
        && flag(g("ch"))
        && num_in(g("pu"), 0.0, 20.0)
        && int_in(g("sp"), 0.0, 60_000.0)
        && (nullish(g("on"))
            || (arr(g("on")).is_some_and(|a| (1..=8).contains(&a.len()))
                && every(g("on"), |x| id_ok(Some(x)))))
        && (nullish(g("ol")) || int_in(g("ol"), 1.0, L::EG_OUTLINE_WIRE_MAX as f64))
        && (nullish(g("y")) || eg_xz(g("y")));
    if !ok {
        return None;
    }
    let mut o: Obj = ["i", "o", "s", "at", "wu", "p", "b", "ch", "pu", "sp"]
        .iter()
        .map(|f| ((*f).to_string(), cp(g(f))))
        .collect();
    put(&mut o, "el", cp(g("el").filter(|v| !v.is_null())));
    put(&mut o, "nm", eg_text(g("nm"), 48));
    for f in ["on", "ol", "y"] {
        if !nullish(g(f)) {
            put(&mut o, f, cp(g(f)));
        }
    }
    Some(order(o, BLOW_KEYS))
}

/// wire.js `egZone`.
fn eg_zone(m: V) -> Option<Obj> {
    let g = |k: &str| gv(m, k);
    let ok = truthy(m)
        && int_in(g("i"), 1.0, 1e9)
        && one_of(g("kind"), EG_ZONE_KINDS)
        && eg_stamp_ok(g("s"), EG_XZ_MAX)
        && eg_ms(g("from"))
        && eg_ms(g("until"))
        && num_in(g("p"), 0.0, 1.0)
        && num_in(g("b"), 0.0, 99.0)
        && (nullish(g("el")) || one_of(g("el"), ELEMENTS))
        && (nullish(g("y")) || eg_xz(g("y")));
    if !ok {
        return None;
    }
    let mut o: Obj = ["i", "kind", "s", "from", "until", "p", "b"]
        .iter()
        .map(|f| ((*f).to_string(), cp(g(f))))
        .collect();
    put(&mut o, "el", cp(g("el").filter(|v| !v.is_null())));
    if !nullish(g("y")) {
        put(&mut o, "y", cp(g("y")));
    }
    Some(o)
}

/// wire.js `egTether`: `[a, b, kind, r]`.
fn eg_tether(t: V) -> Option<Value> {
    let end = |v: V| int_in(v, 1.0, 1e9) || id_ok(v);
    (len_is(t, 4)
        && end(at(t, 0))
        && end(at(t, 1))
        && int_in(at(t, 2), 0.0, 9.0)
        && int_in(at(t, 3), 0.0, 99_999.0))
    .then(|| cp(t))
}
/// wire.js `egMarkW`: `[sub, mark, until, n]`.
fn eg_mark(t: V) -> Option<Value> {
    (len_is(t, 4)
        && id_ok(at(t, 0))
        && int_in(at(t, 1), 0.0, 15.0)
        && eg_ms(at(t, 2))
        && int_in(at(t, 3), 0.0, 9.0))
    .then(|| cp(t))
}
/// `m.f ?? []`.
fn or_empty(v: V) -> Value {
    if nullish(v) {
        json!([])
    } else {
        cp(v)
    }
}

/// wire.js `egProgress`: each errand's own small numbers, the first sixteen entries.
fn eg_progress(pg: V) -> Value {
    let mut out = Obj::new();
    let Some(Value::Object(pg)) = pg else {
        return Value::Object(out);
    };
    for (k, v) in js_entries(pg).into_iter().take(16) {
        if !lower(k, 1, 12, false) {
            continue;
        }
        let small = |x: &Value| abs_le(Some(x), 1e9);
        let keep = match v {
            Value::String(s) => js_len(s) <= 16,
            Value::Number(_) => small(v),
            Value::Null => true,
            Value::Array(a) => {
                a.len() <= 12
                    && a.iter().all(|x| {
                        small(x)
                            || x.as_array().is_some_and(|y| {
                                y.len() <= 3 && y.iter().all(|z| finite(Some(z)).is_some())
                            })
                    })
            }
            _ => false,
        };
        if keep {
            put(&mut out, k, v.clone());
        }
    }
    Value::Object(out)
}

/// wire.js `egRunW`: a member's run row.
fn eg_run(t: V) -> Option<Value> {
    let i = |k: usize| at(t, k);
    let ok = arr(t).is_some_and(|a| a.len() == 8 || a.len() == 9)
        && id_ok(i(0))
        && int_in(i(1), 0.0, 999.0)
        && int_in(i(2), 0.0, 99_999.0)
        && int_in(i(3), 0.0, 999.0)
        && int_in(i(4), 0.0, 9.0)
        && len_le(i(5), 3)
        && every(i(5), |c| int_in(Some(c), 0.0, 9.0))
        && len_le(i(6), 32)
        && every(i(6), |p| {
            len_is(Some(p), 2)
                && int_in(at(Some(p), 0), 0.0, 99.0)
                && int_in(at(Some(p), 1), 1.0, 3.0)
        })
        && int_in(i(7), -1.0, 199.0)
        && (len_is(t, 8)
            || (len_le(i(8), EG_RUN_REL_MAX) && every(i(8), |w| int_in(Some(w), 1.0, 19_999.0))));
    ok.then(|| cp(t))
}
fn eg_decrees(a: V) -> Option<Value> {
    all_of(a, 9, |p| {
        (len_is(p, 2) && int_in(at(p, 0), 0.0, 31.0) && int_in(at(p, 1), 1.0, 2.0)).then(|| cp(p))
    })
}
fn tally_n(v: V) -> bool {
    int_in(v, 0.0, EG_TALLY_WIRE_MAX)
}
fn subs_unique(rows: &Value) -> bool {
    let subs: Vec<V> = arr(Some(rows))
        .into_iter()
        .flatten()
        .map(|r| at(Some(r), 0))
        .collect();
    unique(&subs)
}
/// wire.js `egChartW`: a Court's damage chart, most dealt first, no member twice.
fn eg_chart(a: V) -> Option<Value> {
    let rows = all_of(a, EG_COMPANY_MAX as usize, |t| {
        let i = |k: usize| at(t, k);
        let ok = len_is(t, 8)
            && id_ok(i(0))
            && int_in(i(1), 1.0, L::GATE_LV_WIRE_MAX as f64)
            && tally_n(i(2))
            && tally_n(i(3))
            && n(i(3)) <= n(i(2))
            && int_in(i(4), 0.0, EG_TALLY_WIRE_MAX)
            && tally_n(i(5))
            && n(i(5)) <= n(i(2))
            && int_in(i(6), 0.0, 99.0)
            && tally_n(i(7));
        ok.then(|| cp(t))
    })?;
    let sorted = arr(Some(&rows)).is_some_and(|r| {
        r.windows(2)
            .all(|w| n(at(Some(&w[1]), 2)) <= n(at(Some(&w[0]), 2)))
    });
    (sorted && subs_unique(&rows)).then_some(rows)
}
/// wire.js `egTalliesW`: `[sub, dealt, healed]`, no member twice.
fn eg_tallies(a: V) -> Option<Value> {
    let rows = all_of(a, EG_COMPANY_MAX as usize, |t| {
        (len_is(t, 3) && id_ok(at(t, 0)) && tally_n(at(t, 1)) && tally_n(at(t, 2))).then(|| cp(t))
    })?;
    subs_unique(&rows).then_some(rows)
}
/// `wg`: at most three Wager words, else [].
fn eg_wager(v: V) -> Value {
    if len_le(v, 3) && every(v, |x| int_in(Some(x), 0.0, 31.0)) {
        cp(v)
    } else {
        json!([])
    }
}

/// `validGateIn`'s `heal` (net/wire.js): each caster by peer id, once, and what it healed.
fn gate_heal(h: V) -> Option<Value> {
    let ok = arr(h).is_some_and(|a| (1..=L::GATE_HEAL_ROWS_MAX as usize).contains(&a.len()))
        && every(h, |t| {
            let t = Some(t);
            len_is(t, 2) && id_ok(at(t, 0)) && int_in(at(t, 1), 1.0, L::GATE_HEAL_WIRE_MAX as f64)
        });
    (ok && subs_unique(h?)).then(|| cp(h))
}

/// `validEgIn` (net/wire.js): a client's breach frame, projected.
pub fn valid_eg_in(m: &Value) -> Value {
    if !obj_like(Some(m)) || !one_of(get(m, "k"), EG_KINDS) {
        return Value::Null;
    }
    obj_or_null(eg_in(m))
}

fn eg_in(m: &Value) -> Option<Obj> {
    let g = |k: &str| get(m, k);
    let k = text(g("k"))?;
    let take = |ok: bool, keys: &[&str]| ok.then(|| with(k, m, keys));
    match k {
        "open" => {
            let site = eg_site(g("site"))?;
            let mut o = take(eg_order(g("z")), &["z"])?;
            put(&mut o, "site", site);
            Some(o)
        }
        "in" => {
            let mut o = take(
                eg_order(g("z")) && int_in(g("lv"), 1.0, L::GATE_LV_WIRE_MAX as f64),
                &["z", "lv"],
            )?;
            if int_in(g("bv"), 0.0, 999.0) {
                put(&mut o, "bv", cp(g("bv")));
            }
            Some(o)
        }
        "down" | "spec" => take(int_in(g("h"), 1.0, EG_HALL), &["h"]),
        "home" | "forsake" | "fell" | "yield" | "tonic" | "pot" | "mast" => take(true, &[]),
        "rz" => take(id_ok(g("to")), &["to"]),
        "hit" => {
            // a blow the game server rolls carries its terms, and a miss goes as nothing
            let terms = if int_in(g("r"), 0.0, 2.0) {
                read_boss_terms(m, n(g("r")))
            } else {
                None
            };
            let ok = int_in(g("i"), 1.0, 1e9)
                && int_in(g("q"), 0.0, 2_147_483_647.0)
                && num_in(g("d"), 0.0, 1e6);
            Some(merge(take(ok, &["i", "q", "d", "r"])?, terms?))
        }
        "pick" => take(int_in(g("v"), 0.0, 199.0), &["v"]),
        "surplus" => take(flag(g("use")), &["use"]),
        "vote" => take(
            text(g("q")).is_some_and(|q| lower(q, 1, 24, true)) && int_in(g("y"), 0.0, 9.0),
            &["q", "y"],
        ),
        "cant" | "buy" => take(int_in(g("i"), 0.0, 2.0), &["i"]),
        "lping" | "ping" => take(
            eg_xz(g("x")) && eg_xz(g("z")) && int_in(g("w"), 0.0, 2.0),
            &["x", "z", "w"],
        ),
        "bequest" => take(int_in(g("v"), 0.0, 99.0), &["v"]),
        "pz" => take(
            int_in(g("i"), 0.0, 5.0) && (is_n(g("a"), 1.0) || is_n(g("a"), -1.0)),
            &["i", "a"],
        ),
        "use" => take(int_in(g("i"), 0.0, 7.0), &["i"]),
        "vt" => take(int_in(g("v"), 0.0, L::BODY_WORD_MAX as f64), &["v"]),
        "clk" => {
            let mut o = take(int_in(g("c"), 0.0, 2_147_483_647.0), &["c"])?;
            if int_in(g("h"), 0.0, 5000.0) {
                put(&mut o, "h", cp(g("h")));
            }
            Some(o)
        }
        "void" => take(eg_order(g("z")), &["z"]),
        "claimed" => {
            let w = if nullish(g("w")) {
                json!(0)
            } else {
                cp(g("w"))
            };
            let ok =
                eg_b(g("b")) && one_of(g("q"), &["w", "x", "v"]) && int_in(Some(&w), 0.0, 19_999.0);
            let mut o = take(ok, &["b", "q"])?;
            put(&mut o, "w", w);
            Some(o)
        }
        "heal" => {
            let h = gate_heal(g("h"))?;
            let mut o = take(true, &[])?;
            put(&mut o, "h", h);
            Some(o)
        }
        "wkpaid" => take(int_in(g("w"), 1.0, 19_999.0), &["w"]),
        _ => None,
    }
}

/// wire.js `egSpecW`: a hall's spec as the room says it, handed on whole.
fn eg_spec(sp: V, h: V) -> Option<Value> {
    let Some(Value::Object(_)) = sp else {
        return None;
    };
    let geo = or_zero(gv(sp, "geo"));
    let ok = gv(sp, "h").and_then(Value::as_f64) == h.and_then(Value::as_f64)
        && int_in(gv(sp, "seed"), 0.0, 4_294_967_295.0)
        && int_in(Some(&geo), 0.0, 8.0);
    // shortcut: serde's JSON text stands in for JSON.stringify's (they differ only in a float's exponent form, so
    // only a spec within a few characters of the bound could be judged otherwise); upgrade if a fixture shows one
    let len = serde_json::to_string(sp?)
        .map(|t| js_len(&t))
        .unwrap_or(usize::MAX);
    (ok && len <= EG_SPEC_WIRE_MAX).then(|| cp(sp))
}

/// `validEgOut` (net/wire.js): a breach frame from the hub or a breach's room, projected for the client.
pub fn valid_eg_out(m: &Value) -> Value {
    if !obj_like(Some(m)) || !one_of(get(m, "k"), EG_OUT_KINDS) {
        return Value::Null;
    }
    let keys: &[&str] = match text(get(m, "k")) {
        Some("call") => &[
            "k", "b", "o", "os", "seed", "op", "rh", "co", "site", "ew", "wg", "sg",
        ],
        Some("st") => &[
            "k", "b", "seed", "egv", "op", "wk", "h", "sg", "sa", "su", "cl", "ca", "hw", "dn",
            "tm", "co", "rd", "rh", "dg", "end", "dc", "nx", "pr", "wg", "td", "sr", "geo", "ms",
            "ca2", "mm", "rp", "sp", "as", "ds", "bb", "site",
        ],
        Some("fall") => &["k", "s", "n", "at", "fin"],
        Some("down") => &["k", "s", "n", "until"],
        Some("ead") => &["k", "a", "r", "at"],
        Some("edie") => &["k", "is", "w", "n", "at"],
        Some("tell") => &[
            "k", "i", "o", "s", "at", "wu", "p", "b", "el", "nm", "ch", "pu", "sp", "on", "ol",
            "y", "sh",
        ],
        _ => &[],
    };
    obj_or_null(eg_out(m).map(|o| order(o, keys)))
}

/// `m.f ?? 0`.
fn or_zero(v: V) -> Value {
    if nullish(v) {
        json!(0)
    } else {
        cp(v)
    }
}
fn one_if(v: V) -> Value {
    json!(if is_n(v, 1.0) { 1 } else { 0 })
}
fn re_or_empty(v: V, hi: usize) -> bool {
    nullish(v) || lower(&js_string(v.unwrap_or(&Value::Null)), 0, hi, false)
}

fn eg_out(m: &Value) -> Option<Obj> {
    let g = |k: &str| get(m, k);
    let k = text(g("k"))?;
    let take = |ok: bool, keys: &[&str]| ok.then(|| with(k, m, keys));
    let q_word = || text(g("q")).is_some_and(|q| lower(q, 1, 24, true));
    match k {
        "call" => {
            let co = eg_company(g("co"), false);
            let site = eg_site(g("site"));
            let ok = eg_b(g("b"))
                && text(g("o")).is_some()
                && id_ok(g("os"))
                && int_in(g("seed"), 0.0, 4_294_967_295.0)
                && gate_ms(g("op"))
                && flag(g("rh"));
            let (co, site) = (co?, site?);
            let mut o = take(ok, &["b", "os", "seed", "op", "rh"])?;
            put(&mut o, "o", sanitize(&cp(g("o"))));
            put(&mut o, "co", co);
            put(&mut o, "site", site);
            put(&mut o, "ew", or0(g("ew"), int_in(g("ew"), 0.0, 999.0)));
            put(&mut o, "wg", eg_wager(g("wg")));
            let sg = text(g("sg")).is_some_and(|s| run(s, 86, 86, b64u));
            put(&mut o, "sg", if sg { cp(g("sg")) } else { json!("") });
            Some(o)
        }
        "st" => {
            let st = eg_stage(m);
            let co = eg_company(g("co"), true);
            let ok = eg_b(g("b"))
                && int_in(g("seed"), 0.0, 4_294_967_295.0)
                && int_in(g("egv"), 1.0, 999.0)
                && gate_ms(g("op"))
                && eg_ms(g("wk"))
                && int_in(g("rd"), 0.0, EG_HALL)
                && flag(g("rh"))
                && int_in(g("dg"), 0.0, 4_294_967_295.0)
                && (nullish(g("end")) || one_of(g("end"), EG_END_WORDS));
            let (st, co) = (st?, co?);
            if !ok {
                return None;
            }
            let dc = eg_decrees(Some(&or_empty(g("dc"))));
            let ms = all_of(Some(&or_empty(g("ms"))), EG_COMPANY_MAX as usize, eg_run);
            let nx = eg_decrees(Some(&or_empty(g("nx"))));
            let mm = all_of(Some(&or_empty(g("mm"))), 8, |q| {
                let ok = len_is(q, 5)
                    && id_ok(at(q, 0))
                    && int_in(at(q, 1), 1.0, EG_HALL)
                    && eg_xz(at(q, 2))
                    && eg_xz(at(q, 3))
                    && (is_s(at(q, 4), "") || id_ok(at(q, 4)));
                ok.then(|| cp(q))
            });
            let as_ = all_of(Some(&or_empty(g("as"))), 8, |a| {
                let ok = len_is(a, 3)
                    && text(at(a, 0)).is_some_and(|s| lower(s, 1, 24, true))
                    && len_le(at(a, 1), 4)
                    && every(at(a, 1), |x| int_in(Some(x), 0.0, 99.0))
                    && gate_ms(at(a, 2));
                ok.then(|| cp(a))
            });
            let ds = eg_tallies(Some(&or_empty(g("ds"))));
            let (geo, rp, sp) = (or_zero(g("geo")), or_zero(g("rp")), or_zero(g("sp")));
            let ok = int_in(Some(&geo), 0.0, 8.0)
                && int_in(Some(&rp), 0.0, 1e8)
                && int_in(Some(&sp), 0.0, 9.0);
            let (dc, nx, ms, mm, as_, ds) = (dc?, nx?, ms?, mm?, as_?, ds?);
            if !ok {
                return None;
            }
            let sr = or_empty(g("sr"));
            let sr_ok = len_le(Some(&sr), 8)
                && every(Some(&sr), |x| {
                    x.as_str().is_some_and(|s| lower(s, 0, 16, false))
                });
            if !sr_ok
                || !re_or_empty(g("pr"), 16)
                || !re_or_empty(g("td"), 16)
                || !re_or_empty(g("ca2"), 8)
            {
                return None;
            }
            let mut o = merge(with("st", m, &["b", "seed", "egv", "op", "wk"]), st);
            for f in ["rd", "rh", "dg"] {
                put(&mut o, f, cp(g(f)));
            }
            put(&mut o, "co", co);
            put(&mut o, "end", cp(g("end").filter(|v| !v.is_null())));
            put(&mut o, "dc", dc);
            put(&mut o, "nx", nx);
            let or_blank = |v: V| if nullish(v) { json!("") } else { cp(v) };
            put(&mut o, "pr", or_blank(g("pr")));
            put(&mut o, "wg", eg_wager(g("wg")));
            put(&mut o, "td", or_blank(g("td")));
            put(&mut o, "sr", sr);
            put(&mut o, "geo", geo);
            put(&mut o, "ms", ms);
            put(&mut o, "ca2", or_blank(g("ca2")));
            put(&mut o, "mm", mm);
            put(&mut o, "rp", rp);
            put(&mut o, "sp", sp);
            put(&mut o, "as", as_);
            put(&mut o, "ds", ds);
            if is_n(g("bb"), 1.0) {
                put(&mut o, "bb", json!(1));
            }
            put(&mut o, "site", eg_site(g("site")).unwrap_or(Value::Null));
            Some(o)
        }
        "sg" => Some(merge(with("sg", m, &[]), eg_stage(m)?)),
        "co" => {
            let co = eg_company(g("co"), true)?;
            let mut o = with("co", m, &[]);
            put(&mut o, "co", co);
            Some(o)
        }
        "fall" | "down" => {
            let when = if k == "fall" { "at" } else { "until" };
            let mut o = take(
                id_ok(g("s")) && text(g("n")).is_some() && gate_ms(g(when)),
                &["s", when],
            )?;
            put(&mut o, "n", sanitize(&cp(g("n"))));
            if k == "fall" {
                put(&mut o, "fin", one_if(g("fin")));
            }
            Some(o)
        }
        "rd" => {
            let dm = if g("dm").is_none() {
                None
            } else {
                eg_chart(g("dm"))
            };
            let gg = or_zero(g("g"));
            let ok = int_in(g("w"), 1.0, EG_HALL)
                && int_in(g("h"), 1.0, EG_HALL)
                && gate_ms(g("at"))
                && int_in(g("cl"), 0.0, EG_COUNT_WIRE_MAX)
                && int_in(Some(&gg), -EG_COUNT_WIRE_MAX, EG_COUNT_WIRE_MAX);
            let mut o = take(ok, &["w", "h", "at", "cl"])?;
            put(&mut o, "g", gg);
            put(&mut o, "v", one_if(g("v")));
            put(&mut o, "cov", one_if(g("cov")));
            if let Some(dm) = dm.filter(|d| !arr(Some(d)).is_some_and(Vec::is_empty)) {
                put(&mut o, "dm", dm);
            }
            Some(o)
        }
        "rcpt" => take(receipt(g("r"), "e1", EG_RECEIPT_WIRE_MAX), &["r"]),
        "end" => {
            let ds = eg_tallies(Some(&or_empty(g("ds")))).unwrap_or_else(|| json!([]));
            let dm = if g("dm").is_none() {
                None
            } else {
                eg_chart(g("dm"))
            };
            let mut o = take(
                one_of(g("why"), EG_END_WORDS) && gate_ms(g("at")),
                &["why", "at"],
            )?;
            put(&mut o, "ds", ds);
            if let Some(dm) = dm.filter(|d| !arr(Some(d)).is_some_and(Vec::is_empty)) {
                put(&mut o, "dm", dm);
            }
            Some(o)
        }
        "no" => take(one_of(g("m"), EG_NO_WORDS), &["m"]),
        "bd" => take(true, &[]),
        "clk" => take(
            int_in(g("c"), 0.0, 2_147_483_647.0) && gate_ms(g("now")),
            &["c", "now"],
        ),
        "spec" => {
            let ok = int_in(g("egv"), 1.0, 999.0) && int_in(g("h"), 1.0, EG_HALL);
            let sp = if ok { eg_spec(g("sp"), g("h")) } else { None }?;
            let mut o = with("spec", m, &["egv", "h"]);
            put(&mut o, "sp", sp);
            Some(o)
        }
        "efs" => {
            let b = all_of(g("b"), EG_WIRE_BODIES_MAX, eg_body);
            let bl = all_of(Some(&or_empty(g("bl"))), EG_WIRE_BLOWS_MAX, |x| {
                eg_blow(x).map(Value::Object)
            });
            let tx = all_of(Some(&or_empty(g("tx"))), EG_WIRE_LIST_MAX, eg_tether);
            let mk = all_of(Some(&or_empty(g("mk"))), EG_WIRE_LIST_MAX, eg_mark);
            let zs = all_of(Some(&or_empty(g("zs"))), EG_WIRE_LIST_MAX, |x| {
                eg_zone(x).map(Value::Object)
            });
            let b = b?;
            let r = eg_radii(g("r"), arr(Some(&b)).map_or(0, Vec::len)).ok()?;
            let (bl, tx, mk, zs) = (bl?, tx?, mk?, zs?);
            let mut o = take(int_in(g("h"), 1.0, EG_HALL) && eg_ms(g("wk")), &["h", "wk"])?;
            put(&mut o, "b", b);
            if let Some(r) = r {
                put(&mut o, "r", r);
            }
            put(&mut o, "bl", bl);
            put(&mut o, "tx", tx);
            put(&mut o, "mk", mk);
            put(&mut o, "pg", eg_progress(g("pg")));
            put(&mut o, "zs", zs);
            Some(o)
        }
        "ead" => {
            let a = all_of(g("a"), 24, eg_body)?;
            let r = eg_radii(g("r"), arr(Some(&a)).map_or(0, Vec::len)).ok()?;
            let mut o = take(gate_ms(g("at")), &["at"])?;
            put(&mut o, "a", a);
            if let Some(r) = r {
                put(&mut o, "r", r);
            }
            Some(o)
        }
        "emv" => {
            let mv = all_of(g("m"), EG_WIRE_BODIES_MAX, |t| {
                let i = |k: usize| at(t, k);
                let ok = len_is(t, 10)
                    && int_in(i(0), 1.0, 1e9)
                    && (1..=4).all(|k| eg_xz(i(k)))
                    && num_in(i(5), 0.0, 30.0)
                    && gate_ms(i(6))
                    && eg_xz(i(7))
                    && eg_xz(i(8))
                    && eg_yaw(i(9));
                ok.then(|| cp(t))
            })?;
            let mut o = with("emv", m, &[]);
            put(&mut o, "m", mv);
            Some(o)
        }
        "ehp" => {
            let h = all_of(g("h"), EG_WIRE_BODIES_MAX, |t| {
                (len_is(t, 2) && int_in(at(t, 0), 1.0, 1e9) && int_in(at(t, 1), 0.0, EG_HP_MAX))
                    .then(|| cp(t))
            })?;
            let mut o = with("ehp", m, &[]);
            put(&mut o, "h", h);
            Some(o)
        }
        "edie" => {
            let ok = arr(g("is")).is_some_and(|a| (1..=EG_WIRE_BODIES_MAX).contains(&a.len()))
                && every(g("is"), |i| int_in(Some(i), 1.0, 1e9))
                && int_in(g("w"), 0.0, 2.0)
                && gate_ms(g("at"));
            let mut o = take(ok, &["is", "w", "at"])?;
            put(&mut o, "n", eg_text(g("n"), 48));
            Some(o)
        }
        "efl" => take(
            int_in(g("i"), 1.0, 1e9) && int_in(g("fl"), 0.0, 65535.0),
            &["i", "fl"],
        ),
        "eb" => Some(merge(with("eb", m, &[]), eg_blow(Some(m))?)),
        "ecut" => {
            let mut o = take(int_in(g("i"), 1.0, 1e9), &["i"])?;
            if safe_int(g("at")).is_some_and(|x| x >= 0) {
                put(&mut o, "at", cp(g("at")));
            }
            Some(o)
        }
        "tell" => {
            let b = eg_blow(Some(m))?;
            Some(merge(take(int_in(g("sh"), 1.0, 400.0), &["sh"])?, b))
        }
        "untell" => take(int_in(g("i"), 1.0, 1e9), &["i"]),
        "etx" => {
            let t = all_of(g("t"), EG_WIRE_LIST_MAX, eg_tether)?;
            let mut o = with("etx", m, &[]);
            put(&mut o, "t", t);
            Some(o)
        }
        "emk" => {
            let mk = all_of(g("m"), EG_WIRE_LIST_MAX, eg_mark)?;
            let mut o = with("emk", m, &[]);
            put(&mut o, "m", mk);
            Some(o)
        }
        "eph" => take(
            int_in(g("i"), 1.0, 1e9) && int_in(g("ph"), 1.0, 3.0),
            &["i", "ph"],
        ),
        "efell" => {
            let mut o = take(int_in(g("i"), 1.0, 1e9) && gate_ms(g("at")), &["i", "at"])?;
            put(&mut o, "n", eg_text(g("n"), 48));
            Some(o)
        }
        "eob" => take(
            int_in(g("i"), 1.0, 1e9) && int_in(g("st"), 0.0, 99.0) && gate_ms(g("at")),
            &["i", "st", "at"],
        ),
        "ez" => Some(merge(with("ez", m, &[]), eg_zone(Some(m))?)),
        "esay" => {
            let mut o = take(one_of(g("w"), EG_SAY_KEYS), &["w"])?;
            put(&mut o, "n", eg_text(g("n"), 48));
            put(&mut o, "t", eg_text(g("t"), 48));
            if len_le(g("s"), 8) && every(g("s"), |x| id_ok(Some(x))) {
                put(&mut o, "s", cp(g("s")));
            }
            Some(o)
        }
        "egust" => {
            let ok = gate_ms(g("at"))
                && abs_le(g("dx"), 1.0)
                && abs_le(g("dz"), 1.0)
                && num_in(g("v"), 0.0, 10.0)
                && int_in(g("ms"), 0.0, 5000.0);
            take(ok, &["at", "dx", "dz", "v", "ms"])
        }
        "edark" | "erail" => take(gate_ms(g("until")), &["until"]),
        "ebridge" => {
            let ok = int_in(g("h"), 1.0, EG_HALL)
                && int_in(g("g"), 0.0, L::EG_GAP_WIRE_MAX as f64)
                && gate_ms(g("at"))
                && gate_ms(g("until"))
                && n(g("until")) > n(g("at"))
                && n(g("until")) - n(g("at")) <= L::EG_SB_WIRE_MS as f64
                && id_ok(g("s"));
            let mut o = take(ok, &["h", "g", "at", "until", "s"])?;
            put(&mut o, "n", eg_text(g("n"), 48));
            Some(o)
        }
        "offer" => {
            let nn = or_zero(g("n"));
            let ok = len_le(g("v"), 6)
                && every(g("v"), |c| int_in(Some(c), 0.0, 199.0))
                && int_in(Some(&nn), 0.0, 9.0);
            let mut o = take(ok, &["v"])?;
            put(&mut o, "n", nn);
            Some(o)
        }
        "ask" => {
            let ok = q_word()
                && len_le(g("o"), 4)
                && every(g("o"), |x| int_in(Some(x), 0.0, 99.0))
                && gate_ms(g("until"));
            take(ok, &["q", "o", "until"])
        }
        "asked" => take(q_word() && int_in(g("r"), -1.0, 9.0), &["q", "r"]),
        "tally" => take(
            q_word() && len_le(g("v"), 8) && every(g("v"), |x| int_in(Some(x), 0.0, 9.0)),
            &["q", "v"],
        ),
        "egot" => {
            if !one_of(g("w"), EG_GOT_WORDS) {
                return None;
            }
            if is_s(g("w"), "page") {
                take(int_in(g("p"), 0.0, 29.0), &["w", "p"])
            } else {
                take(true, &["w"])
            }
        }
        "run" => {
            let r = eg_run(g("r"))?;
            let mut o = with("run", m, &[]);
            put(&mut o, "r", r);
            Some(o)
        }
        "rise" => {
            let ok = id_ok(g("s"))
                && finite(g("p")).is_some_and(|p| p > 0.0 && p <= 1.0)
                && eg_xz(g("x"))
                && eg_xz(g("z"))
                && int_in(g("h"), 1.0, EG_HALL);
            let mut o = take(ok, &["s", "p", "x", "z", "h"])?;
            if text(g("by")).is_some_and(|s| !s.is_empty()) {
                put(&mut o, "by", eg_text(g("by"), 48));
            }
            Some(o)
        }
        "eping" => {
            let mut o = take(
                id_ok(g("s")) && eg_xz(g("x")) && eg_xz(g("z")) && int_in(g("w"), 0.0, 2.0),
                &["s", "x", "z", "w"],
            )?;
            put(&mut o, "wit", one_if(g("wit")));
            Some(o)
        }
        "pz" => {
            let ok = len_is(g("st"), 6)
                && every(g("st"), |h| int_in(Some(h), 0.0, 11.0))
                && int_in(g("f"), 0.0, 99.0)
                && int_in(g("lit"), 0.0, 6.0);
            let mut o = take(ok, &["st", "f", "lit"])?;
            put(&mut o, "ok", one_if(g("ok")));
            put(&mut o, "x", one_if(g("x")));
            put(&mut o, "by", eg_text(g("by"), 48));
            Some(o)
        }
        "eheal" => {
            let mut o = take(num_in(g("p"), -1.0, 1.0), &["p"])?;
            let why = text(g("why")).is_some_and(|w| lower(w, 0, 12, false));
            put(&mut o, "why", if why { cp(g("why")) } else { json!("") });
            Some(o)
        }
        "toll" => take(
            int_in(g("q"), 1.0, L::EG_TOLL_WIRE_MAX as f64) && int_in(g("h"), 1.0, EG_HALL),
            &["q", "h"],
        ),
        "eland" => take(
            int_in(g("i"), 1.0, 1e9) && int_in(g("d"), 0.0, EG_HP_MAX),
            &["i", "d"],
        ),
        "efair" => take(one_of(g("w"), EG_FAIR_WIRE_WORDS), &["w"]),
        _ => None,
    }
}
