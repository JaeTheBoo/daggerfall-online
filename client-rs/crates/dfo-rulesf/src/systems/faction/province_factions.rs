//! The provinces' own courts and people past the Bay (`src/systems/faction/provinceFactions.js`): the ids, the nine
//! courts' table, the ruler's name off the DFRandom stream, the thirty-six FACTION.TXT-shaped records, and the shown
//! name, and the records added to the host's dictionary. dfo-rulesd `chargen_apply` takes the records as the host
//! hands them; this builds them. Left out: the translation pack's names: the names here are the English ones.

use std::collections::HashMap;

use serde_json::{json, Value};

use dfo_assets::maps::REGION_NAMES;
use dfo_items::dfrandom::DfRandom;
use dfo_items::painting::full_name;

/// The Bay's region count: the provinces past it are regions 62..70.
const BAY_REGION_COUNT: i64 = 62;

/// `PROVINCE_FACTION_BASE`: each kind's id base, added to the region.
pub const PROVINCE_FACTION_BASE: [(&str, i64); 4] =
    [("province", 6000), ("ruler", 6100), ("court", 6200), ("people", 6300)];

/// Is `region` one of the provinces past the Bay (src/formats/mapsTables.js isProvinceRegion)?
fn is_province_region(region: f64) -> bool {
    region.fract() == 0.0 && (BAY_REGION_COUNT as f64..REGION_NAMES.len() as f64).contains(&region)
}

/// `provinceFactionId(kind, region)`: the base plus the region, or -1 for an unknown kind or a region no province's.
pub fn province_faction_id(kind: &str, region: f64) -> i64 {
    match PROVINCE_FACTION_BASE.iter().find(|(k, _)| *k == kind) {
        Some((_, base)) if is_province_region(region) => base + region as i64,
        _ => -1,
    }
}

/// `RULER`: MacroHelper.GetRulerTitle's codes, odd a man's.
pub mod ruler {
    pub const KING: i64 = 1;
    pub const QUEEN: i64 = 2;
    pub const DUKE: i64 = 3;
    pub const DUCHESS: i64 = 4;
    pub const HIGH_KING: i64 = 13;
    pub const HIGH_QUEEN: i64 = 14;
    pub const EMPEROR: i64 = 15;
    pub const EMPRESS: i64 = 16;
}

/// One province's court (`PROVINCE_COURTS` row).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProvinceCourt {
    pub region: i64,
    /// The ruler's title code (`ruler`).
    pub ruler: i64,
    pub power: i64,
    /// The vampire clan's faction id a bite there gives.
    pub vam: i64,
    /// The people's race, FACTION.TXT's numbering.
    pub race: i64,
    /// The ruler's flat, `archive << 7 | record`.
    pub ruler_flat: i64,
    pub face: i64,
    /// A crown's province (High Rock's and Hammerfell's land past the Bay is not).
    pub crown: bool,
    /// The region's name bank (src/formats/mapsTables.js REGION_NAME_BANKS).
    bank: usize,
}

const fn flat(archive: i64, record: i64) -> i64 {
    (archive << 7) + record
}

/// A table row; the arguments are the row's columns in order.
#[allow(clippy::too_many_arguments)]
const fn court(
    region: i64,
    ruler: i64,
    power: i64,
    vam: i64,
    race: i64,
    ruler_flat: i64,
    face: i64,
    crown: bool,
    bank: usize,
) -> ProvinceCourt {
    ProvinceCourt { region, ruler, power, vam, race, ruler_flat, face, crown, bank }
}

/// `PROVINCE_COURTS`: the nine, by region.
pub const PROVINCE_COURTS: [ProvinceCourt; 9] = [
    court(62, ruler::DUKE, 60, 156, 3, flat(183, 4), 405, false, 0),
    court(63, ruler::DUCHESS, 60, 157, 2, flat(183, 9), 407, false, 1),
    court(64, ruler::HIGH_KING, 80, 151, 0, flat(183, 6), 377, true, 2),
    court(65, ruler::KING, 80, 154, 7, flat(183, 10), 389, true, 3),
    court(66, ruler::QUEEN, 80, 152, 6, flat(183, 11), 362, true, 4),
    court(67, ruler::KING, 70, 155, 5, flat(183, 13), 402, true, 5),
    court(68, ruler::QUEEN, 70, 153, 1, flat(183, 9), 407, true, 6),
    court(69, ruler::KING, 65, 158, 4, flat(183, 7), 377, true, 7),
    court(70, ruler::EMPEROR, 90, 150, 3, flat(183, 6), 377, true, 7),
];

/// `provinceCourtOf(region)`.
pub fn province_court_of(region: f64) -> Option<&'static ProvinceCourt> {
    PROVINCE_COURTS.iter().find(|p| p.region as f64 == region)
}

/// `CYRODIIL_RULER_NAME`: Daggerfall's own Emperor.
pub const CYRODIIL_RULER_NAME: &str = "Uriel Septim VII";

/// `provinceRulerName(region)`: Cyrodiil's Emperor, else a name from the province's bank on the game's banks, the
/// ruler's id the stream's seed. The JS puts the shared stream's seed back after; this draws on a stream of its own.
pub fn province_ruler_name(region: f64) -> Option<String> {
    let p = province_court_of(region)?;
    if p.region == REGION_NAMES.len() as i64 - 1 {
        return Some(CYRODIIL_RULER_NAME.into());
    }
    let mut rng = DfRandom::new(province_faction_id("ruler", region) as u32);
    Some(full_name(&mut rng, p.bank, p.ruler % 2 != 1, "sen"))
}

fn court_name(province: &str) -> String {
    format!("Court of {province}")
}

