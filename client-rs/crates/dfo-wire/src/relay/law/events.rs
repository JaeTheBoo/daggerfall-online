//! The events family of the wire's laws, ported from the JS one function at a time (see law/mod.rs): the gate,
//! the siege, the raid, the rite, the star, the serpent, the dragon and the overworld's `ow` words.

use super::num;
use crate::relay::limits::*;
use crate::relay::{finite, integer, js_len, safe_int};
use serde_json::{Map, Value};

type Obj = Map<String, Value>;

// ─── Constants the JS holds outside wire.js's scalar exports (each pinned to its JS source) ───

/// wire.js GATE_KINDS.
const GATE_KINDS: &[&str] = &["in", "hit", "spent", "site", "xhit", "ahit", "heal", "vt"];
/// wire.js GATE_OUT_KINDS.
const GATE_OUT_KINDS: &[&str] = &[
    "st", "mv", "atk", "hp", "ph", "wrath", "fell", "rcpt", "no", "fed", "cx", "cxh", "cxb",
    "stun", "ad", "amv", "aatk", "ah", "adie", "bd", "vgw", "sdh", "kn", "kr", "rj", "tithe",
    "cpf", "cpw", "go", "cf",
];
/// wire.js GATE_NO_WORDS.
const GATE_NO_WORDS: &[&str] = &[
    "the gate is closed",
    "the gate is sealed",
    "the gate is closing",
    "the court is full",
];
/// gate/gateCourts.js GATE_COURTS_MAX.
const GATE_COURTS_MAX: f64 = 16.0;
/// gate/gateMods.js GATE_FEEDS_MAX.
const GATE_FEEDS_MAX: usize = 5;
/// gate/titheReceipt.js TITHE_RECEIPT_MAX.
const TITHE_RECEIPT_MAX: usize = 400;
/// gate/gateMods.js GATE_ASPECTS' ids, GATE_TRIALS' ids, GATE_TRIALS_A_DAY.
const GATE_ASPECTS: &[&str] = &["burning", "rime", "storm", "venom"];
const GATE_TRIALS: &[&str] = &[
    "colossal",
    "unyielding",
    "vengeful",
    "scarring",
    "grudge",
    "soulhungry",
    "favoured",
    "echoing",
    "legion",
];
const GATE_TRIALS_A_DAY: usize = 2;
/// gate/gateMods.js GATE_PORTENTS' ids in order, GATE_PORTENTS_MAX, GATE_DIRE.
const GATE_PORTENTS: &[&str] = &["vanguard", "sunder", "captive"];
const GATE_PORTENTS_MAX: usize = 2;
const GATE_DIRE: [&str; 2] = ["vanguard", "sunder"];
/// wire.js GATE_LANES_OPEN and SITE_EVENT_LANES: lanes 0 to 8 stand (both lists are the same nine).
const LANE_OPEN_MAX: f64 = 8.0;

/// wire.js SIEGE_KINDS, SIEGE_OUT_KINDS, SIEGE_END_RESULTS.
const SIEGE_KINDS: &[&str] = &["in", "blow", "cast", "ask", "yes"];
const SIEGE_OUT_KINDS: &[&str] = &[
    "st", "hp", "fell", "up", "back", "no", "f", "end", "ask", "bout", "bend", "lad", "won",
];
const SIEGE_END_RESULTS: &[&str] = &["attack", "defend", "tie", "forfeit", "absent"];
/// siege/siegeRef.js SIEGE_WORK_IDS, SIEGE_WORK_TIER_MAX, SIEGE_RAMS_MAX, SIEGE_NPC_MAX, SIEGE_NPC_KINDS.length.
const SIEGE_WORK_GATE: &str = "gh";
const SIEGE_WORK_RAM: &str = "rm";
const SIEGE_WORK_TIER_MAX: f64 = 3.0;
const SIEGE_RAMS_MAX: f64 = 999.0;
const SIEGE_NPC_MAX: usize = 13;
const SIEGE_NPC_KINDS_LEN: f64 = 4.0;
/// siege/siegeRef.js siegeGateVitality(SIEGE_WORK_TIER_MAX) and siegeRamVitality(true).
const SIEGE_GATE_VITALITY_MAX: f64 = 50_000.0;
const SIEGE_RAM_VITALITY_MAX: f64 = 4_500.0;

/// raid/raidLaw.js's bounds.
const RAID_TARGET_MIN: f64 = 15.0;
const RAID_TARGET_MAX: f64 = 25.0;
const RAID_TYPES: f64 = 3.0;
const RAID_WORD_KILLS_MAX: f64 = 999.0;
const RAID_ACCOUNTS_MAX: f64 = 64.0;
const RAID_TOP_MAX: usize = 3;
const RAID_TOWNS_CHUNK: usize = 12288;
const RAID_TOWNS_CHUNKS_MAX: f64 = 22.0;

/// wire.js STAR_NIGHT_MAX.
const STAR_NIGHT_MAX: f64 = 2_147_483_648.0;
/// wire.js OW_KINDS.
const OW_KINDS: &[&str] = &["sp", "dg", "gr"];

/// wire.js SERPENT_KINDS, SERPENT_OUT_KINDS, SERPENT_NO_WORDS.
const SERPENT_KINDS: &[&str] = &["in", "hit", "held", "esc", "wr", "site", "vt"];
const SERPENT_OUT_KINDS: &[&str] = &[
    "st", "sw", "dv", "atk", "hp", "ph", "coil", "ch", "cb", "cr", "cx", "mael", "fell", "gone",
    "no", "rcpt", "bd", "at",
];
const SERPENT_NO_WORDS: &[&str] = &[
    "the serpent is gone",
    "the storm has closed its waters",
    "too far from its waters",
    "the waters are full",
    "it is already slain",
    "reload",
];
/// wire.js DRAGON_KINDS, DRAGON_OUT_KINDS, DRAGON_NO_WORDS.
const DRAGON_KINDS: &[&str] = &["in", "hit", "ask", "vt"];
const DRAGON_OUT_KINDS: &[&str] = &[
    "st", "mv", "atk", "hp", "ph", "md", "fell", "gone", "no", "rcpt", "bd", "omen",
];
const DRAGON_NO_WORDS: &[&str] = &["gone", "far", "full", "slain", "reload"];

/// bossBlowLaw.js's bounds.
const BOSS_SWING_WAYS: f64 = 6.0;
const BOSS_PRESS_MAX: f64 = 65535.0;
const TECHNIQUE_ID_MAX: usize = 32;
const GS_BOOK_MAX: f64 = 1024.0;
const SPELL_INDEX_MAX: f64 = 4096.0;
const PACK_MAX: f64 = 65535.0;
const HAND_TEMPLATE_MAX: f64 = 1000.0;
const HAND_MATERIAL_MAX: f64 = 15.0;
const BOSS_GUN_VOLLEYS_MAX: usize = 8;
const BOSS_GUN_BALLS_MAX: f64 = 64.0;
const GUN_SIDES: f64 = 4.0;
const GUN_LOADS: f64 = 8.0;
const GUN_STAR_MAX: f64 = 100.0;
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;
/// bossBlowLaw.js BOSS_KINDS.
const MELEE: f64 = 0.0;
const SHAFT: f64 = 1.0;
const SPELL: f64 = 2.0;
const GUN: f64 = 3.0;

// ─── Small readers: a JS field read, its type tests and the wire's regexes ───

fn ok(b: bool) -> Option<()> {
    b.then_some(())
}
/// `m.k` - undefined (None) on anything but an object, as a JSON array or scalar has no such field.
fn get<'a>(m: &'a Value, k: &str) -> Option<&'a Value> {
    m.as_object()?.get(k)
}
fn arr(v: Option<&Value>) -> Option<&Vec<Value>> {
    v?.as_array()
}
fn at(v: &[Value], i: usize) -> Option<&Value> {
    v.get(i)
}
/// `v == null`: undefined or null.
fn nullish(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}
fn st(v: Option<&Value>) -> Option<&str> {
    v?.as_str()
}
/// `v === x` for a number literal `x`.
fn is(v: Option<&Value>, x: f64) -> bool {
    matches!(v, Some(Value::Number(_))) && v.and_then(Value::as_f64) == Some(x)
}
fn flag(v: Option<&Value>) -> bool {
    is(v, 0.0) || is(v, 1.0)
}
/// wire.js intIn: `Number.isInteger(v) && v >= lo && v <= hi` (bossBlowLaw.js's safe-integer one agrees on every bound
/// it is given, all inside the safe range).
fn int_in(v: Option<&Value>, lo: f64, hi: f64) -> bool {
    integer(v).is_some_and(|x| x >= lo && x <= hi)
}
fn sint(v: Option<&Value>) -> Option<f64> {
    safe_int(v).map(|i| i as f64)
}
fn sint_ge(v: Option<&Value>, lo: f64) -> bool {
    sint(v).is_some_and(|x| x >= lo)
}
fn num_of(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}
fn cl(v: Option<&Value>) -> Value {
    v.cloned().unwrap_or(Value::Null)
}
fn kind<'a>(m: &'a Value, kinds: &[&str]) -> Option<&'a str> {
    let k = st(get(m, "k"))?;
    kinds.contains(&k).then_some(k)
}
fn obj(pairs: Vec<(&str, Value)>) -> Obj {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}
/// The JS spread `{...a, ...b}`.
fn merge(mut a: Obj, b: Obj) -> Obj {
    a.extend(b);
    a
}
fn put(o: &mut Obj, k: &str, v: Value) {
    o.insert(k.to_string(), v);
}
/// The keys named first, in the JS object literal's order (the relay hands on JSON.stringify, so order is wire text);
/// any key not named keeps its place after them.
fn order(mut o: Obj, keys: &[&str]) -> Obj {
    let mut out = Obj::new();
    for k in keys {
        if let Some(v) = o.shift_remove(*k) {
            out.insert(k.to_string(), v);
        }
    }
    out.extend(o);
    out
}
fn sanitize(v: &Value) -> Value {
    super::core::sanitize_name(v)
}
/// JS truthiness of a value a law may hand back (a sanitized name, a copied list).
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}
/// `top.slice(0, cut).filter(nonempty string).map(sanitizeName)`, or filter then slice when `filter_first`.
fn names(top: Option<&Value>, cut: usize, filter_first: bool) -> Value {
    let Some(a) = arr(top) else {
        return Value::Array(vec![]);
    };
    let good = |v: &&Value| v.as_str().is_some_and(|s| !s.is_empty());
    let out: Vec<Value> = if filter_first {
        a.iter().filter(good).take(cut).map(sanitize).collect()
    } else {
        a.iter().take(cut).filter(good).map(sanitize).collect()
    };
    Value::Array(out)
}

fn word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}
fn digits(t: &str, lo: usize, hi: usize) -> bool {
    (lo..=hi).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit())
}
/// `0|[1-9]\d{0,hi-1}`: a whole number written without a leading zero.
fn canon(t: &str, hi: usize) -> bool {
    t == "0" || (digits(t, 1, hi) && !t.starts_with('0'))
}
/// `-?\d{1,4}`.
fn signed4(t: &str) -> bool {
    digits(t.strip_prefix('-').unwrap_or(t), 1, 4)
}
/// wire.js ID_RE: `^[A-Za-z0-9_-]{4,40}$`.
fn id_ok(v: Option<&Value>) -> bool {
    st(v).is_some_and(|t| (4..=40).contains(&t.len()) && t.bytes().all(word_char))
}
/// `^<p>\.[A-Za-z0-9_-]{a}\.[A-Za-z0-9_-]{b}$` - a receipt's shape (`prefix` holds the first dot).
fn receipt_ok(t: &str, prefix: &str, a: (usize, usize), b: (usize, usize)) -> bool {
    let Some((x, y)) = t.strip_prefix(prefix).and_then(|r| r.split_once('.')) else {
        return false;
    };
    (a.0..=a.1).contains(&x.len())
        && (b.0..=b.1).contains(&y.len())
        && x.bytes().all(word_char)
        && y.bytes().all(word_char)
}
/// A receipt on the wire: a string at most `max` long of the `^<p>\.[..]+\.[..]*$` shape.
fn wire_receipt(v: Option<&Value>, prefix: &str, max: i64) -> bool {
    st(v).is_some_and(|t| {
        js_len(t) <= max as usize && receipt_ok(t, prefix, (1, usize::MAX), (0, usize::MAX))
    })
}
/// `^[a-z]{1,16}$` - a boss's id (wire.js GATE_BOSS_RE, SERPENT_BOSS_RE).
fn boss_id_ok(v: Option<&Value>) -> bool {
    st(v).is_some_and(|t| (1..=16).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_lowercase()))
}
/// `^[0-9a-f]{n}$`.
fn hex_ok(t: &str, n: usize) -> bool {
    t.len() == n
        && t.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// `/^[A-Za-z]/`.
fn starts_alpha(t: &str) -> bool {
    t.bytes().next().is_some_and(|b| b.is_ascii_alphabetic())
}

/// raid/raidLaw.js RAID_KEY_RE: a Bay region's `r:n:s`, or a province's `r:-n:s`.
fn raid_key_ok(v: Option<&Value>) -> bool {
    let Some(t) = st(v) else { return false };
    let p: Vec<&str> = t.split(':').collect();
    let [r, n, s] = p[..] else { return false };
    if !canon(s, 7) {
        return false;
    }
    let bay = match r.as_bytes() {
        [d] => d.is_ascii_digit(),
        [a, b] => {
            ((b'1'..=b'5').contains(a) && b.is_ascii_digit())
                || (*a == b'6' && (*b == b'0' || *b == b'1'))
        }
        _ => false,
    };
    if bay {
        return canon(n, 4);
    }
    let far = matches!(r.as_bytes(), [b'6', b'2'..=b'9'] | [b'7', b'0']);
    far && n
        .strip_prefix('-')
        .is_some_and(|d| digits(d, 1, 8) && !d.starts_with('0'))
}
/// raid/raidLaw.js RAID_SIG_RE: `^\d{1,11}\.\d{1,2}\.\d\.-?\d{1,4}\.-?\d{1,4}$`.
fn raid_sig_shape(t: &str) -> bool {
    let p: Vec<&str> = t.split('.').collect();
    p.len() == 5
        && digits(p[0], 1, 11)
        && digits(p[1], 1, 2)
        && digits(p[2], 1, 1)
        && signed4(p[3])
        && signed4(p[4])
}
/// wire.js raidSigOk.
fn raid_sig_ok(v: Option<&Value>) -> bool {
    st(v).is_some_and(|t| js_len(t) <= 32 && raid_sig_shape(t))
}
/// raid/raidLaw.js RAID_TOWNS_SHA_RE.
fn raid_sha_ok(v: Option<&Value>) -> bool {
    st(v).is_some_and(|t| hex_ok(t, 64))
}
/// wire.js owWireId: OW_BAND_ID_RE or OW_RAIDER_ID_RE, `^[br]-?\d{1,4}\.-?\d{1,4}\.\d{1,9}$`.
fn ow_wire_id(v: &Value) -> bool {
    let Some(rest) = v
        .as_str()
        .and_then(|t| t.strip_prefix('b').or_else(|| t.strip_prefix('r')))
    else {
        return false;
    };
    let p: Vec<&str> = rest.split('.').collect();
    p.len() == 3 && signed4(p[0]) && signed4(p[1]) && digits(p[2], 1, 9)
}
/// siege/siegeRef.js isSiegeNpcId: `n` and a number under SIEGE_NPC_MAX, `^n(?:0|[1-9]\d?)$`.
fn siege_npc_id(v: Option<&Value>) -> bool {
    st(v)
        .and_then(|t| t.strip_prefix('n'))
        .is_some_and(|d| canon(d, 2) && d.parse::<usize>().is_ok_and(|n| n < SIEGE_NPC_MAX))
}

/// wire.js gatePlaceWire on a string: the place's letters, digits, spaces, commas, apostrophes and hyphens, one space
/// at a time, trimmed and cut at GATE_PLACE_MAX.
fn gate_place_wire(p: &str) -> String {
    let mut out = String::new();
    for c in p
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '\'' | ',' | '-'))
    {
        if !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    let t = out.trim_matches(' ');
    // every char left is ASCII, so a byte cut is a UTF-16 cut
    t[..t.len().min(GATE_PLACE_MAX as usize)]
        .trim_matches(' ')
        .to_string()
}
/// A place a site word names: it starts with a letter and gatePlaceWire leaves it as it is.
fn place_ok(v: Option<&Value>) -> bool {
    st(v).is_some_and(|t| starts_alpha(t) && gate_place_wire(t) == t)
}

