//! `src/net/decorLaw.js`: a piece of decor, what it is, where it stands and what it cost. Both ends read this law:
//! the account service keeps an online home's pieces with it, and the client keeps the offline house's and ship's.
//! Every projection answers the JS's object as a `Value` (keys in the JS's order), or `None` for the JS's null.

use dfo_motor::jsmath::{cos, sin};
use serde_json::{json, Map, Value};

use super::val::{
    at, fin, get, is_js_space, is_num, js_number, js_to_string, nullish, round_to, safe_int, safe_num, strict_eq,
    truthy,
};
use crate::js::{js_len, num};

/// `DECOR_OWN_KEPT_BACK`: the Spellbook, the Letter of credit, the House Deed and the Ship Deed.
pub const DECOR_OWN_KEPT_BACK: [i64; 4] = [132, 275, 285, 286];
/// How many pieces one home holds.
pub const DECOR_CAP: f64 = 200.0;
/// A guild hall's interior.
pub const DECOR_HALL_CAP: f64 = 300.0;
/// The ground (m²) a home holds DECOR_CAP for; past it the cap grows with the ground, to DECOR_CAP_MAX in steps.
pub const DECOR_CAP_GROUND_M2: f64 = 200.0;
pub const DECOR_CAP_MAX: f64 = 600.0;
pub const DECOR_CAP_STEP: f64 = 10.0;
/// The home's own access row among its pieces' rows.
pub const DECOR_REST_ID: &str = "_rest";
pub const DECOR_MODEL_MAX: f64 = 999_999.0;
pub const DECOR_ARCHIVE_MAX: f64 = 99_999.0;
pub const DECOR_RECORD_MAX: f64 = 511.0;
pub const DECOR_POS_MAX: f64 = 256.0;
pub const DECOR_SCALE_MIN: f64 = 0.25;
pub const DECOR_SCALE_MAX: f64 = 4.0;
pub const DECOR_LIGHT_RANGE_MIN: f64 = 1.0;
pub const DECOR_LIGHT_RANGE_MAX: f64 = 30.0;
pub const DECOR_LIGHT_INTENSITY_MAX: f64 = 4.0;
pub const DECOR_PRICE_PER_METRE: f64 = 150.0;
pub const DECOR_PRICE_MIN: f64 = 20.0;
pub const DECOR_PRICE_MAX: f64 = 400.0;
pub const DECOR_OPS_MAX: f64 = 600.0;
pub const DECOR_OPS_WINDOW_S: f64 = 3600.0;
pub const DECOR_BATCH_OPS: f64 = 64.0;
pub const DECOR_BATCH_BYTES: f64 = 128.0 * 1024.0;
pub const DECOR_TEMPLATE_MAX: f64 = 9_999.0;
pub const DECOR_ARTIFACT_UNKNOWN: f64 = 255.0;
pub const DECOR_FURNITURE_GROUP: f64 = 8.0;
pub const DECOR_WEAPONS_GROUP: f64 = 3.0;
pub const DECOR_ARMOR_GROUP: f64 = 2.0;
pub const DECOR_ARROW_TEMPLATE: f64 = 131.0;
/// `src/net/trophyLaw.js` TROPHY_TEMPLATE.
pub const TROPHY_TEMPLATE: f64 = 601.0;
pub const DECOR_MOUNT_LIFT: f64 = 0.02;
pub const DECOR_NAME_MAX: usize = 32;
pub const DECOR_HIDDEN_CAP: usize = 200;
pub const DECOR_YARD_CAP: f64 = 60.0;
pub const DECOR_YARD_POS_MAX: f64 = 48.0;
pub const DECOR_YARD_HIGH: f64 = 8.0;
/// The yard's height refusal, the decorator's and the service's one sentence.
pub const DECOR_YARD_HIGH_WHY: &str = "Too high. Yard decorations can be at most 8 m above the ground.";

/// `src/world/npcFlatArchives.js` NPC_FLAT_ARCHIVES: a flat in one of these is a person.
pub const NPC_FLAT_ARCHIVES: [f64; 13] =
    [334.0, 346.0, 357.0, 175.0, 176.0, 177.0, 178.0, 179.0, 180.0, 181.0, 182.0, 183.0, 184.0];
