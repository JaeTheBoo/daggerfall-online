//! The peers family of the wire's laws, ported from the JS one function at a time (see law/mod.rs).

use serde_json::{Map, Value};

use super::num;
use crate::relay::limits::{CHAT_ITEMS_BYTES, CHAT_ITEMS_MAX, CHAT_ITEM_MAX};
use crate::relay::{finite, integer, js_len, safe_int};

/// `wire.js` LIVE_EVENTS.
const LIVE_EVENTS: [&str; 4] = ["dread", "sunbaby", "rocket", "newera"];

/// `dice.js` bounds.
const ROLL_DICE_MAX: f64 = 10.0;
const ROLL_SIDES_MAX: f64 = 1000.0;
const ROLL_MOD_MAX: f64 = 1000.0;

/// `identityToken.js` TITLES.
const TITLES: [&str; 83] = [
    "founder",
    "developer",
    "dungeonmaster",
    "disciple",
    "apostle",
    "hierophant",
    "shadowfang",
    "penitent",
    "gatebreaker",
    "herald",
    "warden",
    "protector",
    "crowned",
    "keeper",
    "champion",
    "grandchampion",
    "arenachampion",
    "aegis",
    "primarch",
    "crystalfist",
    "hourbreaker",
    "hoursfirst",
    "iliacchampion",
    "chaptermaster",
    "chapterofficer",
    "formermaster",
    "highmaster",
    "seasonmaster",
    "ilovelamp",
    "grandmaster",
    "coilbreaker",
    "spirewalker",
    "beaconlighter",
    "kynbane",
    "unfallen",
    "lonebeacon",
    "battlemage",
    "wellheadwalker",
    "mastergallery",
    "mastercairn",
    "mastershade",
    "masterwellhead",
    "spirechampion",
    "spirefirst",
    "wikimaid",
    "doorwarden",
    "covenbane",
    "weirwalker",
    "hourwitness",
    "satakalwitness",
    "starwarden",
    "witchwarden",
    "hearthkeeper",
    "skyfarer",
    "nirnrootsage",
    "bloodhound",
    "beastbane",
    "grandhuntsman",
    "huntlegend",
    "mastermining",
    "masterlogging",
    "masterherbalism",
    "masterhunting",
    "masterfishing",
    "mastersmithing",
    "masterbuilding",
    "masteroutfitting",
    "masterprovisioning",
    "masterenchanting",
    "serpenthunter",
    "deepbane",
    "genesis",
    "wyrmrider",
    "firstwyrmrider",
    "aetherrider",
    "firstaetherrider",
    "dawnbringer",
    "voidwalker",
    "eternalchampion",
    "tremorborn",
    "heartwaker",
    "numidiumecho",
    "coldharbour",
];
/// `identityToken.js` SEAT_TITLES and CHAPTER_TITLES: the titles that carry a `ts` claim (`titleClaimed`).
const CLAIMED_TITLES: [&str; 10] = [
    "warden",
    "protector",
    "crowned",
    "keeper",
    "champion",
    "chaptermaster",
    "chapterofficer",
    "formermaster",
    "highmaster",
    "seasonmaster",
];
/// `identityToken.js` GLYPHS.
const GLYPHS: [&str; 34] = [
    "sprout",
    "dev",
    "mod",
    "dm",
    "disciple",
    "apostle",
    "hierophant",
    "shadowfang",
    "penitent",
    "herald",
    "tower",
    "crownDF",
    "crownWR",
    "crownSN",
    "laurel",
    "aegis",
    "primarch",
    "crystalfist",
    "wikimaid",
    "nirnrootsage",
    "crownSK",
    "crownMW",
    "crownSU",
    "crownVW",
    "crownEW",
    "crownBM",
    "crownCY",
    "origin",
    "oblivion",
    "gatesigil",
    "gearcrown",
    "tonalfork",
    "cog",
    "coldharbour",
];
/// `identityToken.js` GLYPHS_MAX.
const GLYPHS_MAX: usize = GLYPHS.len();
/// `identityToken.js` AURAS.
const AURAS: [&str; 21] = [
    "dagonfire",
    "oblivionward",
    "radiance",
    "shadowcloak",
    "seraphwings",
    "resonance",
    "turninghour",
    "firsthour",
    "maelstrom",
    "beaconlight",
    "burningstair",
    "firstlight",
    "lilacwarren",
    "witchfire",
    "sagesmoke",
    "eternal",
    "dominion",
    "aetherium",
    "gildedcoil",
    "aetherwings",
    "vampirichaze",
];
/// `identityToken.js` ICONS.
const ICONS: [&str; 16] = [
    "tallowskull",
    "twinmoons",
    "wyrdcauldron",
    "soulcake",
    "aetherium",
    "lexicon",
    "gearheart",
    "gatefire",
    "aurbis",
    "elderscroll",
    "azurastar",
    "redmountain",
    "hourglass",
    "sanguinerose",
    "whitegold",
    "guildcrest",
];
/// `identityToken.js` RENOWN_MAX.
const RENOWN_MAX: f64 = 50.0;
/// `heraldryLaw.js` HERALDRY_COLOURS.length.
const HERALDRY_COLOURS_LEN: f64 = 16.0;
/// `armoryLaw.js` ARMORY_PIECES' codes, by slot (head, torso, arms, legs, weapon).
const ARMORY_CODES: [&[u8]; 5] = [b"ab", b"ab", b"abcd", b"ab", b"ab"];
/// `effectLaw.js` EFFECTS' codes, by slot (kill, portal, mount).
const EFFECT_CODES: [&[u8]; 3] = [b"abcd", b"abcd", b"abcd"];
/// `houseLaw.js` bounds.
const HOUSE_NAME_MAX: usize = 24;
const HOUSE_GIVEN_MAX: usize = 20;
const HOUSE_GEN_MAX: f64 = 20.0;