// ─── The lanes (wire.js worldPixelOk, gateLanePixelOk, gateNumberOk, gatePixelOk, starWireOk) ───

fn world_pixel_ok(v: Option<&Value>) -> bool {
    integer(v).is_some_and(|x| x.abs() < WORLD_PIXEL_BOUND as f64)
}
fn lane_open(lane: f64) -> bool {
    (0.0..=LANE_OPEN_MAX).contains(&lane)
}
fn lane_pixel_ok(lane: f64, px: Option<&Value>, py: Option<&Value>) -> bool {
    let bay = int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0);
    if lane == 0.0 {
        bay
    } else {
        !bay && world_pixel_ok(px) && world_pixel_ok(py)
    }
}
fn gate_lane(d: f64) -> f64 {
    (d / GATE_LANE_SPAN_WIRE as f64).floor()
}
fn gate_number_ok(d: Option<&Value>) -> bool {
    sint(d).is_some_and(|d| d >= 0.0 && lane_open(gate_lane(d)))
}
fn gate_pixel_ok(d: Option<&Value>, px: Option<&Value>, py: Option<&Value>) -> bool {
    gate_number_ok(d) && lane_pixel_ok(gate_lane(num_of(d)), px, py)
}
fn star_wire_ok(k: Option<&Value>, px: Option<&Value>, py: Option<&Value>) -> bool {
    integer(k).is_some_and(|k| {
        let lane = (k / STAR_STARS_MAX as f64).floor();
        k >= 0.0
            && k < (STAR_STARS_MAX * STAR_LANES_WIRE) as f64
            && lane_open(lane)
            && lane_pixel_ok(lane, px, py)
    })
}

// ─── bossBlowLaw.js: a blow's terms ───

/// bossBlowLaw.js readBossSpell.
fn read_boss_spell(sp: Option<&Value>) -> Option<Value> {
    let a = arr(sp).filter(|a| a.len() == 2)?;
    ok(int_in(at(a, 0), 0.0, GS_BOOK_MAX - 1.0) && int_in(at(a, 1), 0.0, 4_294_967_295.0))?;
    Some(Value::Array(vec![a[0].clone(), a[1].clone()]))
}
/// bossBlowLaw.js readBossItem.
fn read_boss_item(it: Option<&Value>) -> Option<Value> {
    let it = it.filter(|v| v.is_object())?;
    let (u, p, s) = (get(it, "u"), get(it, "p"), get(it, "s"));
    ok(int_in(s, 0.0, SPELL_INDEX_MAX - 1.0) && nullish(u) != nullish(p))?;
    if !nullish(u) {
        ok(st(u).is_some_and(|t| hex_ok(t, 16)))?;
        return Some(Value::Object(obj(vec![("u", cl(u)), ("s", cl(s))])));
    }
    ok(int_in(p, 0.0, PACK_MAX - 1.0))?;
    Some(Value::Object(obj(vec![("p", cl(p)), ("s", cl(s))])))
}
/// bossBlowLaw.js readBossHand: Ok(None) where it names no hand, Err where it is malformed.
fn read_boss_hand(m: &Value) -> Result<Option<Obj>, ()> {
    let (hw, hu, hb) = (get(m, "hw"), get(m, "hu"), get(m, "hb"));
    if nullish(hw) && nullish(hu) && nullish(hb) {
        return Ok(None);
    }
    if !nullish(hb) {
        return if is(hb, 1.0) && nullish(hw) && nullish(hu) {
            Ok(Some(obj(vec![("hb", num(1.0))])))
        } else {
            Err(())
        };
    }
    let w = arr(hw).filter(|w| w.len() == 2).ok_or(())?;
    if !int_in(at(w, 0), 0.0, HAND_TEMPLATE_MAX) || !int_in(at(w, 1), 0.0, HAND_MATERIAL_MAX) {
        return Err(());
    }
    if !nullish(hu) && !st(hu).is_some_and(|t| hex_ok(t, 16)) {
        return Err(());
    }
    let mut o = obj(vec![("hw", Value::Array(vec![w[0].clone(), w[1].clone()]))]);
    if !nullish(hu) {
        put(&mut o, "hu", cl(hu));
    }
    Ok(Some(o))
}
/// bossBlowLaw.js readBossGuns.
fn read_boss_guns(m: &Value) -> Option<Obj> {
    let gn = arr(get(m, "gn")).filter(|a| (1..=BOSS_GUN_VOLLEYS_MAX).contains(&a.len()))?;
    let gp = arr(get(m, "gp")).filter(|a| a.len() == 4)?;
    let volley = |g: &Value| {
        g.as_array().is_some_and(|g| {
            g.len() == 5
                && int_in(at(g, 0), 0.0, MAX_SAFE)
                && int_in(at(g, 1), 0.0, GUN_SIDES - 1.0)
                && int_in(at(g, 2), 0.0, GUN_LOADS - 1.0)
                && int_in(at(g, 3), 0.0, 4_294_967_295.0)
                && int_in(at(g, 4), 1.0, BOSS_GUN_BALLS_MAX)
        })
    };
    ok(gn.iter().all(volley))?;
    ok(gp
        .iter()
        .all(|x| finite(Some(x)).is_some_and(|x| x.abs() <= GUN_STAR_MAX)))?;
    Some(obj(vec![
        ("gn", Value::Array(gn.clone())),
        ("gp", Value::Array(gp.clone())),
    ]))
}
/// bossBlowLaw.js readTerms.
fn read_terms(m: &Value, r: f64) -> Option<Obj> {
    let f = |k: &str| get(m, k);
    let swing = !nullish(f("sw")) || !nullish(f("oh")) || !nullish(f("tc")) || !nullish(f("tu"));
    let spell = ["sp", "it", "rd"].iter().filter(|k| !nullish(f(k))).count();
    let gun = !nullish(f("gn")) || !nullish(f("gp"));
    if r == GUN {
        return if swing || spell > 0 {
            None
        } else {
            read_boss_guns(m)
        };
    }
    if gun {
        return None;
    }
    if r == SPELL {
        if swing || spell > 1 {
            return None;
        }
        if spell == 0 {
            return Some(Obj::new());
        }
        if !nullish(f("rd")) {
            return is(f("rd"), 1.0).then(|| obj(vec![("rd", num(1.0))]));
        }
        if !nullish(f("it")) {
            return read_boss_item(f("it")).map(|it| obj(vec![("it", it)]));
        }
        return read_boss_spell(f("sp")).map(|sp| obj(vec![("sp", sp)]));
    }
    if spell > 0 {
        return None;
    }
    if !swing {
        return Some(Obj::new());
    }
    // a shaft names its bow's technique and press alone: no way, no hand
    if r != MELEE && !(r == SHAFT && nullish(f("sw")) && nullish(f("oh"))) {
        return None;
    }
    ok(nullish(f("sw")) || int_in(f("sw"), 0.0, BOSS_SWING_WAYS - 1.0))?;
    ok(nullish(f("oh")) || is(f("oh"), 1.0))?;
    ok(nullish(f("tc"))
        || st(f("tc")).is_some_and(|t| !t.is_empty() && js_len(t) <= TECHNIQUE_ID_MAX))?;
    ok(nullish(f("tu")) || (!nullish(f("tc")) && int_in(f("tu"), 1.0, BOSS_PRESS_MAX)))?;
    let mut o = Obj::new();
    if !nullish(f("sw")) {
        put(&mut o, "sw", cl(f("sw")));
    }
    if is(f("oh"), 1.0) {
        put(&mut o, "oh", num(1.0));
    }
    for k in ["tc", "tu"] {
        if !nullish(f(k)) {
            put(&mut o, k, cl(f(k)));
        }
    }
    Some(o)
}
/// bossBlowLaw.js readBossTerms: a blow of kind `r`'s terms, `{}` for none, None for a malformed one.
fn read_boss_terms(m: &Value, r: f64) -> Option<Obj> {
    ok(m.is_object())?;
    let hand = read_boss_hand(m).ok()?;
    ok(hand.is_none() || r == MELEE)?;
    let terms = read_terms(m, r)?;
    Some(match hand {
        Some(h) => merge(terms, h),
        None => terms,
    })
}

// ─── The gate (wire.js validGateIn, validGateOut and their helpers) ───

/// `validGateIn` (src/net/wire.js validGateIn): a client's gate frame, projected.
pub fn valid_gate_in(v: &Value) -> Value {
    gate_in(v).map_or(Value::Null, Value::Object)
}
fn gate_in(m: &Value) -> Option<Obj> {
    let k = kind(m, GATE_KINDS)?;
    let f = |key: &str| get(m, key);
    match k {
        "in" => {
            ok(sint(f("lv")).is_some_and(|lv| (1.0..=GATE_LV_WIRE_MAX as f64).contains(&lv)))?;
            let mut o = obj(vec![("k", "in".into()), ("lv", cl(f("lv")))]);
            if sint(f("bv")).is_some_and(|bv| (0.0..=999.0).contains(&bv)) {
                put(&mut o, "bv", cl(f("bv")));
            }
            return Some(o);
        }
        "spent" => {
            return gate_number_ok(f("d"))
                .then(|| obj(vec![("k", "spent".into()), ("d", cl(f("d")))]));
        }
        "vt" => {
            return int_in(f("v"), 0.0, BODY_WORD_MAX as f64)
                .then(|| obj(vec![("k", "vt".into()), ("v", cl(f("v")))]));
        }
        "heal" => {
            let h = arr(f("h")).filter(|h| (1..=GATE_HEAL_ROWS_MAX as usize).contains(&h.len()))?;
            let mut seen: Vec<&str> = Vec::new();
            let mut rows = Vec::new();
            for t in h {
                let t = t.as_array().filter(|t| t.len() == 2)?;
                ok(id_ok(at(t, 0)) && int_in(at(t, 1), 1.0, GATE_HEAL_WIRE_MAX as f64))?;
                let id = t[0].as_str()?;
                ok(!seen.contains(&id))?;
                seen.push(id);
                rows.push(Value::Array(vec![t[0].clone(), t[1].clone()]));
            }
            return Some(obj(vec![("k", "heal".into()), ("h", Value::Array(rows))]));
        }
        "site" => {
            ok(sint_ge(f("d"), 0.0)
                && gate_pixel_ok(f("d"), f("px"), f("py"))
                && place_ok(f("pl")))?;
            return Some(obj(vec![
                ("k", "site".into()),
                ("d", cl(f("d"))),
                ("px", cl(f("px"))),
                ("py", cl(f("py"))),
                ("pl", cl(f("pl"))),
            ]));
        }
        _ => {}
    }
    ok(sint(f("q")).is_some_and(|q| q >= 0.0 && q <= GATE_SEQ_MAX as f64))?;
    ok(finite(f("d")).is_some_and(|d| d >= 0.0 && d <= GATE_DMG_WIRE_MAX as f64))?;
    ok(is(f("r"), 0.0) || is(f("r"), 1.0) || is(f("r"), 2.0))?;
    let named = read_boss_terms(m, num_of(f("r")))?;
    let blow = |k: &str| {
        obj(vec![
            ("k", k.into()),
            ("q", cl(f("q"))),
            ("d", cl(f("d"))),
            ("r", cl(f("r"))),
        ])
    };
    match k {
        "xhit" => {
            ok(int_in(f("c"), 0.0, (GATE_CRYSTALS_MAX - 1) as f64))?;
            let mut o = blow("xhit");
            put(&mut o, "c", cl(f("c")));
            Some(merge(order(o, &["k", "c"]), named))
        }
        "ahit" => {
            ok(sint(f("i")).is_some_and(|i| i >= 1.0 && i <= GATE_SEQ_MAX as f64))?;
            let mut o = blow("ahit");
            put(&mut o, "i", cl(f("i")));
            Some(merge(order(o, &["k", "i"]), named))
        }
        _ => {
            ok(f("b").is_none() || is(f("b"), 0.0) || is(f("b"), 1.0))?;
            let mut o = blow("hit");
            if is(f("b"), 1.0) {
                put(&mut o, "b", num(1.0));
            }
            Some(merge(o, named))
        }
    }
}

