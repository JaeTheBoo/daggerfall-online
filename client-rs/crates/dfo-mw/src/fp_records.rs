//! The ESM records the first-person and worn-body builds read, ported from src/formats/morrowind/mwFirstPerson.js:
//! a size-led record walk (an unknown type is skipped by its size, a truncated tail ends the walk) and one reader
//! per record kind - BODY, RACE, WEAP, CREA, LIGH, MGEF, STAT, CLOT, ARMO, GMST - plus `extract_arm_records`, the
//! one pass that reads every kind with the same readers. Also the archive and mesh census helpers the inspector
//! reads (BSA index, NIF header line, record-type scan). Display data only.
use crate::esm::{is_first_person_id, MW_BODY_PARTS};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// Bytes as Latin-1 text: each byte is its own code point.
pub fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn i32_at(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn f32_at(b: &[u8], at: usize) -> f64 {
    f32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as f64
}

/// One record off the walk: its type and the span of its subrecords.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecSpan {
    #[serde(rename = "type")]
    pub kind: String,
    pub start: usize,
    pub size: usize,
}

/// TES3 records: name[4], u32 size, 8 bytes of header and flags, then `size` bytes. A truncated tail ends the walk.
pub fn walk_esm(bytes: &[u8], limit: Option<usize>) -> Vec<RecSpan> {
    let limit = limit.unwrap_or(usize::MAX);
    let mut out = vec![];
    let mut p = 0usize;
    while p + 16 <= bytes.len() && out.len() < limit {
        let kind = latin1(&bytes[p..p + 4]);
        let size = u32_at(bytes, p + 4) as usize;
        let body = p + 16;
        if body + size > bytes.len() {
            break;
        }
        out.push(RecSpan { kind, start: body, size });
        p = body + size;
    }
    out
}

/// One subrecord: its name and the span of its data.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SubSpan {
    pub name: String,
    pub start: usize,
    pub len: usize,
}

/// A record's subrecords; one that overruns the record ends the list.
pub fn subrecords(bytes: &[u8], rec: &RecSpan) -> Vec<SubSpan> {
    let mut out = vec![];
    let mut p = rec.start;
    let end = rec.start + rec.size;
    while p + 8 <= end {
        let name = latin1(&bytes[p..p + 4]);
        let len = u32_at(bytes, p + 4) as usize;
        if p + 8 + len > end {
            break;
        }
        out.push(SubSpan { name, start: p + 8, len });
        p = p + 8 + len;
    }
    out
}

/// A NUL-terminated string inside a fixed span.
fn zstr(bytes: &[u8], s: usize, n: usize) -> String {
    let mut e = s;
    while e < s + n && e < bytes.len() && bytes[e] != 0 {
        e += 1;
    }
    latin1(&bytes[s..e])
}

/// A mesh path as the readers keep it: forward slashes, lower case.
fn model_path(bytes: &[u8], sub: &SubSpan) -> String {
    zstr(bytes, sub.start, sub.len).replace('\\', "/").to_lowercase()
}

/// A BODY record (loadbody.hpp): BYDT is part, vampire, flags (Female 1, NotPlayable 2), mesh type (Skin 0).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BodyPart {
    pub id: String,
    pub model: String,
    pub race: String,
    pub part: i32,
    pub female: bool,
    pub playable: bool,
    pub skin: bool,
    pub vampire: bool,
    #[serde(rename = "bodyKind", skip_serializing_if = "Option::is_none")]
    pub body_kind: Option<i32>,
    pub slot: String,
    #[serde(rename = "firstPerson")]
    pub first_person: bool,
}

