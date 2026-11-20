//! The directed family of the wire's laws, ported from the JS one function at a time (see law/mod.rs): the frames one
//! socket sends another (trade, cast, card, page, duel, wed, wild), the referees' words back, and the parked team's.

use super::num;
use crate::relay::limits as l;
use crate::relay::{finite, integer, is_object, js_len, safe_int};
use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

/// `wire.js` WORD_MAX: a report's and a word's number, at most.
const WORD_MAX: f64 = 2_147_483_647.0;
/// `refereeHealthShare.js` HEALTH_SHARE_WHOLE: a pool's whole, in parts.
const HEALTH_SHARE_WHOLE: f64 = 10_000.0;
/// `pvpVitals.js` DECLARES_PER_REPORT and DECLARE_MAX (DECLARE.kit + the kit's eleven spells - 1).
const DECLARES_PER_REPORT: usize = 8;
const DECLARE_MAX: f64 = 20.0;
/// `wire.js` PARTY_LOC_MAX: sanitizeLabel's default bound.
const PARTY_LOC_MAX: usize = 32;
/// `wire.js` PARK_KIND_DEPLOYED and PARK_TIERS.
const PARK_KIND_DEPLOYED: f64 = 2.0;
const PARK_TIERS: [f64; 5] = [0.0, 25.0, 50.0, 75.0, 90.0];
const TRADE_KINDS: [&str; 8] = [
    "ask", "yes", "no", "offer", "lock", "confirm", "commit", "cancel",
];
const TRADE_WHY: [&str; 7] = [
    "declined",
    "cancelled",
    "left",
    "busy",
    "timeout",
    "range",
    "refused",
];
const CAST_SETTINGS: [&str; 11] = [
    "durationBase",
    "durationMod",
    "durationPerLevel",
    "chanceBase",
    "chanceMod",
    "chancePerLevel",
    "magnitudeBaseLow",
    "magnitudeBaseHigh",
    "magnitudeLevelBase",
    "magnitudeLevelHigh",
    "magnitudePerLevel",
];
const DUEL_KINDS: [&str; 8] = [
    "ask", "yes", "no", "start", "cancel", "strike", "spell", "end",
];
const DUEL_WHY: [&str; 11] = [
    "declined",
    "cancelled",
    "busy",
    "timeout",
    "range",
    "outdoors",
    "left",
    "dead",
    "draw",
    "fell",
    "yield",
];
const DUEL_BLOWS: [&str; 2] = ["melee", "arrow"];
const DUEL_SWINGS: [&str; 6] = [
    "StrikeUp",
    "StrikeDownRight",
    "StrikeDownLeft",
    "StrikeDown",
    "StrikeLeft",
    "StrikeRight",
];
const DUEL_REF_KINDS: [&str; 4] = ["bout", "hp", "end", "no"];
const WED_KINDS: [&str; 4] = ["ask", "yes", "no", "done"];
const WED_WHY: [&str; 8] = [
    "declined",
    "busy",
    "temple",
    "house",
    "wed",
    "timeout",
    "cancelled",
    "refused",
];
const WILD_KINDS: [&str; 10] = [
    "strike", "spell", "worn", "pick", "zone", "fall", "take", "helm", "shot", "board",
];
const WILD_DIRECTED: [&str; 4] = ["strike", "spell", "worn", "shot"];
const WILD_OUT_KINDS: [&str; 6] = ["ri", "rm", "got", "no", "gone", "cr"];
const WILD_REF_KINDS: [&str; 11] = [
    "hp", "fell", "rc", "hull", "wreck", "wc", "down", "grace", "flag", "bar", "vil",
];
const WILD_BLOW_SID: &str = "wildzone";
const WDUN_IN: [&str; 7] = ["hi", "in", "out", "here", "die", "gk", "fk"];

// ── the JS's small readers ─────────────────────────────────────────────────────────────────────────────────────────

fn f(v: i64) -> f64 {
    v as f64
}

/// `Number.isInteger(v) && v >= lo && v <= hi`.
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    integer(v).is_some_and(|x| x >= lo && x <= hi)
}

/// `v === n` for a number `n`.
fn is_n(v: Option<&Value>, n: f64) -> bool {
    v.and_then(Value::as_f64) == Some(n)
}

/// `v === 0 || v === 1`.
fn bit(v: Option<&Value>) -> bool {
    is_n(v, 0.0) || is_n(v, 1.0)
}

/// The string `v` holds when it is one of `list` (`list.includes(v)`).
fn one_of<'a>(v: Option<&'a Value>, list: &[&str]) -> Option<&'a str> {
    v.and_then(Value::as_str).filter(|s| list.contains(s))
}

/// A string matching `^[class]{lo,hi}$` for an ASCII class.
fn ascii_word(v: Option<&Value>, lo: usize, hi: usize, ok: fn(u8) -> bool) -> Option<&str> {
    let s = v?.as_str()?;
    (s.len() >= lo && s.len() <= hi && s.bytes().all(ok)).then_some(s)
}

/// `wire.js` ID_RE: `^[A-Za-z0-9_-]{4,40}$`.
fn id_of(v: Option<&Value>) -> Option<&str> {
    ascii_word(v, 4, 40, |b| {
        b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
    })
}

/// TRADE_SID_RE, DUEL_SID_RE and WILD_ID_RE, one alphabet: `^[A-Za-z0-9]{6,16}$`.
fn sid_of(v: Option<&Value>) -> Option<&str> {
    ascii_word(v, 6, 16, |b| b.is_ascii_alphanumeric())
}