fn gate_ms(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| x > 0.0)
}
fn gate_xz(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= GATE_COURT_BOUND as f64)
}
fn gate_hp(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| (0.0..=GATE_HP_MAX as f64).contains(&x))
}
fn yaw8(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= 8.0)
}
fn ms_or_none(v: Option<&Value>) -> bool {
    is(v, 0.0) || gate_ms(v)
}
fn gate_half(v: Option<&Value>) -> bool {
    flag(v)
}
/// `a <= b` on two numbers the caller has checked.
fn le(a: Option<&Value>, b: Option<&Value>) -> bool {
    num_of(a) <= num_of(b)
}
fn copy_fields(m: &Value, keys: &[&str]) -> Obj {
    keys.iter()
        .map(|k| (k.to_string(), cl(get(m, k))))
        .collect()
}
/// wire.js gateMove.
fn gate_move(mv: &Value) -> Option<Obj> {
    let f = |k: &str| get(mv, k);
    ok(mv.is_object() && ["x", "z", "tx", "tz"].iter().all(|k| gate_xz(f(k))))?;
    ok(finite(f("v")).is_some_and(|v| (0.0..=20.0).contains(&v)) && gate_ms(f("at")))?;
    Some(copy_fields(mv, &["x", "z", "tx", "tz", "v", "at"]))
}
/// wire.js gateVg, on its two numbers.
fn gate_vg(a: Option<&Value>, b: Option<&Value>) -> bool {
    int_in(a, 0.0, 2.0) && int_in(b, 0.0, 3.0)
}
/// wire.js gateHalves: a pair, each passing `each`.
fn gate_halves(v: Option<&Value>, each: impl Fn(Option<&Value>) -> bool) -> bool {
    arr(v).is_some_and(|a| a.len() == 2 && a.iter().all(|x| each(Some(x))))
}
/// wire.js gateAtk.
fn gate_atk(a: &Value) -> Option<Obj> {
    let f = |k: &str| get(a, k);
    ok(a.is_object() && sint_ge(f("i"), 1.0) && int_in(f("a"), 0.0, GATE_ATK_ID_MAX as f64))?;
    ok(gate_ms(f("at")) && gate_xz(f("x")) && gate_xz(f("z")) && yaw8(f("yw")))?;
    let tg = arr(f("tg")).filter(|t| t.len() <= GATE_TARGETS_MAX as usize)?;
    let pts = |p: &Value| {
        p.as_array()
            .is_some_and(|p| p.len() == 2 && gate_xz(at(p, 0)) && gate_xz(at(p, 1)))
    };
    ok(tg.iter().all(pts))?;
    if let Some(pk) = f("pk") {
        let pk = pk
            .as_array()
            .filter(|pk| pk.len() == tg.len() && !pk.is_empty())?;
        ok(pk.iter().all(|x| id_ok(Some(x))))?;
    }
    let mut o = copy_fields(a, &["i", "a", "at", "x", "z", "yw"]);
    put(
        &mut o,
        "tg",
        Value::Array(
            tg.iter()
                .map(|p| Value::Array(p.as_array().map(|p| p[..2].to_vec()).unwrap_or_default()))
                .collect(),
        ),
    );
    if let Some(pk) = f("pk") {
        put(&mut o, "pk", pk.clone());
    }
    Some(o)
}
/// wire.js gateSd.
fn gate_sd(sd: &Value) -> Option<Obj> {
    let f = |k: &str| get(sd, k);
    ok(sd.is_object() && gate_half(f("two")) && gate_hp(f("m")))?;
    let m = num_of(f("m"));
    ok(gate_halves(f("h"), |h| gate_hp(h) && num_of(h) <= m))?;
    ok(gate_halves(f("kn"), ms_or_none) && gate_halves(f("lo"), gate_half) && ms_or_none(f("rj")))?;
    let fl = f("fl").filter(|v| v.is_object())?;
    let g = |k: &str| get(fl, k);
    ok(gate_xz(g("x")) && gate_xz(g("z")) && yaw8(g("yw")) && sint_ge(g("sh"), 0.0))?;
    ok(int_in(g("ct"), 0.0, (GATE_FLOORS_MAX - 1) as f64) && ms_or_none(g("su")))?;
    let mv = if nullish(g("mv")) {
        Value::Null
    } else {
        Value::Object(gate_move(g("mv")?)?)
    };
    let atk = if nullish(g("atk")) {
        Value::Null
    } else {
        Value::Object(gate_atk(g("atk")?)?)
    };
    let mut flo = copy_fields(fl, &["x", "z", "yw"]);
    put(&mut flo, "mv", mv);
    put(&mut flo, "atk", atk);
    flo.extend(copy_fields(fl, &["sh", "ct", "su"]));
    let mut o = copy_fields(sd, &["two", "m", "h", "kn", "lo", "rj"]);
    put(&mut o, "fl", Value::Object(flo));
    Some(o)
}
/// wire.js gateCp.
fn gate_cp(c: &Value) -> Option<Value> {
    let a = c.as_array().filter(|a| a.len() == 5)?;
    ok(ms_or_none(at(a, 0))
        && int_in(at(a, 1), 0.0, GATE_HOST_MAX as f64)
        && ms_or_none(at(a, 2)))?;
    ok(sint_ge(at(a, 3), 0.0) && ms_or_none(at(a, 4)))?;
    Some(c.clone())
}
/// wire.js gateXa: Some(list) or None for a bad one (the JS's undefined).
fn gate_xa(xa: Option<&Value>) -> Option<Value> {
    if nullish(xa) {
        return Some(Value::Array(vec![]));
    }
    let a = arr(xa).filter(|a| a.len() <= GATE_WALKS_MAX as usize)?;
    ok(a.iter().all(|t| t.is_null() || gate_ms(Some(t))))?;
    ok(a.last().is_none_or(|t| !t.is_null()))?;
    Some(Value::Array(a.clone()))
}
/// wire.js gateCx.
fn gate_cx(cx: &Value, with_hp: bool) -> Option<Obj> {
    let f = |k: &str| get(cx, k);
    ok(cx.is_object() && sint_ge(f("i"), 1.0) && gate_hp(f("m")))?;
    let c = arr(f("c")).filter(|c| (1..=GATE_CRYSTALS_MAX as usize).contains(&c.len()))?;
    let m = num_of(f("m"));
    let len = if with_hp { 3 } else { 2 };
    let each = |q: &Value| {
        q.as_array().is_some_and(|q| {
            q.len() == len
                && gate_xz(at(q, 0))
                && gate_xz(at(q, 1))
                && (!with_hp || (gate_hp(at(q, 2)) && num_of(at(q, 2)) <= m))
        })
    };
    ok(c.iter().all(each))?;
    let mut o = copy_fields(cx, &["i", "m"]);
    put(&mut o, "c", Value::Array(c.clone()));
    Some(o)
}
/// wire.js gateChartRow.
fn gate_chart_row(r: &Value) -> Option<Obj> {
    let f = |k: &str| get(r, k);
    let d = f("d");
    ok(r.is_object()
        && st(f("n")).is_some()
        && int_in(f("l"), 1.0, GATE_LV_WIRE_MAX as f64)
        && gate_hp(d))?;
    ok(gate_hp(f("x")) && le(f("x"), d) && int_in(f("h"), 0.0, GATE_CHART_COUNT_MAX as f64))?;
    ok(gate_hp(f("b")) && le(f("b"), d) && int_in(f("f"), 0.0, GATE_CHART_COUNT_MAX as f64))?;
    ok(f("a").is_none() || (gate_hp(f("a")) && le(f("a"), d)))?;
    ok(f("hl").is_none() || gate_hp(f("hl")))?;
    let mut o = obj(vec![("n", sanitize(f("n")?))]);
    o.extend(copy_fields(r, &["l", "d", "x", "h", "b", "f"]));
    for k in ["a", "hl"] {
        if f(k).is_some() {
            put(&mut o, k, cl(f(k)));
        }
    }
    Some(o)
}
/// wire.js gateChart.
fn gate_chart(dm: &Value) -> Option<Value> {
    let a = dm
        .as_array()
        .filter(|a| a.len() <= GATE_CHART_MAX as usize)?;
    let mut rows: Vec<Value> = Vec::new();
    let mut last = f64::INFINITY;
    for r in a {
        let row = gate_chart_row(r)?;
        let d = num_of(row.get("d"));
        ok(d <= last)?;
        last = d;
        rows.push(Value::Object(row));
    }
    Some(Value::Array(rows))
}
/// wire.js gateHostList: `min` to GATE_HOST_MAX tuples, each passing `each`, copied.
fn gate_host_list(v: Option<&Value>, each: impl Fn(&[Value]) -> bool, min: usize) -> Option<Value> {
    let a = arr(v).filter(|a| (min..=GATE_HOST_MAX as usize).contains(&a.len()))?;
    ok(a.iter().all(|t| t.as_array().is_some_and(|t| each(t))))?;
    Some(Value::Array(a.clone()))
}
fn host_id(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|i| i >= 1.0 && i <= GATE_SEQ_MAX as f64)
}
fn host_pace(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| (0.0..=20.0).contains(&x))
}
/// wire.js gateHostState.
fn gate_host_state(lg: Option<&Value>) -> Option<Value> {
    gate_host_list(
        lg,
        |t| {
            t.len() == 13
                && host_id(at(t, 0))
                && int_in(at(t, 1), 0.0, (GATE_HOST_KINDS - 1) as f64)
                && gate_hp(at(t, 2))
                && gate_hp(at(t, 3))
                && le(at(t, 2), at(t, 3))
                && [4, 5, 6, 7, 11, 12].iter().all(|&i| gate_xz(at(t, i)))
                && host_pace(at(t, 8))
                && ms_or_none(at(t, 9))
                && ms_or_none(at(t, 10))
        },
        0,
    )
}
/// wire.js gateFell.
fn gate_fell(x: &Value) -> Option<Obj> {
    let f = |k: &str| get(x, k);
    ok(x.is_object()
        && gate_ms(f("at"))
        && sint(f("n")).is_some_and(|n| (0.0..=4096.0).contains(&n)))?;
    let dm = if nullish(f("dm")) {
        None
    } else {
        gate_chart(f("dm")?)
    };
    let mut o = obj(vec![
        ("at", cl(f("at"))),
        ("top", names(f("top"), GATE_TOP_MAX as usize, false)),
        ("n", cl(f("n"))),
    ]);
    if let Some(dm) = dm {
        put(&mut o, "dm", dm);
    }
    Some(o)
}
/// gate/gateMods.js validGateMods: Ok(null or the list), Err for a bad one (the JS's undefined).
fn valid_gate_mods(md: Option<&Value>) -> Result<Value, ()> {
    if nullish(md) {
        return Ok(Value::Null);
    }
    let a = arr(md)
        .filter(|a| a.len() <= GATE_TRIALS_A_DAY + 1)
        .ok_or(())?;
    let known = |x: &Value| {
        x.as_str()
            .is_some_and(|s| GATE_ASPECTS.contains(&s) || GATE_TRIALS.contains(&s))
    };
    let aspects = a
        .iter()
        .filter(|x| x.as_str().is_some_and(|s| GATE_ASPECTS.contains(&s)))
        .count();
    if !a.iter().all(known) || aspects > 1 {
        return Err(());
    }
    Ok(Value::Array(a.clone()))
}
/// gate/gateMods.js validGatePortents: Ok(None) for none, Ok(Some(list)), Err for a bad one.
fn valid_gate_portents(pt: Option<&Value>) -> Result<Option<Value>, ()> {
    if nullish(pt) {
        return Ok(None);
    }
    let a = arr(pt)
        .filter(|a| (1..=GATE_PORTENTS_MAX).contains(&a.len()))
        .ok_or(())?;
    let ids: Vec<&str> = a
        .iter()
        .filter_map(Value::as_str)
        .filter(|s| GATE_PORTENTS.contains(s))
        .collect();
    let unique = ids.iter().enumerate().all(|(i, s)| !ids[..i].contains(s));
    if ids.len() != a.len() || !unique {
        return Err(());
    }
    let ordered: Vec<&str> = GATE_PORTENTS
        .iter()
        .copied()
        .filter(|p| ids.contains(p))
        .collect();
    if ordered.len() == 2 && ordered[..] != GATE_DIRE[..] {
        return Err(());
    }
    Ok(Some(Value::Array(
        ordered.into_iter().map(Value::from).collect(),
    )))
}