/// The string a value holds, when it is one of `list` (`typeof v === 'string' && LIST.includes(v)`).
fn word_of<'a>(v: Option<&'a Value>, list: &[&str]) -> Option<&'a str> {
    v.and_then(Value::as_str).filter(|s| list.contains(s))
}

/// `JSON.stringify(v).length`: the UTF-16 length of the JSON the JS writes for a value.
fn json_len(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(b) => {
            if *b {
                4
            } else {
                5
            }
        }
        Value::Number(n) => n.as_f64().map_or(4, |f| js_number(f).len()),
        Value::String(s) => json_str_len(s),
        Value::Array(a) => 2 + a.iter().map(json_len).sum::<usize>() + a.len().saturating_sub(1),
        Value::Object(o) => {
            2 + o
                .iter()
                .map(|(k, v)| json_str_len(k) + 1 + json_len(v))
                .sum::<usize>()
                + o.len().saturating_sub(1)
        }
    }
}

/// A string's JSON length as `JSON.stringify` escapes it, quotes included.
fn json_str_len(s: &str) -> usize {
    2 + s
        .chars()
        .map(|c| match c {
            '"' | '\\' | '\u{8}' | '\u{c}' | '\n' | '\r' | '\t' => 2,
            c if (c as u32) < 0x20 => 6,
            c => c.len_utf16(),
        })
        .sum::<usize>()
}

/// `Number.prototype.toString` of a finite number (ASCII, so its byte length is its JS length).
fn js_number(f: f64) -> String {
    if !f.is_finite() {
        return "null".into();
    }
    if f == 0.0 {
        return "0".into();
    }
    let sign = if f < 0.0 { "-" } else { "" };
    // Rust's `{:e}` writes the shortest round-trip digits, as JS does; only the layout differs.
    let e = format!("{:e}", f.abs());
    let (mant, exp) = e.split_once('e').unwrap_or((&e, "0"));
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
        let frac = if b.is_empty() {
            String::new()
        } else {
            format!(".{b}")
        };
        let es = if n > 0 { "+" } else { "-" };
        format!("{a}{frac}e{es}{}", (n - 1).abs())
    };
    format!("{sign}{body}")
}

/// `wire.js` validChatItem: a plain object of 1..48 keys, each 1..128 units and not `__proto__`, whose JSON fits
/// CHAT_ITEM_MAX.
pub(crate) fn valid_chat_item(v: &Value) -> bool {
    let Value::Object(o) = v else { return false };
    if o.is_empty() || o.len() > 48 {
        return false;
    }
    if o.keys()
        .any(|k| k.is_empty() || js_len(k) > 128 || k == "__proto__")
    {
        return false;
    }
    json_len(v) <= CHAT_ITEM_MAX as usize
}

/// `wire.js` validChatItems: one to CHAT_ITEMS_MAX items, each a chat item, their JSON within CHAT_ITEMS_BYTES.
pub fn valid_chat_items(v: &Value) -> Value {
    let Value::Array(a) = v else {
        return Value::Null;
    };
    if a.is_empty() || a.len() > CHAT_ITEMS_MAX as usize {
        return Value::Null;
    }
    let mut bytes = 0;
    for one in a {
        if !valid_chat_item(one) {
            return Value::Null;
        }
        bytes += json_len(one);
        if bytes > CHAT_ITEMS_BYTES as usize {
            return Value::Null;
        }
    }
    v.clone()
}

