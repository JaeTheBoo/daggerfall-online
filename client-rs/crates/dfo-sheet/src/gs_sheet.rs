//! The sheet a game server hello claims (src/net/gsSheet.js): the skills and attributes a melee blow reads and
//! the weapon in hand. The server takes it only where it is weaker than the sheet it would stand the seat on.

use crate::character::{Character, Stat};
use crate::js;
use crate::skills::{id, skill_value};
use crate::softcap::SKILL_HARD_CAP;
use crate::stats::{live_stat, MAX_STAT_VALUE};
use serde_json::Value;

/// `GS_SHEET_STATS`: the attributes a claim carries, in order.
pub const GS_SHEET_STATS: [Stat; 3] = [Stat::Strength, Stat::Agility, Stat::Luck];
/// `GS_SHEET_SKILLS`.
pub const GS_SHEET_SKILLS: usize = 4;
/// `GS_SHEET_MATERIAL_MAX`: Daedric, the last material the formula's table knows.
pub const GS_SHEET_MATERIAL_MAX: f64 = 9.0;
/// `DUEL_TEMPLATE_MAX` (wire.js).
pub const DUEL_TEMPLATE_MAX: f64 = 65535.0;

/// The weapon in the right hand as the claim names it. Hand Wraps strike as a bare hand, so the caller passes
/// `None` for them. The skill comes from the weapon template (`weaponSkillUsed`), which the items crate reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandWeapon {
    /// The item template index.
    pub template: f64,
    /// The material.
    pub material: f64,
    /// The skill the template uses, `None` where the template names none.
    pub skill: Option<usize>,
}

/// A sheet claim: `sk` the four skills, `st` the three attributes, `w` the weapon as `[template, material]`.
#[derive(Clone, Debug, PartialEq)]
pub struct GsSheet {
    /// The weapon's own skill, Hand-to-Hand, Critical Strike, Dodging.
    pub sk: Vec<f64>,
    /// Strength, Agility, Luck.
    pub st: Vec<f64>,
    /// The weapon, `None` for a bare hand.
    pub w: Option<(f64, f64)>,
}

fn clamped(v: f64, most: f64) -> f64 {
    let v = if v.is_nan() { 0.0 } else { v };
    js::max(0.0, js::min(most, js::round(v)))
}

/// `gsSheetOf(entity)`: the claim a client sends for its own player. `None` where the JS read throws (it sends null).
pub fn gs_sheet_of(e: &Character, hand: Option<HandWeapon>) -> Option<GsSheet> {
    if !e.effects_readable() {
        return None;
    }
    let own = hand.and_then(|h| h.skill).unwrap_or(id::HAND_TO_HAND);
    Some(GsSheet {
        sk: [own, id::HAND_TO_HAND, id::CRITICAL_STRIKE, id::DODGING]
            .iter()
            .map(|&s| clamped(skill_value(e, s), SKILL_HARD_CAP))
            .collect(),
        st: GS_SHEET_STATS
            .iter()
            .map(|&s| clamped(live_stat(e, s), MAX_STAT_VALUE))
            .collect(),
        w: hand.map(|h| (h.template, clamped(h.material, GS_SHEET_MATERIAL_MAX))),
    })
}

fn whole(v: &Value, most: f64) -> bool {
    v.as_f64()
        .is_some_and(|n| n.trunc() == n && (0.0..=most).contains(&n))
}

fn wholes(v: Option<&Value>, count: usize, most: f64) -> Option<Vec<f64>> {
    let list = v?.as_array().filter(|l| l.len() == count)?;
    list.iter()
        .map(|x| if whole(x, most) { x.as_f64() } else { None })
        .collect()
}

/// `readGsSheet(raw)`: the hello's `sheet` as the server reads it; `None` for none or a malformed one.
pub fn read_gs_sheet(raw: &Value) -> Option<GsSheet> {
    let claim = raw.as_object()?;
    let sk = wholes(claim.get("sk"), GS_SHEET_SKILLS, SKILL_HARD_CAP)?;
    let st = wholes(claim.get("st"), GS_SHEET_STATS.len(), MAX_STAT_VALUE)?;
    let w = match claim.get("w") {
        None => None,
        Some(w) => {
            let pair = w.as_array().filter(|p| p.len() == 2)?;
            if !whole(&pair[0], DUEL_TEMPLATE_MAX) || !whole(&pair[1], GS_SHEET_MATERIAL_MAX) {
                return None;
            }
            Some((pair[0].as_f64()?, pair[1].as_f64()?))
        }
    };
    Some(GsSheet { sk, st, w })
}
