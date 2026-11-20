//! Roleplay & Realism's rules (`src/systems/roleplayRealism/rrRealism.js`): the bow's draw, climbing, the material's
//! to-hit, condition damage, loans, ships, encumbrance, dousing, the cure potions, the class appearances, the guilds'
//! death squads, beds, riding's limits, the charge and the trample, refined training. `rrMeleeWeaponAnimTime` is
//! dfo-combat's (swing.rs); the terrain ring and the mount's look are dfo-motor's (ride.rs).
//!
//! CLIENT-DECIDES: the training price (`rrTrainingCost`, src/systems/roleplayRealism/rrRealism.js:562), the bank loan ceiling (`rrMaxBankLoan`,
//! :192), the bow's hit and damage adjustments (:49, :62) and the encumbrance effect (:218) are worked here on the page.

use super::ModSwitches;
use serde_json::{json, Value};

/// `RR_VENDOR`.
pub const RR_VENDOR: &str = "roleplay-realism";
/// `ENC_EFFECT_SCALE_FACTOR`.
pub const ENC_EFFECT_SCALE_FACTOR: f32 = 2.0;
/// `LOAN_VALUES`.
pub const LOAN_VALUES: [f64; 9] = [2000.0, 4000.0, 6000.0, 8000.0, 10000.0, 20000.0, 30000.0, 40000.0, 50000.0];
/// `BED_MODELS`.
// shortcut: private copy of src/systems/roleplayRealism/rrRealism.js:BED_MODELS (dfo-tail holds it), dedupe at merge.
pub const BED_MODELS: [f64; 3] = [41000.0, 41001.0, 41002.0];
// shortcut: private copy of src/characters/weapons.js:WEAPONS.Short_Bow/Long_Bow, dedupe at merge.
const SHORT_BOW: f64 = 129.0;
const LONG_BOW: f64 = 130.0;

fn is_bow(template_index: Option<f64>) -> bool {
    template_index == Some(SHORT_BOW) || template_index == Some(LONG_BOW)
}

/// `rrAdjustWeaponHitChanceMod(hitChanceMod, weaponAnimTime, weapon)`: a drawn bow's hit chance by its hold, the C#'s
/// shadowed `> 8000` arm kept.
pub fn rr_adjust_weapon_hit_chance_mod(hit_chance_mod: f64, anim_ms: f64, weapon_template: Option<f64>) -> f64 {
    if !(anim_ms > 0.0 && is_bow(weapon_template)) {
        return hit_chance_mod;
    }
    if anim_ms < 200.0 {
        hit_chance_mod - 40.0
    } else if anim_ms < 500.0 {
        hit_chance_mod - 10.0
    } else if anim_ms < 1000.0 {
        hit_chance_mod
    } else if anim_ms < 2000.0 {
        hit_chance_mod + 10.0
    } else if anim_ms > 5000.0 {
        hit_chance_mod - 10.0
    } else {
        hit_chance_mod
    }
}

/// `rrAdjustWeaponAttackDamage(damage, weaponAnimTime, weapon)`: a short draw scales down by `t / 800`, a long hold by
/// 0.85 / 0.75 / 0.5 / 0.25; truncated.
pub fn rr_adjust_weapon_attack_damage(damage: f64, anim_ms: f64, weapon_template: Option<f64>) -> f64 {
    if !(anim_ms > 0.0 && is_bow(weapon_template)) {
        return damage;
    }
    let mut d = damage;
    if anim_ms < 800.0 {
        d *= anim_ms / 800.0;
    } else if anim_ms < 5000.0 {
        d = damage;
    } else if anim_ms < 6000.0 {
        d *= 0.85;
    } else if anim_ms < 8000.0 {
        d *= 0.75;
    } else if anim_ms < 9000.0 {
        d *= 0.5;
    } else if anim_ms >= 9000.0 {
        d *= 0.25;
    }
    d.trunc()
}

/// `NO_CLIMB_HOLDING_WEAPON`.
pub const NO_CLIMB_HOLDING_WEAPON: &str = "You can't climb whilst holding your weapon.";