/// `dice.js` validRollSpec: {n, m, k} integers in the bounds.
pub(crate) fn valid_roll_spec(s: &Value) -> Option<(f64, f64, f64)> {
    let n = integer(s.get("n")).filter(|n| (1.0..=ROLL_DICE_MAX).contains(n))?;
    let m = integer(s.get("m")).filter(|m| (2.0..=ROLL_SIDES_MAX).contains(m))?;
    let k = integer(s.get("k")).filter(|k| (-ROLL_MOD_MAX..=ROLL_MOD_MAX).contains(k))?;
    Some((n, m, k))
}

/// `dice.js` validRoll: the spec's law, n dice each 1..m, the total their sum plus k.
pub fn valid_roll(v: &Value) -> Value {
    let ok = (|| {
        let (n, m, k) = valid_roll_spec(v)?;
        let dice = v.get("dice")?.as_array().filter(|d| d.len() as f64 == n)?;
        let mut sum = 0.0;
        for d in dice {
            sum += integer(Some(d)).filter(|d| (1.0..=m).contains(d))?;
        }
        (finite(v.get("total")) == Some(sum + k)).then_some(())
    })();
    Value::Bool(ok.is_some())
}

/// `wire.js` validLiveEvent: a known event word and a positive safe-integer stamp.
pub fn valid_live_event(v: &Value) -> Value {
    let ok = word_of(v.get("kind"), &LIVE_EVENTS).is_some()
        && safe_int(v.get("at")).is_some_and(|at| at > 0);
    Value::Bool(ok)
}

/// `wire.js` mutedUntilOf: a `muted` frame's `until`, a safe integer from 0, or null.
pub fn muted_until_of(v: &Value) -> Value {
    safe_int(v.get("until"))
        .filter(|u| *u >= 0)
        .map_or(Value::Null, Value::from)
}

/// `identityToken.js` seatTitleClaimOk: [seat key 0..2^32-1, Season 0..9999].
fn seat_title_claim(ts: Option<&Value>) -> Option<(i64, i64)> {
    let ts = ts?.as_array().filter(|a| a.len() == 2)?;
    let key = safe_int(ts.first()).filter(|k| (0..=0xffff_ffff).contains(k))?;
    let season = safe_int(ts.get(1)).filter(|s| (0..=9999).contains(s))?;
    Some((key, season))
}

/// `wire.js` readBadge: `{title, glyphs, ts?}`, the title and glyphs checked against their vocabularies.
pub fn read_badge(v: &Value) -> Value {
    let title = word_of(v.get("title"), &TITLES);
    let mut glyphs: Vec<&str> = Vec::new();
    if let Some(Value::Array(a)) = v.get("glyphs") {
        for g in a {
            let Some(g) = word_of(Some(g), &GLYPHS) else {
                continue;
            };
            if glyphs.contains(&g) {
                continue;
            }
            if glyphs.len() >= GLYPHS_MAX {
                break;
            }
            glyphs.push(g);
        }
    }
    let mut out = Map::new();
    out.insert("title".into(), title.map_or(Value::Null, Value::from));
    out.insert("glyphs".into(), Value::from(glyphs));
    if let Some((key, season)) = title
        .filter(|t| CLAIMED_TITLES.contains(t))
        .and_then(|_| seat_title_claim(v.get("ts")))
    {
        out.insert("ts".into(), Value::from(vec![key, season]));
    }
    Value::Object(out)
}

/// `wire.js` readAura: a known aura word, or null.
pub fn read_aura(v: &Value) -> Value {
    word_of(v.get("au"), &AURAS).map_or(Value::Null, Value::from)
}

/// A kit string: one code per slot, '0' for empty, at least one slot filled (`armoryKitOk`, `effectKitOk`).
fn kit_ok(kit: Option<&Value>, codes: &[&[u8]]) -> bool {
    let Some(kit) = kit.and_then(Value::as_str) else {
        return false;
    };
    // A kit's every unit is an ASCII code, so a non-ASCII string fails here as it does in the JS.
    if !kit.is_ascii() || kit.len() != codes.len() {
        return false;
    }
    let mut any = false;
    for (c, slot) in kit.bytes().zip(codes) {
        if c == b'0' {
            continue;
        }
        if !slot.contains(&c) {
            return false;
        }
        any = true;
    }
    any
}

/// `wire.js` readArmory: an Aura Armory kit of known pieces (`armoryLaw.js` armoryKitOk), or null.
pub fn read_armory(v: &Value) -> Value {
    let ak = v.get("ak");
    if kit_ok(ak, &ARMORY_CODES) {
        ak.cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    }
}

/// `wire.js` readEffects: an effects kit of known effects (`effectLaw.js` effectKitOk), or null.
pub fn read_effects(v: &Value) -> Value {
    let fx = v.get("fx");
    if kit_ok(fx, &EFFECT_CODES) {
        fx.cloned().unwrap_or(Value::Null)
    } else {
        Value::Null
    }
}