pub fn read_body_part(bytes: &[u8], rec: &RecSpan) -> BodyPart {
    let mut e = BodyPart {
        id: String::new(),
        model: String::new(),
        race: String::new(),
        part: -1,
        female: false,
        playable: true,
        skin: false,
        vampire: false,
        body_kind: None,
        slot: String::new(),
        first_person: false,
    };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.race = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "BYDT" if sub.len >= 4 => {
                e.part = bytes[sub.start] as i32;
                e.vampire = bytes[sub.start + 1] != 0;
                let flags = bytes[sub.start + 2];
                e.female = flags & 1 != 0;
                e.playable = flags & 2 == 0;
                e.skin = bytes[sub.start + 3] == 0;
                e.body_kind = Some(bytes[sub.start + 3] as i32);
            }
            _ => {}
        }
    }
    e.slot = usize::try_from(e.part)
        .ok()
        .and_then(|i| MW_BODY_PARTS.get(i))
        .map_or_else(|| format!("#{}", e.part), |s| s.to_string());
    e.first_person = is_first_person_id(&e.id);
    e
}

pub fn body_parts(bytes: &[u8]) -> Vec<BodyPart> {
    walk_esm(bytes, None).iter().filter(|r| r.kind == "BODY").map(|r| read_body_part(bytes, r)).collect()
}

/// A RACE record: RADT's height and weight pairs (120..135) and its flags (136: Playable 1, Beast 2).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FpRace {
    pub id: String,
    pub beast: bool,
    pub playable: bool,
    pub height: [f64; 2],
    pub weight: [f64; 2],
    pub radt: bool,
}

pub fn read_race(bytes: &[u8], rec: &RecSpan) -> Option<FpRace> {
    let mut e =
        FpRace { id: String::new(), beast: false, playable: false, height: [1.0; 2], weight: [1.0; 2], radt: false };
    for sub in subrecords(bytes, rec) {
        if sub.name == "NAME" {
            e.id = zstr(bytes, sub.start, sub.len).to_lowercase();
        } else if sub.name == "RADT" && sub.len >= 140 {
            let s = sub.start;
            e.radt = true;
            e.height = [f32_at(bytes, s + 120), f32_at(bytes, s + 124)];
            e.weight = [f32_at(bytes, s + 128), f32_at(bytes, s + 132)];
            let flags = i32_at(bytes, s + 136);
            e.playable = flags & 1 != 0;
            e.beast = flags & 2 != 0;
        }
    }
    (!e.id.is_empty()).then_some(e)
}

/// Insert or replace by key, a replaced key keeping its place (a JS Map's `set`).
pub(crate) fn map_set<V>(list: &mut Vec<(String, V)>, key: String, v: V) {
    match list.iter_mut().find(|(k, _)| *k == key) {
        Some(slot) => slot.1 = v,
        None => list.push((key, v)),
    }
}

/// Every RACE by id, the last record of an id winning, in first-seen order.
pub fn race_records(bytes: &[u8]) -> Vec<(String, FpRace)> {
    let mut out = vec![];
    for rec in walk_esm(bytes, None).iter().filter(|r| r.kind == "RACE") {
        if let Some(e) = read_race(bytes, rec) {
            map_set(&mut out, e.id.clone(), e);
        }
    }
    out
}

/// Is this race a beast, per this file? None when the file has no RACE of the id with a RADT.
pub fn race_beast_flag(bytes: &[u8], race_id: &str) -> Option<bool> {
    let want = race_id.to_lowercase();
    race_records(bytes).into_iter().find(|(k, _)| *k == want).and_then(|(_, r)| r.radt.then_some(r.beast))
}

/// A WEAP record: WPDT's type (int16 at byte 8) and speed (f32 at 12); a WPDT under 32 bytes is refused.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Weapon {
    pub id: String,
    pub model: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: i32,
    pub enchanted: bool,
    pub speed: f64,
}

pub fn read_weapon(bytes: &[u8], rec: &RecSpan) -> Option<Weapon> {
    let mut e =
        Weapon { id: String::new(), model: String::new(), name: String::new(), kind: -1, enchanted: false, speed: 1.0 };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.name = zstr(bytes, sub.start, sub.len),
            "ENAM" => e.enchanted = true,
            "WPDT" if sub.len >= 32 => {
                e.kind = i16::from_le_bytes([bytes[sub.start + 8], bytes[sub.start + 9]]) as i32;
                e.speed = f32_at(bytes, sub.start + 12);
            }
            _ => {}
        }
    }
    (!e.id.is_empty() && !e.model.is_empty()).then_some(e)
}

