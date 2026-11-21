//! Spell casting costs, from `src/systems/spellcost.js` (DFU FormulaHelper's two cost formulas).
//!
//! The caster's skills come in as `skill_of(skill_id)`: the live skill in the school the effect is cast in
//! (dfo-sheet `skill_value`, after src/systems/arcanePaths.js pathCastSchool for a signature spell). The port's cost modifiers
//! (sets, Legendary powers, free casts) are the caller's: [`apply_player_cost_mods`].

use crate::record::{SpellEffect, SpellRecord};
use dfo_sheet::js;

/// The least a cast costs (castCostFloor).
pub const CAST_COST_FLOOR: f64 = 5.0;
/// Online, a skill past this prices as this, scaled by reference / skill.
pub const SPELL_COST_SKILL_REFERENCE: f64 = 100.0;

/// The magic skills' ids (DFCareer.Skills).
pub mod skills {
    pub const DESTRUCTION: usize = 22;
    pub const RESTORATION: usize = 23;
    pub const ILLUSION: usize = 24;
    pub const ALTERATION: usize = 25;
    pub const THAUMATURGY: usize = 26;
    pub const MYSTICISM: usize = 27;
}
use skills::*;

/// `skillScaledCost`: `trunc(value * (110 - skill) / divisor)`; online, a skill past 100 prices as 100 times
/// 100 / skill.
pub fn skill_scaled_cost(value: f64, skill: f64, divisor: f64, online: bool) -> f64 {
    let r = SPELL_COST_SKILL_REFERENCE;
    if online && skill > r {
        return ((value * (110.0 - r) * r) / (skill * divisor)).trunc();
    }
    ((value * (110.0 - skill)) / divisor).trunc()
}

/// One component's factors: `trunc(offset + a * starting + b * trunc(increase / per))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Costs {
    pub a: f64,
    pub b: f64,
    pub offset: f64,
}

const fn costs(a: f64, b: f64, offset: f64) -> Option<Costs> {
    Some(Costs { a, b, offset })
}

/// One effect class's cost row: its magic skill and the components it supports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CostRow {
    pub skill: usize,
    pub duration: Option<Costs>,
    pub chance: Option<Costs>,
    pub magnitude: Option<Costs>,
}

const fn row(skill: usize, duration: Option<Costs>, chance: Option<Costs>, magnitude: Option<Costs>) -> CostRow {
    CostRow { skill, duration, chance, magnitude }
}

const N: Option<Costs> = None;