/// PARK_CHAR_RE: `^[A-Za-z0-9-]{8,64}$`.
fn char_of(v: Option<&Value>) -> Option<&str> {
    ascii_word(v, 8, 64, |b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A field's value, `undefined` read as null (only ever called on a field the law has checked).
fn got(o: &Obj, k: &str) -> Value {
    o.get(k).cloned().unwrap_or(Value::Null)
}

/// `Array.isArray(p) && p.length === n && p.every(finite)`, the numbers.
fn finite_list(v: Option<&Value>, n: usize) -> Option<Vec<f64>> {
    let a = v?.as_array()?;
    if a.len() != n {
        return None;
    }
    a.iter().map(|x| finite(Some(x))).collect()
}

/// `!it || typeof it !== 'object' || Array.isArray(it)` refused: a list of plain objects, `min..=max` long.
fn plain_list(v: Option<&Value>, min: usize, max: usize) -> Option<&Value> {
    let a = v?.as_array()?;
    (a.len() >= min && a.len() <= max && a.iter().all(|it| is_object(Some(it)))).then_some(v?)
}

/// JavaScript's `\s` (and `.trim()`'s set): WhiteSpace and LineTerminator.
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

/// `.replace(/\s+/g, ' ').trim()`.
fn collapse_trim(s: &str) -> String {
    s.split(js_space)
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A core law's string answer, '' when it gives none.
fn text_of(v: Value) -> String {
    match v {
        Value::String(s) => s,
        _ => String::new(),
    }
}

/// `wire.js` sanitizeLabel(text, max) with the filter on: printable ASCII, spaces collapsed, trimmed, cut, and ''
/// when the name filter catches it.
fn sanitize_label(text: &str, max: usize) -> String {
    let kept: String = text.chars().filter(|c| (' '..='~').contains(c)).collect();
    let s = collapse_trim(&kept);
    let s = s.get(..max.min(s.len())).unwrap_or("").trim_matches(' ');
    if s.is_empty() || super::core::name_allowed(&Value::from(s)) != Value::Bool(true) {
        return String::new();
    }
    s.to_string()
}

/// `wire.js` wordsLine: a line of a player's words, visible characters only, whitespace one space, trimmed, masked.
fn words_line(line: &str) -> String {
    let seen = text_of(super::core::visible_text(&Value::from(
        line.replace('\t', " "),
    )));
    text_of(super::core::mask_text(&Value::from(collapse_trim(&seen))))
}

/// `Math.hypot` as V8 computes it: scaled by the largest, Kahan-summed, so the quotients match to the bit.
fn js_hypot(xs: &[f64]) -> f64 {
    let max = xs.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0.0_f64, 0.0_f64);
    for x in xs {
        let n = x.abs() / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

/// `String(n).length` for a finite number, JavaScript's Number::toString.
fn num_len(x: f64) -> usize {
    if x == 0.0 || !x.is_finite() {
        return if x.is_finite() { 1 } else { 4 };
    }
    let e = format!("{:e}", x.abs());
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let k = mant.bytes().filter(u8::is_ascii_digit).count() as i64;
    let n = exp.parse::<i64>().unwrap_or(0) + 1;
    let len = if k <= n && n <= 21 {
        n
    } else if 0 < n && n <= 21 {
        k + 1
    } else if -6 < n && n <= 0 {
        2 - n + k
    } else {
        (if k == 1 { 1 } else { k + 1 }) + 2 + (n - 1).unsigned_abs().to_string().len() as i64
    };
    usize::from(x < 0.0) + len as usize
}

/// `JSON.stringify(s).length` for a string.
fn str_json_len(s: &str) -> usize {
    2 + s
        .encode_utf16()
        .map(|u| match u {
            0x22 | 0x5c | 0x08 | 0x09 | 0x0a | 0x0c | 0x0d => 2,
            0..=0x1f => 6,
            _ => 1,
        })
        .sum::<usize>()
}

/// `JSON.stringify(v).length`: the size caps the trade, duel and wild data are held to.
fn json_len(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(b) => 4 + usize::from(!b),
        Value::Number(n) => num_len(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => str_json_len(s),
        Value::Array(a) => 2 + a.iter().map(json_len).sum::<usize>() + a.len().saturating_sub(1),
        Value::Object(o) => {
            2 + o
                .iter()
                .map(|(k, v)| str_json_len(k) + 1 + json_len(v))
                .sum::<usize>()
                + o.len().saturating_sub(1)
        }
    }
}

fn fits(out: Obj, max: i64) -> Value {
    let v = Value::Object(out);
    if json_len(&v) as i64 > max {
        Value::Null
    } else {
        v
    }
}

// ── trade ──────────────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` validTradeData: a trade frame's data, projected to exactly what its kind carries, or null.
pub fn valid_trade_data(v: &Value) -> Value {
    trade(v).map_or(Value::Null, |o| fits(o, l::TRADE_DATA_MAX))
}

fn trade(v: &Value) -> Option<Obj> {
    let d = v.as_object()?;
    let k = one_of(d.get("k"), &TRADE_KINDS)?;
    let to = id_of(d.get("to"))?;
    let s = sid_of(d.get("s"))?;
    let mut out = Obj::new();
    out.insert("to".into(), to.into());
    out.insert("k".into(), k.into());
    out.insert("s".into(), s.into());
    let rev = |key: &str| int_in(d.get(key), 0.0, f(l::TRADE_REV_MAX)).then(|| got(d, key));
    let items = || plain_list(d.get("items"), 0, l::TRADE_ITEMS_MAX as usize).cloned();
    let gold = || match d.get("g") {
        None | Some(Value::Null) => Some(json!(0)),
        g => int_in(g, 0.0, f(l::TRADE_GOLD_MAX)).then(|| got(d, "g")),
    };
    match k {
        "offer" => {
            out.insert("r".into(), rev("r")?);
            out.insert("items".into(), items()?);
            out.insert("g".into(), gold()?);
        }
        "lock" => {
            let (r, o) = (rev("r")?, rev("o")?);
            if !bit(d.get("l")) {
                return None;
            }
            out.insert("r".into(), r);
            out.insert("o".into(), o);
            out.insert("l".into(), got(d, "l"));
        }
        "confirm" => {
            out.insert("r".into(), rev("r")?);
            out.insert("o".into(), rev("o")?);
        }
        "commit" => {
            out.insert("r".into(), rev("r")?);
            out.insert("o".into(), rev("o")?);
            out.insert("items".into(), items()?);
            out.insert("g".into(), gold()?);
        }
        "cancel" if d.contains_key("why") => {
            out.insert("why".into(), one_of(d.get("why"), &TRADE_WHY)?.into());
        }
        _ => {}
    }
    Some(out)
}

// ── cast ───────────────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` validCastData: a cast frame's data, `{ to, level, spell }`, or null.
pub fn valid_cast_data(v: &Value) -> Value {
    cast(v).unwrap_or(Value::Null)
}

fn cast(v: &Value) -> Option<Value> {
    let d = v.as_object()?;
    let to = id_of(d.get("to"))?;
    if !int_in(d.get("level"), 1.0, f(l::CAST_LEVEL_MAX)) {
        return None;
    }
    let spell = cast_spell_of(d.get("spell"), &[1.0, 2.0])?;
    Some(json!({ "to": to, "level": got(d, "level"), "spell": spell }))
}

/// `wire.js` castSpellOf: a spell record through the cast frame's law, or null.
fn cast_spell_of(sp: Option<&Value>, range_types: &[f64]) -> Option<Value> {
    let sp = sp?.as_object()?;
    if !int_in(sp.get("element"), 0.0, 4.0) {
        return None;
    }
    let rt = sp.get("rangeType").and_then(Value::as_f64)?;
    if !range_types.contains(&rt) {
        return None;
    }
    let icon = match sp.get("icon") {
        None | Some(Value::Null) => json!(0),
        i if int_in(i, 0.0, f(l::CAST_ICON_MAX)) => got(sp, "icon"),
        _ => return None,
    };
    let list = sp.get("effects")?.as_array()?;
    if list.is_empty() || list.len() > l::CAST_EFFECTS_MAX as usize {
        return None;
    }
    let mut effects = Vec::new();
    for e in list {
        let e = e.as_object()?;
        if !int_in(e.get("type"), 0.0, 44.0) || !int_in(e.get("subType"), -1.0, 255.0) {
            return None;
        }
        let mut out = Obj::new();
        out.insert("type".into(), got(e, "type"));
        out.insert("subType".into(), got(e, "subType"));
        for k in CAST_SETTINGS {
            let v = match e.get(k) {
                None | Some(Value::Null) => json!(0),
                Some(v) => v.clone(),
            };
            if !int_in(Some(&v), 0.0, f(l::CAST_SETTING_MAX)) {
                return None;
            }
            out.insert(k.into(), v);
        }
        effects.push(Value::Object(out));
    }
    let name = match sp.get("name").and_then(Value::as_str) {
        Some(n) => {
            let s = sanitize_label(n, PARTY_LOC_MAX);
            s.get(..(l::CAST_NAME_MAX as usize).min(s.len()))
                .unwrap_or("")
                .to_string()
        }
        None => String::new(),
    };
    Some(json!({
        "name": name,
        "element": got(sp, "element"),
        "rangeType": got(sp, "rangeType"),
        "icon": icon,
        "effects": effects,
    }))
}

// ── card and page ──────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` validCardData: `{ to, ask: true }` or `{ to, card }`, exactly one of the two, or null.
pub fn valid_card_data(v: &Value) -> Value {
    card_data(v).unwrap_or(Value::Null)
}

fn card_data(v: &Value) -> Option<Value> {
    let d = v.as_object()?;
    let to = id_of(d.get("to"))?;
    if d.get("ask") == Some(&Value::Bool(true)) && !d.contains_key("card") {
        return Some(json!({ "to": to, "ask": true }));
    }
    if d.contains_key("ask") || !d.contains_key("card") {
        return None;
    }
    Some(json!({ "to": to, "card": valid_card(d.get("card"))? }))
}

/// `wire.js` validCard: `{ level, attrs[8], vitals[3], look }`, every number inside its bound, or null.
fn valid_card(c: Option<&Value>) -> Option<Value> {
    let c = c?.as_object()?;
    if !int_in(c.get("level"), 1.0, f(l::CARD_LEVEL_MAX)) {
        return None;
    }
    let bounded = |key: &str, n: i64, max: i64| {
        let a = c.get(key)?.as_array()?;
        (a.len() as i64 == n && a.iter().all(|v| int_in(Some(v), 0.0, f(max)))).then(|| got(c, key))
    };
    let attrs = bounded("attrs", l::CARD_ATTRS, l::CARD_STAT_MAX)?;
    let vitals = bounded("vitals", l::CARD_VITALS, l::CARD_VITAL_MAX)?;
    let look = c.get("look").filter(|v| is_object(Some(v)))?;
    Some(json!({
        "level": got(c, "level"),
        "attrs": attrs,
        "vitals": vitals,
        "look": super::core::valid_look(look),
    }))
}

/// `wire.js` validPageData: `{ to, page }`, the page through pageLaw, or null.
pub fn valid_page_data(v: &Value) -> Value {
    page_data(v).unwrap_or(Value::Null)
}

fn page_data(v: &Value) -> Option<Value> {
    let d = v.as_object()?;
    let to = id_of(d.get("to"))?;
    Some(json!({ "to": to, "page": valid_page(d.get("page"))? }))
}

/// `wire.js` pageLaw's page (validPage): its head and lines cleaned and laid out, or null.
fn valid_page(p: Option<&Value>) -> Option<Value> {
    let p = p?.as_object()?;
    let head = p.get("head")?.as_str()?;
    let raw: Vec<&str> = p
        .get("lines")?
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    let head = words_line(head);
    if js_len(&head) > l::PAGE_HEAD_MAX as usize {
        return None;
    }
    let cleaned: Vec<String> = raw.into_iter().map(words_line).collect();
    if cleaned
        .iter()
        .any(|x| js_len(x) > l::PAGE_LINE_MAX as usize)
    {
        return None;
    }
    // foldBlankLines: a run of blank lines one, none at either end
    let mut lines: Vec<String> = Vec::new();
    for x in cleaned {
        if x.is_empty() && lines.last().is_none_or(String::is_empty) {
            continue;
        }
        lines.push(x);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    if lines.is_empty() || lines.len() > l::PAGE_LINES_MAX as usize {
        return None;
    }
    Some(json!({ "head": head, "lines": lines }))
}

// ── duel ───────────────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` duelPoint and wildPoint (one law): `[x, y, z]` inside the world, or null.
fn point(v: Option<&Value>) -> Option<Value> {
    let p = finite_list(v, 3)?;
    let (b, yb) = (f(l::POSE_BOUND), f(l::POSE_Y_BOUND));
    if p[0].abs() > b || p[2].abs() > b || p[1].abs() > yb {
        return None;
    }
    v.cloned()
}

/// `wire.js` duelWeapon: `{ t, m, c }`, or null.
fn duel_weapon(v: Option<&Value>) -> Option<Value> {
    let w = v?.as_object()?;
    let ok = int_in(w.get("t"), 0.0, f(l::DUEL_TEMPLATE_MAX))
        && int_in(w.get("m"), 0.0, f(l::DUEL_MATERIAL_MAX))
        && int_in(w.get("c"), 0.0, 100.0);
    ok.then(|| json!({ "t": got(w, "t"), "m": got(w, "m"), "c": got(w, "c") }))
}

/// `wire.js` validDuelData: a duel frame's data, projected to exactly what its kind carries, or null.
pub fn valid_duel_data(v: &Value) -> Value {
    v.as_object()
        .and_then(duel)
        .map_or(Value::Null, Value::Object)
}

fn duel(d: &Obj) -> Option<Obj> {
    let k = one_of(d.get("k"), &DUEL_KINDS)?;
    let to = id_of(d.get("to"))?;
    let s = sid_of(d.get("s"))?;
    let mut out = Obj::new();
    out.insert("to".into(), to.into());
    out.insert("k".into(), k.into());
    out.insert("s".into(), s.into());
    let seq = |key: &str| int_in(d.get(key), 1.0, f(l::DUEL_SEQ_MAX));
    let dmg = || int_in(d.get("d"), 0.0, f(l::DUEL_DMG_MAX));
    match k {
        "start" => {
            out.insert("c".into(), point(d.get("c"))?);
        }
        "cancel" | "end" => {
            if !d.contains_key("why") {
                return (k != "end").then_some(out);
            }
            out.insert("why".into(), one_of(d.get("why"), &DUEL_WHY)?.into());
        }
        "strike" => {
            let p = point(d.get("p"));
            let by = one_of(d.get("by"), &DUEL_BLOWS);
            let (Some(p), Some(by), true, true) = (p, by, seq("n"), dmg()) else {
                return None;
            };
            out.insert("n".into(), got(d, "n"));
            out.insert("by".into(), by.into());
            out.insert("p".into(), p);
            out.insert("d".into(), got(d, "d"));
            if !matches!(d.get("w"), None | Some(Value::Null)) {
                out.insert("w".into(), duel_weapon(d.get("w"))?);
            }
            if d.contains_key("sw") {
                out.insert("sw".into(), one_of(d.get("sw"), &DUEL_SWINGS)?.into());
            }
            if d.contains_key("at") {
                if !int_in(d.get("at"), 0.0, f(l::DUEL_DRAW_MS_MAX)) {
                    return None;
                }
                out.insert("at".into(), got(d, "at"));
            }
        }
        "spell" => {
            let p = point(d.get("p"));
            let (Some(p), true, true) = (p, seq("n"), dmg()) else {
                return None;
            };
            if d.contains_key("el") && !int_in(d.get("el"), 0.0, f(l::PVP_ELEMENTS - 1)) {
                return None;
            }
            if d.contains_key("c") && !seq("c") {
                return None;
            }
            out.insert("n".into(), got(d, "n"));
            out.insert("p".into(), p);
            out.insert("d".into(), got(d, "d"));
            for key in ["el", "c"] {
                if d.contains_key(key) {
                    out.insert(key.into(), got(d, key));
                }
            }
        }
        _ => {}
    }
    (json_len(&Value::Object(out.clone())) as i64 <= l::DUEL_DATA_MAX).then_some(out)
}

/// `wire.js` duelRefVitals: `[[id, hp, max], [id, hp, max]]`, two fighters, `hp` held to `max`, or null.
fn duel_ref_vitals(v: Option<&Value>) -> Option<Value> {
    let h = v?.as_array()?;
    if h.len() != 2 {
        return None;
    }
    let mut out = Vec::new();
    for e in h {
        let e = e.as_array()?;
        if e.len() != 3 {
            return None;
        }
        let id = id_of(e.first())?;
        let max = f(l::CARD_VITAL_MAX);
        if !int_in(e.get(1), 0.0, max) || !int_in(e.get(2), 1.0, max) {
            return None;
        }
        let (hp, top) = (integer(e.get(1))?, integer(e.get(2))?);
        out.push((id, json!([id, num(hp.min(top)), e.get(2)])));
    }
    if out[0].0 == out[1].0 {
        return None;
    }
    Some(Value::Array(out.into_iter().map(|(_, v)| v).collect()))
}

/// `wire.js` validDuelRefOut: the referee's word on a duel (`bout`, `hp`, `end`, `no`), projected, or null.
pub fn valid_duel_ref_out(v: &Value) -> Value {
    duel_ref(v).unwrap_or(Value::Null)
}

fn duel_ref(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if m.get("t").and_then(Value::as_str) != Some("dref") {
        return None;
    }
    let k = one_of(m.get("k"), &DUEL_REF_KINDS)?;
    let s = sid_of(m.get("s"))?;
    let vmax = f(l::CARD_VITAL_MAX);
    match k {
        "bout" => {
            let h = duel_ref_vitals(m.get("h"));
            let op = id_of(m.get("op"))?;
            if !int_in(m.get("ms"), 0.0, 60_000.0) {
                return None;
            }
            Some(json!({ "k": "bout", "s": s, "op": op, "ms": got(m, "ms"), "h": h? }))
        }
        "hp" => {
            let h = duel_ref_vitals(m.get("h"));
            let (by, to) = (id_of(m.get("by"))?, id_of(m.get("to"))?);
            if !int_in(m.get("d"), 0.0, vmax) || !int_in(m.get("r"), 0.0, 2.0) {
                return None;
            }
            Some(
                json!({ "k": "hp", "s": s, "by": by, "to": to, "d": got(m, "d"), "r": got(m, "r"), "h": h? }),
            )
        }
        "end" => {
            let w = m.get("w").and_then(Value::as_str)?;
            if !w.is_empty() && id_of(m.get("w")).is_none() {
                return None;
            }
            let why = one_of(m.get("why"), &DUEL_WHY)?;
            let mut out = json!({ "k": "end", "s": s, "w": w, "why": why });
            if m.contains_key("rc") {
                let rc = m.get("rc").and_then(Value::as_str)?;
                if rc.is_empty() || js_len(rc) > l::DUEL_REF_RECEIPT_MAX as usize {
                    return None;
                }
                out["rc"] = rc.into();
            }
            Some(out)
        }
        _ => Some(json!({ "k": "no", "s": s, "why": one_of(m.get("why"), &DUEL_WHY)? })),
    }
}

/// `wire.js` validWedData: `{ to, k, s }` and, on a `no` alone, its `why`, or null.
pub fn valid_wed_data(v: &Value) -> Value {
    wed(v).unwrap_or(Value::Null)
}

fn wed(v: &Value) -> Option<Value> {
    let d = v.as_object()?;
    let k = one_of(d.get("k"), &WED_KINDS)?;
    let to = id_of(d.get("to"))?;
    let s = sid_of(d.get("s"))?;
    let mut out = json!({ "to": to, "k": k, "s": s });
    if d.contains_key("why") {
        if k != "no" {
            return None;
        }
        out["why"] = one_of(d.get("why"), &WED_WHY)?.into();
    }
    Some(out)
}

// ── the open zone ──────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` validWildData: a wild frame's data, projected to exactly what its kind carries, or null.
pub fn valid_wild_data(v: &Value) -> Value {
    wild(v).map_or(Value::Null, |o| fits(o, l::WILD_DATA_MAX))
}

fn wild(v: &Value) -> Option<Obj> {
    let d = v.as_object()?;
    let k = one_of(d.get("k"), &WILD_KINDS)?;
    let mut out = Obj::new();
    let mut put = |key: &str, v: Value| {
        out.insert(key.into(), v);
    };
    match k {
        "strike" | "spell" => {
            // the duel's blow, projected under a sid no duel mints, the sid then dropped
            let mut blow = d.clone();
            blow.insert("s".into(), WILD_BLOW_SID.into());
            let mut b = duel(&blow)?;
            b.shift_remove("s"); // shift, not swap: the keys keep the JS order
            return Some(b);
        }
        "worn" => {
            let to = id_of(d.get("to"))?;
            let s = sid_of(d.get("s"))?;
            let it = plain_list(d.get("items"), 0, l::WILD_ITEMS_MAX as usize)?;
            put("to", to.into());
            put("k", "worn".into());
            put("s", s.into());
            put("items", it.clone());
        }
        "zone" => {
            if !bit(d.get("z")) || (d.contains_key("fl") && !bit(d.get("fl"))) {
                return None;
            }
            let on = is_n(d.get("z"), 1.0);
            put("k", "zone".into());
            put("z", got(d, "z"));
            if !on && is_n(d.get("dd"), 1.0) {
                put("dd", json!(1));
            }
            if on && d.contains_key("fl") {
                put("fl", got(d, "fl"));
            }
            for key in ["ed", "sf"] {
                if on && is_n(d.get(key), 1.0) {
                    put(key, json!(1));
                }
            }
        }
        "helm" => {
            let hl = integer(d.get("hl")).filter(|x| (-1.0..=4.0).contains(x))?;
            let ok = int_in(d.get("t"), 100.0, f(l::SEA_TOUGH_WIRE_MAX))
                && int_in(
                    d.get("u"),
                    if hl >= 0.0 { 1.0 } else { 0.0 },
                    2_147_483_647.0,
                )
                && int_in(d.get("h"), 0.0, 1000.0);
            if !ok {
                return None;
            }
            put("k", "helm".into());
            for key in ["hl", "t", "u", "h"] {
                put(key, got(d, key));
            }
        }
        "shot" => {
            let to = id_of(d.get("to"))?;
            let max = f(l::SEA_SHOT_MAX);
            if !int_in(d.get("d"), 0.0, max) || !int_in(d.get("s"), 0.0, max) || !bit(d.get("f")) {
                return None;
            }
            put("to", to.into());
            put("k", "shot".into());
            for key in ["d", "s", "f"] {
                put(key, got(d, key));
            }
        }
        _ => {
            let r = sid_of(d.get("r"))?;
            put("k", k.into());
            put("r", r.into());
            match k {
                "board" => {}
                "pick" => {
                    let w = integer(d.get("w"))
                        .filter(|x| *x >= -1.0 && *x <= f(l::WILD_ITEMS_MAX - 1))?;
                    put("w", got(d, "w"));
                    if d.contains_key("t") || d.contains_key("m") {
                        if w < 0.0
                            || !int_in(d.get("t"), 0.0, 65535.0)
                            || !int_in(d.get("m"), 0.0, 65535.0)
                        {
                            return None;
                        }
                        put("t", got(d, "t"));
                        put("m", got(d, "m"));
                    }
                }
                "fall" => {
                    let p = point(d.get("p"))?;
                    let items = plain_list(d.get("items"), 1, l::WILD_ITEMS_MAX as usize)?;
                    if !bit(d.get("last")) {
                        return None;
                    }
                    let o = d.get("o").and_then(Value::as_str)?;
                    if o.is_empty() || js_len(o) > l::WILD_ORDER_MAX as usize {
                        return None;
                    }
                    put("p", p);
                    put("items", items.clone());
                    put("last", got(d, "last"));
                    put("o", o.into());
                }
                _ => {
                    let ok = int_in(d.get("i"), 0.0, f(l::WILD_REMAINS_ITEMS_MAX - 1))
                        && int_in(d.get("n"), 1.0, f(l::WILD_STACK_MAX));
                    if !ok {
                        return None;
                    }
                    put("i", got(d, "i"));
                    put("n", got(d, "n"));
                }
            }
        }
    }
    Some(out)
}

/// `wire.js` wildDirected over validWildData: whether the projected frame names one socket, or null when refused.
pub fn wild_directed(v: &Value) -> Value {
    match valid_wild_data(v) {
        Value::Object(o) => Value::Bool(one_of(o.get("k"), &WILD_DIRECTED).is_some()),
        _ => Value::Null,
    }
}

/// `wire.js` validWildOut: a room's word on its remains (`ri`, `rm`, `got`, `no`, `gone`, `cr`), projected, or null.
pub fn valid_wild_out(v: &Value) -> Value {
    wild_out(v).unwrap_or(Value::Null)
}

fn wild_out(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let k = one_of(m.get("k"), &WILD_OUT_KINDS)?;
    let r = sid_of(m.get("r"))?;
    let slot = |key: &str| int_in(m.get(key), 0.0, f(l::WILD_REMAINS_ITEMS_MAX - 1));
    match k {
        "ri" => {
            let p = point(m.get("p"))?;
            let ok = int_in(m.get("ttl"), 0.0, f(l::WILD_REMAINS_MS))
                && slot("off")
                && bit(m.get("end"));
            if !ok {
                return None;
            }
            let items = m.get("items")?.as_array()?;
            let off = integer(m.get("off"))?;
            if items.len() > l::WILD_ITEMS_MAX as usize
                || off + items.len() as f64 > f(l::WILD_REMAINS_ITEMS_MAX)
            {
                return None;
            }
            if !items.iter().all(|it| it.is_null() || is_object(Some(it))) {
                return None;
            }
            let os = m
                .get("os")
                .and_then(Value::as_str)
                .filter(|s| js_len(s) <= 64);
            let nm = match m.get("nm") {
                Some(n @ Value::String(_)) => super::core::sanitize_name(n),
                _ => json!(""),
            };
            let mut out = json!({
                "k": "ri", "r": r, "p": p, "nm": nm, "os": os, "oid": id_of(m.get("oid")),
                "ttl": got(m, "ttl"), "off": got(m, "off"), "items": got(m, "items"), "end": got(m, "end"),
            });
            let wk = m
                .get("wk")
                .and_then(Value::as_str)
                .filter(|s| js_len(s) <= 64);
            if let (Some(wk), true) = (wk, slot("wi")) {
                out["wk"] = wk.into();
                out["wi"] = got(m, "wi");
            }
            Some(out)
        }
        "rm" => (slot("i") && int_in(m.get("n"), 1.0, f(l::WILD_STACK_MAX)))
            .then(|| json!({ "k": "rm", "r": r, "i": got(m, "i"), "n": got(m, "n") })),
        "got" => (slot("i") && is_object(m.get("it")))
            .then(|| json!({ "k": "got", "r": r, "i": got(m, "i"), "it": got(m, "it") })),
        "no" => slot("i").then(|| json!({ "k": "no", "r": r, "i": got(m, "i") })),
        "cr" => {
            let cr = m.get("cr").and_then(Value::as_str)?;
            (slot("i") && !cr.is_empty() && js_len(cr) <= l::WILD_COLLECT_MAX as usize)
                .then(|| json!({ "k": "cr", "r": r, "i": got(m, "i"), "cr": cr }))
        }
        _ => Some(json!({ "k": "gone", "r": r })),
    }
}

/// `wire.js` validWildRefOut: the zone referee's word (`wref`), projected, or null.
pub fn valid_wild_ref_out(v: &Value) -> Value {
    wild_ref(v).unwrap_or(Value::Null)
}

fn wild_ref(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if m.get("t").and_then(Value::as_str) != Some("wref") {
        return None;
    }
    let k = one_of(m.get("k"), &WILD_REF_KINDS)?;
    let id = |key: &str| id_of(m.get(key));
    let has = |key: &str| m.contains_key(key);
    match k {
        "hp" => {
            let h = duel_ref_vitals(m.get("h"));
            let (by, to) = (id("by")?, id("to")?);
            let ok = int_in(m.get("d"), 0.0, f(l::CARD_VITAL_MAX))
                && int_in(m.get("r"), 0.0, 2.0)
                && (!has("ev") || is_n(m.get("ev"), 1.0));
            if !ok {
                return None;
            }
            let mut out = json!({ "k": "hp", "by": by, "to": to, "d": got(m, "d"), "r": got(m, "r"), "h": h? });
            if is_n(m.get("ev"), 1.0) {
                out["ev"] = json!(1);
            }
            return Some(out);
        }
        "hull" => {
            let (by, to) = (id("by")?, id("to")?);
            let pm = |key: &str| int_in(m.get(key), 0.0, 1000.0);
            if !(pm("d") && pm("s") && bit(m.get("f")) && pm("h")) {
                return None;
            }
            return Some(json!({
                "k": "hull", "by": by, "to": to, "d": got(m, "d"), "s": got(m, "s"), "f": got(m, "f"), "h": got(m, "h"),
            }));
        }
        "down" => return wild_down(m),
        "flag" => {
            let who = id("id")?;
            if !bit(m.get("f")) {
                return None;
            }
            let mut out = json!({ "k": "flag", "id": who, "f": got(m, "f") });
            let up = is_n(m.get("f"), 1.0);
            if up && integer(m.get("a")).is_some_and(|a| a > 0.0 && a <= 60_000.0) {
                out["a"] = got(m, "a");
            }
            if up && is_n(m.get("v"), 1.0) {
                out["v"] = json!(1);
            }
            return Some(out);
        }
        "bar" => {
            let who = id("id")?;
            if !int_in(m.get("h"), 0.0, 100.0) || (has("s") && !int_in(m.get("s"), 0.0, 100.0)) {
                return None;
            }
            let mut out = json!({ "k": "bar", "id": who, "h": got(m, "h") });
            if m.get("s").and_then(Value::as_f64).is_some_and(|s| s > 0.0) {
                out["s"] = got(m, "s");
            }
            return Some(out);
        }
        "vil" => {
            return int_in(m.get("n"), 0.0, 10_000.0)
                .then(|| json!({ "k": "vil", "n": got(m, "n") }))
        }
        "grace" => {
            let who = id("id")?;
            let ok = int_in(m.get("ms"), 0.0, f(l::WILD_GRACE_MS_MAX))
                && (!has("n") || is_n(m.get("n"), 1.0));
            if !ok {
                return None;
            }
            let mut out = json!({ "k": "grace", "id": who, "ms": got(m, "ms") });
            if is_n(m.get("n"), 1.0) {
                out["n"] = json!(1);
            }
            return Some(out);
        }
        _ => {}
    }
    let r = sid_of(m.get("r"))?;
    match k {
        "fell" | "wreck" => Some(json!({ "k": k, "id": id("id")?, "by": id("by")?, "r": r })),
        _ => {
            let rc = m.get("rc").and_then(Value::as_str)?;
            let ok = !rc.is_empty() && js_len(rc) <= l::DUEL_REF_RECEIPT_MAX as usize;
            ok.then(|| json!({ "k": if k == "wc" { "wc" } else { "rc" }, "r": r, "rc": rc }))
        }
    }
}

/// `wire.js` validWildDown: a `down` word, its time left, and the body's remains' id and place together or neither.
fn wild_down(m: &Obj) -> Option<Value> {
    if !int_in(m.get("ms"), 1.0, f(l::WILD_DOWN_MS_MAX)) {
        return None;
    }
    let mut out = json!({ "k": "down", "ms": got(m, "ms") });
    // the remains' id and place come before the away word, as the JS spreads it last
    if m.contains_key("r") || m.contains_key("p") {
        out["r"] = sid_of(m.get("r"))?.into();
        if m.contains_key("p") {
            out["p"] = point(m.get("p"))?;
        }
    }
    if is_n(m.get("aw"), 1.0) {
        out["aw"] = json!(1);
        if let Some(n) = m.get("n").and_then(Value::as_str) {
            if !n.is_empty() && js_len(n) <= l::NAME_MAX as usize {
                out["n"] = n.into();
            }
        }
    }
    Some(out)
}

// ── shared health ──────────────────────────────────────────────────────────────────────────────────────────────────

/// `Number.isSafeInteger(v) && v >= 0`.
fn epoch_ok(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|x| x >= 0)
}

/// `Array.isArray(v) && v.length === n && v.every((x) => intIn(x, 0, max))`.
fn int_list(v: Option<&Value>, n: usize, max: f64) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|a| a.len() == n && a.iter().all(|x| int_in(Some(x), 0.0, max)))
}

/// `wire.js` validVitIn: a client's health report, `{ report, share, seen, ... }`, or null.
pub fn valid_vit_in(v: &Value) -> Value {
    vit_in(v).unwrap_or(Value::Null)
}

fn vit_in(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if !int_in(m.get("n"), 1.0, WORD_MAX) || !int_in(m.get("s"), 0.0, HEALTH_SHARE_WHOLE) {
        return None;
    }
    let list = m.get("seen")?.as_array()?;
    if list.len() > l::VIT_SEEN_MAX as usize {
        return None;
    }
    let mut seen = Vec::new();
    for pair in list {
        let p = pair.as_array().filter(|p| p.len() == 2)?;
        if !epoch_ok(p.first()) || !int_in(p.get(1), 0.0, WORD_MAX) {
            return None;
        }
        seen.push(pair.clone());
    }
    let has = |key: &str| m.contains_key(key);
    let bad = |key: &str, lo: f64, hi: f64| has(key) && !int_in(m.get(key), lo, hi);
    if bad("x", 1.0, f(l::CARD_VITAL_MAX)) || bad("r", 0.0, f(l::VIT_RESTORATION_MAX)) {
        return None;
    }
    if (has("g") && !int_list(m.get("g"), 3, f(l::VIT_GUARD_MAX)))
        || (has("w") && !int_list(m.get("w"), l::PVP_ELEMENTS as usize, 100.0))
    {
        return None;
    }
    let sh = m.get("sh");
    if has("sh") && !bit(sh) && !int_in(sh, f(l::VIT_SHIELD_MIN), f(l::VIT_SHIELD_MAX)) {
        return None;
    }
    if bad("dg", 0.0, f(l::VIT_DODGE_MAX)) || bad("pe", 0.0, f(l::VIT_EVADE_MAX)) {
        return None;
    }
    if bad("m", 0.0, HEALTH_SHARE_WHOLE) || bad("f", 0.0, HEALTH_SHARE_WHOLE) {
        return None;
    }
    if has("u") {
        let u = m.get("u").and_then(Value::as_array)?;
        if u.len() > DECLARES_PER_REPORT || !u.iter().all(|x| int_in(Some(x), 1.0, DECLARE_MAX)) {
            return None;
        }
    }
    let mut out = json!({ "report": got(m, "n"), "share": got(m, "s"), "seen": seen });
    for (from, to) in [
        ("m", "mp"),
        ("f", "fp"),
        ("u", "use"),
        ("x", "max"),
        ("r", "resto"),
        ("g", "guard"),
        ("w", "ward"),
        ("sh", "shield"),
        ("dg", "dodge"),
        ("pe", "evade"),
    ] {
        if has(from) {
            out[to] = if from == "sh" && is_n(sh, 1.0) {
                json!(l::VIT_SHIELD_MAX)
            } else {
                got(m, from)
            };
        }
    }
    Some(out)
}

/// `wire.js` validVitOut: the referee's pool word (`h`) or its ask (`ask`), projected, or null.
pub fn valid_vit_out(v: &Value) -> Value {
    vit_out(v).unwrap_or(Value::Null)
}

fn vit_out(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if m.get("t").and_then(Value::as_str) != Some("vit") {
        return None;
    }
    match m.get("k").and_then(Value::as_str) {
        Some("ask") => Some(json!({ "k": "ask" })),
        Some("h") => {
            let max = integer(m.get("m")).filter(|x| *x >= 1.0 && *x <= f(l::CARD_VITAL_MAX))?;
            let ok = int_in(m.get("h"), 0.0, max)
                && epoch_ok(m.get("e"))
                && int_in(m.get("w"), 0.0, WORD_MAX)
                && int_in(m.get("n"), 0.0, WORD_MAX);
            ok.then(|| {
                json!({
                    "k": "h", "health": got(m, "h"), "max": got(m, "m"), "epoch": got(m, "e"),
                    "word": got(m, "w"), "report": got(m, "n"),
                })
            })
        }
        _ => None,
    }
}

// ── the zone's halls ───────────────────────────────────────────────────────────────────────────────────────────────

/// `\d{1,max}`, optionally after a `-`, as its number.
fn digits(s: &str, signed: bool, max: usize) -> Option<i64> {
    let body = if signed {
        s.strip_prefix('-').unwrap_or(s)
    } else {
        s
    };
    if body.is_empty() || body.len() > max || !body.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// `wire.js` seaVaultCell: `e<cx>,<cy>` inside the sea's lattice, as its cell.
fn sea_vault_cell(s: &str) -> Option<(i64, i64)> {
    let (a, b) = s.strip_prefix('e')?.split_once(',')?;
    let (cx, cy) = (digits(a, false, 3)?, digits(b, false, 3)?);
    (cx < l::WDUN_SEA_CELLS_W && cy < l::WDUN_SEA_CELLS_H).then_some((cx, cy))
}

/// `wire.js` wdunHall: a hall's key as the hub spells it (`px,py` a world pixel, or a sea vault's), or null.
fn wdun_hall(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?;
    if let Some((cx, cy)) = sea_vault_cell(s) {
        return Some(format!("e{cx},{cy}"));
    }
    let (a, b) = s.split_once(',')?;
    let (x, y) = (digits(a, true, 4)?, digits(b, true, 4)?);
    (x.abs() < l::WORLD_PIXEL_BOUND && y.abs() < l::WORLD_PIXEL_BOUND).then(|| format!("{x},{y}"))
}

/// `wire.js` fleetN: a sailing's number.
fn fleet_n(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|n| (0..100_000_000).contains(&n))
}

/// `wire.js` validWdunIn: a client's word to the hub about the zone's halls, projected, or null.
pub fn valid_wdun_in(v: &Value) -> Value {
    wdun_in(v).unwrap_or(Value::Null)
}

fn wdun_in(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let k = one_of(m.get("k"), &WDUN_IN)?;
    match k {
        "hi" => Some(json!({ "k": "hi" })),
        "gk" => safe_int(m.get("g"))
            .filter(|g| (0..8).contains(g))
            .map(|_| json!({ "k": "gk", "g": got(m, "g") })),
        "fk" => fleet_n(m.get("n")).then(|| json!({ "k": "fk", "n": got(m, "n") })),
        _ => Some(json!({ "k": k, "h": wdun_hall(m.get("h"))? })),
    }
}

/// `wire.js` msOf: a time left within a week, rounded, or null.
fn ms_of(v: Option<&Value>) -> Option<Value> {
    finite(v)
        .filter(|x| *x >= 0.0 && *x <= 7.0 * f(l::WDUN_DAY_MS))
        .map(|x| num((x + 0.5).floor()))
}

/// `wire.js` pairs: `[[hall, ms]]`, the first `max` read, the unreadable dropped.
fn pairs(v: Option<&Value>, max: usize) -> Value {
    let list = v
        .and_then(Value::as_array)
        .map_or(&[][..], |a| &a[..a.len().min(max)]);
    let out = list.iter().filter_map(|e| {
        let e = e.as_array()?;
        Some(json!([wdun_hall(e.first())?, ms_of(e.get(1))?]))
    });
    Value::Array(out.collect())
}

/// `wire.js` giantPairs: the giants down, `[[g, msLeft]]`.
fn giant_pairs(v: Option<&Value>) -> Value {
    let list = v
        .and_then(Value::as_array)
        .map_or(&[][..], |a| &a[..a.len().min(8)]);
    let out = list.iter().filter_map(|e| {
        let e = e.as_array()?;
        safe_int(e.first()).filter(|g| (0..8).contains(g))?;
        Some(json!([e.first(), ms_of(e.get(1))?]))
    });
    Value::Array(out.collect())
}

/// `wire.js` fleetList: the sailings sunk, at most four read.
fn fleet_list(v: Option<&Value>) -> Value {
    let list = v
        .and_then(Value::as_array)
        .map_or(&[][..], |a| &a[..a.len().min(4)]);
    Value::Array(list.iter().filter(|n| fleet_n(Some(n))).cloned().collect())
}

/// `wire.js` validWdunOut: the hub's word about the zone's halls (`st`, `ok`, `no`, `lk`, `cr`, `gd`, `fd`), or null.
pub fn valid_wdun_out(v: &Value) -> Value {
    wdun_out(v).unwrap_or(Value::Null)
}

fn wdun_out(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    if m.get("t").and_then(Value::as_str) != Some("wdun") {
        return None;
    }
    let k = m.get("k").and_then(Value::as_str)?;
    match k {
        "st" => {
            safe_int(m.get("day")).filter(|d| (0..10_000_000).contains(d))?;
            Some(json!({
                "k": "st",
                "day": got(m, "day"),
                "now": finite(m.get("now")).map(|_| got(m, "now")),
                "locks": pairs(m.get("locks"), 64),
                "crows": pairs(m.get("crows"), 128),
                "giants": giant_pairs(m.get("giants")),
                "fleets": fleet_list(m.get("fleets")),
            }))
        }
        "ok" => {
            let h = wdun_hall(m.get("h"))?;
            let ep = match safe_int(m.get("ep")) {
                Some(e) if (0..1_000_000_000).contains(&e) => got(m, "ep"),
                _ => json!(0),
            };
            Some(json!({ "k": "ok", "h": h, "ep": ep }))
        }
        "no" | "lk" => {
            let h = wdun_hall(m.get("h"));
            Some(json!({ "k": k, "h": h?, "left": ms_of(m.get("left"))? }))
        }
        "cr" => {
            let mut out = json!({ "k": "cr", "crows": pairs(m.get("crows"), 128) });
            if let Some(who) = m.get("who").and_then(Value::as_str) {
                if !who.is_empty() && js_len(who) <= 128 {
                    out["who"] = who.into();
                }
            }
            Some(out)
        }
        "gd" => Some(json!({ "k": "gd", "giants": giant_pairs(m.get("giants")) })),
        "fd" => Some(json!({ "k": "fd", "fleets": fleet_list(m.get("fleets")) })),
        _ => None,
    }
}

// ── the parked team ────────────────────────────────────────────────────────────────────────────────────────────────

/// `wire.js` validParkData: a park frame's data, `{ c, a?, r? }`, the team's record checked and normalised, or null.
pub fn valid_park_data(v: &Value) -> Value {
    park(v).unwrap_or(Value::Null)
}

fn park(v: &Value) -> Option<Value> {
    let d = v.as_object()?;
    let c = char_of(d.get("c"))?;
    let no_r = matches!(d.get("r"), None | Some(Value::Null));
    if matches!(d.get("a"), None | Some(Value::Null)) {
        return no_r.then(|| json!({ "c": c }));
    }
    let pb = f(l::POSE_BOUND);
    let a = finite_list(d.get("a"), 2).filter(|a| a.iter().all(|x| x.abs() <= pb))?;
    let mut out = json!({ "c": c, "a": got(d, "a") });
    if no_r {
        return Some(out);
    }
    let r = d.get("r")?.as_object()?;
    let reach = f(l::PARK_REACH);
    let near = |x: f64, z: f64| (x - a[0]).abs() <= reach && (z - a[1]).abs() <= reach;
    let yb = f(l::POSE_Y_BOUND);
    let mut rec = Obj::new();
    let mut spot = None;
    if r.contains_key("w") {
        let w = finite_list(r.get("w"), 10).filter(|w| w[0] == PARK_KIND_DEPLOYED)?;
        if !near(w[1], w[3]) || w[2].abs() > yb {
            return None;
        }
        let len = js_hypot(&w[4..8]);
        if !(len > 0.5 && len < 2.0) || !PARK_TIERS.contains(&w[8]) {
            return None;
        }
        let ws = r.get("w").and_then(Value::as_array)?;
        let mut out_w = vec![json!(2), ws[1].clone(), ws[2].clone(), ws[3].clone()];
        out_w.extend(w[4..8].iter().map(|q| num(q / len)));
        out_w.push(ws[8].clone());
        out_w.push(json!(0));
        rec.insert("w".into(), Value::Array(out_w));
        spot = Some((w[1], w[3]));
        if int_in(r.get("wk"), 1.0, f(l::PARK_WAGON_KINDS_MAX)) {
            rec.insert("wk".into(), got(r, "wk"));
        }
        if is_n(r.get("wh"), 1.0) {
            rec.insert("wh".into(), json!(1));
        }
        if int_in(r.get("wl"), 1.0, f(l::PARK_WAGON_LOOK_MAX)) {
            rec.insert("wl".into(), got(r, "wl"));
        }
        if int_in(r.get("we"), 1.0, f(l::PARK_WAGON_ENTRY_MAX)) {
            rec.insert("we".into(), got(r, "we"));
        }
        let guild = is_n(rec.get("we"), f(l::PARK_WAGON_ENTRY_GUILD));
        let tag = ascii_word(r.get("wg"), 2, 4, |b| {
            b.is_ascii_uppercase() || b.is_ascii_digit()
        });
        if let (true, Some(tag)) = (guild, tag) {
            rec.insert("wg".into(), tag.into());
        }
    }
    if r.contains_key("h") {
        let h = finite_list(r.get("h"), 6).filter(|h| h[5] == 0.0)?;
        let fl = js_hypot(&h[3..5]);
        if !near(h[0], h[2]) || h[1].abs() > yb || fl <= 1e-6 {
            return None;
        }
        let hs = r.get("h").and_then(Value::as_array)?;
        let facing = [num(h[3] / fl), num(h[4] / fl)];
        rec.insert(
            "h".into(),
            json!([hs[0], hs[1], hs[2], facing[0], facing[1], 0]),
        );
    }
    if r.contains_key("n") {
        let n = r
            .get("n")
            .and_then(Value::as_str)
            .filter(|n| js_len(n) <= 124)?;
        let n = sanitize_label(n, 31);
        if !n.is_empty() && rec.contains_key("h") {
            rec.insert("n".into(), n.into());
        }
    }
    if !rec.contains_key("w") && !rec.contains_key("h") {
        return None;
    }
    if int_in(r.get("hc"), 1.0, f(l::HORSE_LOOK_MAX)) {
        rec.insert("hc".into(), got(r, "hc"));
    }
    let land = f(l::WARDEN_LAND_REACH);
    let ly = finite_list(r.get("ly"), 2);
    if let (Some((sx, sz)), Some(ly)) = (spot, ly) {
        if ly.iter().all(|x| x.abs() <= pb)
            && (ly[0] - sx).abs() <= land
            && (ly[1] - sz).abs() <= land
        {
            rec.insert("ly".into(), got(r, "ly"));
            if int_in(r.get("tw"), 0.0, f(l::WARDEN_TOWN_MAX)) {
                rec.insert("tw".into(), got(r, "tw"));
            }
            if is_n(r.get("rd"), 1.0) {
                rec.insert("rd".into(), json!(1));
            }
        }
    }
    out["r"] = Value::Object(rec);
    Some(out)
}

/// `wire.js` validParkYeet: the watch's word that it threw the owner's team, `{ at, from, to, k }`, or null.
pub fn valid_park_yeet(v: &Value) -> Value {
    park_yeet(v).unwrap_or(Value::Null)
}

fn park_yeet(v: &Value) -> Option<Value> {
    let m = v.as_object()?;
    let pb = f(l::POSE_BOUND);
    let pt = |key: &str| finite_list(m.get(key), 2).filter(|p| p.iter().all(|x| x.abs() <= pb));
    finite(m.get("at"))?;
    let (from, to) = (pt("from")?, pt("to")?);
    let land = f(l::WARDEN_LAND_REACH);
    if (to[0] - from[0]).abs() > land || (to[1] - from[1]).abs() > land {
        return None;
    }
    if m.contains_key("k") {
        ascii_word(m.get("k"), 24, 24, |b| {
            b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
        })?;
    }
    Some(
        json!({ "at": got(m, "at"), "from": got(m, "from"), "to": got(m, "to"), "k": got(m, "k") }),
    )
}

/// `wire.js` validCaravanData: a caravan frame's data, `{ c, d }` (the document a plain object or null), or null.
pub fn valid_caravan_data(v: &Value) -> Value {
    let Some(d) = v.as_object() else {
        return Value::Null;
    };
    let (Some(c), Some(doc)) = (char_of(d.get("c")), d.get("d")) else {
        return Value::Null;
    };
    if doc.is_null() || doc.is_object() {
        json!({ "c": c, "d": doc })
    } else {
        Value::Null
    }
}
