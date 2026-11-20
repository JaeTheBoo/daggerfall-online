//! Roleplay & Realism: Items' starting spells (`src/systems/roleplayRealismItems/rriSpells.js`): its nine spells and
//! the book a new character's primary and major skills hand out.

use crate::dex::enums::skill;
use serde_json::{json, Value};

/// `RRI_SPELL_INDEX_BASE`.
pub const RRI_SPELL_INDEX_BASE: i64 = 990;

/// One of the nine (key, name, rangeType, element, icon, effect key, duration, chance, magnitude, cost).
type SpellRow = (&'static str, &'static str, i64, i64, i64, (i64, i64), [i64; 3], [i64; 3], [i64; 5], i64);

// `cost` is src/systems/spellcost.js classicCastingCost of the record.
// shortcut: private copy of src/systems/spellcost.js:classicCastingCost's answers for the nine, dedupe at merge.
const SPELLS: [SpellRow; 9] = [
    ("minorShock", "Minor Shock", 1, 3, 37, (4, 0), [0, 0, 0], [0, 0, 0], [2, 10, 1, 2, 1], 22),
    ("arcaneArrow", "Arcane Arrow", 2, 4, 57, (4, 0), [0, 0, 0], [0, 0, 0], [5, 6, 1, 1, 2], 22),
    ("gentleFall", "Gentle Fall", 0, 4, 31, (25, 255), [2, 1, 2], [0, 0, 0], [0, 0, 0, 0, 0], 8),
    ("candle", "Candle", 0, 4, 22, (15, 255), [4, 4, 1], [0, 0, 0], [0, 0, 0, 0, 0], 76),
    ("knickKnack", "Knick-Knack", 0, 4, 26, (2, 255), [4, 1, 2], [0, 0, 0], [0, 0, 0, 0, 0], 16),
    ("salveBruise", "Salve Bruise", 0, 4, 13, (10, 8), [0, 0, 0], [0, 0, 0], [3, 6, 0, 0, 1], 12),
    ("smellingSalts", "Smelling Salts", 0, 4, 10, (10, 9), [0, 0, 0], [0, 0, 0], [3, 6, 0, 0, 1], 5),
    ("rise", "Rise", 0, 4, 13, (14, 255), [1, 1, 2], [0, 0, 0], [0, 0, 0, 0, 0], 5),
    ("knock", "Knock", 0, 4, 3, (17, 255), [1, 1, 0], [8, 0, 2], [0, 0, 0, 0, 0], 33),
];

fn effect(t: (i64, i64), d: [i64; 3], c: [i64; 3], m: [i64; 5]) -> Value {
    json!({ "type": t.0, "subType": t.1, "durationBase": d[0], "durationMod": d[1], "durationPerLevel": d[2],
        "chanceBase": c[0], "chanceMod": c[1], "chancePerLevel": c[2], "magnitudeBaseLow": m[0], "magnitudeBaseHigh": m[1],
        "magnitudeLevelBase": m[2], "magnitudeLevelHigh": m[3], "magnitudePerLevel": m[4] })
}

/// `RRI_SPELLS[key]` as the JS's record (`rri: true`, three effect slots, its index and cost).
pub fn rri_spell(key: &str) -> Option<Value> {
    let (i, s) = SPELLS.iter().enumerate().find(|(_, s)| s.0 == key)?;
    let unused = effect((-1, -1), [0; 3], [0; 3], [0; 5]);
    Some(json!({
        "effects": [effect(s.5, s.6, s.7, s.8), unused.clone(), unused],
        "element": s.3, "rangeType": s.2, "name": s.1, "icon": s.4,
        "index": RRI_SPELL_INDEX_BASE + i as i64, "rri": true, "cost": s.9,
    }))
}

/// `RRI_SPELLS`' keys, in order.
pub fn rri_spell_keys() -> impl Iterator<Item = &'static str> {
    SPELLS.iter().map(|s| s.0)
}

/// A spell a skill hands out: one of the nine, or a SPELLS.STD record by its index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellPick {
    Rri(&'static str),
    Classic(i64),
}

/// `assignSkillSpells(spells, skill, primary, spellsByIndex)`: a classic pick is pushed only where `has_classic`
/// finds it.
pub fn assign_skill_spells(out: &mut Vec<SpellPick>, sk: f64, primary: bool, has_classic: &dyn Fn(i64) -> bool) {
    let classic = |out: &mut Vec<SpellPick>, id| {
        if has_classic(id) {
            out.push(SpellPick::Classic(id));
        }
    };
    let is = |name| skill(name) as f64 == sk;
    if is("Alteration") {
        out.push(SpellPick::Rri("gentleFall"));
        if primary {
            classic(out, 38);
        }
    } else if is("Destruction") {
        out.push(SpellPick::Rri("arcaneArrow"));
        if primary {
            out.push(SpellPick::Rri("minorShock"));
        }
    } else if is("Illusion") {
        out.push(SpellPick::Rri("candle"));
        if primary {
            classic(out, 44);
        }
    } else if is("Mysticism") {
        out.push(SpellPick::Rri("knock"));
        out.push(SpellPick::Rri("knickKnack"));
        if primary {
            classic(out, 1);
            classic(out, 94);
        }
    } else if is("Restoration") {
        out.push(SpellPick::Rri("salveBruise"));
        if primary {
            out.push(SpellPick::Rri("smellingSalts"));
            classic(out, 97);
        }
    } else if is("Thaumaturgy") {
        classic(out, 2);
        if primary {
            out.push(SpellPick::Rri("rise"));
        }
    }
}

/// `assignSkillSpellbook(career, spellsByIndex)`: the three primary skills, then the three major.
pub fn assign_skill_spellbook(primary: &[f64], major: &[f64], has_classic: &dyn Fn(i64) -> bool) -> Vec<SpellPick> {
    let mut out = Vec::new();
    for s in primary {
        assign_skill_spells(&mut out, *s, true, has_classic);
    }
    for s in major {
        assign_skill_spells(&mut out, *s, false, has_classic);
    }
    out
}