/// `rrParkourRefusal({ weaponDrawn, weaponMelee })`: the mod's line for a drawn weapon that is not bare hands.
pub fn rr_parkour_refusal(weapon_drawn: bool, weapon_melee: bool) -> Option<&'static str> {
    (weapon_drawn && !weapon_melee).then_some(NO_CLIMB_HOLDING_WEAPON)
}

/// The climber (`rrClimbingChance`'s options).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climber {
    /// The JS record's `climbing`.
    pub climbing: f64,
    /// The JS record's `luck`.
    pub luck: f64,
    /// The JS record's `khajiit`.
    pub khajiit: bool,
    /// The JS record's `enhanced`.
    pub enhanced: bool,
    /// The JS record's `weaponDrawn`.
    pub weapon_drawn: bool,
    /// The JS record's `weaponMelee`.
    pub weapon_melee: bool,
}

impl Default for Climber {
    fn default() -> Self {
        Climber { climbing: 0.0, luck: 0.0, khajiit: false, enhanced: false, weapon_drawn: false, weapon_melee: true }
    }
}

/// `rrClimbingChance(base, opts)`: 0 with a weapon drawn (and the line said: the second value), else DFU's formula.
pub fn rr_climbing_chance(base: f64, c: &Climber) -> (f64, Option<&'static str>) {
    if c.weapon_drawn && !c.weapon_melee {
        return (0.0, Some(NO_CLIMB_HOLDING_WEAPON));
    }
    let mut skill = c.climbing + if c.khajiit { 30.0 } else { 0.0 };
    if c.enhanced {
        skill *= 2.0;
    }
    skill = 95f64.min(5f64.max(skill));
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * 1f64.min(0f64.max(t));
    let luck_factor = lerp(0.0, 10.0, c.luck * 0.01);
    ((lerp(base, 100.0, skill * 0.01) + luck_factor).trunc(), None)
}

/// `rrWeaponToHit(weapon)`: the material's modifier x3.
pub fn rr_weapon_to_hit(material: Option<f64>) -> f64 {
    dfo_items::weapons::weapon_material_modifier(material.unwrap_or(0.0)) as f64 * 3.0
}

/// `rrConditionDamageThroughPhysicalHit(item, damage, lower)`: armor takes `damage * 5` (the amount to lower, and
/// true); anything else `None` (DFU's own arm runs).
pub fn rr_condition_damage_through_physical_hit(item_group: Option<&str>, damage: f64) -> Option<f64> {
    (item_group == Some("Armor")).then_some(damage * 5.0)
}

/// `rrDamageModifierClassic(strength)`.
pub fn rr_damage_modifier_classic(strength: f64) -> f64 {
    ((strength - 50.0) / 10.0).floor()
}

/// `rrLoanMaxPerLevel()`: `LOAN_VALUES[loanAmountPerLevel ?? 4] ?? LOAN_VALUES[4]` (an index by its JS key).
pub fn rr_loan_max_per_level(rr: &ModSwitches) -> f64 {
    let key = match rr.setting("loanAmountPerLevel") {
        None | Some(Value::Null) => "4".to_string(),
        Some(v) => crate::js::to_js_string(Some(v)),
    };
    let index = key.parse::<usize>().ok().filter(|i| i.to_string() == key);
    index.and_then(|i| LOAN_VALUES.get(i)).copied().unwrap_or(LOAN_VALUES[4])
}

/// `rrMaxBankLoan(level)`: `Level * loanMaxPerLevel` while the mod is on, else `None`.
pub fn rr_max_bank_loan(rr: &ModSwitches, level: f64) -> Option<f64> {
    rr.enabled().then(|| f64::from(crate::js::to_int32(level)) * rr_loan_max_per_level(rr))
}