pub fn weapon_records(bytes: &[u8]) -> Vec<Weapon> {
    walk_esm(bytes, None).iter().filter(|r| r.kind == "WEAP").filter_map(|r| read_weapon(bytes, r)).collect()
}

/// A CREA record's FLAG bits (loadcrea.hpp; the reader keeps the low byte).
pub mod crea_flag {
    pub const BIPEDAL: i32 = 0x01;
    pub const RESPAWN: i32 = 0x02;
    pub const WEAPON: i32 = 0x04;
    pub const BASE: i32 = 0x08;
    pub const SWIMS: i32 = 0x10;
    pub const FLIES: i32 = 0x20;
    pub const WALKS: i32 = 0x40;
    pub const ESSENTIAL: i32 = 0x80;
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Creature {
    pub id: String,
    pub model: String,
    pub name: String,
    pub flags: i32,
    pub scale: f64,
}

pub fn read_creature(bytes: &[u8], rec: &RecSpan) -> Option<Creature> {
    let mut e = Creature { id: String::new(), model: String::new(), name: String::new(), flags: 0, scale: 1.0 };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.name = zstr(bytes, sub.start, sub.len),
            "FLAG" if sub.len >= 4 => e.flags = i32_at(bytes, sub.start) & 0xff,
            "XSCL" if sub.len >= 4 => e.scale = f32_at(bytes, sub.start),
            _ => {}
        }
    }
    (!e.id.is_empty() && !e.model.is_empty()).then_some(e)
}

pub fn creature_records(bytes: &[u8]) -> Vec<Creature> {
    walk_esm(bytes, None).iter().filter(|r| r.kind == "CREA").filter_map(|r| read_creature(bytes, r)).collect()
}

/// LHDT flags (loadligh.hpp): only a light the player can carry is a hand candidate.
pub const MW_LIGHT_CARRY: i32 = 0x2;
pub const MW_LIGHT_FIRE: i32 = 0x10;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Light {
    pub id: String,
    pub model: String,
    pub name: String,
    pub carry: bool,
    pub fire: bool,
    pub flags: i32,
}

pub fn read_light(bytes: &[u8], rec: &RecSpan) -> Option<Light> {
    let mut e =
        Light { id: String::new(), model: String::new(), name: String::new(), carry: false, fire: false, flags: 0 };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.name = zstr(bytes, sub.start, sub.len),
            "LHDT" if sub.len >= 24 => {
                e.flags = i32_at(bytes, sub.start + 20);
                e.carry = e.flags & MW_LIGHT_CARRY != 0;
                e.fire = e.flags & MW_LIGHT_FIRE != 0;
            }
            _ => {}
        }
    }
    (!e.id.is_empty() && !e.model.is_empty()).then_some(e)
}

pub fn light_records(bytes: &[u8]) -> Vec<Light> {
    walk_esm(bytes, None).iter().filter(|r| r.kind == "LIGH").filter_map(|r| read_light(bytes, r)).collect()
}

/// An MGEF record: INDX, MEDT's school, modifiable flags, colour and speed, the particle texture and the four visuals.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MagicEffect {
    pub index: i32,
    pub school: i32,
    pub flags: i32,
    pub color: [i32; 3],
    pub speed: f64,
    pub particle: String,
    pub casting: String,
    pub bolt: String,
    pub hit: String,
    pub area: String,
}