/// `validGateOut` (src/net/wire.js validGateOut): a room's gate frame, projected for the client.
pub fn valid_gate_out(v: &Value) -> Value {
    gate_out(v).map_or(Value::Null, Value::Object)
}
fn gate_out(m: &Value) -> Option<Obj> {
    let k = kind(m, GATE_OUT_KINDS)?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    let b_ok = f("b").is_none() || is(f("b"), 1.0);
    let with_b = |mut o: Obj| {
        if is(f("b"), 1.0) {
            put(&mut o, "b", num(1.0));
        }
        o
    };
    match k {
        "bd" => Some(obj(vec![("k", "bd".into())])),
        "st" => gate_state(m),
        "mv" => {
            let mv = gate_move(m)?;
            ok(b_ok)?;
            Some(with_b(merge(obj(vec![("k", "mv".into())]), mv)))
        }
        "atk" => {
            let a = gate_atk(m)?;
            ok(b_ok)?;
            Some(with_b(merge(obj(vec![("k", "atk".into())]), a)))
        }
        "hp" => (gate_hp(f("h")) && gate_hp(f("m")) && le(f("h"), f("m"))).then(|| kv(&["h", "m"])),
        "ph" => (int_in(f("n"), 2.0, 3.0) && gate_ms(f("until")) && b_ok)
            .then(|| with_b(kv(&["n", "until"]))),
        "sdh" => {
            let m_hp = num_of(f("m"));
            (gate_halves(f("h"), gate_hp)
                && gate_hp(f("m"))
                && gate_halves(f("h"), |h| num_of(h) <= m_hp))
            .then(|| kv(&["h", "m"]))
        }
        "kn" => (gate_half(f("b")) && gate_ms(f("at"))).then(|| kv(&["b", "at"])),
        "kr" => (gate_half(f("b")) && gate_hp(f("h")) && gate_ms(f("at")))
            .then(|| kv(&["b", "h", "at"])),
        "rj" | "cpf" | "wrath" => gate_ms(f("at")).then(|| kv(&["at"])),
        "tithe" => {
            ok(
                sint(f("c")).is_some_and(|c| (0.0..=4_294_967_295.0).contains(&c))
                    && gate_ms(f("at")),
            )?;
            let mut o = kv(&["c", "at"]);
            if st(f("r")).is_some_and(|r| !r.is_empty() && js_len(r) <= TITHE_RECEIPT_MAX) {
                put(&mut o, "r", cl(f("r")));
            }
            Some(o)
        }
        "cpw" => (sint_ge(f("i"), 1.0) && gate_ms(f("at"))).then(|| kv(&["i", "at"])),
        "fell" => {
            let fell = gate_fell(m)?;
            ok(f("d").is_none() || sint_ge(f("d"), 0.0))?;
            ok(f("w").is_none() || int_in(f("w"), 0.0, GATE_COURTS_MAX))?;
            ok(f("cs").is_none() || int_in(f("cs"), 0.0, GATE_COURTS_MAX))?;
            let mut o = merge(obj(vec![("k", "fell".into())]), fell);
            for key in ["d", "w", "cs"] {
                if f(key).is_some() {
                    put(&mut o, key, cl(f(key)));
                }
            }
            Some(o)
        }
        "go" => (sint_ge(f("d"), 0.0) && int_in(f("c"), 0.0, GATE_COURTS_MAX - 1.0))
            .then(|| kv(&["d", "c"])),
        "cf" => {
            let fell = gate_fell(m)?;
            ok(sint_ge(f("d"), 0.0) && int_in(f("c"), 0.0, GATE_COURTS_MAX - 1.0))?;
            ok(f("cs").is_none() || int_in(f("cs"), 1.0, GATE_COURTS_MAX))?;
            let mut o = merge(obj(vec![("k", "cf".into())]), fell);
            o.extend(copy_fields(m, &["d", "c"]));
            if f("cs").is_some() {
                put(&mut o, "cs", cl(f("cs")));
            }
            Some(o)
        }
        "rcpt" => wire_receipt(f("r"), "r1.", GATE_RECEIPT_MAX).then(|| kv(&["r"])),
        "no" => st(f("m"))
            .is_some_and(|w| GATE_NO_WORDS.contains(&w))
            .then(|| kv(&["m"])),
        "cx" => gate_cx(m, false).map(|cx| merge(obj(vec![("k", "cx".into())]), cx)),
        "cxh" => {
            let h = arr(f("h")).filter(|h| (1..=GATE_CRYSTALS_MAX as usize).contains(&h.len()));
            (sint_ge(f("i"), 1.0) && h.is_some_and(|h| h.iter().all(|x| gate_hp(Some(x)))))
                .then(|| kv(&["i", "h"]))
        }
        "cxb" => {
            ok(sint_ge(f("i"), 1.0) && int_in(f("c"), 0.0, (GATE_CRYSTALS_MAX - 1) as f64))?;
            ok(st(f("n")).is_some() && gate_ms(f("at")))?;
            let mut o = kv(&["i", "c", "at"]);
            put(&mut o, "n", sanitize(f("n")?));
            Some(order(o, &["k", "i", "c", "n", "at"]))
        }
        "stun" => (gate_ms(f("until")) && gate_ms(f("at")) && num_of(f("until")) > num_of(f("at")))
            .then(|| kv(&["until", "at"])),
        "vgw" => {
            ok(int_in(f("e"), 0.0, (GATE_VG_WORDS - 1) as f64) && gate_vg(f("s"), f("w")))?;
            ok(f("x").is_none() || int_in(f("x"), 0.0, (GATE_WALKS_MAX - 1) as f64))?;
            ok(gate_ms(f("at")))?;
            let mut o = kv(&["e", "s", "w", "at"]);
            if f("x").is_some() {
                put(&mut o, "x", cl(f("x")));
            }
            Some(order(o, &["k", "e", "s", "w", "x", "at"]))
        }
        "fed" => {
            let ns = arr(f("ns")).filter(|a| (1..=GATE_FEEDS_MAX).contains(&a.len()))?;
            ok(ns.iter().all(Value::is_string))?;
            ok(gate_hp(f("h")) && gate_hp(f("m")) && le(f("h"), f("m")) && gate_ms(f("at")))?;
            let mut o = kv(&["h", "m", "at"]);
            put(
                &mut o,
                "ns",
                Value::Array(ns.iter().map(sanitize).collect()),
            );
            Some(order(o, &["k", "ns"]))
        }
        "ad" => {
            let a = gate_host_list(
                f("a"),
                |t| t.len() == 3 && host_id(at(t, 0)) && gate_xz(at(t, 1)) && gate_xz(at(t, 2)),
                1,
            )?;
            ok(int_in(f("w"), 0.0, (GATE_HOST_KINDS - 1) as f64)
                && gate_hp(f("m"))
                && num_of(f("m")) >= 1.0)?;
            ok(gate_ms(f("at")))?;
            let mut o = kv(&["w", "m", "at"]);
            put(&mut o, "a", a);
            Some(order(o, &["k", "w", "m", "a", "at"]))
        }
        "amv" => {
            let each = |t: &[Value]| {
                t.len() == 7
                    && host_id(at(t, 0))
                    && (1..=4).all(|i| gate_xz(at(t, i)))
                    && host_pace(at(t, 5))
                    && gate_ms(at(t, 6))
            };
            gate_host_list(f("m"), each, 1).map(|mv| obj(vec![("k", "amv".into()), ("m", mv)]))
        }
        "aatk" => {
            let each = |t: &[Value]| {
                t.len() == 4
                    && host_id(at(t, 0))
                    && gate_ms(at(t, 1))
                    && gate_xz(at(t, 2))
                    && gate_xz(at(t, 3))
            };
            gate_host_list(f("a"), each, 1).map(|a| obj(vec![("k", "aatk".into()), ("a", a)]))
        }
        "ah" => {
            let each = |t: &[Value]| t.len() == 2 && host_id(at(t, 0)) && gate_hp(at(t, 1));
            gate_host_list(f("h"), each, 1).map(|h| obj(vec![("k", "ah".into()), ("h", h)]))
        }
        "adie" => {
            let is_ = arr(f("is")).filter(|a| (1..=GATE_HOST_MAX as usize).contains(&a.len()))?;
            ok(is_.iter().all(|x| host_id(Some(x))))?;
            ok(int_in(f("w"), 0.0, (GATE_HOST_GONE - 1) as f64) && gate_ms(f("at")))?;
            let fed = !nullish(f("h")) || !nullish(f("m"));
            ok(!fed || (gate_hp(f("h")) && gate_hp(f("m")) && le(f("h"), f("m"))))?;
            let mut o = kv(&["is", "w", "at"]);
            if let Some(n) = f("n").filter(|n| n.is_string()) {
                put(&mut o, "n", sanitize(n));
            }
            if fed {
                o.extend(copy_fields(m, &["h", "m"]));
            }
            Some(order(o, &["k", "is", "w", "n", "h", "m", "at"]))
        }
        _ => None,
    }
}
/// wire.js validGateOut's `st`: the whole fight.
fn gate_state(m: &Value) -> Option<Obj> {
    let f = |key: &str| get(m, key);
    ok(sint_ge(f("d"), 0.0) && boss_id_ok(f("b")))?;
    ok(int_in(f("ph"), 1.0, 3.0) && gate_hp(f("h")) && gate_hp(f("m")) && le(f("h"), f("m")))?;
    ok(gate_xz(f("x"))
        && gate_xz(f("z"))
        && yaw8(f("yw"))
        && sint_ge(f("sh"), 0.0)
        && gate_ms(f("wr")))?;
    ok(sint(f("n")).is_some_and(|n| (0.0..=4096.0).contains(&n)))?;
    let opt = |key: &str, read: &dyn Fn(&Value) -> Option<Obj>| -> Option<Value> {
        match f(key) {
            None | Some(Value::Null) => Some(Value::Null),
            Some(v) => read(v).map(Value::Object),
        }
    };
    let mv = opt("mv", &gate_move)?;
    let atk = opt("atk", &gate_atk)?;
    let fell = opt("fell", &gate_fell)?;
    ok(nullish(f("wrath")) || gate_ms(f("wrath")))?;
    let md = valid_gate_mods(f("md")).ok()?;
    let pt = valid_gate_portents(f("pt")).ok()?;
    let xa = gate_xa(f("xa"))?;
    let cx = opt("cx", &|v| gate_cx(v, true))?;
    ok(nullish(f("ct")) || int_in(f("ct"), 0.0, (GATE_FLOORS_MAX - 1) as f64))?;
    ok(nullish(f("su")) || ms_or_none(f("su")))?;
    ok(nullish(f("rk")) || ms_or_none(f("rk")))?;
    let lg = if nullish(f("lg")) {
        None
    } else {
        Some(gate_host_state(f("lg"))?)
    };
    ok(nullish(f("op")) || ms_or_none(f("op")))?;
    let vg = if nullish(f("vg")) {
        None
    } else {
        let a = arr(f("vg")).filter(|a| a.len() == 2)?;
        ok(gate_vg(at(a, 0), at(a, 1)))?;
        Some(Value::Array(a.clone()))
    };
    let sd = if nullish(f("sd")) {
        None
    } else {
        Some(Value::Object(gate_sd(f("sd")?)?))
    };
    let cp = if nullish(f("cp")) {
        None
    } else {
        Some(gate_cp(f("cp")?)?)
    };
    // `x ?? d`: the field where it is a value, the default where it is undefined or null
    let or = |key: &str, d: Value| if nullish(f(key)) { d } else { cl(f(key)) };
    let mut o = obj(vec![("k", "st".into())]);
    o.extend(copy_fields(m, &["d", "b", "ph", "h", "m", "x", "z", "yw"]));
    put(&mut o, "mv", mv);
    put(&mut o, "atk", atk);
    o.extend(copy_fields(m, &["sh", "wr", "n"]));
    put(&mut o, "fell", fell);
    put(&mut o, "wrath", or("wrath", Value::Null));
    put(&mut o, "md", md);
    put(&mut o, "ct", or("ct", num(0.0)));
    put(&mut o, "xa", xa);
    put(&mut o, "cx", cx);
    for key in ["su", "rk", "op"] {
        put(&mut o, key, or(key, num(0.0)));
    }
    for (key, v) in [("lg", lg), ("pt", pt), ("vg", vg), ("sd", sd), ("cp", cp)] {
        if let Some(v) = v {
            put(&mut o, key, v);
        }
    }
    for key in ["me", "bb"] {
        if is(f(key), 1.0) {
            put(&mut o, key, num(1.0));
        }
    }
    Some(o)
}

// ─── The siege (wire.js validSiegeIn, validSiegeOut) ───

