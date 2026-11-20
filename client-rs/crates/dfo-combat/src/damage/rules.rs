//! The small combat laws beside the cores: the enemy groups (`src/combat/enemyGroups.js`), friendly fire
//! (`friendlyFire.js`), a body's health share (`healthShare.js`), the claws' metal cap (`clawMetal.js`) and the tail of
//! `formulas.js` (pacification, knockback, pickpocketing, the melee hit gate).

use dfo_sheet::skills::id as sk;

use super::idx;

/// `ENEMY_GROUPS` (DFCareer.EnemyGroups).
pub const ENEMY_GROUP_NONE: f64 = -1.0;
pub const ENEMY_GROUP_UNDEAD: f64 = 0.0;
pub const ENEMY_GROUP_DAEDRA: f64 = 1.0;
pub const ENEMY_GROUP_HUMANOID: f64 = 2.0;
pub const ENEMY_GROUP_ANIMALS: f64 = 3.0;

/// `ENEMY_GROUP_BY_CAREER`: (career index, group).
const ENEMY_GROUP_BY_CAREER: [(u32, f64); 39] = [
    (0, 3.0),
    (3, 3.0),
    (4, 3.0),
    (5, 3.0),
    (6, 3.0),
    (11, 3.0),
    (20, 3.0),
    (34, 3.0),
    (39, 3.0),
    (40, 3.0),
    (1, 2.0),
    (2, 2.0),
    (7, 2.0),
    (8, 2.0),
    (9, 2.0),
    (10, 2.0),
    (12, 2.0),
    (13, 2.0),
    (14, 2.0),
    (16, 2.0),
    (21, 2.0),
    (22, 2.0),
    (24, 2.0),
    (41, 2.0),
    (42, 2.0),
    (15, 0.0),
    (17, 0.0),
    (18, 0.0),
    (19, 0.0),
    (23, 0.0),
    (28, 0.0),
    (30, 0.0),
    (32, 0.0),
    (33, 0.0),
    (25, 1.0),
    (26, 1.0),
    (27, 1.0),
    (29, 1.0),
    (31, 1.0),
];

/// `enemyEntityGroup` (FormulaHelper.GetEnemyEntityEnemyGroup) by career index; a mod's group door is not ported.
pub fn enemy_entity_group(career_index: f64) -> f64 {
    ENEMY_GROUP_BY_CAREER.iter().find(|(c, _)| *c as f64 == career_index).map_or(ENEMY_GROUP_NONE, |(_, g)| *g)
}

/// JS `Math.round`: half toward positive infinity, keeping `-0`.
pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    let f = x.floor();
    let r = if x - f >= 0.5 { f + 1.0 } else { f };
    if r == 0.0 && (x < 0.0 || (x == 0.0 && x.is_sign_negative())) {
        -0.0
    } else {
        r
    }
}

/// What friendly fire reads of a pool's foe (`friendlyFire.js`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ally {
    /// `deckBoat != null`.
    pub on_deck: bool,
    pub shipmate: bool,
    pub refugee: bool,
    pub defender: bool,
    pub dead: bool,
    /// `entity.team === 'PlayerAlly'`.
    pub player_ally: bool,
    /// `entity.bout`: its id (as a string) and side, for an arena bout's fighter.
    pub bout: Option<(String, f64)>,
}

/// `isShipmate`: an ally of the player's, alive, on a ship's deck (or named a room's crew).
pub fn is_shipmate(t: &Ally) -> bool {
    (t.on_deck || t.shipmate) && !t.dead && t.player_ally
}
/// `isRefugee`: a raid's refugee, alive, the player's ally.
pub fn is_refugee(t: &Ally) -> bool {
    t.refugee && !t.dead && t.player_ally
}
/// `sparedBySwing`.
pub fn spared_by_swing(t: &Ally) -> bool {
    is_shipmate(t) || is_refugee(t)
}
/// `sparedByPlayer`: a town's defender too.
pub fn spared_by_player(t: &Ally) -> bool {
    t.defender || spared_by_swing(t)
}
/// `boutTeammates`: two fighters of one bout on one side (`same` = the two are one body).
pub fn bout_teammates(a: &Ally, b: &Ally, same: bool) -> bool {
    match (&a.bout, &b.bout) {
        (Some((x, xs)), Some((y, ys))) => !same && x == y && super::to_i32(*xs) == super::to_i32(*ys),
        _ => false,
    }
}