pub fn read_magic_effect(bytes: &[u8], rec: &RecSpan) -> Option<MagicEffect> {
    let mut e = MagicEffect {
        index: -1,
        school: 0,
        flags: 0,
        color: [255; 3],
        speed: 1.0,
        particle: String::new(),
        casting: String::new(),
        bolt: String::new(),
        hit: String::new(),
        area: String::new(),
    };
    for sub in subrecords(bytes, rec) {
        let s = sub.start;
        match sub.name.as_str() {
            "INDX" if sub.len >= 4 => e.index = i32_at(bytes, s),
            "MEDT" if sub.len >= 36 => {
                e.school = i32_at(bytes, s);
                // AllowSpellmaking | AllowEnchanting | NegativeLight: the three bits the file owns
                e.flags = i32_at(bytes, s + 8) & (0x200 | 0x400 | 0x800);
                e.color = [i32_at(bytes, s + 12), i32_at(bytes, s + 16), i32_at(bytes, s + 20)];
                e.speed = f32_at(bytes, s + 28);
            }
            "PTEX" => e.particle = zstr(bytes, s, sub.len),
            "CVFX" => e.casting = zstr(bytes, s, sub.len).to_lowercase(),
            "BVFX" => e.bolt = zstr(bytes, s, sub.len).to_lowercase(),
            "HVFX" => e.hit = zstr(bytes, s, sub.len).to_lowercase(),
            "AVFX" => e.area = zstr(bytes, s, sub.len).to_lowercase(),
            _ => {}
        }
    }
    (0..256).contains(&e.index).then_some(e)
}

pub fn magic_effect_records(bytes: &[u8]) -> Vec<MagicEffect> {
    walk_esm(bytes, None).iter().filter(|r| r.kind == "MGEF").filter_map(|r| read_magic_effect(bytes, r)).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Static {
    pub id: String,
    pub model: String,
}

pub fn read_static(bytes: &[u8], rec: &RecSpan) -> Option<Static> {
    let mut e = Static { id: String::new(), model: String::new() };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            _ => {}
        }
    }
    (!e.id.is_empty() && !e.model.is_empty()).then_some(e)
}

pub const VFX_STATIC_PREFIX: &str = "vfx_";

/// The statics an effect draws with: every vfx_ id and any id this file's MGEFs name.
fn vfx_statics(by_id: &[(String, Static)], effects: &[MagicEffect]) -> Vec<Static> {
    let named: Vec<&str> = effects
        .iter()
        .flat_map(|m| [m.casting.as_str(), m.bolt.as_str(), m.hit.as_str(), m.area.as_str()])
        .filter(|s| !s.is_empty())
        .collect();
    by_id
        .iter()
        .map(|(_, e)| e)
        .filter(|e| e.id.starts_with(VFX_STATIC_PREFIX) || named.contains(&e.id.as_str()))
        .cloned()
        .collect()
}

pub fn vfx_static_records(bytes: &[u8]) -> Vec<Static> {
    let mut by_id = vec![];
    let mut effects = vec![];
    for rec in walk_esm(bytes, None) {
        if rec.kind == "STAT" {
            if let Some(e) = read_static(bytes, &rec) {
                map_set(&mut by_id, e.id.clone(), e);
            }
        } else if rec.kind == "MGEF" {
            effects.extend(read_magic_effect(bytes, &rec));
        }
    }
    vfx_statics(&by_id, &effects)
}

/// One part reference of an ARMO or CLOT (INDX opens it, BNAM the male BODY, CNAM the female).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartRef {
    pub part: i32,
    pub male: Option<String>,
    pub female: Option<String>,
}

fn read_part_ref(bytes: &[u8], sub: &SubSpan, id: &str, parts: &mut Vec<PartRef>, kind: &str) -> Result<(), String> {
    match sub.name.as_str() {
        "INDX" => {
            if sub.len != 1 {
                return Err(format!("{kind} {id}: INDX is {} bytes", sub.len));
            }
            parts.push(PartRef { part: bytes[sub.start] as i32, male: None, female: None });
        }
        "BNAM" => {
            if let Some(last) = parts.last_mut() {
                last.male = Some(zstr(bytes, sub.start, sub.len).to_lowercase());
            }
        }
        "CNAM" => {
            if let Some(last) = parts.last_mut() {
                last.female = Some(zstr(bytes, sub.start, sub.len).to_lowercase());
            }
        }
        _ => {}
    }
    Ok(())
}

