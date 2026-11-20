//! The creature foes' Morrowind bodies (src/characters/creatureBodies.js): which Morrowind creature each Daggerfall
//! creature mobile stands in, or why it keeps its sprite. Every creature mobile is named: the table is the census. A
//! spectral's body is veiled (drawn translucent at Daggerfall's own spectral opacity); a flyer stands only in a record
//! that flies. A mod's creatures register their own rows after the classic table, under the same audits.

use crate::basics::{basics, Behaviour};

/// A row: the Morrowind creature ids (the first carried wins) or why there is none; `veil` a spectral's, `flies` a
/// flyer's.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureMatch {
    pub creature: Vec<String>,
    pub miss: Option<String>,
    pub veil: bool,
    pub flies: bool,
}

fn hit(ids: &[&str]) -> CreatureMatch {
    CreatureMatch { creature: ids.iter().map(|s| s.to_string()).collect(), miss: None, veil: false, flies: false }
}
fn miss(why: &str) -> CreatureMatch {
    CreatureMatch { creature: Vec::new(), miss: Some(why.to_string()), veil: false, flies: false }
}
fn veiled(ids: &[&str]) -> CreatureMatch {
    CreatureMatch { veil: true, ..hit(ids) }
}

/// CREATURE_MATCH: the classic table, by mobile type.
pub fn classic_match(t: u16) -> Option<CreatureMatch> {
    const PERSON_ORC: &str = "an orc is a person";
    const PERSON_VAMP: &str = "a vampire is a person";
    const WATER: &str = "a water creature - the swimming groups are not driven yet";
    Some(match t {
        0 => hit(&["rat"]),
        1 => miss("a flyer - Morrowind's scamp walks, and no imp flies there"),
        2 => hit(&["bm_spriggan"]),
        3 => miss("no bat walks Morrowind"),
        4 => hit(&["bm_bear_black"]),
        5 => miss("no great cat"),
        6 => miss("no giant spider (the centurion spider is a Dwemer machine)"),
        7 => miss("an orc is a person - Morrowind's Orc (MWNPC12, foeBodies.js isPersonFoe), never a creature"),
        8 => miss("no centaur"),
        9 => miss(
            "a werewolf is a person in its beast form - Bloodmoon's wolf (MWNPC15, foeBodies.js isPersonFoe), never a creature",
        ),
        10 => miss("no nymph"),
        11 => miss(WATER),
        12 => miss(PERSON_ORC),
        13 => miss("no harpy"),
        14 => miss("no wereboar"),
        15 => hit(&["skeleton warrior", "skeleton"]),
        16 => hit(&["bm_frost_giant"]),
        17 => hit(&["bonewalker"]),
        18 => veiled(&["ancestor_ghost"]),
        19 => hit(&["draugr"]),
        20 => miss("no giant scorpion"),
        21 => miss(PERSON_ORC),
        22 => miss("no gargoyle"),
        23 => veiled(&["ancestor_ghost"]),
        24 => miss(PERSON_ORC),
        25 => hit(&["atronach_frost"]),
        26 => hit(&["atronach_flame"]),
        27 => hit(&["daedroth"]),
        28 => miss("a vampire is a person - its race's vampire head (MWNPC14, foeBodies.js isPersonFoe), never a creature"),
        29 => CreatureMatch { flies: true, ..hit(&["winged twilight"]) },
        30 => miss(PERSON_VAMP),
        31 => hit(&["dremora_lord"]),
        32 | 33 => hit(&["lich"]),
        34 | 40 => miss("no dragon"),
        35 => hit(&["atronach_flame"]),
        36 => hit(&["atronach_storm"]),
        37 => miss("no flesh atronach"),
        38 => hit(&["atronach_frost"]),
        39 => miss("not a foe"),
        41 => miss(WATER),
        42 => miss("no lamia"),
        _ => return None,
    })
}