/// `validSiegeIn` (src/net/wire.js validSiegeIn): a client's siege frame, projected.
pub fn valid_siege_in(v: &Value) -> Value {
    siege_in(v).map_or(Value::Null, Value::Object)
}
fn siege_in(m: &Value) -> Option<Obj> {
    let k = kind(m, SIEGE_KINDS)?;
    let f = |key: &str| get(m, key);
    if k == "in" {
        return Some(obj(vec![("k", "in".into())]));
    }
    let to = f("to");
    let work = st(to).is_some_and(|t| t == SIEGE_WORK_GATE || t == SIEGE_WORK_RAM);
    let npc = siege_npc_id(to) && (k == "blow" || k == "cast");
    ok(st(to).is_some() && (id_ok(to) || (work && k == "blow") || npc))?;
    let mut o = obj(vec![("k", k.into()), ("to", cl(to))]);
    if k == "ask" || k == "yes" {
        return Some(o);
    }
    // a blow of 0 is a swing that connected and missed, which the referee counts; a cast of 0 is nothing
    let d = finite(f("d"))?;
    ok(d >= 0.0 && !(d == 0.0 && k != "blow") && d <= SIEGE_DMG_WIRE_MAX as f64)?;
    if k == "cast" {
        put(&mut o, "d", cl(f("d")));
        // a cast on one of the relay's own fighters names its spell in the book, for the game server's roll
        let sp = if nullish(f("sp")) {
            None
        } else if npc && !is(f("h"), 1.0) {
            Some(read_boss_spell(f("sp"))?)
        } else {
            return None;
        };
        put(&mut o, "h", num(if is(f("h"), 1.0) { 1.0 } else { 0.0 }));
        if int_in(f("el"), 0.0, (PVP_ELEMENTS - 1) as f64) {
            put(&mut o, "el", cl(f("el")));
        }
        if let Some(sp) = sp {
            put(&mut o, "sp", sp);
        }
        return Some(o);
    }
    ok(is(f("w"), -1.0) || int_in(f("w"), 0.0, 65535.0))?;
    ok(int_in(f("m"), 0.0, 9.0))?;
    ok(is(f("r"), MELEE) || is(f("r"), SHAFT))?;
    ok(nullish(f("sw")) || (is(f("r"), MELEE) && int_in(f("sw"), 0.0, BOSS_SWING_WAYS - 1.0)))?;
    ok(nullish(f("oh")) || is(f("oh"), 1.0))?;
    // the JS's order: k, to, w, m, d, r
    o.extend(copy_fields(m, &["w", "m"]));
    put(&mut o, "d", cl(f("d")));
    o.extend(copy_fields(m, &["r"]));
    if !nullish(f("sw")) {
        put(&mut o, "sw", cl(f("sw")));
    }
    if is(f("oh"), 1.0) {
        put(&mut o, "oh", num(1.0));
    }
    Some(o)
}

fn siege_hp(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| (0.0..=1000.0).contains(&x))
}
fn siege_code(v: Option<&Value>) -> bool {
    is(v, 0.0) || is(v, 1.0) || is(v, 2.0)
}
fn siege_body(v: Option<&Value>) -> bool {
    id_ok(v) || siege_npc_id(v)
}

/// `validSiegeOut` (src/net/wire.js validSiegeOut): a siege room's word, projected for the client.
pub fn valid_siege_out(v: &Value) -> Value {
    siege_out(v).map_or(Value::Null, Value::Object)
}
fn siege_out(m: &Value) -> Option<Obj> {
    let k = kind(m, SIEGE_OUT_KINDS)?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "st" => {
            let rows = arr(f("f")).filter(|a| a.len() <= SIEGE_ROLL_MAX as usize)?;
            for r in rows {
                let r = r.as_array().filter(|r| r.len() == 4 || r.len() == 5)?;
                ok(id_ok(at(r, 0))
                    && siege_hp(at(r, 1))
                    && siege_hp(at(r, 2))
                    && le(at(r, 1), at(r, 2))
                    && flag(at(r, 3)))?;
                ok(r.len() == 4 || is(at(r, 4), 1.0) || is(at(r, 4), 2.0))?;
            }
            Some(kv(&["f"]))
        }
        "hp" => (siege_body(f("id")) && siege_hp(f("h")) && siege_hp(f("m")) && le(f("h"), f("m")))
            .then(|| kv(&["id", "h", "m"])),
        // one of the relay's own felled by a fighter, or a fighter felled by one of them - never one by another
        "fell" => {
            (siege_body(f("id")) && siege_body(f("by")) && (id_ok(f("id")) || id_ok(f("by"))))
                .then(|| kv(&["id", "by"]))
        }
        "up" => {
            ok(id_ok(f("id")))?;
            let Some(p) = f("p") else {
                return Some(kv(&["id"]));
            };
            let p = super::core::valid_pose(p);
            ok(truthy(&p))?;
            let mut o = kv(&["id"]);
            put(&mut o, "p", p);
            Some(o)
        }
        "back" => {
            let p = super::core::valid_pose(f("p").unwrap_or(&Value::Null));
            truthy(&p).then(|| obj(vec![("k", "back".into()), ("p", p)]))
        }
        "no" => st(f("m"))
            .is_some_and(|t| (1..=120).contains(&js_len(t)))
            .then(|| kv(&["m"])),
        "f" => siege_field(m),
        "end" => {
            ok(st(f("r")).is_some_and(|r| SIEGE_END_RESULTS.contains(&r)) && flag(f("a")))?;
            ok(f("rc").is_none()
                || st(f("rc")).is_some_and(|t| receipt_ok(t, "s1.", (1, 380), (0, 128))))?;
            let mut o = kv(&["r", "a"]);
            if f("rc").is_some() {
                put(&mut o, "rc", cl(f("rc")));
            }
            Some(o)
        }
        "ask" => id_ok(f("id")).then(|| kv(&["id"])),
        "bout" => {
            ok(id_ok(f("a")) && id_ok(f("b")) && f("a") != f("b") && int_in(f("n"), 1.0, 1e9))?;
            ok(sint(f("s")).is_some()
                && sint(f("e")).is_some()
                && num_of(f("e")) > num_of(f("s")))?;
            Some(kv(&["a", "b", "n", "s", "e"]))
        }
        "bend" => {
            ok(int_in(f("n"), 1.0, 1e9) && flag(f("c")))?;
            let empty = |v: Option<&Value>| st(v) == Some("");
            let draw = empty(f("w")) && empty(f("l"));
            // a walkover's loser gone: no id
            ok(draw || (id_ok(f("w")) && (id_ok(f("l")) || empty(f("l"))) && f("w") != f("l")))?;
            let mut o = kv(&["n", "w", "l"]);
            put(&mut o, "c", if draw { num(0.0) } else { cl(f("c")) });
            Some(o)
        }
        "lad" => {
            let l = arr(f("l")).filter(|a| a.len() <= ROYAL_LADDER_MAX as usize)?;
            let row = |r: &Value| {
                r.as_array().is_some_and(|r| {
                    r.len() == 3
                        && (st(at(r, 0)) == Some("") || id_ok(at(r, 0)))
                        && int_in(at(r, 1), 0.0, 1e6)
                        && int_in(at(r, 2), 0.0, 1e6)
                })
            };
            l.iter().all(row).then(|| kv(&["l"]))
        }
        "won" => st(f("rc"))
            .is_some_and(|t| receipt_ok(t, "t1.", (1, 380), (0, 128)))
            .then(|| kv(&["rc"])),
        _ => None,
    }
}
/// wire.js validSiegeOut's `f`: the field each second.
fn siege_field(m: &Value) -> Option<Obj> {
    let f = |key: &str| get(m, key);
    let revolt = is(f("v"), 1.0);
    ok(f("v").is_none() || revolt)?;
    // a revolt's field has no banner; every other battle's three or four
    let b = arr(f("b")).filter(|b| {
        if revolt {
            b.is_empty()
        } else {
            (3..=4).contains(&b.len())
        }
    })?;
    let banner = |x: &Value| {
        x.as_array().is_some_and(|x| {
            x.len() == 3
                && siege_code(at(x, 0))
                && int_in(at(x, 1), 0.0, 20.0)
                && siege_code(at(x, 2))
        })
    };
    ok(b.iter().all(banner))?;
    ok(int_in(f("th"), 0.0, 180.0)
        && sint(f("s")).is_some()
        && sint(f("e")).is_some()
        && num_of(f("e")) > num_of(f("s")))?;
    let n = arr(f("n")).filter(|n| n.len() == 3)?;
    ok(n.iter()
        .all(|v| int_in(Some(v), 0.0, SIEGE_ROOM_MAX as f64)))?;
    let (gate_max, ram_max) = (SIEGE_GATE_VITALITY_MAX, SIEGE_RAM_VITALITY_MAX);
    if let Some(g) = f("g") {
        let g = g.as_array().filter(|g| g.len() == 2)?;
        ok(int_in(at(g, 0), 0.0, gate_max)
            && int_in(at(g, 1), 1.0, gate_max)
            && le(at(g, 0), at(g, 1)))?;
    }
    if let Some(r) = f("r") {
        let r = r.as_array().filter(|r| r.len() == 4)?;
        ok(int_in(at(r, 0), 0.0, ram_max)
            && int_in(at(r, 1), 0.0, ram_max)
            && le(at(r, 0), at(r, 1)))?;
        ok(int_in(at(r, 2), 0.0, 10.0) && int_in(at(r, 3), 0.0, SIEGE_RAMS_MAX))?;
    }
    ok(f("w").is_none() || int_in(f("w"), 1.0, SIEGE_WORK_TIER_MAX))?;
    // the relay's own fighters - `[id, kind, vitality, whole, x, z, tx, tz, down, blow's landing]`, each id once
    if let Some(np) = f("np") {
        let np = np.as_array().filter(|np| np.len() <= SIEGE_NPC_MAX)?;
        let mut ids: Vec<&Value> = Vec::new();
        for r in np {
            let r = r.as_array().filter(|r| r.len() == 10)?;
            ok(siege_npc_id(at(r, 0))
                && !ids.contains(&&r[0])
                && int_in(at(r, 1), 1.0, SIEGE_NPC_KINDS_LEN - 1.0))?;
            let xz = SIEGE_NPC_XZ_MAX as f64;
            ok(siege_hp(at(r, 2)) && int_in(at(r, 3), 1.0, 1000.0) && le(at(r, 2), at(r, 3)))?;
            ok((4..8).all(|i| int_in(at(r, i), -xz, xz)))?;
            ok(flag(at(r, 8)) && (is(at(r, 9), 0.0) || sint(at(r, 9)).is_some_and(|x| x > 0.0)))?;
            ids.push(&r[0]);
        }
    }
    let mut o = obj(vec![("k", "f".into())]);
    o.extend(copy_fields(m, &["b", "th", "s", "e", "n"]));
    for key in ["g", "r", "w"] {
        if f(key).is_some() {
            put(&mut o, key, cl(f(key)));
        }
    }
    if revolt {
        put(&mut o, "v", num(1.0));
    }
    if f("np").is_some() {
        put(&mut o, "np", cl(f("np")));
    }
    Some(o)
}

// ─── The raid (wire.js validRaidTownsIn, validRaidIn, validRaidOut) ───

/// `validRaidTownsIn` (src/net/wire.js validRaidTownsIn): a piece of the towns table a client hands the hub.
pub fn valid_raid_towns_in(v: &Value) -> Value {
    let f = |key: &str| get(v, key);
    let good = raid_sha_ok(f("h"))
        && int_in(f("n"), 1.0, RAID_TOWNS_CHUNKS_MAX)
        && int_in(f("i"), 0.0, num_of(f("n")) - 1.0)
        && st(f("c")).is_some_and(|c| (1..=RAID_TOWNS_CHUNK).contains(&js_len(c)));
    if good {
        Value::Object(copy_fields(v, &["h", "n", "i", "c"]))
    } else {
        Value::Null
    }
}

/// `validRaidIn` (src/net/wire.js validRaidIn): a client's raid word, projected.
pub fn valid_raid_in(v: &Value) -> Value {
    raid_in(v).map_or(Value::Null, Value::Object)
}
fn raid_in(m: &Value) -> Option<Obj> {
    kind(m, &["w"])?;
    let f = |key: &str| get(m, key);
    ok(raid_key_ok(f("key")) && sint_ge(f("st"), 0.0))?;
    ok(int_in(f("tg"), RAID_TARGET_MIN, RAID_TARGET_MAX) && int_in(f("ty"), 0.0, RAID_TYPES - 1.0))?;
    ok(world_pixel_ok(f("px"))
        && world_pixel_ok(f("py"))
        && int_in(f("n"), 0.0, RAID_WORD_KILLS_MAX))?;
    ok(f("s").is_none() || flag(f("s")))?;
    let mut o = obj(vec![("k", "w".into())]);
    o.extend(copy_fields(m, &["key", "st", "tg", "ty", "px", "py", "n"]));
    put(&mut o, "s", num(if is(f("s"), 1.0) { 1.0 } else { 0.0 }));
    Some(o)
}

fn raid_ms(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| x > 0.0)
}

/// `validRaidOut` (src/net/wire.js validRaidOut): a cell's or the hub's raid frame, projected for the client.
pub fn valid_raid_out(v: &Value) -> Value {
    raid_out(v).map_or(Value::Null, Value::Object)
}
fn raid_out(m: &Value) -> Option<Obj> {
    let k = kind(m, &["st", "cl", "rc", "cls", "tw"])?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "st" => {
            ok(raid_key_ok(f("key"))
                && int_in(f("tg"), RAID_TARGET_MIN, RAID_TARGET_MAX)
                && int_in(f("n"), 0.0, num_of(f("tg"))))?;
            ok(sint_ge(f("st"), 0.0)
                && (is(f("c"), 0.0) || raid_ms(f("c")))
                && raid_sig_ok(f("g")))?;
            Some(kv(&["key", "n", "tg", "st", "c", "g"]))
        }
        "cl" => {
            ok(raid_key_ok(f("key"))
                && raid_ms(f("at"))
                && int_in(f("n"), 0.0, RAID_ACCOUNTS_MAX)
                && raid_sig_ok(f("g")))?;
            let mut o = kv(&["key", "at", "n", "g"]);
            put(&mut o, "top", names(f("top"), RAID_TOP_MAX, false));
            Some(order(o, &["k", "key", "at", "top", "n", "g"]))
        }
        "rc" => wire_receipt(f("r"), "w1.", RAID_RECEIPT_WIRE_MAX).then(|| kv(&["r"])),
        "cls" => {
            let l = arr(f("l"))?;
            let good = |e: &&Value| {
                e.as_array().is_some_and(|e| {
                    e.len() == 3
                        && raid_key_ok(at(e, 0))
                        && raid_ms(at(e, 1))
                        && raid_sig_ok(at(e, 2))
                })
            };
            let kept: Vec<Value> = l
                .iter()
                .filter(good)
                .take(RAID_CLEANS_MAX as usize)
                .cloned()
                .collect();
            Some(obj(vec![("k", "cls".into()), ("l", Value::Array(kept))]))
        }
        "tw" => raid_sha_ok(f("h")).then(|| kv(&["h"])),
        _ => None,
    }
}