/// A CLOT record: CTDT's type (u32; the subrecord must be 12 bytes) and its part references. MODL is the ground
/// mesh and optional: a garment worn only by its parts (the werewolf's robe) is kept.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Clothing {
    pub id: String,
    pub model: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: i64,
    pub enchanted: bool,
    pub parts: Vec<PartRef>,
}

pub fn read_clothing(bytes: &[u8], rec: &RecSpan) -> Result<Option<Clothing>, String> {
    let mut e = Clothing {
        id: String::new(),
        model: String::new(),
        name: String::new(),
        kind: -1,
        enchanted: false,
        parts: vec![],
    };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.name = zstr(bytes, sub.start, sub.len),
            "ENAM" => e.enchanted = true,
            "CTDT" => {
                if sub.len != 12 {
                    return Err(format!("CLOT {}: CTDT is {} bytes", e.id, sub.len));
                }
                e.kind = u32_at(bytes, sub.start) as i64;
            }
            _ => read_part_ref(bytes, &sub, &e.id.clone(), &mut e.parts, "CLOT")?,
        }
    }
    Ok((!e.id.is_empty() && (!e.model.is_empty() || !e.parts.is_empty())).then_some(e))
}

pub fn clothing_records(bytes: &[u8]) -> Result<Vec<Clothing>, String> {
    let mut out = vec![];
    for rec in walk_esm(bytes, None).iter().filter(|r| r.kind == "CLOT") {
        out.extend(read_clothing(bytes, rec)?);
    }
    Ok(out)
}

/// An ARMO record: id, ground mesh, name, enchantment and the part references it is worn by. AODT is not read.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Armor {
    pub id: String,
    pub model: String,
    pub name: String,
    pub enchanted: bool,
    pub parts: Vec<PartRef>,
}

pub fn read_armor(bytes: &[u8], rec: &RecSpan) -> Result<Option<Armor>, String> {
    let mut e = Armor { id: String::new(), model: String::new(), name: String::new(), enchanted: false, parts: vec![] };
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => e.id = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "MODL" => e.model = model_path(bytes, &sub),
            "FNAM" => e.name = zstr(bytes, sub.start, sub.len),
            "ENAM" => e.enchanted = true,
            _ => read_part_ref(bytes, &sub, &e.id.clone(), &mut e.parts, "ARMO")?,
        }
    }
    Ok((!e.id.is_empty() && !e.model.is_empty()).then_some(e))
}

pub fn armor_records(bytes: &[u8]) -> Result<Vec<Armor>, String> {
    let mut out = vec![];
    for rec in walk_esm(bytes, None).iter().filter(|r| r.kind == "ARMO") {
        out.extend(read_armor(bytes, rec)?);
    }
    Ok(out)
}

/// A GMST's id and value: INTV an integer, FLTV a float, STRV a string; null when none is carried.
pub fn read_gmst(bytes: &[u8], rec: &RecSpan) -> (String, Value) {
    let mut name = String::new();
    let mut value = Value::Null;
    for sub in subrecords(bytes, rec) {
        match sub.name.as_str() {
            "NAME" => name = zstr(bytes, sub.start, sub.len).to_lowercase(),
            "INTV" if sub.len >= 4 => value = Value::from(i32_at(bytes, sub.start)),
            "FLTV" if sub.len >= 4 => {
                value = serde_json::Number::from_f64(f32_at(bytes, sub.start)).map_or(Value::Null, Value::Number)
            }
            "STRV" => value = Value::from(zstr(bytes, sub.start, sub.len)),
            _ => {}
        }
    }
    (name, value)
}

/// The first GMST of this id, or null.
pub fn gmst_value(bytes: &[u8], id: &str) -> Value {
    let want = id.to_lowercase();
    for rec in walk_esm(bytes, None).iter().filter(|r| r.kind == "GMST") {
        let (name, value) = read_gmst(bytes, rec);
        if name == want {
            return value;
        }
    }
    Value::Null
}