fn people_name(province: &str) -> String {
    format!("People of {province}")
}

/// A FACTION.TXT-shaped record, every field, defaults first (src/formats/factionFile.js newFaction's fields).
fn record(fields: Value) -> Value {
    let mut r = json!({
        "id": 0, "parent": 0, "type": 0, "name": "", "rep": 0, "summon": -1, "region": -1, "power": 0, "flags": 0,
        "ruler": 0, "ally1": 0, "ally2": 0, "ally3": 0, "enemy1": 0, "enemy2": 0, "enemy3": 0, "face": -1, "race": -1,
        "flat1": 0, "flat2": 0, "sgroup": 0, "ggroup": 0, "minf": 0, "maxf": 0, "vam": 0, "rank": 0,
        "rulerNameSeed": 0, "rulerPowerBonus": 0, "children": null,
    });
    if let (Some(o), Some(f)) = (r.as_object_mut(), fields.as_object()) {
        for (k, v) in f {
            o.insert(k.clone(), v.clone());
        }
    }
    r
}

/// FACTION_TYPES, SOCIAL_GROUPS, GUILD_GROUPS and FACTION_FLAGS values the records use.
const TYPE_INDIVIDUAL: i64 = 4;
const TYPE_PROVINCE: i64 = 7;
const TYPE_COURTS: i64 = 14;
const TYPE_PEOPLE: i64 = 15;
const SG_COMMONERS: i64 = 0;
const SG_NOBILITY: i64 = 3;
const GG_NONE: i64 = -1;
const GG_GENERAL_POPULACE: i64 = 4;
const GG_REGION: i64 = 15;
const FLAG_RULER_IMMUNE: i64 = 16;

/// `provinceFactionRecords()`: each province's Province, ruler, Court and People, in that order.
pub fn province_faction_records() -> Vec<Value> {
    let mut out = Vec::with_capacity(36);
    for p in &PROVINCE_COURTS {
        let region = p.region;
        let r = region as f64;
        let province = REGION_NAMES[region as usize];
        let id = |k: &str| province_faction_id(k, r);
        out.push(record(json!({
            "id": id("province"), "type": TYPE_PROVINCE, "name": province, "region": region, "power": p.power,
            "flags": if p.crown { 60 } else { FLAG_RULER_IMMUNE }, "ruler": p.ruler, "race": p.race,
            "flat1": flat(183, 6), "flat2": flat(183, 8), "sgroup": SG_NOBILITY, "ggroup": GG_REGION, "minf": 20,
            "maxf": 70, "vam": p.vam, "children": [id("ruler"), id("court"), id("people")],
        })));
        out.push(record(json!({
            "id": id("ruler"), "parent": id("province"), "type": TYPE_INDIVIDUAL, "name": province_ruler_name(r),
            "region": region, "power": 15, "face": p.face, "race": p.race, "flat1": p.ruler_flat,
            "flat2": p.ruler_flat, "sgroup": SG_NOBILITY, "ggroup": GG_NONE, "minf": 20, "maxf": 90,
        })));
        out.push(record(json!({
            "id": id("court"), "parent": id("province"), "type": TYPE_COURTS, "name": court_name(province),
            "region": region, "power": 25, "flags": 128, "race": p.race, "flat1": flat(182, 20),
            "flat2": flat(182, 20), "sgroup": SG_NOBILITY, "ggroup": GG_REGION, "minf": 20, "maxf": 80,
        })));
        out.push(record(json!({
            "id": id("people"), "parent": id("province"), "type": TYPE_PEOPLE, "name": people_name(province),
            "region": region, "power": 5, "race": p.race, "flat1": flat(182, 20), "flat2": flat(182, 28),
            "sgroup": SG_COMMONERS, "ggroup": GG_GENERAL_POPULACE, "minf": 5, "maxf": 30,
        })));
    }
    out
}

/// `PROVINCE_FACTION_IDS`: every province faction's id, in the records' order.
pub fn province_faction_ids() -> Vec<i64> {
    PROVINCE_COURTS
        .iter()
        .flat_map(|p| PROVINCE_FACTION_BASE.iter().map(move |(k, _)| province_faction_id(k, p.region as f64)))
        .collect()
}

/// `isProvinceFactionId(id)`.
pub fn is_province_faction_id(id: f64) -> bool {
    province_faction_ids().iter().any(|&i| i as f64 == id)
}

/// `provinceFactionShownName(id)`, in English: the region's name, the Court's and People's pattern over it, or the
/// ruler's own name; None for any other id.
pub fn province_faction_shown_name(id: f64) -> Option<String> {
    if !is_province_faction_id(id) {
        return None;
    }
    let kind = (id / 100.0).floor() * 100.0;
    let region = id - kind;
    let shown = REGION_NAMES[region as usize];
    match kind as i64 {
        6000 => Some(shown.into()),
        6200 => Some(court_name(shown)),
        6300 => Some(people_name(shown)),
        _ => province_ruler_name(region),
    }
}

/// `addProvinceFactions(dict, nameToId)`: every province faction `dict` does not hold, added; its name into
/// `name_to_id` where kept (the first name wins). Answers how many were added.
pub fn add_province_factions(
    dict: &mut HashMap<i64, Value>,
    mut name_to_id: Option<&mut HashMap<String, i64>>,
) -> usize {
    let mut added = 0;
    for f in province_faction_records() {
        let id = f["id"].as_i64().unwrap_or(-1);
        if dict.contains_key(&id) {
            continue;
        }
        if let (Some(m), Some(name)) = (name_to_id.as_deref_mut(), f["name"].as_str()) {
            m.entry(name.into()).or_insert(id);
        }
        dict.insert(id, f);
        added += 1;
    }
    added
}