/// What `healthShare` reads of a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShareOf {
    /// An entity's own `health` of `maxHealth` (`None` where either is no finite number).
    Own { health: Option<f64>, max_health: Option<f64> },
    /// A body the relay runs: its reader's answer (`None`: no reader, a throw, or no number).
    Relay(Option<f64>),
}

/// `healthShare`: 0..1, whole where an entity says none, `None` where the relay's word says nothing.
pub fn health_share(e: ShareOf) -> Option<f64> {
    match e {
        ShareOf::Own { health, max_health } => match (health, max_health) {
            (Some(h), Some(m)) if h.is_finite() && m > 0.0 => Some(h / m),
            _ => Some(1.0),
        },
        ShareOf::Relay(s) => s.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)),
    }
}

/// `wordShare`: `hp / max`, `None` where either is no finite number or `max` is not above 0.
pub fn word_share(hp: f64, max: f64) -> Option<f64> {
    (hp.is_finite() && max.is_finite() && max > 0.0).then(|| hp / max)
}

/// `CLAW_METAL_MAX`: Daedric's material modifier.
pub const CLAW_METAL_MAX: f64 = 6.0;
/// `clawMetalDamage` over its resolved inputs: the plate metal's material modifier (`None` for no plate gauntlet,
/// out of beast form, or a broken piece), never below 0.
pub fn claw_metal_damage(in_beast_form: bool, plate_metal_modifier: Option<f64>) -> f64 {
    if !in_beast_form {
        return 0.0;
    }
    plate_metal_modifier.map_or(0.0, |m| m.max(0.0))
}

/// The class careers that speak Streetwise.
const CLASS_STREETWISE: [f64; 6] = [7.0, 8.0, 9.0, 10.0, 11.0, 5.0];
/// `MONSTER_LANGUAGE`: (career, skill).
const MONSTER_LANGUAGE: [(u32, usize); 24] = [
    (7, sk::ORCISH),
    (12, sk::ORCISH),
    (21, sk::ORCISH),
    (24, sk::ORCISH),
    (13, sk::HARPY),
    (16, sk::GIANTISH),
    (22, sk::GIANTISH),
    (34, sk::DRAGONISH),
    (40, sk::DRAGONISH),
    (10, sk::NYMPH),
    (42, sk::NYMPH),
    (25, sk::DAEDRIC),
    (26, sk::DAEDRIC),
    (27, sk::DAEDRIC),
    (29, sk::DAEDRIC),
    (31, sk::DAEDRIC),
    (2, sk::SPRIGGAN),
    (8, sk::CENTAURIAN),
    (1, sk::IMPISH),
    (41, sk::IMPISH),
    (28, sk::ETIQUETTE),
    (30, sk::ETIQUETTE),
    (32, sk::ETIQUETTE),
    (33, sk::ETIQUETTE),
];

/// `enemyLanguageSkill`: the skill a foe is spoken to with, -1 for none (a mod's language door is not ported).
pub fn enemy_language_skill(is_class: bool, career_index: f64) -> f64 {
    if is_class {
        return if CLASS_STREETWISE.contains(&career_index) { sk::STREETWISE as f64 } else { sk::ETIQUETTE as f64 };
    }
    MONSTER_LANGUAGE.iter().find(|(c, _)| *c as f64 == career_index).map_or(-1.0, |(_, s)| *s as f64)
}