pub const GMST_SNEAK_DELTA: &str = "i1stpersonsneakdelta";
pub const ARM_GMST_IDS: [&str; 1] = [GMST_SNEAK_DELTA];
/// The shape of `extract_arm_records`' answer; a stored set of another version is re-extracted.
pub const ARM_RECORDS_VERSION: i32 = 6;

/// Every record the arm build reads, from one walk.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ArmRecords {
    pub version: i32,
    pub parts: Vec<BodyPart>,
    pub races: Vec<(String, FpRace)>,
    pub armors: Vec<Armor>,
    pub clothes: Vec<Clothing>,
    pub weapons: Vec<Weapon>,
    pub lights: Vec<Light>,
    #[serde(rename = "magicEffects")]
    pub magic_effects: Vec<MagicEffect>,
    pub statics: Vec<Static>,
    pub creatures: Vec<Creature>,
    pub gmst: BTreeMap<String, Value>,
}

/// Same readers, same order, same filters as the per-kind extractors; `gmst` holds the first record of each asked id.
pub fn extract_arm_records(bytes: &[u8], gmst: &[&str]) -> Result<ArmRecords, String> {
    let want: Vec<String> = gmst.iter().map(|s| s.to_lowercase()).collect();
    let mut out = ArmRecords {
        version: ARM_RECORDS_VERSION,
        parts: vec![],
        races: vec![],
        armors: vec![],
        clothes: vec![],
        weapons: vec![],
        lights: vec![],
        magic_effects: vec![],
        statics: vec![],
        creatures: vec![],
        gmst: BTreeMap::new(),
    };
    let mut statics = vec![];
    for rec in walk_esm(bytes, None) {
        match rec.kind.as_str() {
            "BODY" => out.parts.push(read_body_part(bytes, &rec)),
            "RACE" => {
                if let Some(e) = read_race(bytes, &rec) {
                    map_set(&mut out.races, e.id.clone(), e);
                }
            }
            "ARMO" => out.armors.extend(read_armor(bytes, &rec)?),
            "CLOT" => out.clothes.extend(read_clothing(bytes, &rec)?),
            "WEAP" => out.weapons.extend(read_weapon(bytes, &rec)),
            "CREA" => out.creatures.extend(read_creature(bytes, &rec)),
            "LIGH" => out.lights.extend(read_light(bytes, &rec)),
            "MGEF" => out.magic_effects.extend(read_magic_effect(bytes, &rec)),
            "STAT" => {
                if let Some(e) = read_static(bytes, &rec) {
                    map_set(&mut statics, e.id.clone(), e);
                }
            }
            "GMST" => {
                let (name, value) = read_gmst(bytes, &rec);
                if want.contains(&name) && !out.gmst.contains_key(&name) {
                    out.gmst.insert(name, value);
                }
            }
            _ => {}
        }
    }
    out.statics = vfx_statics(&statics, &out.magic_effects);
    Ok(out)
}

/// Is this a record set this build reads: its version, every list present, a GMST object? A stored set of another
/// version, or a torn one, is re-extracted.
pub fn is_arm_records(r: &Value) -> bool {
    let Some(o) = r.as_object() else { return false };
    o.get("version").and_then(Value::as_f64) == Some(ARM_RECORDS_VERSION as f64)
        && ["parts", "races", "armors", "clothes", "weapons", "lights", "magicEffects", "statics", "creatures"]
            .iter()
            .all(|k| o.get(*k).is_some_and(Value::is_array))
        && o.get("gmst").is_some_and(|g| g.is_object() || g.is_array())
}

/// The first-person skeletons the reference asks for, by actor; the last is only the name an old rig hardcoded.
pub const FP_SKELETONS: [(&str, &str); 6] = [
    ("meshes/xbase_anim.1st.nif", "male, non-beast"),
    ("meshes/base_anim_female.1st.nif", "female"),
    ("meshes/base_animkna.1st.nif", "beast (Khajiit, Argonian)"),
    ("meshes/wolf/skin.1st.nif", "werewolf"),
    ("meshes/xbase_anim.1st.kf", "first-person animation source"),
    ("meshes/base_anim.1st.nif", "THE NAME THE REVERTED RIG HARDCODED"),
];

