//! FACTION.TXT, ported from `src/formats/factionFile.js` (DFU's FactionFile.cs).
//!
//! `#id`-headed blocks of `tag: value` lines; a block's parent comes from its leading TABs. A repeated id gets the
//! next id from 980. Region is stored 0-based. A flat is `archive << 7 | record`; one flat fills both slots, a
//! second is the female one.
//!
//! Departures: data only. DFU draws a ruler seed and power bonus per faction from DFRandom, then drops both, so they
//! stay 0 and the draws are left to the game rules. A number that does not parse (or needs more than 63 bits) is an
//! Err, where the JS stores NaN or skips the flat; the shipped file has none.

use crate::bio::{is_js_space, js_trim};
use crate::{FormatError, Result};
use serde::Serialize;
use std::collections::HashMap;

pub const FACTION_FLAG_RULER_IMMUNE: i64 = 0x10;
pub const FACTION_FLAG_SUMMONED: i64 = 0x40;
const RESOLVER_START: i64 = 980;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Faction {
    pub id: i64,
    pub parent: i64,
    #[serde(rename = "type")]
    pub kind: i64,
    pub name: String,
    pub rep: i64,
    pub summon: i64,
    pub region: i64,
    pub power: i64,
    pub flags: i64,
    pub ruler: i64,
    pub ally1: i64,
    pub ally2: i64,
    pub ally3: i64,
    pub enemy1: i64,
    pub enemy2: i64,
    pub enemy3: i64,
    pub face: i64,
    pub race: i64,
    pub flat1: i64,
    pub flat2: i64,
    pub sgroup: i64,
    pub ggroup: i64,
    pub minf: i64,
    pub maxf: i64,
    pub vam: i64,
    pub rank: i64,
    pub ruler_name_seed: i64,
    pub ruler_power_bonus: i64,
    pub children: Option<Vec<i64>>,
}

pub fn flat_archive(flat: i64) -> i64 {
    flat >> 7
}
pub fn flat_record(flat: i64) -> i64 {
    flat & 0x7f
}

/// JavaScript's `parseInt(s, 10)`: leading whitespace, a sign, then the leading digits.
fn parse_int(s: &str) -> Option<i64> {
    let t = s.trim_start_matches(is_js_space);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    let v: i64 = digits[..end].parse().ok()?;
    Some(if neg { -v } else { v })
}

fn int(value: &str, tag: &str, id: i64) -> Result<i64> {
    parse_int(value).ok_or_else(|| FormatError(format!("Invalid number '{value}' for tag '{tag}' on faction #{id}")))
}

fn parse_flat(value: &str) -> Result<i64> {
    let parts: Vec<&str> = value.split(is_js_space).filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [_] => Ok(0),
        // `<<` is a 32-bit operation in the JS; the `+` is not.
        [a, r] => Ok(((int(a, "flat", 0)? as i32).wrapping_shl(7)) as i64 + int(r, "flat", 0)?),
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
                    f.region = f.region.wrapping_sub(1);
                }
            }
            "type" => f.kind = n()?,
            "power" => f.power = n()?,
            "flags" => f.flags = ((f.flags as i32) | (n()? as i32)) as i64, // `|=` is 32-bit in the JS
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
    by_id: HashMap<i64, usize>,
    by_name: HashMap<String, i64>,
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
        let mut parents: Vec<i64> = Vec::new();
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

    pub fn faction(&self, id: i64) -> Option<&Faction> {
        self.by_id.get(&id).map(|&i| &self.factions[i])
    }

    /// The id of the first faction with this name, or -1.
    pub fn faction_id(&self, name: &str) -> i64 {
        self.by_name.get(name).copied().unwrap_or(-1)
    }
}

pub fn is_ally(a: &Faction, b: &Faction) -> bool {
    [a.ally1, a.ally2, a.ally3].contains(&b.id)
}
pub fn is_enemy(a: &Faction, b: &Faction) -> bool {
    [a.enemy1, a.enemy2, a.enemy3].contains(&b.id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_follow_the_js_arithmetic() {
        let f =
            FactionFile::parse("#1\nrep: 3000000000\nregion: -2147483648\nflat: 16777215 200\nflags: 1\nflags: 2\n")
                .unwrap();
        let x = f.faction(1).unwrap();
        assert_eq!((x.rep, x.region, x.flags), (3000000000, -2147483649, 3));
        // `16777215 << 7` wraps in 32 bits; adding 200 does not.
        assert_eq!(x.flat1, (16777215i32.wrapping_shl(7)) as i64 + 200);
        assert!(FactionFile::parse("#1\nrep: x\n").is_err());
    }
}