// ─── The rite (wire.js validRiteIn, validRiteOut) ───

/// `validRiteIn` (src/net/wire.js validRiteIn): a client's rite word, projected.
pub fn valid_rite_in(v: &Value) -> Value {
    let f = |key: &str| get(v, key);
    let c = f("c").unwrap_or(&Value::Null);
    let c_ok = f("c").is_none() || flag(Some(c));
    let good = sint_ge(f("d"), 0.0)
        && gate_pixel_ok(f("d"), f("px"), f("py"))
        && flag(f("s"))
        && flag(f("f"))
        && c_ok;
    if !good {
        return Value::Null;
    }
    let mut o = copy_fields(v, &["d", "px", "py", "s", "f"]);
    put(
        &mut o,
        "c",
        if f("c").is_none() {
            num(0.0)
        } else {
            c.clone()
        },
    );
    Value::Object(o)
}

/// `validRiteOut` (src/net/wire.js validRiteOut): the hub's word of a rite, projected for the client.
pub fn valid_rite_out(v: &Value) -> Value {
    rite_out(v).map_or(Value::Null, Value::Object)
}
fn rite_out(m: &Value) -> Option<Obj> {
    let k = kind(m, &["br", "cl"])?;
    let f = |key: &str| get(m, key);
    ok(sint_ge(f("d"), 0.0)
        && gate_pixel_ok(f("d"), f("px"), f("py"))
        && sint(f("at")).is_some_and(|a| a > 0.0))?;
    let mut o = merge(
        obj(vec![("k", k.into())]),
        copy_fields(m, &["d", "px", "py", "at"]),
    );
    if k == "cl" {
        return Some(o);
    }
    // junk never hides a name
    let by = names(f("by"), RITE_BY_MAX as usize, true);
    let len = by.as_array().map_or(0, Vec::len) as f64;
    put(
        &mut o,
        "n",
        if int_in(f("n"), len, RITE_COUNT_MAX as f64) {
            cl(f("n"))
        } else {
            num(len)
        },
    );
    put(&mut o, "by", by);
    Some(order(o, &["k", "d", "px", "py", "at", "by", "n"]))
}

// ─── The star (wire.js validStarIn, validStarOut) ───

fn night_ok(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|n| n > 0.0 && n < STAR_NIGHT_MAX)
}
fn ms_ok(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| x >= 0.0)
}

/// `validStarIn` (src/net/wire.js validStarIn): a client's star word, projected.
pub fn valid_star_in(v: &Value) -> Value {
    let f = |key: &str| get(v, key);
    let good = night_ok(f("n"))
        && star_wire_ok(f("k"), f("px"), f("py"))
        && int_in(f("lv"), 1.0, STAR_LEVEL_WIRE_MAX as f64)
        && flag(f("s"))
        && flag(f("o"))
        && flag(f("mf"))
        && int_in(f("kw"), 0.0, STAR_WAVES_MAX as f64)
        && int_in(f("kn"), 0.0, STAR_KILLS_MAX as f64)
        && int_in(f("wc"), 0.0, STAR_WAVES_MAX as f64)
        && int_in(f("hb"), 0.0, STAR_BLOWS_MAX as f64);
    if good {
        Value::Object(copy_fields(
            v,
            &[
                "n", "k", "px", "py", "lv", "s", "o", "kw", "kn", "wc", "hb", "mf",
            ],
        ))
    } else {
        Value::Null
    }
}

/// `validStarOut` (src/net/wire.js validStarOut): a cell's or the hub's star word, projected for the client.
pub fn valid_star_out(v: &Value) -> Value {
    star_out(v).map_or(Value::Null, Value::Object)
}
fn star_out(m: &Value) -> Option<Obj> {
    let k = kind(m, &["st", "hd", "rc", "hds"])?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    if k == "rc" {
        return wire_receipt(f("r"), "j1.", STAR_RECEIPT_WIRE_MAX).then(|| kv(&["r"]));
    }
    if k == "hds" {
        let l = arr(f("l"))?;
        let held = |e: &&Value| {
            e.as_array().is_some_and(|e| {
                e.len() == 5
                    && night_ok(at(e, 0))
                    && star_wire_ok(at(e, 1), at(e, 2), at(e, 3))
                    && sint(at(e, 4)).is_some_and(|x| x > 0.0)
            })
        };
        let kept: Vec<Value> = l
            .iter()
            .take(STAR_HELD_MAX as usize)
            .filter(held)
            .cloned()
            .collect();
        return Some(obj(vec![("k", "hds".into()), ("l", Value::Array(kept))]));
    }
    ok(night_ok(f("n")) && star_wire_ok(f("s"), f("px"), f("py")))?;
    if k == "hd" {
        ok(sint(f("at")).is_some_and(|a| a > 0.0))?;
        let top = names(f("top"), STAR_TOP_WIRE_MAX as usize, true);
        let len = top.as_array().map_or(0, Vec::len) as f64;
        let mut o = kv(&["n", "s", "px", "py", "at"]);
        put(
            &mut o,
            "c",
            if int_in(f("c"), len, STAR_COUNT_MAX as f64) {
                cl(f("c"))
            } else {
                num(len)
            },
        );
        put(&mut o, "top", top);
        return Some(order(o, &["k", "n", "s", "px", "py", "at", "top", "c"]));
    }
    let i = |key, lo: f64, hi: i64| int_in(f(key), lo, hi as f64);
    ok(i("p", 0.0, STAR_PHASE_MAX)
        && i("w", 0.0, STAR_WAVES_MAX)
        && i("wz", 0.0, STAR_WAVE_SIZE_MAX)
        && i("kn", 0.0, STAR_KILLS_MAX))?;
    ok(sint_ge(f("wl"), -1.0)
        && i("lt", 0.0, STAR_LIGHT_MAX)
        && i("nd", 0.0, STAR_COUNT_MAX)
        && i("b", 1.0, 3))?;
    ok(flag(f("ow"))
        && i("hc", 0.0, STAR_BLOWS_MAX)
        && ms_ok(f("hd"))
        && ms_ok(f("lo"))
        && i("why", 0.0, 2))?;
    ok(f("hm").is_none() || i("hm", 0.0, STAR_BLOWS_MAX))?;
    // a wave past an older client's, said whole
    ok(f("wx").is_none()
        || (is(f("wz"), STAR_WAVE_SIZE_OLD_MAX as f64)
            && i(
                "wx",
                (STAR_WAVE_SIZE_OLD_MAX + 1) as f64,
                STAR_WAVE_SIZE_MAX,
            )))?;
    let mut o = kv(&[
        "n", "s", "px", "py", "p", "w", "kn", "wl", "lt", "nd", "b", "ow", "hc", "hd", "lo", "why",
    ]);
    put(
        &mut o,
        "wz",
        if nullish(f("wx")) {
            cl(f("wz"))
        } else {
            cl(f("wx"))
        },
    );
    if f("hm").is_some() {
        put(&mut o, "hm", cl(f("hm")));
    }
    Some(order(o, &["k", "n", "s", "px", "py", "p", "w", "wz"]))
}

// ─── The overworld's `ow` (wire.js validOwIn, validOwOut, owGraveIn, owGraveOut, owWireRow) ───

/// wire.js owGraveIn.
fn ow_grave_in(r: &[Value]) -> Option<Vec<Value>> {
    ok(r.len() == 3
        && world_pixel_ok(at(r, 0))
        && world_pixel_ok(at(r, 1))
        && int_in(at(r, 2), 0.0, OW_GRAVE_N_MAX as f64))?;
    Some(r.to_vec())
}
/// wire.js owGraveOut.
fn ow_grave_out(r: &Value) -> Option<Value> {
    let r = r.as_array().filter(|r| r.len() == 6)?;
    let g = ow_grave_in(&r[..3])?;
    ok(finite(at(r, 3)).is_some_and(|x| x >= 0.0))?;
    ok(st(at(r, 4)).is_some_and(|a| (1..=OW_GRAVE_ACCT_MAX as usize).contains(&js_len(a))))?;
    ok(st(at(r, 5)).is_some_and(|n| js_len(n) <= NAME_MAX as usize))?;
    Some(Value::Array(
        g.into_iter().chain(r[3..].iter().cloned()).collect(),
    ))
}
/// wire.js owWireRow.
fn ow_wire_row(r: &Value) -> Option<Value> {
    let a = r.as_array().filter(|a| a.len() == 3 || a.len() == 4)?;
    ok(world_pixel_ok(at(a, 0))
        && world_pixel_ok(at(a, 1))
        && finite(at(a, 2)).is_some_and(|s| s >= 0.0))?;
    if a.len() == 3 || a[3].is_null() {
        return Some(Value::Array(a[..3].to_vec()));
    }
    ok(finite(at(a, 3)).is_some_and(|c| c >= 0.0))?;
    Some(r.clone())
}
/// `[...new Set(ids)]`: each once, in first order.
fn once(ids: impl Iterator<Item = Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for id in ids {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// `validOwIn` (src/net/wire.js validOwIn): a client's `ow` word, projected.
pub fn valid_ow_in(v: &Value) -> Value {
    ow_in(v).map_or(Value::Null, Value::Object)
}
fn ow_in(m: &Value) -> Option<Obj> {
    let k = kind(m, OW_KINDS)?;
    if k == "sp" {
        let ids =
            arr(get(m, "ids")).filter(|a| (1..=OW_WORD_IDS_MAX as usize).contains(&a.len()))?;
        ok(ids.iter().all(ow_wire_id))?;
        return Some(obj(vec![
            ("k", "sp".into()),
            ("ids", Value::Array(once(ids.iter().cloned()))),
        ]));
    }
    let rows =
        arr(get(m, "rows")).filter(|a| (1..=OW_WORD_ROWS_MAX as usize).contains(&a.len()))?;
    if k == "gr" {
        // each stone once: a Map keyed by the row's numbers keeps the first place and the last row
        let mut kept: Vec<(Vec<f64>, Value)> = Vec::new();
        for r in rows {
            let g = ow_grave_in(r.as_array()?)?;
            let key: Vec<f64> = g.iter().map(|x| num_of(Some(x))).collect();
            match kept.iter_mut().find(|(k, _)| *k == key) {
                Some(slot) => slot.1 = Value::Array(g),
                None => kept.push((key, Value::Array(g))),
            }
        }
        return Some(obj(vec![
            ("k", "gr".into()),
            (
                "rows",
                Value::Array(kept.into_iter().map(|(_, g)| g).collect()),
            ),
        ]));
    }
    let rows: Option<Vec<Value>> = rows.iter().map(ow_wire_row).collect();
    Some(obj(vec![("k", "dg".into()), ("rows", Value::Array(rows?))]))
}

/// `validOwOut` (src/net/wire.js validOwOut): a cell's `ow` word, projected for the client.
pub fn valid_ow_out(v: &Value) -> Value {
    ow_out(v).map_or(Value::Null, Value::Object)
}
fn ow_out(m: &Value) -> Option<Obj> {
    let k = kind(m, OW_KINDS)?;
    let (key, list): (&str, Vec<Value>) = if k == "sp" {
        let ids = arr(get(m, "ids"))?;
        (
            "ids",
            once(
                ids.iter()
                    .take(OW_CELL_SPENT_MAX as usize)
                    .filter(|v| ow_wire_id(v))
                    .cloned(),
            ),
        )
    } else {
        let rows = arr(get(m, "rows"))?;
        if k == "gr" {
            (
                "rows",
                rows.iter()
                    .take(OW_CELL_GRAVES_MAX as usize)
                    .filter_map(ow_grave_out)
                    .collect(),
            )
        } else {
            (
                "rows",
                rows.iter()
                    .take(OW_CELL_ROWS_MAX as usize)
                    .filter_map(ow_wire_row)
                    .collect(),
            )
        }
    };
    ok(!list.is_empty())?;
    Some(obj(vec![("k", k.into()), (key, Value::Array(list))]))
}

// ─── The serpent (wire.js validSerpentIn, validSerpentOut and their helpers) ───

fn sp_xz(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= SERPENT_XZ_BOUND as f64)
}
fn sp_ms(v: Option<&Value>) -> bool {
    ms_ok(v)
}
fn sp_hp(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| (0.0..=SERPENT_HP_MAX as f64).contains(&x))
}
fn pose_bound(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= POSE_BOUND as f64)
}
fn safe_pose_bound(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| x.abs() <= POSE_BOUND as f64)
}