/// A Morrowind BSA's directory (bsafile.cpp): offsets are made absolute, names normalised to slash and lower case.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BsaIndex {
    #[serde(rename = "fileCount")]
    pub file_count: u32,
    #[serde(rename = "dirSize")]
    pub dir_size: u32,
    #[serde(rename = "dataStart")]
    pub data_start: u64,
    pub files: Vec<BsaEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BsaEntry {
    pub name: String,
    pub size: u32,
    pub offset: u64,
}

pub fn parse_bsa_index(bytes: &[u8]) -> Result<BsaIndex, String> {
    let size = bytes.len() as u64;
    if size < 12 {
        return Err("file too small to be a BSA (under 12 bytes)".into());
    }
    let id = u32_at(bytes, 0);
    if id != 0x100 {
        return Err(format!("not a Morrowind BSA: header id is 0x{id:x}, expected 0x100"));
    }
    let dirsize = u32_at(bytes, 4);
    let filenum = u32_at(bytes, 8);
    if filenum as u64 * 21 > size - 12 {
        return Err("directory larger than the archive (file count)".into());
    }
    if dirsize as u64 + 8 * filenum as u64 > size - 12 {
        return Err("directory larger than the archive (dir size)".into());
    }
    let table_bytes = 12 * filenum as i64;
    let string_start = (12 + table_bytes) as usize;
    let string_len = dirsize as i64 - table_bytes;
    if string_len < 0 {
        return Err("directory smaller than its own offset table".into());
    }
    let string_len = string_len as usize;
    let data_start = 12 + dirsize as u64 + 8 * filenum as u64;
    let u32i = |i: usize| u32_at(bytes, 12 + i * 4);
    let mut files = vec![];
    for i in 0..filenum as usize {
        let file_size = u32i(i * 2);
        let offset = u32i(i * 2 + 1) as u64 + data_start;
        let name_offset = u32i(2 * filenum as usize + i) as usize;
        if name_offset >= string_len {
            return Err(format!("name offset outside the string buffer (entry {i})"));
        }
        let mut end = string_start + name_offset;
        while end < string_start + string_len && bytes[end] != 0 {
            end += 1;
        }
        if end >= string_start + string_len {
            return Err(format!("unterminated name (entry {i})"));
        }
        let name = latin1(&bytes[string_start + name_offset..end]).replace('\\', "/").to_lowercase();
        files.push(BsaEntry { name, size: file_size, offset });
    }
    Ok(BsaIndex { file_count: filenum, dir_size: dirsize, data_start, files })
}

pub const NIF_MAGICS: [&str; 2] = ["NetImmerse File Format", "Gamebryo File Format"];

/// The NIF header line (a prefix test on one newline-terminated line) and the raw BCD version after it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NifHeader {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    #[serde(rename = "versionText", skip_serializing_if = "Option::is_none")]
    pub version_text: Option<String>,
    #[serde(rename = "boolBytes", skip_serializing_if = "Option::is_none")]
    pub bool_bytes: Option<u32>,
}

pub fn read_nif_header(bytes: &[u8]) -> NifHeader {
    let fail = |why: String, line: Option<String>| NifHeader {
        ok: false,
        why: Some(why),
        magic: None,
        line,
        version: None,
        version_text: None,
        bool_bytes: None,
    };
    let Some(nl) = bytes[..bytes.len().min(128)].iter().position(|&b| b == 0x0a) else {
        return fail("no newline in the first 128 bytes - not a NIF".into(), None);
    };
    let raw = latin1(&bytes[..nl]);
    let line = raw.strip_suffix('\r').unwrap_or(&raw).to_string();
    let Some(magic) = NIF_MAGICS.iter().find(|m| line.starts_with(*m)) else {
        let why = format!("header line is {}", serde_json::to_string(&line).unwrap());
        return fail(why, Some(line));
    };
    if bytes.len() < nl + 5 {
        return fail("file ends before the version field".into(), Some(line));
    }
    let version = u32_at(bytes, nl + 1);
    let text = [24, 16, 8, 0].map(|s| ((version >> s) & 0xff).to_string()).join(".");
    NifHeader {
        ok: true,
        why: None,
        magic: Some(magic.to_string()),
        line: Some(line),
        version: Some(version),
        version_text: Some(text),
        bool_bytes: Some(if version < 0x04010000 { 4 } else { 1 }),
    }
}