/// `wire.js` readIcon: a known profile icon word, or null.
pub fn read_icon(v: &Value) -> Value {
    word_of(v.get("pi"), &ICONS).map_or(Value::Null, Value::from)
}

/// `wire.js` readRibbon: two different whole indexes of HERALDRY_COLOURS (`heraldryLaw.js` ribbonClaimOk), or null.
pub fn read_ribbon(v: &Value) -> Value {
    let Some(rb) = v
        .get("rb")
        .and_then(Value::as_array)
        .filter(|a| a.len() == 2)
    else {
        return Value::Null;
    };
    let idx = |i: usize| integer(rb.get(i)).filter(|x| (0.0..HERALDRY_COLOURS_LEN).contains(x));
    match (idx(0), idx(1)) {
        (Some(f), Some(b)) if f != b => Value::from(vec![num(f), num(b)]),
        _ => Value::Null,
    }
}

/// `wire.js` readRenown: a level 1..RENOWN_MAX (`identityToken.js` renownIssuable), or null.
pub fn read_renown(v: &Value) -> Value {
    safe_int(v.get("lv"))
        .filter(|lv| (1.0..=RENOWN_MAX).contains(&(*lv as f64)))
        .map_or(Value::Null, Value::from)
}

/// `wire.js` readGuildTag: a tag of 2..4 of A-Z0-9 (`guildLaw.js` GUILD_TAG_RE), or null.
pub fn read_guild_tag(v: &Value) -> Value {
    let ok = |s: &&str| {
        (2..=4).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    };
    v.get("gt")
        .and_then(Value::as_str)
        .filter(ok)
        .map_or(Value::Null, Value::from)
}

/// `\p{L}`, as near as std gets: Alphabetic less the letter numbers and the circled letters.
///
/// shortcut: still takes the combining marks Unicode counts Alphabetic (Indic vowel signs), which `\p{L}` refuses;
/// upgrade to a general-category table if a fixture shows one.
fn is_letter(c: char) -> bool {
    let n = c as u32;
    c.is_alphabetic()
        && !matches!(n,
            0x16ee..=0x16f0 | 0x2160..=0x2188 | 0x3007 | 0x3021..=0x3029 | 0x3038..=0x303a | 0xa6e6..=0xa6ef
            | 0x10140..=0x10174 | 0x10341 | 0x1034a | 0x103d1..=0x103d5 | 0x12400..=0x1246e
            | 0x24b6..=0x24e9 | 0x1f130..=0x1f149 | 0x1f150..=0x1f169 | 0x1f170..=0x1f189)
}

/// `houseLaw.js` nameOk: a letter, then letters, apostrophes, hyphens and single spaces, not ending on one of those.
fn name_ok(v: &Value, max: usize) -> bool {
    let Some(s) = v.as_str() else { return false };
    let len = js_len(s);
    let mut chars = s.chars();
    len > 0
        && len <= max
        && chars.next().is_some_and(is_letter)
        && chars.all(|c| is_letter(c) || matches!(c, '\'' | '-' | ' '))
        && !s.contains("  ")
        && !s.ends_with([' ', '\'', '-'])
}

/// `houseLaw.js` readHouse: `{hn, hc?, hb?, hg?}` when it fits houseClaimOk, or null.
pub fn read_house(v: &Value) -> Value {
    let Value::Object(row) = v else {
        return Value::Null;
    };
    let Some(hn) = row.get("hn").filter(|h| !h.is_null()) else {
        return Value::Null;
    };
    if !name_ok(hn, HOUSE_NAME_MAX) {
        return Value::Null;
    }
    let mut h = Map::new();
    h.insert("hn".into(), hn.clone());
    if let Some(hc) = row.get("hc") {
        if !name_ok(hc, HOUSE_GIVEN_MAX) {
            return Value::Null;
        }
        h.insert("hc".into(), hc.clone());
    }
    if let Some(hb) = row.get("hb") {
        if finite(Some(hb)) != Some(1.0) {
            return Value::Null;
        }
        h.insert("hb".into(), num(1.0));
    }
    if let Some(hg) = row.get("hg") {
        let Some(g) = safe_int(Some(hg)).filter(|g| (2.0..=HOUSE_GEN_MAX).contains(&(*g as f64)))
        else {
            return Value::Null;
        };
        h.insert("hg".into(), Value::from(g));
    }
    Value::Object(h)
}

/// `wire.js` subOf: the account id (`ID_RE`: 4..40 of A-Za-z0-9_-) a row carries, or null.
pub fn sub_of(v: &Value) -> Value {
    let ok = |s: &&str| {
        (4..=40).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    v.get("sub")
        .and_then(Value::as_str)
        .filter(ok)
        .map_or(Value::Null, Value::from)
}