/// `validSerpentIn` (src/net/wire.js validSerpentIn): a client's serpent word, projected.
pub fn valid_serpent_in(v: &Value) -> Value {
    serpent_in(v).map_or(Value::Null, Value::Object)
}
fn serpent_in(m: &Value) -> Option<Obj> {
    let k = kind(m, SERPENT_KINDS)?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "in" => {
            ok(sint_ge(f("d"), 0.0)
                && int_in(f("bv"), 0.0, 999.0)
                && int_in(f("lv"), 1.0, SERPENT_LV_WIRE_MAX as f64))?;
            ok(int_in(f("hl"), -1.0, SERPENT_HULL_MAX as f64)
                && pose_bound(f("sx"))
                && pose_bound(f("sz")))?;
            Some(kv(&["d", "bv", "lv", "hl", "sx", "sz"]))
        }
        // `r` 1 a hand's own weapons; `h` a hand's one blow, its kind with its terms, for the game server to roll
        "hit" => {
            let d = finite(f("d"))?;
            ok(d <= SERPENT_DMG_WIRE_MAX as f64 && int_in(f("z"), 0.0, 2.0))?;
            ok(f("r").is_none() || flag(f("r")))?;
            let r1 = is(f("r"), 1.0);
            let Some(h) = f("h") else {
                ok(d > 0.0)?;
                let mut o = kv(&["d", "z"]);
                if r1 {
                    put(&mut o, "r", num(1.0));
                }
                return Some(o);
            };
            let hs = Some(h);
            let gun = !r1 && is(hs, GUN);
            let hand = r1 && (is(hs, 1.0) || is(hs, 2.0));
            ok((hand || gun) && d >= 0.0)?;
            let terms = read_boss_terms(m, num_of(hs))?;
            let mut o = kv(&["d", "z"]);
            if !gun {
                put(&mut o, "r", num(1.0));
            }
            put(&mut o, "h", h.clone());
            Some(merge(o, terms))
        }
        "wr" => flag(f("w")).then(|| kv(&["w"])),
        "vt" => int_in(f("v"), 0.0, BODY_WORD_MAX as f64).then(|| kv(&["v"])),
        "site" => {
            ok(sint_ge(f("d"), 0.0)
                && safe_pose_bound(f("sx"))
                && safe_pose_bound(f("sz"))
                && st(f("pl")).is_some())?;
            ok(f("sl").is_none() || int_in(f("sl"), 1.0, 999.0))?;
            ok(place_ok(f("pl")))?;
            let mut o = kv(&["d", "sx", "sz", "pl"]);
            if f("sl").is_some() {
                put(&mut o, "sl", cl(f("sl")));
            }
            Some(o)
        }
        _ => {
            ok(sint_ge(f("i"), 1.0))?;
            if k == "esc" {
                return Some(kv(&["i"]));
            }
            (sp_xz(f("x")) && sp_xz(f("z"))).then(|| {
                obj(vec![
                    ("k", "held".into()),
                    ("i", cl(f("i"))),
                    ("x", cl(f("x"))),
                    ("z", cl(f("z"))),
                ])
            })
        }
    }
}

/// wire.js spLeg.
fn sp_leg(l: &Value) -> Option<Obj> {
    let f = |k: &str| get(l, k);
    ok(l.is_object()
        && flag(f("k"))
        && sp_ms(f("at"))
        && sp_xz(f("x"))
        && sp_xz(f("z"))
        && yaw8(f("yw")))?;
    ok(finite(f("v")).is_some_and(|v| v > 0.0 && v <= 100.0))?;
    let mut o = copy_fields(l, &["k", "at", "x", "z", "yw", "v"]);
    if is(f("k"), 1.0) {
        ok(finite(f("r")).is_some_and(|r| r > 0.0 && r <= 1000.0)
            && (is(f("sd"), 1.0) || is(f("sd"), -1.0)))?;
        o.extend(copy_fields(l, &["r", "sd"]));
    }
    if is(f("j"), 1.0) {
        put(&mut o, "j", num(1.0));
    }
    Some(o)
}
/// wire.js spMode.
fn sp_mode(d: &Value) -> Option<Obj> {
    (d.is_object() && sp_ms(get(d, "at")) && int_in(get(d, "m"), 0.0, (SERPENT_MODES - 1) as f64))
        .then(|| copy_fields(d, &["at", "m"]))
}
/// wire.js spAtk.
fn sp_atk(a: &Value) -> Option<Obj> {
    let f = |k: &str| get(a, k);
    ok(a.is_object()
        && sint_ge(f("i"), 1.0)
        && int_in(f("a"), 0.0, (SERPENT_ATTACKS - 1) as f64)
        && sp_ms(f("at")))?;
    ok(sp_xz(f("x")) && sp_xz(f("z")) && yaw8(f("yw")))?;
    let tg = arr(f("tg")).filter(|t| t.len() <= 2)?;
    ok(tg.iter().all(|p| {
        p.as_array()
            .is_some_and(|p| p.len() == 2 && sp_xz(at(p, 0)) && sp_xz(at(p, 1)))
    }))?;
    ok(f("s").is_none() || id_ok(f("s")))?;
    let mut o = copy_fields(a, &["i", "a", "at", "x", "z", "yw", "tg"]);
    if f("s").is_some() {
        put(&mut o, "s", cl(f("s")));
    }
    Some(o)
}
/// wire.js spCoil.
fn sp_coil(c: &Value) -> Option<Obj> {
    let f = |k: &str| get(c, k);
    ok(c.is_object()
        && sint_ge(f("i"), 1.0)
        && (matches!(f("s"), Some(Value::Null)) || id_ok(f("s"))))?;
    ok(sp_xz(f("x")) && sp_xz(f("z")) && yaw8(f("th")))?;
    ok(sp_ms(f("at"))
        && sp_ms(f("until"))
        && sp_hp(f("h"))
        && sp_hp(f("m"))
        && le(f("h"), f("m")))?;
    ok(f("off").is_none() || sp_ms(f("off")))?;
    ok(f("w").is_none() || sp_ms(f("w")))?;
    let mut o = copy_fields(c, &["i", "s", "x", "z", "th", "at", "until", "h", "m"]);
    if f("w").is_some() {
        put(&mut o, "w", cl(f("w")));
    }
    put(
        &mut o,
        "off",
        if f("off").is_some() {
            cl(f("off"))
        } else {
            num(0.0)
        },
    );
    Some(order(
        o,
        &[
            "i", "s", "x", "z", "th", "at", "w", "until", "off", "h", "m",
        ],
    ))
}
/// wire.js spChart.
fn sp_chart(dm: &Value) -> Option<Value> {
    let a = dm.as_array()?;
    let row = |r: &Value| -> Option<Value> {
        let f = |k: &str| get(r, k);
        ok(r.is_object() && st(f("n")).is_some() && int_in(f("h"), -1.0, SERPENT_HULL_MAX as f64))?;
        ok(sp_hp(f("d"))
            && sp_hp(f("c"))
            && le(f("c"), f("d"))
            && int_in(f("x"), 0.0, 1e6)
            && sp_hp(f("b")))?;
        let mut o = obj(vec![("n", sanitize(f("n")?))]);
        o.extend(copy_fields(r, &["h", "d", "c", "x", "b"]));
        Some(Value::Object(o))
    };
    let rows: Option<Vec<Value>> = a.iter().take(SERPENT_CHART_MAX as usize).map(row).collect();
    rows.map(Value::Array)
}
/// wire.js spFell and dgFell: the kill, its names and its chart (`chart` the kind's own).
fn boss_fell(x: &Value, top_max: i64, chart: fn(&Value) -> Option<Value>) -> Option<Obj> {
    let f = |k: &str| get(x, k);
    ok(x.is_object() && ms_ok(f("at")) && int_in(f("n"), 0.0, 100_000.0))?;
    let dm = match f("dm") {
        Some(dm) => Some(chart(dm)?),
        None => None,
    };
    let mut o = obj(vec![
        ("at", cl(f("at"))),
        ("top", names(f("top"), top_max as usize, false)),
        ("n", cl(f("n"))),
    ]);
    if let Some(dm) = dm {
        put(&mut o, "dm", dm);
    }
    Some(o)
}
fn sp_fell(x: &Value) -> Option<Obj> {
    boss_fell(x, SERPENT_TOP_MAX, sp_chart)
}

/// `validSerpentOut` (src/net/wire.js validSerpentOut): the serpent's cell's word, projected for the client.
pub fn valid_serpent_out(v: &Value) -> Value {
    serpent_out(v).map_or(Value::Null, Value::Object)
}
fn serpent_out(m: &Value) -> Option<Obj> {
    let k = kind(m, SERPENT_OUT_KINDS)?;
    if k == "st" || k == "no" || k == "rcpt" {
        return serpent_out_of(m, k);
    }
    let (sx, sz) = (get(m, "sx"), get(m, "sz"));
    let site = if sx.is_none() && sz.is_none() {
        Obj::new()
    } else {
        ok(pose_bound(sx) && pose_bound(sz))?;
        copy_fields(m, &["sx", "sz"])
    };
    Some(merge(serpent_out_of(m, k)?, site))
}
/// wire.js serpentOutOf: a word's own fields.
fn serpent_out_of(m: &Value, k: &str) -> Option<Obj> {
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "bd" => Some(obj(vec![("k", "bd".into())])),
        "st" => serpent_state(m),
        "sw" => sp_leg(f("l")?).map(|l| obj(vec![("k", "sw".into()), ("l", Value::Object(l))])),
        "dv" => sp_mode(m).map(|d| merge(obj(vec![("k", "dv".into())]), d)),
        "atk" => sp_atk(m).map(|a| merge(obj(vec![("k", "atk".into())]), a)),
        "hp" => {
            ok(sp_hp(f("h"))
                && sp_hp(f("m"))
                && le(f("h"), f("m"))
                && (f("n").is_none() || int_in(f("n"), 0.0, 100_000.0)))?;
            let mut o = kv(&["h", "m"]);
            if f("n").is_some() {
                put(&mut o, "n", cl(f("n")));
            }
            Some(o)
        }
        "ph" => (int_in(f("n"), 1.0, 3.0) && sp_ms(f("until"))).then(|| kv(&["n", "until"])),
        "coil" => sp_coil(m).map(|c| merge(obj(vec![("k", "coil".into())]), c)),
        "ch" => (sint_ge(f("i"), 1.0) && sp_hp(f("h"))).then(|| kv(&["i", "h"])),
        "cb" => {
            ok(sint_ge(f("i"), 1.0) && st(f("n")).is_some() && sp_ms(f("at")) && sp_ms(f("su")))?;
            let mut o = kv(&["i", "at", "su"]);
            put(&mut o, "n", sanitize(f("n")?));
            Some(order(o, &["k", "i", "n", "at", "su"]))
        }
        "cr" | "cx" => (sint_ge(f("i"), 1.0) && sp_ms(f("at"))).then(|| kv(&["i", "at"])),
        "mael" => (sp_ms(f("at")) && sp_xz(f("x")) && sp_xz(f("z"))).then(|| kv(&["at", "x", "z"])),
        "fell" => {
            let fell = sp_fell(m)?;
            // the hub's word names the day and the place it fell off
            ok(f("d").is_none() || sint_ge(f("d"), 0.0))?;
            let mut o = merge(obj(vec![("k", "fell".into())]), fell);
            if f("d").is_some() {
                put(&mut o, "d", cl(f("d")));
            }
            if let Some(near) = f("near")
                .filter(|n| n.is_string())
                .map(sanitize)
                .filter(truthy)
            {
                put(&mut o, "near", near);
            }
            Some(o)
        }
        "gone" => sp_ms(f("at")).then(|| kv(&["at"])),
        "no" => st(f("m"))
            .is_some_and(|w| SERPENT_NO_WORDS.contains(&w))
            .then(|| kv(&["m"])),
        "at" => (sint_ge(f("d"), 0.0)
            && sint(f("sx")).is_some()
            && sint(f("sz")).is_some()
            && place_ok(f("pl")))
        .then(|| kv(&["d", "pl"])),
        "rcpt" => wire_receipt(f("r"), "l1.", SERPENT_RECEIPT_WIRE_MAX).then(|| kv(&["r"])),
        _ => None,
    }
}
/// wire.js serpentOutOf's `st`: the whole state.
fn serpent_state(m: &Value) -> Option<Obj> {
    let f = |key: &str| get(m, key);
    ok(sint_ge(f("d"), 0.0) && boss_id_ok(f("b")) && pose_bound(f("sx")) && pose_bound(f("sz")))?;
    ok(int_in(f("ph"), 1.0, 3.0) && sp_hp(f("h")) && sp_hp(f("m")) && le(f("h"), f("m")))?;
    ok(sp_ms(f("sh"))
        && sp_ms(f("su"))
        && sp_ms(f("sa"))
        && int_in(f("n"), 0.0, 100_000.0)
        && sp_ms(f("op")))?;
    let legs = arr(f("legs")).filter(|a| (1..=SERPENT_LEGS_MAX as usize).contains(&a.len()))?;
    let modes = arr(f("modes")).filter(|a| (1..=SERPENT_MODES_MAX as usize).contains(&a.len()))?;
    let legs: Option<Vec<Value>> = legs.iter().map(|l| sp_leg(l).map(Value::Object)).collect();
    let modes: Option<Vec<Value>> = modes
        .iter()
        .map(|d| sp_mode(d).map(Value::Object))
        .collect();
    let (legs, modes) = (legs?, modes?);
    let opt = |key: &str, read: fn(&Value) -> Option<Obj>| -> Option<Value> {
        match f(key) {
            None | Some(Value::Null) => Some(Value::Null),
            Some(v) => read(v).map(Value::Object),
        }
    };
    let coil = opt("coil", sp_coil)?;
    let mael = opt("mael", |x| {
        (sp_ms(get(x, "at")) && sp_xz(get(x, "x")) && sp_xz(get(x, "z")))
            .then(|| copy_fields(x, &["at", "x", "z"]))
    })?;
    let atk = opt("atk", sp_atk)?;
    let fell = opt("fell", sp_fell)?;
    ok(nullish(f("gone")) || sp_ms(f("gone")))?;
    let mut o = obj(vec![("k", "st".into())]);
    o.extend(copy_fields(m, &["d", "b", "sx", "sz", "ph", "h", "m"]));
    put(&mut o, "legs", Value::Array(legs));
    put(&mut o, "modes", Value::Array(modes));
    put(&mut o, "coil", coil);
    put(&mut o, "mael", mael);
    put(&mut o, "atk", atk);
    o.extend(copy_fields(m, &["sh", "su", "sa", "n", "op"]));
    put(&mut o, "fell", fell);
    if is(f("bb"), 1.0) {
        put(&mut o, "bb", num(1.0));
    }
    put(
        &mut o,
        "gone",
        if nullish(f("gone")) {
            Value::Null
        } else {
            cl(f("gone"))
        },
    );
    Some(o)
}

