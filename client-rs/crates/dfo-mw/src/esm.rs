//! Morrowind ESM/ESP (TES3), ported from src/formats/morrowind/mwEsmFile.js. Decodes the character-assembly records
//! (BODY, RACE, NPC_, CREA) into id-keyed maps; every other type is skipped by size and counted.
use serde::Serialize;
use std::collections::BTreeMap;

pub const MW_BODY_PARTS: [&str; 15] = [
    "head", "hair", "neck", "chest", "groin", "hand", "wrist", "forearm", "upperarm", "foot", "ankle", "knee",
    "upperleg", "clavicle", "tail",
];

/// BODY kinds (BYDT byte 3).
pub mod body_type {
    pub const SKIN: i32 = 0;
    pub const CLOTHING: i32 = 1;
    pub const ARMOR: i32 = 2;
}

/// A first-person body part is a record whose id ends in "1st", not a mesh path with .1st spliced in.
pub fn is_first_person_id(id: &str) -> bool {
    id.to_lowercase().ends_with("1st")
}

/// Windows-1252 bytes to text, as the JS TextDecoder('windows-1252') reads them.
pub fn cp1252(bytes: &[u8]) -> String {
    const HIGH: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D,
        0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A,
        0x0153, 0x9D, 0x017E, 0x0178,
    ];
    bytes
        .iter()
        .map(|&b| {
            if (0x80..0xa0).contains(&b) {
                char::from_u32(HIGH[(b - 0x80) as usize] as u32).unwrap()
            } else {
                b as char
            }
        })
        .collect()
}