/// `rrShipAvailable({ onShip, locationLoaded, portTown, ownsShip })`: `None` hands the question back.
pub fn rr_ship_available(
    rr: &ModSwitches,
    on_ship: bool,
    location_loaded: bool,
    port_town: Option<bool>,
    owns_ship: bool,
) -> Option<bool> {
    if !rr.module("shipPorts") {
        return None;
    }
    if on_ship {
        return Some(true);
    }
    if location_loaded {
        return port_town.map(|p| p && owns_ship);
    }
    Some(false)
}

/// `rrEncumbranceEffect`'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EncumbranceEffect {
    /// The JS record's `encPc`.
    pub enc_pc: f64,
    /// The JS record's `encOver`.
    pub enc_over: f64,
    /// The JS record's `speedEffect`.
    pub speed_effect: f64,
    /// The JS record's `fatigueEffect`.
    pub fatigue_effect: f64,
}

/// `rrEncumbranceEffect({ carriedWeight, maxEncumbrance, liveSpeed, permanentSpeed, currentFatigue })`: past three
/// quarters of the most carried, the speed and fatigue taken (float32 as the C#'s); `None` under it.
pub fn rr_encumbrance_effect(
    carried: f64,
    max_enc: f64,
    live_speed: f64,
    permanent_speed: f64,
    fatigue: f64,
) -> Option<EncumbranceEffect> {
    let fr = |x: f64| f64::from(x as f32);
    let enc_pc = fr((if max_enc > 0.0 { fr(carried / max_enc) } else { 0.0 }).min(1.2));
    let enc_over = fr(fr(0f64.max(fr(enc_pc - 0.75))) * f64::from(ENC_EFFECT_SCALE_FACTOR));
    if !(enc_over > 0.0) {
        return None;
    }
    let speed_effect = (live_speed - 2.0).min(fr(permanent_speed * enc_over).trunc());
    let fatigue_effect = (fatigue - 100.0).min(fr(enc_over * 100.0).trunc());
    Some(EncumbranceEffect { enc_pc, enc_over, speed_effect, fatigue_effect })
}

/// `rrBandageHeal(medical, maxHealth)`: this mod's `medical / 2` (never registered beside RRI; kept for the record).
pub fn rr_bandage_heal(medical: f64, max_health: f64) -> f64 {
    (medical / 2.0).trunc().min(max_health * 0.4).trunc()
}

/// `rrDouseOnDungeonExit(entity, { isDay })`: leaving a dungeon by day with a light lit douses it - true where it does.
pub fn rr_douse_on_dungeon_exit(rr: &ModSwitches, has_light: bool, is_day: bool) -> bool {
    rr.module("autoExtinguishLight") && has_light && is_day
}

/// `RR_POTION_RECIPES`: the Cure Disease effect's two recipes, as the JS's rows.
pub fn rr_potion_recipes() -> Value {
    json!([
        { "name": "cureDisease", "price": 100, "ingredients": [31, 56, 62], "effect": "3,0", "displayName": "Cure Disease",
          "textureRecord": 35, "settings": { "chanceMod": 10 } },
        { "name": "purification", "price": 500, "ingredients": [3, 31, 39, 49, 56, 60, 62, 63], "effect": "3,0",
          "displayName": "Purification", "textureRecord": 35,
          "settings": { "chanceMod": 10, "magnitudeBaseLow": 5, "magnitudeBaseHigh": 5, "magnitudeLevelBase": 19, "magnitudeLevelHigh": 19 },
          "secondary": ["10,8", "3,1"] },
    ])
}