// ─── The dragon (wire.js validDragonIn, validDragonOut and their helpers) ───

fn dg_xz(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= DRAGON_XZ_BOUND as f64)
}
fn dg_hp(v: Option<&Value>) -> bool {
    sint(v).is_some_and(|x| (0.0..=DRAGON_HP_MAX as f64).contains(&x))
}
fn dg_yaw(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| x.abs() <= 4.0)
}
fn dg_alt(v: Option<&Value>) -> bool {
    finite(v).is_some_and(|x| (-10.0..=1000.0).contains(&x))
}

/// `validDragonIn` (src/net/wire.js validDragonIn): a client's dragon word, projected.
pub fn valid_dragon_in(v: &Value) -> Value {
    dragon_in(v).map_or(Value::Null, Value::Object)
}
fn dragon_in(m: &Value) -> Option<Obj> {
    let k = kind(m, DRAGON_KINDS)?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "ask" => sint_ge(f("w"), 0.0).then(|| kv(&["w"])),
        "vt" => int_in(f("v"), 0.0, BODY_WORD_MAX as f64).then(|| kv(&["v"])),
        "in" => {
            ok(sint_ge(f("w"), 0.0)
                && int_in(f("bv"), 0.0, 999.0)
                && int_in(f("lv"), 1.0, DRAGON_LV_WIRE_MAX as f64))?;
            ok(pose_bound(f("sx")) && pose_bound(f("sz")))?;
            Some(kv(&["w", "bv", "lv", "sx", "sz"]))
        }
        _ => {
            // a blow that reached it for nothing is told where the game server rolls, with its terms
            ok(int_in(f("r"), 0.0, 2.0))?;
            let named = read_boss_terms(m, num_of(f("r")))?;
            ok(finite(f("d")).is_some_and(|d| (0.0..=DRAGON_DMG_WIRE_MAX as f64).contains(&d)))?;
            Some(merge(kv(&["d", "r"]), named))
        }
    }
}

/// eliteGates/egShape.js egStampOk: a blow's shape stamp, `bound` the frame's coordinate bound.
fn eg_stamp_ok(s: &Value, bound: f64) -> bool {
    let Some(s) = s.as_array() else { return false };
    let Some(kind) = s.first().and_then(Value::as_str) else {
        return false;
    };
    let n = |i: usize, lo: f64, hi: f64| finite(s.get(i)).is_some_and(|x| x >= lo && x <= hi);
    let b = |i: usize| n(i, -bound, bound);
    match kind {
        "d" => s.len() == 4 && b(1) && b(2) && n(3, 0.1, 80.0),
        "l" => s.len() == 6 && b(1) && b(2) && b(3) && b(4) && n(5, 0.1, 80.0),
        "c" => {
            s.len() == 6 && b(1) && b(2) && n(3, -4.0, 4.0) && n(4, 0.1, 80.0) && n(5, 1.0, 360.0)
        }
        "r" => {
            s.len() == 5
                && b(1)
                && b(2)
                && n(3, 0.0, 80.0)
                && n(4, 0.1, 120.0)
                && num_of(s.get(3)) < num_of(s.get(4))
        }
        "a" => s.len() == 1,
        "h" => {
            s.len() >= 4
                && (s.len() - 1) % 3 == 0
                && s.len() <= 1 + 3 * 8
                && (1..s.len()).all(|i| {
                    if (i - 1) % 3 == 2 {
                        n(i, 0.1, 40.0)
                    } else {
                        b(i)
                    }
                })
        }
        _ => false,
    }
}
/// wire.js dgLeg.
fn dg_leg(l: &Value) -> Option<Value> {
    let f = |k: &str| get(l, k);
    ok(l.is_object() && ms_ok(f("at")))?;
    if is(f("k"), 0.0) {
        ok(ms_ok(f("ms"))
            && num_of(f("ms")) <= 600_000.0
            && ["x", "z", "tx", "tz"].iter().all(|k| dg_xz(f(k))))?;
        ok(dg_alt(f("a")) && dg_alt(f("ta")) && dg_yaw(f("yw")) && flag(f("e")))?;
        let mut o = obj(vec![("k", num(0.0))]);
        o.extend(copy_fields(
            l,
            &["at", "ms", "x", "z", "a", "tx", "tz", "ta", "yw", "e"],
        ));
        return Some(Value::Object(o));
    }
    ok(is(f("k"), 1.0)
        && dg_xz(f("cx"))
        && dg_xz(f("cz"))
        && finite(f("r")).is_some_and(|r| (1.0..=2000.0).contains(&r)))?;
    ok(dg_yaw(f("a0"))
        && (is(f("sd"), 1.0) || is(f("sd"), -1.0))
        && dg_alt(f("a"))
        && dg_alt(f("ta"))
        && ms_ok(f("ams")))?;
    let mut o = obj(vec![("k", num(1.0))]);
    o.extend(copy_fields(
        l,
        &["at", "cx", "cz", "r", "a0", "sd", "a", "ta", "ams"],
    ));
    Some(Value::Object(o))
}
/// wire.js dgLegs.
fn dg_legs(legs: Option<&Value>) -> Option<Value> {
    let a = arr(legs).filter(|a| (1..=DRAGON_LEGS_MAX as usize).contains(&a.len()))?;
    let out: Option<Vec<Value>> = a.iter().map(dg_leg).collect();
    out.map(Value::Array)
}
/// wire.js dgBlow.
fn dg_blow(b: &Value) -> Option<Obj> {
    let f = |k: &str| get(b, k);
    ok(b.is_object()
        && sint_ge(f("i"), 1.0)
        && int_in(f("a"), 0.0, (DRAGON_BLOW_KINDS - 1) as f64)
        && ms_ok(f("at")))?;
    ok(ms_ok(f("wu")) && num_of(f("wu")) <= 60_000.0)?;
    let s = arr(f("s")).filter(|s| (1..=10).contains(&s.len()))?;
    ok(s.iter().all(|x| eg_stamp_ok(x, DRAGON_XZ_BOUND as f64)))?;
    // a sweep's span, judged over its length
    ok(f("sp").is_none() || (ms_ok(f("sp")) && num_of(f("sp")) <= 10_000.0))?;
    let mut o = copy_fields(b, &["i", "a", "at", "wu", "s"]);
    if f("sp").is_some_and(truthy) {
        put(&mut o, "sp", cl(f("sp")));
    }
    Some(o)
}
/// wire.js dgChart.
fn dg_chart(dm: &Value) -> Option<Value> {
    let a = dm.as_array()?;
    let row = |r: &Value| -> Option<Value> {
        let f = |k: &str| get(r, k);
        ok(r.is_object()
            && st(f("n")).is_some()
            && int_in(f("l"), 1.0, DRAGON_LV_WIRE_MAX as f64))?;
        ok(dg_hp(f("d")) && int_in(f("h"), 0.0, 1e6) && dg_hp(f("b")))?;
        let mut o = copy_fields(r, &["l"]);
        put(&mut o, "n", sanitize(f("n")?));
        o.extend(copy_fields(r, &["d", "h", "b"]));
        Some(Value::Object(o))
    };
    let rows: Option<Vec<Value>> = a.iter().take(DRAGON_CHART_MAX as usize).map(row).collect();
    rows.map(Value::Array)
}
fn dg_fell(x: &Value) -> Option<Obj> {
    boss_fell(x, DRAGON_TOP_MAX, dg_chart)
}

/// `validDragonOut` (src/net/wire.js validDragonOut): the dragon's cell's word, projected for the client.
pub fn valid_dragon_out(v: &Value) -> Value {
    dragon_out(v).map_or(Value::Null, Value::Object)
}
fn dragon_out(m: &Value) -> Option<Obj> {
    let k = kind(m, DRAGON_OUT_KINDS)?;
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "no" => {
            return st(f("m"))
                .is_some_and(|w| DRAGON_NO_WORDS.contains(&w))
                .then(|| kv(&["m"]));
        }
        "bd" => return Some(obj(vec![("k", "bd".into())])),
        "rcpt" => return wire_receipt(f("r"), "z1.", DRAGON_RECEIPT_WIRE_MAX).then(|| kv(&["r"])),
        "omen" => {
            let s_ok = matches!(f("s"), Some(Value::Null))
                || sint(f("s")).is_some_and(|s| (0.0..=4_294_967_295.0).contains(&s));
            return (sint_ge(f("w"), 0.0) && s_ok).then(|| kv(&["w", "s"]));
        }
        _ => {}
    }
    ok(pose_bound(f("sx")) && pose_bound(f("sz")) && sint_ge(f("w"), 0.0))?;
    let w = dragon_out_of(m, k)?;
    Some(merge(w, copy_fields(m, &["w", "sx", "sz"])))
}
/// wire.js dragonOutOf: a fight word's own fields.
fn dragon_out_of(m: &Value, k: &str) -> Option<Obj> {
    let f = |key: &str| get(m, key);
    let kv = |pairs: &[&str]| merge(obj(vec![("k", k.into())]), copy_fields(m, pairs));
    match k {
        "st" => {
            ok(int_in(f("b"), 0.0, 1.0)
                && int_in(f("ph"), 1.0, 3.0)
                && dg_hp(f("h"))
                && dg_hp(f("m"))
                && le(f("h"), f("m")))?;
            ok(int_in(f("md"), 0.0, 1.0)
                && ms_ok(f("mu"))
                && ms_ok(f("sh"))
                && ms_ok(f("lv"))
                && ms_ok(f("op")))?;
            ok(int_in(f("n"), 0.0, 100_000.0))?;
            let legs = dg_legs(f("legs"))?;
            let blows = arr(f("blows")).filter(|a| a.len() <= DRAGON_BLOWS_WIRE_MAX as usize)?;
            let blows: Option<Vec<Value>> = blows
                .iter()
                .map(|b| dg_blow(b).map(Value::Object))
                .collect();
            let blows = blows?;
            let fell = if nullish(f("fell")) {
                Value::Null
            } else {
                Value::Object(dg_fell(f("fell")?)?)
            };
            ok(nullish(f("gone")) || ms_ok(f("gone")))?;
            ok(f("ma").is_none() || ms_ok(f("ma")))?;
            let mut o = kv(&["b", "ph", "h", "m", "md", "mu", "sh", "n", "lv", "op"]);
            if f("ma").is_some() {
                put(&mut o, "ma", cl(f("ma")));
            }
            put(&mut o, "legs", legs);
            put(&mut o, "blows", Value::Array(blows));
            put(&mut o, "fell", fell);
            put(
                &mut o,
                "gone",
                if nullish(f("gone")) {
                    Value::Null
                } else {
                    cl(f("gone"))
                },
            );
            if is(f("bb"), 1.0) {
                put(&mut o, "bb", num(1.0));
            }
            Some(order(
                o,
                &[
                    "k", "b", "ph", "h", "m", "md", "ma", "mu", "sh", "legs", "blows", "n", "lv",
                    "op", "fell", "gone", "bb",
                ],
            ))
        }
        "mv" => dg_legs(f("legs")).map(|legs| obj(vec![("k", "mv".into()), ("legs", legs)])),
        "atk" => dg_blow(m).map(|b| merge(obj(vec![("k", "atk".into())]), b)),
        "hp" => {
            ok(dg_hp(f("h"))
                && dg_hp(f("m"))
                && le(f("h"), f("m"))
                && (f("n").is_none() || int_in(f("n"), 0.0, 100_000.0)))?;
            let mut o = kv(&["h", "m"]);
            if f("n").is_some() {
                put(&mut o, "n", cl(f("n")));
            }
            Some(o)
        }
        "ph" => (int_in(f("n"), 1.0, 3.0) && ms_ok(f("until"))).then(|| kv(&["n", "until"])),
        "md" => (int_in(f("m"), 0.0, 1.0) && ms_ok(f("at")) && ms_ok(f("until")))
            .then(|| kv(&["m", "at", "until"])),
        "fell" => dg_fell(m).map(|fell| merge(obj(vec![("k", "fell".into())]), fell)),
        "gone" => ms_ok(f("at")).then(|| kv(&["at"])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hand_written_regexes_hold_the_js_shapes() {
        assert!(raid_key_ok(Some(&json!("12:345:6"))));
        assert!(raid_key_ok(Some(&json!("61:0:0"))));
        assert!(raid_key_ok(Some(&json!("70:-12:3"))));
        assert!(!raid_key_ok(Some(&json!("62:5:3"))));
        assert!(!raid_key_ok(Some(&json!("06:5:3"))));
        assert!(!raid_key_ok(Some(&json!("6:-5:0"))));
        assert!(raid_sig_shape("123.4.5.-6.7"));
        assert!(!raid_sig_shape("123.4.56.6.7"));
        assert!(ow_wire_id(&json!("b-12.34.5")));
        assert!(!ow_wire_id(&json!("x1.2.3")));
        assert!(siege_npc_id(Some(&json!("n12"))));
        assert!(!siege_npc_id(Some(&json!("n13"))));
        assert!(!siege_npc_id(Some(&json!("n01"))));
        assert_eq!(
            gate_place_wire("  Daggerfall,  the  Bay! "),
            "Daggerfall, the Bay"
        );
    }
}
