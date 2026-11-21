//! The stats card's own rules (`src/combat/combatStats.js`): the reference foes, the critical roll as each combat
//! core plays it, the exact expectation of a swing's hit roll over the struck-part table, and the card's signs.
//!
//! `computeCombatStats` itself composes the combat formulas (src/combat/formulas.js, src/combat/pcaao.js, the blow modifiers), which
//! `dfo_combat::damage` holds; it belongs beside them, so this module ports only what src/combat/combatStats.js adds.

use crate::shared::jsmath;

/// `STRUCK_BODY_PARTS` (src/combat/formulas.js): the classic core's part table.
pub const STRUCK_BODY_PARTS: [usize; 20] = [0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 6];
/// `PCAAO_BODY_PARTS` (src/combat/pcaao.js): the overhaul's.
pub const PCAAO_BODY_PARTS: [usize; 20] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 5, 6, 6];

/// A reference foe: its id and armour (`None` = a class foe in mail).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefFoe {
    pub id: &'static str,
    pub label: &'static str,
    pub armor_value: Option<f64>,
}

/// `REFERENCE_FOES` (the tips are the card's).
pub const REFERENCE_FOES: [RefFoe; 4] = [
    RefFoe { id: "soft", label: "Soft monster", armor_value: Some(6.0) },
    RefFoe { id: "tough", label: "Tough monster", armor_value: Some(0.0) },
    RefFoe { id: "armoured", label: "Armored monster", armor_value: Some(-10.0) },
    RefFoe { id: "human", label: "Human foe", armor_value: None },
];

/// `SWING_LIST`: the swings the card shows (a bow shows one release, StrikeDown).
pub const SWING_LIST: [(&str, &str); 5] = [
    ("StrikeLeft", "Sideways"),
    ("StrikeUp", "Thrust up"),
    ("StrikeDownRight", "Down-right"),
    ("StrikeDownLeft", "Down-left"),
    ("StrikeDown", "Overhead"),
];

/// `skillsLevel(level)` (src/characters/enemy/enemyEntity.js): a foe's flat skill, 5 x level + 30, at most 100.
pub fn skills_level(level: f64) -> f64 {
    let s = level * 5.0 + 30.0;
    if s > 100.0 {
        100.0
    } else {
        s
    }
}

/// `referenceFoe`'s armour on every part: a monster's ArmorValue x 5, a class foe's 60.
pub fn reference_foe_armor(def: &RefFoe) -> f64 {
    match def.armor_value {
        Some(a) => a * 5.0,
        None => 60.0,
    }
}

/// `criticalModel`'s answer: the critical roll's chance, what a success adds to the hit chance, the damage factor,
/// and whether it raises damage (the overhaul's `criticalStrikesIncreaseDamage`) rather than the hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crit {
    pub chance: f64,
    pub hit_bonus: f64,
    pub damage_mult: f64,
    pub raises_damage: bool,
}

/// `criticalModel(entity, core)` from the entity's Critical Strike skill and live Luck.
pub fn critical_model(crit: f64, luck: f64, overhaul: bool, crit_increases_damage: bool) -> Crit {
    let pct = |n: f64| jsmath::max(0.0, jsmath::min(100.0, n)) / 100.0;
    if !overhaul {
        return Crit { chance: pct(crit), hit_bonus: (crit / 10.0).trunc(), damage_mult: 1.0, raises_damage: false };
    }
    if !crit_increases_damage {
        let c = (crit / 3.0).trunc();
        return Crit { chance: pct(c), hit_bonus: c, damage_mult: 1.0, raises_damage: false };
    }
    let luck_term = jsmath::floor(jsmath::fround((luck - 50.0) / 25.0));
    Crit {
        chance: pct((crit / (4.0 - luck_term)).trunc()),
        hit_bonus: (crit / 4.0).trunc(),
        damage_mult: jsmath::fround(jsmath::fround((crit / 5.0).trunc() * jsmath::fround(0.05)) + 1.0),
        raises_damage: true,
    }
}

/// `weightsOf(table)`: each part's share of the table.
pub fn weights_of(table: &[usize]) -> [f64; 7] {
    let mut w = [0.0; 7];
    for &p in table {
        if p < 7 {
            w[p] += 1.0;
        }
    }
    w.map(|n| n / table.len() as f64)
}

/// `hitModel`'s expectation: the swing's hit chance with and without the critical roll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitOdds {
    pub hit: f64,
    pub hit_plain: f64,
    pub hit_crit: f64,
    /// The part-weighted armour term the card prints.
    pub armour: f64,
}

/// `hitModel`'s sum: `base` and `other` are the core's to-hit terms, `armour[p]` the foe's term for part p (the
/// overhaul's `pcaaoArmorToHit`, the classic core's armour value). Each part's roll is clamped to 3..97.
pub fn hit_odds(base: f64, other: f64, armour: &[f64; 7], overhaul: bool, crit: &Crit) -> HitOdds {
    let clamp = |x: f64| jsmath::max(3.0, jsmath::min(97.0, x));
    let weights = weights_of(if overhaul { &PCAAO_BODY_PARTS } else { &STRUCK_BODY_PARTS });
    let (mut plain, mut crit1, mut avg) = (0.0, 0.0, 0.0);
    for (p, w) in weights.iter().enumerate() {
        let a = armour[p];
        avg += w * a;
        plain += (w * clamp(base + a + other)) / 100.0;
        crit1 += (w * clamp(base + a + other + crit.hit_bonus)) / 100.0;
    }
    HitOdds { hit: (1.0 - crit.chance) * plain + crit.chance * crit1, hit_plain: plain, hit_crit: crit1, armour: avg }
}

/// `perFoe`'s `perSwing`: the expected damage of one swing, from the hit odds and the plain and critical means.
pub fn per_swing(odds: &HitOdds, crit_chance: f64, avg: f64, crit_avg: f64) -> f64 {
    (1.0 - crit_chance) * odds.hit_plain * avg + crit_chance * odds.hit_crit * crit_avg
}

/// `signed(n)`: `+n`, `−n` (a true minus) or `±0`, n as JS prints it.
pub fn signed(n: f64) -> String {
    let s = |v: f64| crate::nav::bake::js_num_str(v);
    if n > 0.0 {
        format!("+{}", s(n))
    } else if n < 0.0 {
        format!("\u{2212}{}", s(n.abs()))
    } else {
        "\u{00b1}0".into()
    }
}

/// The card's hit lines for agility, speed and luck (strength, endurance and willpower read src/combat/formulas.js).
pub fn attribute_hit_effects(agility: f64, speed: f64, luck: f64, overhaul: bool) -> [String; 3] {
    let ag = if overhaul { ((agility - 50.0) / 4.0).trunc() } else { ((agility - 50.0) / 10.0).trunc() };
    [
        format!("Hit {}", signed(ag)),
        if overhaul { format!("Hit {}", signed(((speed - 50.0) / 8.0).trunc())) } else { String::new() },
        format!("Hit {}", signed(((luck - 50.0) / 10.0).trunc())),
    ]
}

/// `backstab.chance`: Backstabbing over 1 lands its skill in a hundred, at most every time.
pub fn backstab_chance(skill: f64) -> f64 {
    if skill > 1.0 {
        jsmath::min(100.0, skill) / 100.0
    } else {
        0.0
    }
}