/// `calculateEnemyPacification`: `skill_value` is the player's live value of `language_skill`.
pub fn calculate_enemy_pacification(
    language_skill: f64,
    skill_value: f64,
    personality: f64,
    sheathed: bool,
    roll01: f64,
    comprehend_bonus: f64,
) -> bool {
    let mut chance = 0.0;
    if language_skill == sk::ETIQUETTE as f64 || language_skill == sk::STREETWISE as f64 {
        chance += (skill_value / 10.0).trunc();
        chance += (personality / 5.0).trunc();
    } else {
        chance += skill_value;
        chance += (personality / 10.0).trunc();
    }
    chance += if sheathed { 10.0 } else { -25.0 };
    chance += comprehend_bonus;
    (roll01 * 200.0).floor() < chance
}

/// `MELEE_HIT_YAW_DEG`.
pub const MELEE_HIT_YAW_DEG: f64 = 35.156;
/// `MELEE_DISTANCE` (characters/enemy/enemyMotor.js).
pub const MELEE_DISTANCE: f64 = 2.25;
/// `meleeHitConnects`: EnemyAttack.MeleeDamage's gate.
pub fn melee_hit_connects(dist: f64, in_sight: bool, within_hit_yaw: bool) -> bool {
    in_sight && (dist <= 0.25 || (dist <= MELEE_DISTANCE && within_hit_yaw))
}

/// `CLASSIC_TO_UNITY_RATIO` (player/motor.js).
pub const CLASSIC_TO_UNITY_RATIO: f64 = 39.5;
/// `KB_UNIT`.
pub const KB_UNIT: f64 = CLASSIC_TO_UNITY_RATIO / 10.0;

/// `enemyWeightClassicUnits`: `items_kg` is the foe's own items' weight (`totalWeight`).
pub fn enemy_weight_classic_units(is_class: bool, female: bool, mobile_weight: f64, items_kg: f64) -> f64 {
    let items = (items_kg * 4.0).trunc();
    let base = if !is_class {
        mobile_weight
    } else if female {
        240.0
    } else {
        350.0
    };
    items + base
}

/// `calculateShopliftingChance`: the chance of being detected, 5..95.
pub fn calculate_shoplifting_chance(pickpocket_skill: f64, shop_quality: f64, weight_and_num_items: f64) -> f64 {
    super::clamp_js((100.0 - pickpocket_skill) + shop_quality + weight_and_num_items, 5.0, 95.0)
}

/// `calculatePickpocketingChance`: 5..95; `target_level` none for a townsperson.
pub fn calculate_pickpocketing_chance(pickpocket_skill: f64, player_level: f64, target_level: Option<f64>) -> f64 {
    let mut chance = pickpocket_skill;
    if let Some(t) = target_level {
        chance += 5.0 * (player_level - t);
    }
    super::clamp_js(chance, 5.0, 95.0)
}

/// `weaponKnockbackApplies`: `(speed <= 5/ratio && isClass) || weight > 0`.
pub fn weapon_knockback_applies(knockback_speed: f64, is_class: bool, mobile_weight: f64) -> bool {
    (knockback_speed <= 5.0 / KB_UNIT && is_class) || mobile_weight > 0.0
}

/// `enemyKnockbackApplies`: `speed <= 5/ratio && (attackerIsClass || weight > 0)`.
pub fn enemy_knockback_applies(knockback_speed: f64, attacker_is_class: bool, target_mobile_weight: f64) -> bool {
    knockback_speed <= 5.0 / KB_UNIT && (attacker_is_class || target_mobile_weight > 0.0)
}

/// `weaponKnockbackSpeed`: floored at 15 classic units.
pub fn weapon_knockback_speed(damage: f64, weight_classic: f64) -> f64 {
    let ten = damage * 10.0;
    let two = damage * 2.0;
    let kb = ((ten - weight_classic) * 256.0) / (weight_classic + ten) * two;
    let mut ks = (ten / weight_classic) * (two - kb / 256.0);
    ks /= KB_UNIT;
    let floor = 15.0 / KB_UNIT;
    if ks < floor {
        floor
    } else {
        ks
    }
}

/// The skill at index `i` of a fighter, used by callers that read a language skill by number.
pub fn skill_at(skills: &[f64], i: f64) -> f64 {
    idx(i).and_then(|i| skills.get(i)).copied().unwrap_or(0.0)
}
