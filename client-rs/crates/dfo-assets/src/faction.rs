//! FACTION.TXT, ported from `src/formats/factionFile.js` (DFU's FactionFile.cs).
//!
//! `#id`-headed blocks of `tag: value` lines (one malformed tag in the shipped file splits on a space instead). A
//! block's parent is set by its leading TABs against a stack of the previous ids. A repeated id gets the next id from
//! 980. Region is stored 0-based. A flat is `archive << 7 | record`; one flat fills both slots, a second is the
//! female one. Children lists are built after the parse.
//!
//! Departures: data only. DFU draws a ruler name seed and power bonus from DFRandom per faction and then drops both
//! (FactionData is a struct copied before the draw), so the fields stay 0; the draws themselves, which move the
//! DFRandom stream, belong to the game rules. A tag whose number does not parse is an Err here, where the JS stores
//! NaN; the shipped file has none.

use crate::bio::{is_js_space, js_trim};
use crate::{FormatError, Result};
use serde::Serialize;
use std::collections::HashMap;

pub const FACTION_FLAG_RULER_IMMUNE: i32 = 0x10;
pub const FACTION_FLAG_SUMMONED: i32 = 0x40;
const RESOLVER_START: i32 = 980;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Faction {
    pub id: i32,
    pub parent: i32,
    #[serde(rename = "type")]
    pub kind: i32,
    pub name: String,
    pub rep: i32,
    pub summon: i32,
    pub region: i32,
    pub power: i32,
    pub flags: i32,
    pub ruler: i32,
    pub ally1: i32,
    pub ally2: i32,
    pub ally3: i32,
    pub enemy1: i32,
    pub enemy2: i32,
    pub enemy3: i32,
    pub face: i32,
    pub race: i32,
    pub flat1: i32,
    pub flat2: i32,
    pub sgroup: i32,
    pub ggroup: i32,
    pub minf: i32,
    pub maxf: i32,
    pub vam: i32,
    pub rank: i32,
    pub ruler_name_seed: i32,
    pub ruler_power_bonus: i32,
    pub children: Option<Vec<i32>>,
}

pub fn flat_archive(flat: i32) -> i32 {
    flat >> 7
}
pub fn flat_record(flat: i32) -> i32 {
    flat & 0x7f
}

/// JavaScript's `parseInt(s, 10)`: leading whitespace, a sign, then the leading digits.
fn parse_int(s: &str) -> Option<i32> {
    let t = s.trim_start_matches(is_js_space);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    let v: i64 = digits[..end].parse().ok()?;
    Some(if neg { -v } else { v } as i32)
}

fn int(value: &str, tag: &str, id: i32) -> Result<i32> {
    parse_int(value).ok_or_else(|| FormatError(format!("Invalid number '{value}' for tag '{tag}' on faction #{id}")))
}

fn parse_flat(value: &str) -> Result<i32> {
    let parts: Vec<&str> = value.split(is_js_space).filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [_] => Ok(0),
        [a, r] => Ok((int(a, "flat", 0)? << 7) + int(r, "flat", 0)?),
        _ => Err(FormatError(format!("Invalid flat format for value {value}"))),
    }
}