/// A fixed-size zero-padded string field.
fn zstring(raw: &[u8]) -> String {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    cp1252(&raw[..end])
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn f32_at(b: &[u8], at: usize) -> f32 {
    f32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// One record's subrecords: (type, data).
fn subrecords(bytes: &[u8]) -> Result<Vec<(String, &[u8])>, String> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + 8 <= bytes.len() {
        let ty = cp1252(&bytes[pos..pos + 4]);
        let size = u32_at(bytes, pos + 4) as usize;
        pos += 8;
        if pos + size > bytes.len() {
            return Err(format!("subrecord {ty} overruns its record"));
        }
        out.push((ty, &bytes[pos..pos + size]));
        pos += size;
    }
    Ok(out)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EsmHeader {
    pub version: f32,
    #[serde(rename = "fileType")]
    pub file_type: u32,
    pub company: String,
    pub description: String,
    #[serde(rename = "declaredRecords")]
    pub declared_records: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Body {
    pub id: Option<String>,
    pub model: Option<String>,
    pub race: Option<String>,
    pub part: i32,
    pub vampire: u8,
    pub female: bool,
    pub playable: bool,
    pub kind: i32,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Race {
    pub id: Option<String>,
    pub name: Option<String>,
    pub playable: bool,
    pub beast: bool,
    pub height: [f32; 2],
    pub weight: [f32; 2],
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Npc {
    pub id: Option<String>,
    pub name: Option<String>,
    pub model: Option<String>,
    pub race: Option<String>,
    pub cls: Option<String>,
    pub faction: Option<String>,
    pub head: Option<String>,
    pub hair: Option<String>,
    pub female: bool,
    pub autocalc: bool,
    pub level: i16,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Creature {
    pub id: Option<String>,
    pub name: Option<String>,
    pub model: Option<String>,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct Esm {
    pub header: Option<EsmHeader>,
    pub bodies: BTreeMap<String, Body>,
    /// Body ids in file order (a re-defined id keeps its first place), as the JS Map iterates them.
    #[serde(skip)]
    pub body_order: Vec<String>,
    pub races: BTreeMap<String, Race>,
    pub npcs: BTreeMap<String, Npc>,
    pub creatures: BTreeMap<String, Creature>,
    pub skipped: BTreeMap<String, u32>,
    #[serde(rename = "recordCount")]
    pub record_count: u32,
}

fn decode_body(data: &[u8]) -> Result<Body, String> {
    let mut out =
        Body { id: None, model: None, race: None, part: -1, vampire: 0, female: false, playable: true, kind: -1 };
    for (ty, d) in subrecords(data)? {
        match ty.as_str() {
            "NAME" => out.id = Some(zstring(d).to_lowercase()),
            "MODL" => out.model = Some(zstring(d)),
            "FNAM" => out.race = Some(zstring(d).to_lowercase()),
            "BYDT" => {
                if d.len() != 4 {
                    return Err(format!("BODY {}: BYDT is {} bytes", out.id.as_deref().unwrap_or("null"), d.len()));
                }
                out.part = d[0] as i32;
                out.vampire = d[1];
                out.female = d[2] & 1 != 0;
                out.playable = d[2] & 2 == 0;
                out.kind = d[3] as i32;
            }
            _ => {}
        }
    }
    Ok(out)
}

fn decode_race(data: &[u8]) -> Result<Race, String> {
    let mut out = Race { id: None, name: None, playable: false, beast: false, height: [1.0; 2], weight: [1.0; 2] };
    for (ty, d) in subrecords(data)? {
        match ty.as_str() {
            "NAME" => out.id = Some(zstring(d).to_lowercase()),
            "FNAM" => out.name = Some(zstring(d)),
            "RADT" => {
                if d.len() != 140 {
                    return Err(format!("RACE {}: RADT is {} bytes", out.id.as_deref().unwrap_or("null"), d.len()));
                }
                // 7 skill pairs (56) + 8x2 attributes (64), then height and weight (male, female) and the flags.
                out.height = [f32_at(d, 120), f32_at(d, 124)];
                out.weight = [f32_at(d, 128), f32_at(d, 132)];
                let flags = u32_at(d, 136);
                out.playable = flags & 1 != 0;
                out.beast = flags & 2 != 0;
            }
            _ => {}
        }
    }
    Ok(out)
}

fn decode_npc(data: &[u8]) -> Result<Npc, String> {
    let mut out = Npc {
        id: None,
        name: None,
        model: None,
        race: None,
        cls: None,
        faction: None,
        head: None,
        hair: None,
        female: false,
        autocalc: false,
        level: 0,
    };
    for (ty, d) in subrecords(data)? {
        match ty.as_str() {
            "NAME" => out.id = Some(zstring(d).to_lowercase()),
            "FNAM" => out.name = Some(zstring(d)),
            "MODL" => out.model = Some(zstring(d)),
            "RNAM" => out.race = Some(zstring(d).to_lowercase()),
            "CNAM" => out.cls = Some(zstring(d)),
            "ANAM" => out.faction = Some(zstring(d)),
            "BNAM" => out.head = Some(zstring(d).to_lowercase()),
            "KNAM" => out.hair = Some(zstring(d).to_lowercase()),
            "FLAG" => {
                if d.len() < 4 {
                    return Err("NPC_ FLAG is short".into()); // the JS's DataView read throws here
                }
                let f = u32_at(d, 0);
                out.female = f & 0x01 != 0;
                out.autocalc = f & 0x10 != 0;
            }
            "NPDT" => {
                // 52-byte full stats or 12-byte autocalc; level leads both.
                if d.len() != 52 && d.len() != 12 {
                    return Err(format!("NPC_ {}: NPDT is {} bytes", out.id.as_deref().unwrap_or("null"), d.len()));
                }
                out.level = i16::from_le_bytes([d[0], d[1]]);
            }
            _ => {}
        }
    }
    Ok(out)
}

fn decode_creature(data: &[u8]) -> Result<Creature, String> {
    let mut out = Creature { id: None, name: None, model: None };
    for (ty, d) in subrecords(data)? {
        match ty.as_str() {
            "NAME" => out.id = Some(zstring(d).to_lowercase()),
            "FNAM" => out.name = Some(zstring(d)),
            "MODL" => out.model = Some(zstring(d)),
            _ => {}
        }
    }
    Ok(out)
}

fn need_id(id: &Option<String>, ty: &str, at: usize) -> Result<String, String> {
    id.clone().filter(|s| !s.is_empty()).ok_or_else(|| format!("{ty} record without NAME at {at}"))
}

/// Parse a TES3 .esm/.esp.
pub fn parse_esm(bytes: &[u8]) -> Result<Esm, String> {
    let mut out = Esm::default();
    let mut pos = 0;
    while pos + 16 <= bytes.len() {
        let ty = cp1252(&bytes[pos..pos + 4]);
        let size = u32_at(bytes, pos + 4) as usize;
        let flags = u32_at(bytes, pos + 12);
        let at = pos;
        pos += 16;
        if pos + size > bytes.len() {
            return Err(format!("record {ty} overruns the file"));
        }
        let data = &bytes[pos..pos + size];
        pos += size;
        out.record_count += 1;
        if ty == "TES3" {
            for (sty, h) in subrecords(data)? {
                if sty != "HEDR" {
                    continue;
                }
                if h.len() < 300 {
                    return Err(format!("TES3 HEDR is {} bytes", h.len()));
                }
                out.header = Some(EsmHeader {
                    version: f32_at(h, 0),
                    file_type: u32_at(h, 4),
                    company: zstring(&h[8..40]),
                    description: zstring(&h[40..296]),
                    declared_records: u32_at(h, 296),
                });
            }
            continue;
        }
        if !matches!(ty.as_str(), "BODY" | "RACE" | "NPC_" | "CREA") {
            *out.skipped.entry(ty).or_insert(0) += 1;
            continue;
        }
        if flags & 0x0020 != 0 {
            continue; // deleted
        }
        match ty.as_str() {
            "BODY" => {
                let r = decode_body(data)?;
                let id = need_id(&r.id, &ty, at)?;
                if out.bodies.insert(id.clone(), r).is_none() {
                    out.body_order.push(id);
                }
            }
            "RACE" => {
                let r = decode_race(data)?;
                out.races.insert(need_id(&r.id, &ty, at)?, r);
            }
            "NPC_" => {
                let r = decode_npc(data)?;
                out.npcs.insert(need_id(&r.id, &ty, at)?, r);
            }
            _ => {
                let r = decode_creature(data)?;
                out.creatures.insert(need_id(&r.id, &ty, at)?, r);
            }
        }
    }
    if out.header.is_none() {
        return Err("parseEsm: no TES3 header record".into());
    }
    Ok(out)
}