/// `RR_ENEMY_APPEARANCE`: the eight class rows' new pictures and frames, by mobile id (JSON fields of the basics row).
pub fn rr_enemy_appearance() -> Vec<(i64, Value)> {
    let archer = json!({ "maleTexture": 480, "femaleTexture": 479, "primaryAttackAnimFrames": [0, 1, -1, 2, 3, 4, -1, 5, 0],
        "chanceForAttack2": 33, "primaryAttackAnimFrames2": [4, 4, -1, 5, 0, 0], "chanceForAttack3": 33,
        "primaryAttackAnimFrames3": [4, -1, 5, 0, 0, 1, -1, 2, 3, 4, -1, 5, 0] });
    let bard = json!({ "maleTexture": 482, "femaleTexture": 481, "primaryAttackAnimFrames": [0, 1, -1, 2, 3, 4, -1, 5],
        "chanceForAttack2": 50, "primaryAttackAnimFrames2": [3, 4, -1, 5, 0], "chanceForAttack3": 0 });
    let warrior = json!({ "maleTexture": 478, "femaleTexture": 477, "primaryAttackAnimFrames": [0, 1, 2, -1, 3, 4, 5],
        "chanceForAttack2": 50, "primaryAttackAnimFrames2": [4, 5, -1, 3, 2, 1, 0], "chanceForAttack3": 0 });
    vec![
        (
            131,
            json!({ "maleTexture": 476, "femaleTexture": 475, "hasRangedAttack1": false, "castsMagic": true,
            "primaryAttackAnimFrames": [0, 1, -1, 2, 3, 4, 5], "chanceForAttack2": 33, "primaryAttackAnimFrames2": [5, 4, 3, -1, 2, 1, 0],
            "chanceForAttack3": 33, "primaryAttackAnimFrames3": [0, 1, -1, 2, 2, 1, 0], "hasSpellAnimation": true,
            "spellAnimFrames": [0, 1, 2, 3, 3] }),
        ),
        (134, bard.clone()),
        (
            136,
            json!({ "maleTexture": 488, "femaleTexture": 487, "primaryAttackAnimFrames": [0, 0, 1, -1, 2, 2, 1, 0],
            "primaryAttackAnimFrames2": [0, 1, -1, 2, 3, 4, 5], "primaryAttackAnimFrames3": [5, 5, 3, -1, 2, 1, 0] }),
        ),
        (141, archer.clone()),
        (142, archer),
        (143, bard),
        (144, warrior.clone()),
        (145, warrior),
    ]
}

/// `applyEnemyAppearance(basics)`'s write on one row: the mod's fields over it (`None` for an id the mod leaves).
pub fn rr_appearance_row(id: f64, row: &serde_json::Map<String, Value>) -> Option<serde_json::Map<String, Value>> {
    let (_, a) = rr_enemy_appearance().into_iter().find(|(k, _)| *k as f64 == id)?;
    let mut out = row.clone();
    for (k, v) in a.as_object()? {
        out.insert(k.clone(), v.clone());
    }
    Some(out)
}

/// One death squad's spawner (`RR_UNDERWORLD[guild].squad(level)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squad {
    /// The JS record's `mobileType`.
    pub mobile_type: i64,
    /// The JS record's `count`.
    pub count: f64,
    /// The JS record's `minDistance`.
    pub min_distance: f64,
    /// The JS record's `maxDistance`.
    pub max_distance: f64,
}

/// A guild's expulsion rule (`RR_UNDERWORLD[guild]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Underworld {
    /// The JS record's `joinReputationFloor`.
    pub join_reputation_floor: f64,
    /// The JS record's `expulsion`.
    pub expulsion: &'static [&'static str],
    thieves: bool,
}

impl Underworld {
    /// `squad(level)`: the two spawners the guild's Leave sends.
    pub fn squad(&self, level: f64) -> [Squad; 2] {
        if self.thieves {
            let c = 4.0 + (level / 1.5).trunc();
            [
                Squad { mobile_type: 136, count: c, min_distance: 1.0, max_distance: 8.0 },
                Squad { mobile_type: 138, count: c, min_distance: 1.0, max_distance: 4.0 },
            ]
        } else {
            let c = 4.0 + (level / 2.0).trunc();
            [
                Squad { mobile_type: 139, count: c, min_distance: 1.0, max_distance: 5.0 },
                Squad { mobile_type: 133, count: c, min_distance: 4.0, max_distance: 16.0 },
            ]
        }
    }
}