fn parse_block(block: &[&str], f: &mut Faction) -> Result<()> {
    let (mut allies, mut enemies, mut flats) = (0, 0, 0);
    for line in block {
        if let Some((_, rest)) = line.split_once('#') {
            let id_text = js_trim(rest.split('#').next().unwrap_or(""));
            f.id = int(id_text, "#", f.id)?;
            continue;
        }
        if js_trim(line).is_empty() {
            continue;
        }
        let mut parts: Vec<&str> = line.split(':').collect();
        if parts.len() != 2 {
            parts = line.split(' ').collect();
            if parts.len() != 2 {
                return Err(FormatError(format!("Invalid tag format for data {line} on faction {}", f.id)));
            }
        }
        let tag = js_trim(parts[0]).to_lowercase();
        let value = js_trim(parts[1]);
        let id = f.id;
        let n = || int(value, &tag, id);
        match tag.as_str() {
            "name" => f.name = value.to_string(),
            "rep" => f.rep = n()?,
            "summon" => f.summon = n()?,
            "region" => {
                f.region = n()?;
                if f.region != -1 {
                    f.region -= 1;
                }
            }
            "type" => f.kind = n()?,
            "power" => f.power = n()?,
            "flags" => f.flags |= n()?,
            "ruler" => f.ruler = n()?,
            "face" => f.face = n()?,
            "race" => f.race = n()?,
            "sgroup" => f.sgroup = n()?,
            "ggroup" => f.ggroup = n()?,
            "minf" => f.minf = n()?,
            "maxf" => f.maxf = n()?,
            "vam" => f.vam = n()?,
            "rank" => f.rank = n()?,
            "ally" => {
                let v = n()?;
                *[&mut f.ally1, &mut f.ally2, &mut f.ally3]
                    .into_iter()
                    .nth(allies)
                    .ok_or_else(|| FormatError(format!("Too many allies for faction #{}", f.id)))? = v;
                allies += 1;
            }
            "enemy" => {
                let v = n()?;
                *[&mut f.enemy1, &mut f.enemy2, &mut f.enemy3]
                    .into_iter()
                    .nth(enemies)
                    .ok_or_else(|| FormatError(format!("Too many enemies for faction #{}", f.id)))? = v;
                enemies += 1;
            }
            "flat" => {
                let flat = parse_flat(value)?;
                if flat > 0 {
                    match flats {
                        0 => (f.flat1, f.flat2) = (flat, flat),
                        1 => f.flat2 = flat,
                        _ => return Err(FormatError(format!("Too many flats for faction #{}", f.id))),
                    }
                    flats += 1;
                }
            }
            _ => return Err(FormatError(format!("Unexpected tag '{tag}' with value '{value}' on faction #{}", f.id))),
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub struct FactionFile {
    /// Every faction in the order the dictionary took them.
    pub factions: Vec<Faction>,
    by_id: HashMap<i32, usize>,
    by_name: HashMap<String, i32>,
}

impl FactionFile {
    /// `load`: FACTION.TXT's bytes as UTF-8 (a BOM dropped, bad bytes replaced, as TextDecoder does).
    pub fn load(bytes: &[u8]) -> Result<Self> {
        let text = String::from_utf8_lossy(bytes);
        Self::parse(text.strip_prefix('\u{feff}').unwrap_or(&text))
    }

    pub fn parse(txt: &str) -> Result<Self> {
        let mut blocks: Vec<Vec<&str>> = Vec::new();
        let mut current: Vec<&str> = Vec::new();
        for line in txt.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)) {
            if line.starts_with(';') || line.is_empty() {
                continue;
            }
            if line.contains('#') && !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            current.push(line);
        }
        if !current.is_empty() {
            blocks.push(current);
        }

        let mut file = Self::default();
        let mut resolver = RESOLVER_START;
        let (mut last_tabs, mut previous_id) = (0, 0);
        let mut parents: Vec<i32> = Vec::new();
        for block in &blocks {
            let mut f = Faction::default();
            let tabs = block[0].bytes().take_while(|&b| b == b'\t').count();
            if tabs > last_tabs {
                parents.push(previous_id);
            } else if tabs < last_tabs {
                parents.truncate(tabs);
            }
            last_tabs = tabs;
            if let Some(&p) = parents.last() {
                f.parent = p;
            }
            parse_block(block, &mut f)?;
            if file.by_id.contains_key(&f.id) {
                f.id = resolver;
                resolver += 1;
            }
            file.by_name.entry(f.name.clone()).or_insert(f.id);
            previous_id = f.id;
            match file.by_id.get(&f.id) {
                Some(&i) => file.factions[i] = f,
                None => {
                    file.by_id.insert(f.id, file.factions.len());
                    file.factions.push(f);
                }
            }
        }
        // relinkChildren: in dictionary order, each faction joins its parent's list.
        for i in 0..file.factions.len() {
            let (id, parent) = (file.factions[i].id, file.factions[i].parent);
            if let Some(&p) = file.by_id.get(&parent) {
                file.factions[p].children.get_or_insert_with(Vec::new).push(id);
            }
        }
        Ok(file)
    }

    pub fn faction(&self, id: i32) -> Option<&Faction> {
        self.by_id.get(&id).map(|&i| &self.factions[i])
    }

    /// The id of the first faction with this name, or -1.
    pub fn faction_id(&self, name: &str) -> i32 {
        self.by_name.get(name).copied().unwrap_or(-1)
    }
}

pub fn is_ally(a: &Faction, b: &Faction) -> bool {
    [a.ally1, a.ally2, a.ally3].contains(&b.id)
}
pub fn is_enemy(a: &Faction, b: &Faction) -> bool {
    [a.enemy1, a.enemy2, a.enemy3].contains(&b.id)
}