/// `EFFECT_COST_TABLE`: the classic `(type, subType)` keys DFU's effect library prices. A key with no row is no effect.
pub fn cost_row(kind: i64, sub: i64) -> Option<CostRow> {
    let stat = (0..=7).contains(&sub);
    Some(match (kind, sub) {
        // Alteration
        (0, 255) => row(ALTERATION, costs(28.0, 100.0, 0.0), costs(28.0, 100.0, 0.0), N),
        (8, 0..=4) => row(ALTERATION, costs(100.0, 100.0, 0.0), costs(8.0, 100.0, 0.0), N),
        (25, 255) => row(ALTERATION, costs(20.0, 100.0, 0.0), N, N),
        (27, 255) => row(ALTERATION, costs(20.0, 8.0, 0.0), N, N),
        (28, 255) => row(ALTERATION, costs(20.0, 20.0, 0.0), N, N),
        (30, 255) => row(ALTERATION, costs(20.0, 8.0, 0.0), N, N),
        (35, 255) => row(ALTERATION, costs(28.0, 8.0, 0.0), N, costs(80.0, 60.0, 0.0)),
        // Destruction
        (1, 0) => row(DESTRUCTION, costs(28.0, 8.0, 0.0), N, costs(40.0, 28.0, 0.0)),
        (1, 1) => row(DESTRUCTION, costs(20.0, 8.0, 0.0), N, costs(40.0, 28.0, 0.0)),
        (1, 2) => row(DESTRUCTION, costs(40.0, 8.0, 0.0), N, costs(40.0, 28.0, 0.0)),
        (4, 0..=2) => row(DESTRUCTION, N, N, costs(20.0, 28.0, 0.0)),
        (5, 255) => row(DESTRUCTION, N, costs(80.0, 140.0, 0.0), N),
        (7, _) if stat => row(DESTRUCTION, N, N, costs(8.0, 100.0, 116.0)),
        (11, 0..=9) => row(DESTRUCTION, N, N, costs(60.0, 100.0, 40.0)),
        // Illusion
        (13, 0) => row(ILLUSION, costs(40.0, 120.0, 0.0), N, N),
        (13, 1) => row(ILLUSION, costs(60.0, 140.0, 0.0), N, N),
        (15, 255) => row(ILLUSION, costs(8.0, 40.0, 0.0), N, N),
        (23, 0) => row(ILLUSION, costs(20.0, 80.0, 0.0), N, N),
        (23, 1) => row(ILLUSION, costs(40.0, 120.0, 0.0), N, N),
        (24, 0) => row(ILLUSION, costs(20.0, 80.0, 0.0), N, N),
        (24, 1) => row(ILLUSION, costs(40.0, 120.0, 0.0), N, N),
        (29, 255) => row(ILLUSION, N, N, N),
        (45, 255) => row(RESTORATION, N, N, N),
        // Mysticism
        (2, 255) => row(MYSTICISM, costs(60.0, 120.0, 0.0), N, N),
        (6, 0) => row(MYSTICISM, N, costs(120.0, 180.0, 0.0), N),
        (6, 1) => row(MYSTICISM, N, costs(80.0, 140.0, 0.0), N),
        (6, 2) => row(MYSTICISM, N, costs(120.0, 180.0, 0.0), N),
        (12, 255) => row(MYSTICISM, costs(60.0, 68.0, 0.0), costs(40.0, 68.0, 0.0), N),
        (16, 255) => row(MYSTICISM, N, costs(28.0, 120.0, 120.0), N),
        (17, 255) => row(MYSTICISM, N, costs(20.0, 100.0, 0.0), N),
        (19, 255) => row(MYSTICISM, costs(20.0, 100.0, 0.0), costs(20.0, 100.0, 0.0), N),
        (43, 255) => row(MYSTICISM, N, N, N),
        (46, 255) => row(MYSTICISM, costs(8.0, 8.0, 0.0), N, N),
        (44, 255) => row(MYSTICISM, costs(60.0, 68.0, 0.0), costs(40.0, 68.0, 0.0), N),
        // Restoration
        (3, 0) | (3, 1) => row(RESTORATION, N, costs(8.0, 100.0, 0.0), N),
        (3, 2) => row(RESTORATION, N, costs(20.0, 140.0, 0.0), N),
        (9, _) if stat => row(RESTORATION, costs(28.0, 100.0, 0.0), N, costs(40.0, 120.0, 0.0)),
        (10, _) if stat => row(RESTORATION, N, N, costs(40.0, 28.0, 0.0)),
        (10, 8) => row(RESTORATION, N, N, costs(20.0, 28.0, 0.0)),
        (10, 9) => row(RESTORATION, N, N, costs(8.0, 28.0, 0.0)),
        (18, 255) => row(RESTORATION, costs(100.0, 20.0, 0.0), N, costs(8.0, 8.0, 0.0)),
        (20, 255) => row(RESTORATION, costs(28.0, 140.0, 0.0), costs(28.0, 140.0, 0.0), N),
        (26, 255) => row(RESTORATION, costs(20.0, 8.0, 0.0), N, N),
        // Thaumaturgy
        (14, 255) => row(THAUMATURGY, costs(60.0, 100.0, 0.0), N, N),
        (21, 255) => row(THAUMATURGY, costs(28.0, 140.0, 0.0), costs(28.0, 140.0, 0.0), N),
        (22, 255) => row(THAUMATURGY, costs(20.0, 100.0, 0.0), costs(20.0, 100.0, 0.0), N),
        (31, 255) => row(THAUMATURGY, costs(20.0, 8.0, 0.0), N, N),
        (33, 0) => row(THAUMATURGY, N, costs(60.0, 100.0, 160.0), N),
        (33, 1) | (33, 2) => row(THAUMATURGY, N, costs(80.0, 140.0, 60.0), N),
        (33, 3) => row(THAUMATURGY, N, costs(60.0, 120.0, 36.0), N),
        (34, 255) => row(THAUMATURGY, N, costs(40.0, 60.0, 0.0), N),
        (39, 0) | (39, 1) => row(THAUMATURGY, costs(20.0, 8.0, 200.0), N, N),
        (39, 2) => row(THAUMATURGY, costs(20.0, 8.0, 160.0), N, N),
        (40, 255) => row(THAUMATURGY, N, costs(40.0, 100.0, 28.0), N),
        _ => return None,
    })
}