/// `RR_UNDERWORLD.ThievesGuild`.
pub const THIEVES_GUILD: Underworld = Underworld {
    join_reputation_floor: 2.0,
    expulsion: &[
        "%pcn, you've disappointed us yet again with your bleedin'",
        "shoddy work and our patience has run as dry as a desert.",
        "An' without bringing in nearly enough dough or gaining",
        "powerful connections, is not sufficient to save your skin.",
        "",
        "You're bloody done as a thief, get 'em lads!",
    ],
    thieves: true,
};
/// `RR_UNDERWORLD.DarkBrotherhood`.
pub const DARK_BROTHERHOOD: Underworld = Underworld {
    join_reputation_floor: 2.0,
    expulsion: &[
        "%pcn, you have disappointed us yet again, and you've not",
        "made powerful enough connections to save your reputation.",
        "",
        "Our patience is limited and it's worn thin. Now your",
        "membership, and by extension your life, is forfeit!",
    ],
    thieves: false,
};

/// `rrUnderworldRule(guildName)`: the guild's rule while underworldExpulsion is on.
pub fn rr_underworld_rule(rr: &ModSwitches, guild: &str) -> Option<Underworld> {
    if !rr.module("underworldExpulsion") {
        return None;
    }
    match guild {
        "ThievesGuild" => Some(THIEVES_GUILD),
        "DarkBrotherhood" => Some(DARK_BROTHERHOOD),
        _ => None,
    }
}

/// `isBedModel(modelIdNum)`.
pub fn is_bed_model(model: f64) -> bool {
    BED_MODELS.contains(&model)
}

/// `bedSleepingOn()`.
pub fn bed_sleeping_on(rr: &ModSwitches) -> bool {
    rr.module("bedSleeping")
}

/// `RR_WEEK_BUTTON`, `RR_INTENSIVE_DAYS`, `RR_INTENSIVE_SKILL_POINTS`.
pub const RR_WEEK_BUTTON: i64 = 21;
/// One of the table above, as the JS names it.
pub const RR_INTENSIVE_DAYS: i64 = 4;
/// One of the table above, as the JS names it.
pub const RR_INTENSIVE_SKILL_POINTS: i64 = 4;

/// `rrRefinedTrainingOn()`.
pub fn rr_refined_training_on(rr: &ModSwitches) -> bool {
    rr.enabled() && rr.setting("RefinedTraining.refinedTraining") == Some(&Value::Bool(true))
}

/// `rrTrainingCost(baseCost, skillValue, trainingMax, variable)`: a raw skill trains for half (float32 as the C#'s).
pub fn rr_training_cost(base_cost: f64, skill: f64, training_max: f64, variable: bool) -> f64 {
    if !variable || !(training_max > 0.0) {
        return base_cost;
    }
    let fr = |x: f64| f64::from(x as f32);
    let skill_of_max = fr(1.0 - fr(skill / training_max));
    base_cost - fr((base_cost * skill_of_max) / 2.0).trunc()
}

/// `rrIntensiveCost(trainingCost, level)`.
pub fn rr_intensive_cost(training_cost: f64, level: f64) -> f64 {
    (training_cost + level * 8.0 + 72.0) * 5.0
}

/// `rrIntensiveOffered(intensive, skillValue, trainingMax)`.
pub fn rr_intensive_offered(intensive: bool, skill: f64, training_max: f64) -> bool {
    intensive && skill < training_max - 4.0
}

/// `RR_TRAINING_LINES`.
pub const RR_TRAINING_LINES: &[(&str, &str)] = &[
    ("trainingSkill1", "Training your {0} skill will cost %a gold for a single session."),
    ("trainingSkill2", "You can also pay extra to train intensively for five days if you wish,"),
    ("trainingSkill3", "with a training session each day, this will cost {0} gold in total."),
    ("trainingSkill4", "So, would you like to train your {0} skill with me?"),
    ("trainingSkillIntense1", "You have spent the last 4 days intensively training your "),
    ("trainingSkillIntense2", "{0} skill, and have improved it significantly."),
    ("trainingSkillIntense3", "Now it's time to begin your fifth and final session..."),
];