/// A census of NIF record type names (a u32 length then that many name bytes), not a parse: it can say a
/// NiSkinInstance is present and nothing more. Counts in first-seen order.
pub fn scan_nif_record_types(bytes: &[u8]) -> Vec<(String, u32)> {
    let mut census: Vec<(String, u32)> = vec![];
    let mut i = 0usize;
    while i + 4 < bytes.len() {
        let len = u32_at(bytes, i) as usize;
        if !(3..=40).contains(&len) || i + 4 + len > bytes.len() {
            i += 1;
            continue;
        }
        let name_bytes = &bytes[i + 4..i + 4 + len];
        let ok = name_bytes.iter().all(|&c| c.is_ascii_alphanumeric() || c == b'_');
        let name = latin1(name_bytes);
        let starts_upper = name_bytes[0].is_ascii_uppercase();
        if !ok || !starts_upper || !(name.starts_with("Ni") || name == "RootCollisionNode" || name == "AvoidNode") {
            i += 1;
            continue;
        }
        match census.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 += 1,
            None => census.push((name, 1)),
        }
        i += 4 + len;
    }
    census
}

/// Is this mesh skinned? Only ever true because a NiSkinInstance was seen.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkinVerdict {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skinned: Option<bool>,
    #[serde(rename = "skinInstances", skip_serializing_if = "Option::is_none")]
    pub skin_instances: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shapes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub census: Option<Vec<(String, u32)>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

pub fn skin_verdict(bytes: &[u8]) -> SkinVerdict {
    let header = read_nif_header(bytes);
    if !header.ok {
        return SkinVerdict {
            ok: false,
            why: header.why,
            version: None,
            skinned: None,
            skin_instances: None,
            shapes: None,
            census: None,
            method: None,
        };
    }
    let mut census = scan_nif_record_types(bytes);
    let count = |n: &str| census.iter().find(|(k, _)| k == n).map_or(0, |e| e.1);
    let skin_instances = count("NiSkinInstance");
    let shapes = count("NiTriShape") + count("NiTriStrips");
    // b[1] - a[1] || a[0].localeCompare(b[0]): the names are ASCII, where localeCompare is case-insensitive first
    census.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| locale_compare(&a.0, &b.0)));
    SkinVerdict {
        ok: true,
        why: None,
        version: header.version_text,
        skinned: Some(skin_instances > 0),
        skin_instances: Some(skin_instances),
        shapes: Some(shapes),
        census: Some(census),
        method: Some(
            "record-type SCAN, not a parse - it can tell you a NiSkinInstance is present, nothing more".into(),
        ),
    }
}

/// ICU's root-locale order on ASCII identifiers: letters case-insensitively, lower case first on a tie; the
/// underscore and digits before letters.
fn locale_compare(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |c: u8| -> (u8, u8) {
        match c {
            b'_' => (0, 0),
            b'0'..=b'9' => (1, c),
            b'a'..=b'z' => (2, c),
            b'A'..=b'Z' => (2, c.to_ascii_lowercase()),
            _ => (3, c),
        }
    };
    let primary = a.bytes().map(key).cmp(b.bytes().map(key));
    primary.then_with(|| {
        // tertiary: lower case sorts before upper case
        let t = |c: u8| u8::from(c.is_ascii_uppercase());
        a.bytes().map(t).cmp(b.bytes().map(t))
    })
}