/// The classic key of an effect as the cost table reads it: its type as a whole number and its subtype as a byte
/// (`${type},${subType & 0xff}`). None for a type the table's string key can never name (a fraction, NaN).
pub fn classic_key(e: &SpellEffect) -> Option<(i64, i64)> {
    let t = e.kind;
    if !t.is_finite() || t.fract() != 0.0 {
        return None;
    }
    Some((t as i64, i64::from(js::to_int32(e.sub_type) & 0xff)))
}

/// The cost row of an effect, or None for no effect class.
pub fn row_of(e: &SpellEffect) -> Option<CostRow> {
    classic_key(e).and_then(|(t, s)| cost_row(t, s))
}

/// `effectSchool`: the effect's magic school, Destruction for an effect the table does not hold.
pub fn effect_school(e: &SpellEffect) -> usize {
    row_of(e).map_or(DESTRUCTION, |r| r.skill)
}

/// What one effect or one spell costs: gold to buy, spell points to cast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    pub gold: f64,
    pub sp: f64,
}

fn component(c: Costs, starting: f64, increase: f64, per: f64) -> f64 {
    (c.offset + c.a * starting + c.b * (increase / js::max(1.0, per)).trunc()).trunc()
}

const FUDGE: Costs = Costs { a: 60.0, b: 100.0, offset: 160.0 };

/// `effectCost`: one effect's gold and spell points at the caster's skill. An effect with no class costs nothing.
pub fn effect_cost(e: &SpellEffect, skill_of: &dyn Fn(usize) -> f64, online: bool) -> Cost {
    let Some(entry) = row_of(e) else {
        return Cost::default();
    };
    let skill = skill_of(entry.skill);
    let mut gold = 0.0;
    let mut active = false;
    if let Some(c) = entry.duration {
        active = true;
        gold += component(c, e.duration_base, e.duration_mod, e.duration_per_level);
    }
    if let Some(c) = entry.chance {
        active = true;
        gold += component(c, e.chance_base, e.chance_mod, e.chance_per_level);
    }
    if let Some(c) = entry.magnitude {
        active = true;
        let base = ((e.magnitude_base_low + e.magnitude_base_high) / 2.0).trunc();
        let plus = ((e.magnitude_level_base + e.magnitude_level_high) / 2.0).trunc();
        gold += component(c, base, plus, e.magnitude_per_level);
    }
    if !active {
        gold += component(FUDGE, 1.0, 1.0, 1.0);
    }
    Cost { gold, sp: skill_scaled_cost(gold, skill, 400.0, online) }
}

/// `TARGET_COST_MULT`: the range's multiplier on the sums, 1 for a range it does not name.
pub fn target_cost_mult(range_type: f64) -> f64 {
    match range_type {
        2.0 => 1.5,
        3.0 => 2.0,
        4.0 => 2.5,
        _ => 1.0,
    }
}

/// `calculateCastCost` without the port's player modifiers (the caster is no player, or `portMods` is off): the
/// per-effect sums, the range's multiplier, the floor, a granted record's fixed floor and the PvP bar's own price.
pub fn calculate_cast_cost(spell: &SpellRecord, skill_of: &dyn Fn(usize) -> f64, online: bool) -> Cost {
    let mut gold = 0.0;
    let mut sp = 0.0;
    for e in &spell.effects {
        if e.kind <= -1.0 {
            continue;
        }
        let c = effect_cost(e, skill_of, online);
        gold += c.gold;
        sp += c.sp;
    }
    let m = target_cost_mult(spell.range_type);
    gold = (gold * m).trunc();
    sp = (sp * m).trunc();
    if spell.minimum_casting_cost {
        sp = CAST_COST_FLOOR;
    }
    if sp < CAST_COST_FLOOR {
        sp = CAST_COST_FLOOR;
    }
    if let Some(k) = spell.pvp_kit_cost.filter(|k| *k > 0.0) {
        sp = k.trunc();
    }
    Cost { gold, sp }
}

/// The port's cost modifiers over a player's own cast (registerSpellCostMod, registerSpellFreeCast). Each modifier
/// answers the new spell points, or None where its JS would throw; a finite answer is rounded, never under 1. Then a
/// free cast that answers `Some(true)` prices it at nothing.
pub fn apply_player_cost_mods(
    mut sp: f64,
    mods: &[&dyn Fn(f64) -> Option<f64>],
    free: &[&dyn Fn() -> Option<bool>],
) -> f64 {
    for m in mods {
        if let Some(n) = m(sp).filter(|n| n.is_finite()) {
            sp = js::max(1.0, js::round(n));
        }
    }
    if free.iter().any(|f| f() == Some(true)) {
        sp = 0.0;
    }
    sp
}