/// `isNpcFlat(archive)`: a person's archive (the number itself, as a Set's `has`).
pub fn is_npc_flat(archive: Option<&Value>) -> bool {
    fin(archive).is_some_and(|a| NPC_FLAT_ARCHIVES.contains(&a))
}
/// `src/world/natureArchives.js` isNatureArchive: 500 to 511 (a string is read as a number, as `>=` reads it).
pub fn is_nature_archive(archive: Option<&Value>) -> bool {
    let a = js_number(archive);
    (500.0..=511.0).contains(&a)
}

/// `DECOR_STATIONS`: the crafts a placed piece may serve, in the JS's order.
pub const DECOR_STATIONS: [&str; 11] =
    ["alchemy", "spells", "enchant", "forge", "workbench", "cooking", "music", "loom", "mason", "jeweller", "vendor"];
/// `DECOR_STATION_FEES[station]`: a station's licence, once.
pub fn decor_station_fee(station: &str) -> Option<f64> {
    Some(match station {
        "alchemy" => 50_000.0,
        "spells" => 100_000.0,
        "enchant" => 200_000.0,
        "forge" | "workbench" | "cooking" | "loom" | "mason" | "jeweller" => 50_000.0,
        "music" => 5_000.0,
        "vendor" => 25_000.0,
        _ => return None,
    })
}
/// `DECOR_STATION_SERVICES[station]`: the guild service a craft opens.
pub fn decor_station_service(station: &str) -> Option<&'static str> {
    match station {
        "alchemy" => Some("guildServicePotionMaker"),
        "spells" => Some("guildServiceSpellMaker"),
        "enchant" => Some("guildServiceItemMaker"),
        _ => None,
    }
}
/// `DECOR_STATION_NAMES[station]` (in English).
pub fn decor_station_name(station: &str) -> Option<&'static str> {
    Some(match station {
        "alchemy" => "Alchemy station",
        "spells" => "Spellmaking station",
        "enchant" => "Enchanting station",
        "forge" => "Forge",
        "workbench" => "Workbench",
        "cooking" => "Cooking station",
        "music" => "Music box",
        "loom" => "Loom",
        "mason" => "Mason's bench",
        "jeweller" => "Jeweller's bench",
        "vendor" => "Hired trader",
        _ => return None,
    })
}
fn is_station(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| DECOR_STATIONS.contains(&s))
}

/// `decorCapOf(groundM2)`: the pieces a home of that ground holds.
pub fn decor_cap_of(ground_m2: f64) -> f64 {
    if !(ground_m2.is_finite() && ground_m2 > 0.0) {
        return DECOR_CAP;
    }
    let n = ((DECOR_CAP * ground_m2) / DECOR_CAP_GROUND_M2 / DECOR_CAP_STEP).floor() * DECOR_CAP_STEP;
    DECOR_CAP_MAX.min(DECOR_CAP.max(n))
}