/// SPECTRAL_VEIL: the veiled pass's mode and the opacity Daggerfall draws its spectral sprite at
/// (BaseImageFile.SPECTRAL_ALPHA of 255).
pub const SPECTRAL_VEIL_MODE: u32 = 3;
pub const SPECTRAL_VEIL_ALPHA: f64 = dfo_assets::baseimage::SPECTRAL_ALPHA as f64 / 255.0;

/// A creature's look: the Morrowind ids, veiled or flying.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureLook {
    pub creature: Vec<String>,
    pub veil: bool,
    pub flies: bool,
}

/// A class mobile (128 and up) is a person, never a creature.
pub fn is_class_enemy_id(t: u32) -> bool {
    t & 128 != 0
}

/// The mods' rows (registerCreatureMatches), read after the classic table.
#[derive(Clone, Debug, Default)]
pub struct CreatureMatches {
    rows: Vec<(u32, CreatureMatch)>,
}

impl CreatureMatches {
    /// Register a mod's rows, each mobile once; refused (with the JS's words) where the classic table's audits refuse.
    pub fn register(&mut self, rows: Vec<(u32, CreatureMatch)>) -> Result<(), String> {
        for (t, m) in rows {
            if (t < 0x1_0000 && classic_match(t as u16).is_some()) || self.rows.iter().any(|(k, _)| *k == t) {
                return Err(format!("registerCreatureMatches: mobile {t} is already named"));
            }
            if is_class_enemy_id(t) {
                return Err(format!(
                    "registerCreatureMatches: mobile {t} is a class - a person (foeBodies.js registerPersonFoes), never a creature"
                ));
            }
            let has = !m.creature.is_empty();
            if has == m.miss.is_some() {
                return Err(format!("registerCreatureMatches: mobile {t} is a match or a miss, never both"));
            }
            if has && !m.creature.iter().all(|id| *id == id.to_lowercase() && id.trim() == id) {
                return Err(format!(
                    "registerCreatureMatches: mobile {t}'s ids as the reader keeps them (lower case, trimmed)"
                ));
            }
            if m.miss.as_ref().is_some_and(|s| s.chars().count() <= 4) {
                return Err(format!("registerCreatureMatches: mobile {t}'s miss says why"));
            }
            let b = u16::try_from(t).ok().and_then(basics).map(|b| b.behaviour).unwrap_or_default();
            if has && (b == Behaviour::Aquatic || (b == Behaviour::Flying && !m.flies)) {
                return Err(format!(
                    "registerCreatureMatches: mobile {t} ({b:?}) needs a Morrowind creature that moves as it does"
                ));
            }
            self.rows.push((t, m));
        }
        Ok(())
    }

    /// creatureMatch: a mobile's row, the classic table's else a mod's.
    pub fn creature_match(&self, t: u32) -> Option<CreatureMatch> {
        u16::try_from(t)
            .ok()
            .and_then(classic_match)
            .or_else(|| self.rows.iter().find(|(k, _)| *k == t).map(|(_, m)| m.clone()))
    }

    /// creatureLook: the creature foe's look, or None (a person, a creature with no match, a Daedra Seducer in her
    /// mortal guise, a named spectral standing in its own archive). `transformed`: the mobile's
    /// specialTransformationCompleted, None for a record with no mobile; `archive`: the record's mobileArchive or
    /// archive.
    pub fn creature_look(
        &self,
        mobile_type: u32,
        transformed: Option<bool>,
        archive: Option<u32>,
    ) -> Option<CreatureLook> {
        let m = self.creature_match(mobile_type).filter(|m| !m.creature.is_empty())?;
        if mobile_type == 29 && transformed == Some(false) {
            return None;
        }
        if m.veil {
            if let (Some(a), Some(b)) = (archive, u16::try_from(mobile_type).ok().and_then(basics)) {
                if a != b.male_texture as u32 && a != b.female_texture as u32 {
                    return None;
                }
            }
        }
        Some(CreatureLook { creature: m.creature, veil: m.veil, flies: m.flies })
    }
}