// ── CalculateCastingCost: DFU's second, "reversed from classic" formula ──

const CLASSIC_INDEX_ROWS: [&[u8]; 51] = [
    &[0x00],
    &[0x01, 0x02, 0x03],
    &[0x04],
    &[0x05, 0x05, 0x06],
    &[0x07, 0x07, 0x07],
    &[0x08],
    &[0x09, 0x08, 0x09],
    &[0x0a; 8],
    &[0x0b; 5],
    &[0x0c; 8],
    &[0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x0d, 0x07, 0x0e],
    &[0x0f; 10],
    &[0x26],
    &[0x10, 0x11],
    &[0x12],
    &[0x13],
    &[0x14],
    &[0x28],
    &[0x15],
    &[0x16],
    &[0x17],
    &[0x17],
    &[0x16],
    &[0x18, 0x10],
    &[0x18, 0x10],
    &[0x14],
    &[0x02],
    &[0x02],
    &[0x19],
    &[0x1a; 7],
    &[0x02],
    &[0x02],
    &[0x1b],
    &[0x1a, 0x1c, 0x1c, 0x1d],
    &[0x1e],
    &[0x1f],
    &[0x27],
    &[0x20],
    &[0x20],
    &[0x21, 0x21, 0x22],
    &[0x23],
    &[0x24],
    &[0x07],
    &[0x25],
    &[0x29],
    &[0x2a],
    &[0x2a],
    &[0x2a],
    &[0x2a],
    &[0x2a],
    &[0x2a],
];

const CLASSIC_COEFFICIENTS: [[f64; 4]; 43] = [
    [7.0, 25.0, 7.0, 25.0],
    [7.0, 2.0, 10.0, 7.0],
    [5.0, 2.0, 10.0, 7.0],
    [10.0, 2.0, 10.0, 7.0],
    [15.0, 30.0, 0.0, 0.0],
    [2.0, 25.0, 0.0, 0.0],
    [5.0, 35.0, 0.0, 0.0],
    [5.0, 7.0, 0.0, 0.0],
    [20.0, 35.0, 0.0, 0.0],
    [30.0, 45.0, 0.0, 0.0],
    [4.0, 25.0, 2.0, 25.0],
    [25.0, 25.0, 2.0, 25.0],
    [7.0, 25.0, 10.0, 30.0],
    [10.0, 7.0, 0.0, 0.0],
    [2.0, 7.0, 0.0, 0.0],
    [5.0, 5.0, 15.0, 25.0],
    [10.0, 30.0, 0.0, 0.0],
    [15.0, 35.0, 0.0, 0.0],
    [15.0, 25.0, 0.0, 0.0],
    [2.0, 10.0, 0.0, 0.0],
    [5.0, 25.0, 7.0, 30.0],
    [25.0, 5.0, 2.0, 2.0],
    [5.0, 25.0, 5.0, 25.0],
    [7.0, 35.0, 7.0, 35.0],
    [5.0, 20.0, 0.0, 0.0],
    [5.0, 5.0, 0.0, 0.0],
    [15.0, 25.0, 15.0, 25.0],
    [10.0, 20.0, 20.0, 40.0],
    [10.0, 5.0, 20.0, 35.0],
    [7.0, 2.0, 15.0, 30.0],
    [5.0, 2.0, 10.0, 15.0],
    [7.0, 2.0, 20.0, 15.0],
    [35.0, 2.0, 10.0, 25.0],
    [5.0, 2.0, 20.0, 30.0],
    [5.0, 2.0, 15.0, 25.0],
    [5.0, 2.0, 10.0, 25.0],
    [7.0, 12.0, 5.0, 5.0],
    [35.0, 45.0, 0.0, 0.0],
    [15.0, 17.0, 10.0, 17.0],
    [20.0, 17.0, 25.0, 35.0],
    [5.0, 25.0, 0.0, 0.0],
    [15.0, 17.0, 10.0, 17.0],
    [15.0, 15.0, 5.0, 5.0],
];