/// `DECOR_ID_RE`: a piece's id, 1 to 24 of `[A-Za-z0-9_-]`.
pub fn decor_id_ok(s: &str) -> bool {
    (1..=24).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
/// `DECOR_TXN_RE`: a batch's id, 16 to 64 of `[A-Za-z0-9_-]`.
pub fn decor_txn_ok(s: &str) -> bool {
    (16..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
/// `src/net/recipeLaw.js` PROVENANCE_RE: sixteen lowercase hex digits.
pub fn provenance_ok(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `decorItemOf(raw)`: the owner's own item a piece shows, `{ t, g, m, v, a, p, pv?, mk? }`, or None.
pub fn decor_item_of(raw: Option<&Value>) -> Option<Value> {
    if !truthy(raw) || !matches!(raw, Some(Value::Object(_) | Value::Array(_))) {
        return None;
    }
    let field = |k: &str| get(raw, k).cloned().unwrap_or(Value::Null);
    let small = |x: &Value, max: f64| x.is_null() || safe_int(Some(x)).is_some_and(|n| n >= 0.0 && n <= max);
    let t = safe_int(get(raw, "t")).filter(|t| *t >= 0.0 && *t <= DECOR_TEMPLATE_MAX)?;
    let (g, m, v, a, p) = (field("g"), field("m"), field("v"), field("a"), field("p"));
    if !small(&g, 63.0) || !small(&m, 65535.0) || !small(&v, 255.0) || !small(&a, 255.0) || !small(&p, 65535.0) {
        return None;
    }
    let pv = field("pv");
    if !pv.is_null() && !pv.as_str().is_some_and(provenance_ok) {
        return None;
    }
    let mk = field("mk");
    if !mk.is_null() && (mk.as_str().is_none() || dfo_items::naming::maker_name(&mk).as_deref() != mk.as_str()) {
        return None;
    }
    let n = |x: &Value| x.as_f64().map_or(Value::Null, num);
    let mut out = Map::new();
    out.insert("t".into(), num(t));
    out.insert("g".into(), n(&g));
    out.insert("m".into(), n(&m));
    out.insert("v".into(), n(&v));
    out.insert("a".into(), n(&a));
    out.insert("p".into(), n(&p));
    if truthy(Some(&pv)) {
        out.insert("pv".into(), pv.clone());
        if truthy(Some(&mk)) {
            out.insert("mk".into(), mk);
        }
    }
    Some(Value::Object(out))
}

/// `decorIsMount(piece)`: one of the owner's weapons (arrows aside), armour or a trophy, hung flat; or a catalogue
/// picture hung on a yard's wall (`hung`).
pub fn decor_is_mount(piece: Option<&Value>) -> bool {
    if !truthy(piece) || !nullish(get(piece, "model")) || !get(piece, "flat").is_some_and(Value::is_array) {
        return false;
    }
    let it = get(piece, "item");
    if !truthy(it) {
        return get(piece, "hung") == Some(&Value::Bool(true));
    }
    (is_num(get(it, "g"), DECOR_WEAPONS_GROUP) && !is_num(get(it, "t"), DECOR_ARROW_TEMPLATE))
        || is_num(get(it, "g"), DECOR_ARMOR_GROUP)
        || is_num(get(it, "t"), TROPHY_TEMPLATE)
}
/// `decorIsTrophy(piece)`: a mounted trophy, its beast its item's `p`.
pub fn decor_is_trophy(piece: Option<&Value>) -> bool {
    let it = get(piece, "item");
    decor_is_mount(piece) && is_num(get(it, "t"), TROPHY_TEMPLATE) && safe_int(get(it, "p")).is_some()
}
/// `decorFlatMirrored(piece)`: a flat turned more than a quarter either way is drawn mirrored.
pub fn decor_flat_mirrored(piece: Option<&Value>) -> bool {
    if !truthy(piece)
        || !nullish(get(piece, "model"))
        || !get(piece, "flat").is_some_and(Value::is_array)
        || decor_is_mount(piece)
    {
        return false;
    }
    let rot = get(piece, "rot");
    let yaw = match rot {
        Some(Value::String(s)) => {
            let first: Vec<u16> = s.encode_utf16().take(1).collect();
            if first.is_empty() {
                f64::NAN
            } else {
                super::val::str_to_number(&String::from_utf16_lossy(&first))
            }
        }
        _ => js_number(at(rot, 0)),
    };
    yaw.is_finite() && yaw.abs() > 90.0
}
/// `decorIsFigure(piece)`: one of Daggerfall's people, standing at its own size.
pub fn decor_is_figure(piece: Option<&Value>) -> bool {
    truthy(piece)
        && nullish(get(piece, "model"))
        && !truthy(get(piece, "item"))
        && get(piece, "flat").is_some_and(Value::is_array)
        && is_npc_flat(at(get(piece, "flat"), 0))
}
/// `decorDrawnScale(piece)`: a figure's 1, any other its record's scale (1 where it has none).
pub fn decor_drawn_scale(piece: Option<&Value>) -> Value {
    if decor_is_figure(piece) {
        return Value::from(1);
    }
    match get(piece, "scale") {
        None | Some(Value::Null) => Value::from(1),
        Some(s) => s.clone(),
    }
}
/// `decorScaleOk(piece)`: a figure's scale is 1.
pub fn decor_scale_ok(piece: Option<&Value>) -> bool {
    !decor_is_figure(piece) || is_num(get(piece, "scale"), 1.0)
}

/// A mount's frame: `normal` out of the surface, `right` and `up` in it as the viewer reads the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MountFrame {
    pub normal: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
}
const RAD: f64 = std::f64::consts::PI / 180.0;
/// `decorMountFrame(rot)`: the frame of [heading, tilt, spin] in degrees (a missing or non-number one is 0).
pub fn decor_mount_frame(rot: Option<&Value>) -> MountFrame {
    let a = |i: usize| fin(at(rot, i)).map_or(0.0, |d| d * RAD);
    let (yaw, pitch, spin) = (a(0), a(1), a(2));
    let cp = cos(pitch);
    let normal = [sin(yaw) * cp, sin(pitch), cos(yaw) * cp];
    let r0 = [-cos(yaw), 0.0, sin(yaw)];
    let u0 = [
        r0[1] * normal[2] - r0[2] * normal[1],
        r0[2] * normal[0] - r0[0] * normal[2],
        r0[0] * normal[1] - r0[1] * normal[0],
    ];
    let c = cos(spin);
    let s = sin(spin);
    MountFrame {
        normal,
        right: [r0[0] * c - u0[0] * s, r0[1] * c - u0[1] * s, r0[2] * c - u0[2] * s],
        up: [u0[0] * c + r0[0] * s, u0[1] * c + r0[1] * s, u0[2] * c + r0[2] * s],
    }
}

/// `decorWhatOf(raw)`: `{ model, flat: null, item? }` or `{ model: null, flat: [a, r], item? }`, or None.
pub fn decor_what_of(raw: Option<&Value>) -> Option<Value> {
    let or_null = |k| match get(raw, k) {
        None | Some(Value::Null) => None,
        Some(v) => Some(v),
    };
    let (model, flat, item) = (or_null("model"), or_null("flat"), or_null("item"));
    if flat.is_none() {
        if let Some(m) = safe_int(model).filter(|m| *m > 0.0 && *m <= DECOR_MODEL_MAX) {
            if item.is_none() {
                return Some(json!({ "model": num(m), "flat": null }));
            }
            let own = decor_item_of(item)?;
            return is_num(own.get("g"), DECOR_FURNITURE_GROUP)
                .then(|| json!({ "model": num(m), "flat": null, "item": own }));
        }
    }
    if model.is_none() {
        let f = flat.and_then(Value::as_array).filter(|f| f.len() == 2)?;
        let a = safe_int(f.first()).filter(|a| *a >= 0.0 && *a <= DECOR_ARCHIVE_MAX)?;
        let r = safe_int(f.get(1)).filter(|r| *r >= 0.0 && *r <= DECOR_RECORD_MAX)?;
        if item.is_none() {
            return Some(json!({ "model": null, "flat": [num(a), num(r)] }));
        }
        if is_npc_flat(f.first()) {
            return None;
        }
        let own = decor_item_of(item)?;
        return Some(json!({ "model": null, "flat": [num(a), num(r)], "item": own }));
    }
    None
}

/// `decorLightOf(raw)`: `{ color, range, intensity }`, rounded, or None for a bad light.
pub fn decor_light_of(raw: Option<&Value>) -> Option<Value> {
    if !truthy(raw) || !matches!(raw, Some(Value::Object(_) | Value::Array(_))) {
        return None;
    }
    let color = get(raw, "color").and_then(Value::as_array).filter(|c| c.len() == 3)?;
    let cs: Vec<f64> = color.iter().map(|c| fin(Some(c)).filter(|c| (0.0..=1.0).contains(c))).collect::<Option<_>>()?;
    let range = fin(get(raw, "range")).filter(|r| (DECOR_LIGHT_RANGE_MIN..=DECOR_LIGHT_RANGE_MAX).contains(r))?;
    let intensity = fin(get(raw, "intensity")).filter(|i| *i > 0.0 && *i <= DECOR_LIGHT_INTENSITY_MAX)?;
    Some(json!({
        "color": cs.iter().map(|c| num(round_to(*c, 3))).collect::<Vec<_>>(),
        "range": num(round_to(range, 2)),
        "intensity": num(round_to(intensity, 2)),
    }))
}

/// `decorNameOf(raw)`'s three answers: no name (null), a bad one (false), or the name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecorName {
    None,
    Bad,
    Name(String),
}
impl DecorName {
    /// As the JS answers it: null, false or the string.
    pub fn to_value(&self) -> Value {
        match self {
            DecorName::None => Value::Null,
            DecorName::Bad => Value::Bool(false),
            DecorName::Name(s) => Value::String(s.clone()),
        }
    }
}
/// `decorNameOf(raw)`: a placed piece's own name, its runs of space made one and trimmed.
pub fn decor_name_of(raw: Option<&Value>) -> DecorName {
    let s = match raw {
        None | Some(Value::Null) => return DecorName::None,
        Some(Value::String(s)) if s.is_empty() => return DecorName::None,
        Some(Value::String(s)) => s,
        Some(_) => return DecorName::Bad,
    };
    let mut one = String::new();
    let mut in_space = false;
    for c in s.chars() {
        if is_js_space(c) {
            if !in_space {
                one.push(' ');
            }
            in_space = true;
        } else {
            one.push(c);
            in_space = false;
        }
    }
    let name = super::val::trim(&one);
    if name.is_empty() {
        return DecorName::None;
    }
    if js_len(name) > DECOR_NAME_MAX || name.chars().any(|c| matches!(c, '\0'..='\u{1f}' | '\u{7f}' | '<' | '>')) {
        return DecorName::Bad;
    }
    DecorName::Name(name.to_string())
}

fn triple(a: Option<&Value>, max: f64) -> Option<[f64; 3]> {
    let a = a?.as_array().filter(|a| a.len() == 3)?;
    let v: Vec<f64> = a.iter().map(|x| fin(Some(x)).filter(|x| x.abs() <= max)).collect::<Option<_>>()?;
    Some([v[0], v[1], v[2]])
}

/// `decorPlaceOf(raw)`: where a piece stands and what it cost, projected and rounded, or None.
pub fn decor_place_of(raw: Option<&Value>) -> Option<Value> {
    if !truthy(raw) || !matches!(raw, Some(Value::Object(_) | Value::Array(_))) {
        return None;
    }
    let pos = triple(get(raw, "pos"), DECOR_POS_MAX)?;
    let rot = triple(get(raw, "rot"), 180.0)?;
    let scale = fin(get(raw, "scale")).filter(|s| (DECOR_SCALE_MIN..=DECOR_SCALE_MAX).contains(s))?;
    let dflt = |k: &str, d: Value| get(raw, k).cloned().unwrap_or(d);
    let (storage, hung) = (dflt("storage", Value::Bool(false)), dflt("hung", Value::Bool(false)));
    let (Value::Bool(storage), Value::Bool(hung)) = (storage, hung) else { return None };
    let station = dflt("station", Value::Null);
    if !station.is_null() && (!is_station(Some(&station)) || storage) {
        return None;
    }
    let paid = safe_int(get(raw, "paid")).filter(|p| *p >= 0.0 && *p <= DECOR_PRICE_MAX)?;
    let light = dflt("light", Value::Null);
    let lit = if light.is_null() { Value::Null } else { decor_light_of(Some(&light))? };
    let name = match decor_name_of(get(raw, "name")) {
        DecorName::Bad => return None,
        DecorName::None => None,
        DecorName::Name(n) => Some(n),
    };
    let mut out = Map::new();
    out.insert("pos".into(), pos.iter().map(|v| num(round_to(*v, 3))).collect());
    out.insert("rot".into(), rot.iter().map(|v| num(round_to(*v, 1))).collect());
    out.insert("scale".into(), num(round_to(scale, 3)));
    out.insert("light".into(), lit);
    out.insert("storage".into(), Value::Bool(storage));
    out.insert("paid".into(), num(paid));
    if truthy(Some(&station)) {
        out.insert("station".into(), station);
    }
    if let Some(n) = name {
        out.insert("name".into(), Value::String(n));
    }
    if hung {
        out.insert("hung".into(), Value::Bool(true));
    }
    Some(Value::Object(out))
}

/// `decorPieceOf(raw)`: a whole piece, `{ id, ...what, ...place }`, or None.
pub fn decor_piece_of(raw: Option<&Value>) -> Option<Value> {
    let id = get(raw, "id").and_then(Value::as_str).filter(|id| decor_id_ok(id) && *id != DECOR_REST_ID)?;
    let what = decor_what_of(raw);
    let place = decor_place_of(raw);
    let (what, place) = (what?, place?);
    let item = what.get("item");
    if truthy(item) && (!is_num(place.get("paid"), 0.0) || truthy(place.get("storage")) || truthy(place.get("station")))
    {
        return None;
    }
    if truthy(place.get("hung")) {
        let a = at(what.get("flat"), 0);
        if !nullish(what.get("model")) || truthy(item) || is_npc_flat(a) || is_nature_archive(a) {
            return None;
        }
    }
    let mut out = Map::new();
    out.insert("id".into(), Value::String(id.to_string()));
    for src in [&what, &place] {
        if let Value::Object(m) = src {
            for (k, v) in m {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    Some(Value::Object(out))
}

/// `decorPrice(radiusMetres, scale)`: gold by size, bounded; 0 for a size nobody can read.
pub fn decor_price(radius_metres: f64, scale: f64) -> f64 {
    if !radius_metres.is_finite() || radius_metres <= 0.0 || !scale.is_finite() || scale <= 0.0 {
        return 0.0;
    }
    DECOR_PRICE_MAX.min(DECOR_PRICE_MIN.max(crate::js::round(DECOR_PRICE_PER_METRE * radius_metres * scale)))
}

/// `decorRefund(paid)` for a number: half of what it cost.
pub fn decor_refund_num(paid: f64) -> f64 {
    ((if safe_num(paid) && paid > 0.0 { paid } else { 0.0 }) / 2.0).trunc()
}
/// `decorRefund(paid)` for a value read off a record (only a safe whole number pays).
pub fn decor_refund(paid: Option<&Value>) -> f64 {
    safe_int(paid).map_or(0.0, decor_refund_num)
}
/// `decorSaleBack(pieces)`: each piece's half.
pub fn decor_sale_back(pieces: Option<&Value>) -> f64 {
    pieces.and_then(Value::as_array).map_or(0.0, |a| a.iter().fold(0.0, |n, p| n + decor_refund(get(Some(p), "paid"))))
}

/// `decorRescale`'s answer: what is paid, what comes back, and the piece's new cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rescale {
    pub pay: f64,
    pub refund: f64,
    pub paid: f64,
}
/// `decorRescale(radiusMetres, paid, scale)`.
pub fn decor_rescale(radius_metres: f64, paid: Option<&Value>, scale: f64) -> Rescale {
    let now = decor_price(radius_metres, scale);
    let was = safe_int(paid).filter(|p| *p > 0.0).unwrap_or(0.0);
    if now >= was {
        return Rescale { pay: now - was, refund: 0.0, paid: now };
    }
    Rescale { pay: 0.0, refund: ((was - now) / 2.0).trunc(), paid: now }
}

/// `decorGoldMove`'s answer: what the record gains (`delta`, negative: the purse pays) and what records have now paid
/// for the piece (`ledger`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GoldMove {
    pub delta: f64,
    pub ledger: f64,
}
fn or0(x: f64) -> f64 {
    if x.is_nan() || x == 0.0 {
        0.0
    } else {
        x
    }
}
/// `DECOR_STATION_FEES[key]` as JS reads a property: a station's fee, an inherited member's NaN, else undefined.
fn fee_of(station: &Value) -> Option<f64> {
    let key = js_to_string(station);
    if let Some(f) = decor_station_fee(&key) {
        return Some(f);
    }
    const PROTO: [&str; 12] = [
        "constructor",
        "toString",
        "toLocaleString",
        "valueOf",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "__proto__",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ];
    PROTO.contains(&key.as_str()).then_some(f64::NAN)
}
/// `decorGoldMove(was, now, ledger)`: `ledger` None is the JS's undefined (it reads `was.paid`).
pub fn decor_gold_move(was: Option<&Value>, now: Option<&Value>, ledger: Option<&Value>) -> GoldMove {
    let ledger = ledger.or_else(|| get(was, "paid"));
    let paid_was = if truthy(was) { 0f64.max(or0(js_number(get(was, "paid")))) } else { 0.0 };
    let own = paid_was.min(0f64.max(or0(js_number(ledger))));
    if !truthy(now) {
        return GoldMove { delta: decor_refund_num(own), ledger: 0.0 };
    }
    let paid_now = 0f64.max(or0(js_number(get(now, "paid"))));
    let (mut delta, next) = if paid_now >= paid_was {
        (paid_was - paid_now, own + paid_now - paid_was)
    } else {
        let base = (paid_was - paid_now).min(own);
        ((base / 2.0).trunc(), own - base)
    };
    let st = get(now, "station");
    let was_st = match get(was, "station") {
        None | Some(Value::Null) => Some(&Value::Null),
        s => s,
    };
    if truthy(st) && !strict_eq(st, was_st) {
        if let Some(f) = st.and_then(fee_of) {
            delta -= f;
        }
    }
    GoldMove { delta, ledger: next }
}
/// `decorGoldDelta(was, now, ledger)`: the gold alone.
pub fn decor_gold_delta(was: Option<&Value>, now: Option<&Value>, ledger: Option<&Value>) -> f64 {
    decor_gold_move(was, now, ledger).delta
}

/// `mintDecorId(rand)`: twelve base-36 characters, each `floor(rand() * 36)`.
pub fn mint_decor_id(rand: &mut impl FnMut() -> f64) -> String {
    (0..12).map(|_| super::val::base36((rand() * 36.0).floor())).collect()
}

/// `decorIsDoorKey(key)`: a room's swing door taken out (`intdoor:`).
pub fn decor_is_door_key(key: Option<&Value>) -> bool {
    key.and_then(Value::as_str).is_some_and(|k| k.starts_with("intdoor:"))
}
/// `decorBaseModelKey(placement, model)`.
pub fn decor_base_model_key(placement: f64, model: f64) -> String {
    format!("m{}:{}", super::val::num_str(placement), super::val::num_str(model))
}
/// `decorBaseFlatKey(flat, archive, record)`.
pub fn decor_base_flat_key(flat: f64, archive: f64, record: f64) -> String {
    use super::val::num_str;
    format!("f{}:{}.{}", num_str(flat), num_str(archive), num_str(record))
}

/// A canonical whole number of 1 to `1 + more` digits: "0" or no leading zero.
fn canon(s: &str, more: usize) -> bool {
    s == "0" || (!s.is_empty() && s.len() <= 1 + more && s.bytes().all(|b| b.is_ascii_digit()) && !s.starts_with('0'))
}
/// `DECOR_BASE_KEY_RE`: `m<placement>:<model>`, `f<flat>:<archive>.<record>` or `intdoor:<record>`.
pub fn decor_base_key_ok(key: &str) -> bool {
    if let Some(r) = key.strip_prefix("intdoor:") {
        return canon(r, 2);
    }
    if let Some(r) = key.strip_prefix('m') {
        return r.split_once(':').is_some_and(|(p, m)| canon(p, 3) && canon(m, 5));
    }
    if let Some(r) = key.strip_prefix('f') {
        return r
            .split_once(':')
            .is_some_and(|(f, ar)| canon(f, 3) && ar.split_once('.').is_some_and(|(a, r)| canon(a, 4) && canon(r, 2)));
    }
    false
}
/// `decorBaseWhat(key)`: `{ model }` or `{ flat: [archive, record] }`, or None.
pub fn decor_base_what(key: Option<&Value>) -> Option<Value> {
    let k = key?.as_str().filter(|k| decor_base_key_ok(k) && !k.starts_with("intdoor:"))?;
    let (_, rest) = k.split_once(':')?;
    let n = |s: &str| num(s.parse::<f64>().unwrap_or(f64::NAN));
    if k.starts_with('m') {
        return Some(json!({ "model": n(rest) }));
    }
    let (a, r) = rest.split_once('.')?;
    Some(json!({ "flat": [n(a), n(r)] }))
}
/// `decorHiddenOf(raw)`: the room's taken-out list, sorted, or None (refused whole).
pub fn decor_hidden_of(raw: Option<&Value>) -> Option<Vec<String>> {
    let a = raw?.as_array().filter(|a| a.len() <= DECOR_HIDDEN_CAP)?;
    let mut seen: Vec<String> = Vec::with_capacity(a.len());
    for k in a {
        let k = k.as_str().filter(|k| decor_base_key_ok(k))?;
        if seen.iter().any(|s| s == k) {
            return None;
        }
        seen.push(k.to_string());
    }
    seen.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    Some(seen)
}

/// `decorYardHighOk(pl)`: the place stands within DECOR_YARD_HIGH of the ground.
pub fn decor_yard_high_ok(pl: Option<&Value>) -> bool {
    let pos = get(pl, "pos");
    pos.is_some_and(Value::is_array) && js_number(at(pos, 1)) <= DECOR_YARD_HIGH
}
/// `decorYardPlaceOf(raw)`: a yard piece's place, or None.
pub fn decor_yard_place_of(raw: Option<&Value>) -> Option<Value> {
    let pl = decor_place_of(raw)?;
    if truthy(pl.get("storage")) || truthy(pl.get("station")) || truthy(pl.get("light")) {
        return None;
    }
    let ok = pl["pos"]
        .as_array()
        .is_some_and(|p| p.iter().all(|v| v.as_f64().is_some_and(|v| v.abs() <= DECOR_YARD_POS_MAX)));
    ok.then_some(pl)
}
/// `decorYardPieceOf(raw)`: a whole yard piece, or None.
pub fn decor_yard_piece_of(raw: Option<&Value>) -> Option<Value> {
    let p = decor_piece_of(raw)?;
    (!truthy(p.get("item")) && decor_yard_place_of(Some(&p)).is_some()).then_some(p)
}