const CLASSIC_MAGIC_SCHOOLS: [usize; 51] = [
    0, 2, 3, 1, 2, 2, 3, 2, 0, 1, 1, 2, 3, 5, 4, 5, 3, 3, 1, 3, 1, 4, 4, 5, 5, 0, 1, 0, 0, 5, 0, 4, 0, 4, 4, 0, 3, 3,
    0, 4, 4, 4, 5, 3, 3, 0, 0, 4, 4, 4, 4,
];
const CLASSIC_MAGIC_SKILLS: [usize; 6] = [ALTERATION, RESTORATION, DESTRUCTION, MYSTICISM, THAUMATURGY, ILLUSION];
const CLASSIC_SETTINGS_TYPES: [u8; 51] = [
    1, 2, 3, 4, 5, 4, 4, 2, 1, 6, 5, 6, 1, 3, 3, 3, 1, 4, 2, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 1, 3, 3, 1, 1, 1, 2, 2, 1,
    1, 1, 1, 1, 3, 4, 1, 2, 2, 2, 2, 2, 2,
];
const CLASSIC_RANGE_MODIFIERS: [f64; 5] = [2.0, 2.0, 3.0, 4.0, 5.0];

/// A whole-number index into a table, as the JS's `table[x]` finds one (a fraction, NaN or a negative finds none).
fn at<T: Copy>(table: &[T], x: f64) -> Option<T> {
    if x.is_finite() && x >= 0.0 && x.fract() == 0.0 {
        table.get(x as usize).copied()
    } else {
        None
    }
}

/// C# int division with the port's guard: a zero divisor reads as 1.
fn cdiv(a: f64, b: f64) -> f64 {
    let d = if b == 0.0 || b.is_nan() { 1.0 } else { b };
    (a / d).trunc()
}

fn classic_cost_from_settings(settings_type: u8, e: &SpellEffect, c: [f64; 4]) -> f64 {
    let mag_base = ((e.magnitude_base_low + e.magnitude_base_high) / 2.0).trunc();
    let mag_plus = ((e.magnitude_level_base + e.magnitude_level_high) / 2.0).trunc();
    match settings_type {
        1 => {
            c[0] * e.duration_base
                + cdiv(e.duration_mod, e.duration_per_level) * c[1]
                + c[2] * e.chance_base
                + cdiv(e.chance_mod, e.chance_per_level) * c[3]
        }
        2 => {
            c[0] * e.duration_base
                + cdiv(e.duration_mod, e.duration_per_level) * c[1]
                + mag_base * c[2]
                + cdiv(mag_plus, e.magnitude_per_level) * c[3]
        }
        3 => c[0] * e.duration_base + cdiv(e.duration_mod, e.duration_per_level) * c[1],
        4 => c[0] * e.chance_base + cdiv(e.chance_mod, e.chance_per_level) * c[1],
        5 => c[0] * mag_base + cdiv(mag_plus, e.magnitude_per_level) * c[1],
        6 => {
            c[0] * e.duration_base
                + cdiv(c[1] * e.duration_mod, e.duration_per_level)
                + mag_base * c[2]
                + cdiv(c[3], e.magnitude_per_level) * mag_plus
        }
        _ => 0.0,
    }
}

/// `classicCastingCost` (CalculateCastingCost): the first three effects priced off their settings bytes, at
/// `skill_of`'s live skill, or at 50 for an item enchantment (`skill_of` None). Then the range modifier and the floor.
pub fn classic_casting_cost(spell: &SpellRecord, skill_of: Option<&dyn Fn(usize) -> f64>, online: bool) -> f64 {
    let mut cost = 0.0;
    for e in spell.effects.iter().take(3) {
        if e.kind == -1.0 || e.kind.is_nan() {
            continue;
        }
        let sub = if e.sub_type == -1.0 || e.sub_type.is_nan() { 0.0 } else { e.sub_type };
        let indices = at(&CLASSIC_INDEX_ROWS, e.kind);
        // a row is 12 wide, zero-filled past its own entries; past 12 the JS reads undefined
        let coef_index = indices.and_then(|r| {
            if sub.is_finite() && sub >= 0.0 && sub.fract() == 0.0 && sub < 12.0 {
                Some(r.get(sub as usize).copied().unwrap_or(0))
            } else {
                None
            }
        });
        let coef = CLASSIC_COEFFICIENTS[usize::from(coef_index.unwrap_or(0))];
        let skill = match skill_of {
            Some(f) => f(CLASSIC_MAGIC_SKILLS[at(&CLASSIC_MAGIC_SCHOOLS, e.kind).unwrap_or(0)]),
            None => 50.0,
        };
        let st = at(&CLASSIC_SETTINGS_TYPES, e.kind).unwrap_or(0);
        cost += skill_scaled_cost(classic_cost_from_settings(st, e, coef), skill, 100.0, online);
    }
    let range = at(&CLASSIC_RANGE_MODIFIERS, spell.range_type).unwrap_or(2.0);
    let c = js::to_int32(cost * range) >> 1;
    let c = f64::from(c);
    if c < 5.0 {
        5.0
    } else {
        c
    }
}
