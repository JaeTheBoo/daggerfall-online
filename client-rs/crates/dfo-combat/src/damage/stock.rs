//! The stock core: `src/combat/formulas.js`, DFU's FormulaHelper as the port keeps it. The game runs the overhaul's core
//! ([`super::pcaao`]) by default; this one stands when the overhaul is off, and its small laws (the derived stats, the
//! hand-to-hand span, the enemy-type term) are read everywhere.

use dfo_sheet::skills::id as sk;

use super::rules::{enemy_entity_group, ENEMY_GROUP_ANIMALS, ENEMY_GROUP_DAEDRA, ENEMY_GROUP_HUMANOID};
use super::rules::{ENEMY_GROUP_NONE, ENEMY_GROUP_UNDEAD};
use super::{clamp_js, dice100, idx, range, to_i32, Fighter, Hooks, Notes, Weapon};

/// `RACES` (src/systems/races.js): the DFU race ids the racial terms read.
pub mod races {
    pub const BRETON: f64 = 1.0;
    pub const REDGUARD: f64 = 2.0;
    pub const NORD: f64 = 3.0;
    pub const DARK_ELF: f64 = 4.0;
    pub const HIGH_ELF: f64 = 5.0;
    pub const WOOD_ELF: f64 = 6.0;
    pub const KHAJIIT: f64 = 7.0;
    pub const ARGONIAN: f64 = 8.0;
}

/// `SPECIAL_ABILITY_BITS.adrenalineRush`.
pub const ADRENALINE_RUSH_BIT: i32 = 4;
/// `PROFICIENCY_BITS.handToHand`.
pub const PROFICIENCY_HAND_TO_HAND: i32 = 4;
/// `GetWeaponMaterialModifier`, by weapon material 0..9.
pub const WEAPON_MATERIAL_MODIFIER: [f64; 10] = [-1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0];
/// `CalculateStruckBodyPart`'s table.
pub const STRUCK_BODY_PARTS: [f64; 20] =
    [0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0, 5.0, 5.0, 5.0, 6.0];
/// `GROUP_BITS`: `[bonus, phobia]` per enemy group.
pub const GROUP_BITS: [[i32; 2]; 4] = [[0x01, 0x10], [0x02, 0x20], [0x04, 0x40], [0x08, 0x80]];
pub const ADRENALINE_RUSH_MODIFIER: f64 = 5.0;
pub const IMPROVED_ADRENALINE_RUSH_MODIFIER: f64 = 8.0;
/// `MonsterCareers.SkeletalWarrior`.
pub const SKELETAL_WARRIOR_INDEX: f64 = 15.0;
/// The HUD line for a weapon whose material cannot bite (Internal_Strings.csv:56).
pub const MATERIAL_INEFFECTIVE_TEXT: &str = "The material of the weapon you are using is ineffective.";
/// The backstab popup (Internal_Strings.csv:57).
pub const SUCCESSFUL_BACKSTAB_TEXT: &str = "Successful backstab!";

/// The material modifier of weapon material `m`, 0 off the table.
pub fn weapon_material_modifier(m: f64) -> f64 {
    idx(m).and_then(|i| WEAPON_MATERIAL_MODIFIER.get(i)).copied().unwrap_or(0.0)
}

/// `damageModifier`: `floor((strength - 50) / 5)` (the overhaul's override, when its switch is on, is
/// [`super::pcaao::pcaao_damage_modifier`]).
pub fn damage_modifier(strength: f64) -> f64 {
    ((strength - 50.0) / 5.0).floor()
}
pub fn max_encumbrance(strength: f64) -> f64 {
    (strength * 1.5).floor()
}
/// `entityMaxEncumbrance`: the formula over live Strength plus the IncreasedWeightAllowance multiplier.
pub fn entity_max_encumbrance(strength: f64, weight_mult: f64) -> f64 {
    let amount = max_encumbrance(strength);
    if weight_mult > 0.0 {
        amount + (amount * weight_mult).trunc()
    } else {
        amount
    }
}
pub fn spell_points_for(intelligence: f64, multiplier: f64) -> f64 {
    (intelligence * multiplier).floor()
}
pub fn magic_resist(willpower: f64) -> f64 {
    (willpower / 10.0).floor()
}
pub fn to_hit_modifier(agility: f64) -> f64 {
    (agility / 10.0).floor() - 5.0
}
pub fn hit_points_modifier(endurance: f64) -> f64 {
    (endurance / 10.0).floor() - 5.0
}
pub fn healing_rate_modifier(endurance: f64) -> f64 {
    (endurance / 10.0).floor() - 5.0
}
pub fn hand_to_hand_min_damage(skill: f64) -> f64 {
    (skill / 10.0).floor() + 1.0
}
pub fn hand_to_hand_max_damage(skill: f64) -> f64 {
    (skill / 5.0).floor() + 1.0
}

/// `calculateStruckBodyPart`: the part a roll in 0..1 strikes.
pub fn calculate_struck_body_part(roll01: f64) -> f64 {
    let i = (roll01 * STRUCK_BODY_PARTS.len() as f64).floor();
    idx(i).and_then(|i| STRUCK_BODY_PARTS.get(i)).copied().unwrap_or(f64::NAN)
}

/// `careerAttackModifier`: 1 bonus, -1 phobia, 0 neither, decoded exclusively (bonus first).
pub fn career_attack_modifier(flags: f64, group: f64) -> f64 {
    let Some(bits) = idx(group).and_then(|g| GROUP_BITS.get(g)) else { return 0.0 };
    let f = to_i32(flags);
    if f & bits[0] == bits[0] {
        1.0
    } else if f & bits[1] == bits[1] {
        -1.0
    } else {
        0.0
    }
}

/// `bonusOrPenaltyByEnemyType`: the career's bonus or phobia against the target's group, times the attacker's level.
pub fn bonus_or_penalty_by_enemy_type(attacker: &Fighter, target: &Fighter) -> f64 {
    let Some(flags) = attacker.attack_modifier_flags else { return 0.0 };
    let group = if target.is_player {
        if target.vampire {
            ENEMY_GROUP_UNDEAD
        } else {
            ENEMY_GROUP_HUMANOID
        }
    } else if target.affinity_human {
        ENEMY_GROUP_HUMANOID
    } else {
        let g = enemy_entity_group(target.career_index.unwrap_or(f64::NAN));
        if g == ENEMY_GROUP_UNDEAD || g == ENEMY_GROUP_DAEDRA || g == ENEMY_GROUP_ANIMALS {
            g
        } else {
            ENEMY_GROUP_NONE
        }
    };
    if group == ENEMY_GROUP_NONE {
        return 0.0;
    }
    career_attack_modifier(flags, group) * attacker.level
}

/// A `{ damageMod, toHitMod }` pair.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mods {
    pub damage_mod: f64,
    pub to_hit_mod: f64,
}

/// The expert set, bits 16..21 of the career field.
pub(crate) fn expert_bits(f: &Fighter) -> i32 {
    ((to_i32(f.weapon_armor_shields_bitfield) as u32 >> 16) & 0x3f) as i32
}

/// `proficiencyModifiers`: an expert weapon (or the bare hand) grants level/3 + 1 damage and level to hit.
pub fn proficiency_modifiers(attacker: &Fighter, weapon: Option<&Weapon>) -> Mods {
    let expert = expert_bits(attacker);
    let granted = match weapon {
        Some(w) => expert & to_i32(w.proficiency_flag) != 0,
        None => expert & PROFICIENCY_HAND_TO_HAND != 0,
    };
    if granted {
        Mods { damage_mod: (attacker.level / 3.0).trunc() + 1.0, to_hit_mod: attacker.level }
    } else {
        Mods::default()
    }
}

/// `racialModifiers`: the else-if ladder (a Dark Elf any weapon, a Wood Elf a bow, a Redguard any but a bow).
pub fn racial_modifiers(attacker: &Fighter, weapon: Option<&Weapon>) -> Mods {
    let Some(w) = weapon else { return Mods::default() };
    let n = if attacker.race_id == races::DARK_ELF {
        Some((attacker.level / 4.0).trunc())
    } else if w.skill == sk::ARCHERY {
        (attacker.race_id == races::WOOD_ELF).then(|| (attacker.level / 3.0).trunc())
    } else if attacker.race_id == races::REDGUARD {
        Some((attacker.level / 3.0).trunc())
    } else {
        None
    };
    n.map_or(Mods::default(), |n| Mods { damage_mod: n, to_hit_mod: n })
}

/// `statsToHit`: the luck and agility differences, each over ten.
pub fn stats_to_hit(a: &Fighter, t: &Fighter) -> f64 {
    ((a.stats.luck - t.stats.luck) / 10.0).trunc() + ((a.stats.agility - t.stats.agility) / 10.0).trunc()
}

/// `skillsToHit`: the target's Dodging quartered, and the critical strike roll's crit/10 when it lands.
pub fn skills_to_hit(a: &Fighter, t: &Fighter, roll01: f64, notes: &mut Notes) -> f64 {
    let mut m = -(t.skill(sk::DODGING) / 4.0).floor();
    let crit = a.skill(sk::CRITICAL_STRIKE);
    if dice100(crit, roll01) {
        m += (crit / 10.0).floor();
        notes.critical = true;
    }
    m
}

/// `adjustmentsToHit`: the biography's avoid-hit, +40 against a monster, -50 always.
pub fn adjustments_to_hit(target: &Fighter) -> f64 {
    let mut m = 0.0;
    if target.is_player {
        m -= target.biography_avoid_hit_mod;
    }
    if !target.is_player && target.is_class == Some(false) {
        m += 40.0;
    }
    m - 50.0
}

fn in_adrenaline_rush(e: &Fighter, below: f64) -> bool {
    to_i32(e.ability_bitfield) & ADRENALINE_RUSH_BIT == ADRENALINE_RUSH_BIT && e.health < (e.max_health / below).trunc()
}

/// `adrenalineRushToHit`: under an eighth of health, +5 (+8 improved) for the attacker, the same off for the target.
pub fn adrenaline_rush_to_hit(attacker: &Fighter, target: &Fighter) -> f64 {
    let mut m = 0.0;
    if in_adrenaline_rush(attacker, 8.0) {
        m += if attacker.improved_adrenaline_rush {
            IMPROVED_ADRENALINE_RUSH_MODIFIER
        } else {
            ADRENALINE_RUSH_MODIFIER
        };
    }
    if in_adrenaline_rush(target, 8.0) {
        m -= if target.improved_adrenaline_rush { IMPROVED_ADRENALINE_RUSH_MODIFIER } else { ADRENALINE_RUSH_MODIFIER };
    }
    m
}

/// `calculateSuccessfulHit`: the terms summed, clamped to 3..97, then a Dice100 roll. Draws one roll for the critical
/// strike and one for the hit.
pub fn calculate_successful_hit(
    attacker: &Fighter,
    target: &Fighter,
    chance_to_hit_mod: f64,
    struck_body_part: f64,
    rolls: &mut dyn FnMut() -> f64,
    notes: &mut Notes,
) -> bool {
    let part_mod = idx(struck_body_part).and_then(|i| target.stock_armor_mod.get(i)).copied().unwrap_or(0.0);
    let mut chance = chance_to_hit_mod;
    chance += target.armor_value(struck_body_part) + part_mod;
    chance += adrenaline_rush_to_hit(attacker, target);
    chance += attacker.enchant_to_hit;
    chance += stats_to_hit(attacker, target);
    chance += skills_to_hit(attacker, target, rolls(), notes);
    chance += adjustments_to_hit(target);
    chance = clamp_js(chance, 3.0, 97.0);
    dice100(chance, rolls())
}

/// `handToHandAttackDamage`: the skill's span, the swing's modifier, Strength (a player's), the claws' metal, the
/// enemy-type term, the blow modifiers (a player's fists, not the beast's claws). `wraps` is the Hand Wraps' own lines
/// over the roll, when the fist wears them.
pub fn hand_to_hand_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    damage_mod: f64,
    is_player: bool,
    rolls: &mut dyn FnMut() -> f64,
    hooks: &Hooks,
    wraps: Option<&dyn Fn(f64) -> f64>,
) -> f64 {
    let h2h = attacker.skill(sk::HAND_TO_HAND);
    let mut damage = range(hand_to_hand_min_damage(h2h), hand_to_hand_max_damage(h2h), rolls);
    if is_player {
        if let Some(w) = wraps {
            damage = w(damage);
        }
    }
    damage += damage_mod;
    if is_player {
        damage += damage_modifier(attacker.stats.strength);
        damage += attacker.claw_metal;
    }
    damage += bonus_or_penalty_by_enemy_type(attacker, target);
    if is_player && !attacker.in_beast_form {
        damage = (hooks.blow)(damage);
    }
    damage
}

/// `weaponAttackDamage`: the weapon's roll and modifiers, the Skeletal Warrior's rule, Strength, the material, the
/// floor, the enemy-type term, the blow modifiers, the damage hook.
pub fn weapon_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    damage_mod: f64,
    weapon: &Weapon,
    rolls: &mut dyn FnMut() -> f64,
    hooks: &Hooks,
) -> f64 {
    let mut damage = (hooks.weapon_damage)(range(weapon.min_damage, weapon.max_damage, rolls)) + damage_mod;
    if !target.is_player && target.career_index == Some(SKELETAL_WARRIOR_INDEX) {
        if to_i32(weapon.flags) & 0x10 == 0 {
            damage = (damage / 2.0).trunc();
        }
        if weapon.material == 2.0 {
            damage *= 2.0;
        }
    }
    damage += damage_modifier(attacker.stats.strength);
    damage += weapon_material_modifier(weapon.material);
    if damage < 1.0 {
        damage = 0.0;
    }
    damage += bonus_or_penalty_by_enemy_type(attacker, target);
    damage = (hooks.blow)(damage);
    (hooks.adjust_damage)(damage)
}

/// `backstabDamage`: trebled on a Dice100 of the Backstabbing level, rolled only when that level is over 1. The bool is
/// whether the popup ([`SUCCESSFUL_BACKSTAB_TEXT`]) is said.
pub fn backstab_damage(damage: f64, backstabbing_level: f64, rolls: &mut dyn FnMut() -> f64) -> (f64, bool) {
    if backstabbing_level > 1.0 && dice100(backstabbing_level, rolls()) {
        (damage * 3.0, true)
    } else {
        (damage, false)
    }
}

/// `chooseEnemyWeapon`: an enemy keeps its natural attack when that averages higher than its weapon.
pub fn choose_enemy_weapon(weapon: Option<Weapon>, basics: Option<&super::Basics>) -> Option<Weapon> {
    let w = weapon?;
    let weapon_avg = ((w.min_damage + w.max_damage) / 2.0).trunc();
    let (min, max) = basics.map_or((0.0, 0.0), |b| b[0]);
    let none_avg = ((min + max) / 2.0).trunc();
    (none_avg <= weapon_avg).then_some(w)
}

/// `dropWeaponIfTargetImmune`: a foe's weapon below the other foe's least metal falls to its hand-to-hand attack.
pub fn drop_weapon_if_target_immune(weapon: Option<Weapon>, target: Option<&Fighter>) -> Option<Weapon> {
    let w = weapon?;
    match target {
        Some(t) if t.min_metal_to_hit > w.material => None,
        _ => Some(w),
    }
}

/// `foeDamageScaled`: a foe's blow at its own scale, at least 1 for a blow that hurt.
pub fn foe_damage_scaled(attacker_is_player: bool, damage_scale: Option<f64>, damage: f64) -> f64 {
    match damage_scale {
        Some(s) if !attacker_is_player && damage > 0.0 && s.is_finite() && s != 1.0 => {
            crate::damage::rules::js_round(damage * s).max(1.0)
        }
        _ => damage,
    }
}

/// The options of one blow (`calculateAttackDamage`'s bag, the parts the core reads).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlowOpts {
    pub damage_mod: f64,
    pub to_hit_mod: f64,
    pub backstab_chance: f64,
    /// `dfRand() % 100` draws for a monster's reflex gate come from `df_rolls`.
    pub player_reflexes: Option<f64>,
}

/// What one blow came to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow {
    pub damage: f64,
    pub notes: Notes,
    /// The body part the blow was rolled at, -1 where the core returned before rolling one.
    pub struck_part: f64,
    /// The weapon's poison was inflicted (and cleared).
    pub poisoned: bool,
}

/// The stock core of `calculateAttackDamage`, up to the clamped damage (the equipment's wear and the callers' tail -
/// mentor mode, a staggered target, the Strikes payloads - are not ported; a foe's own scale is
/// [`foe_damage_scaled`]). `df_rolls` stands for DFRandom's `rand()`.
pub fn calculate_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    weapon: Option<&Weapon>,
    o: &BlowOpts,
    rolls: &mut dyn FnMut() -> f64,
    df_rolls: &mut dyn FnMut() -> f64,
    hooks: &Hooks,
) -> Blow {
    let mut notes = Notes::default();
    if let Some(w) = weapon {
        if target.min_metal_to_hit > w.material {
            notes.ineffective = true;
            return Blow { damage: 0.0, notes, struck_part: -1.0, poisoned: false };
        }
    }
    let attack_skill = weapon.map_or(sk::HAND_TO_HAND, |w| w.skill);
    let mut chance = attacker.skill(attack_skill) + o.to_hit_mod;
    let mut damage_mods = o.damage_mod;
    if attacker.is_player {
        let prof = proficiency_modifiers(attacker, weapon);
        damage_mods += prof.damage_mod;
        chance += prof.to_hit_mod;
        let racial = racial_modifiers(attacker, weapon);
        damage_mods += racial.damage_mod;
        chance += racial.to_hit_mod;
    }
    chance += o.backstab_chance;
    if let Some(w) = weapon {
        chance += weapon_material_modifier(w.material) * 10.0;
        chance = (hooks.adjust_hit)(chance);
    }
    let struck = calculate_struck_body_part(rolls());
    let mut damage = 0.0;
    match weapon {
        None => {
            if let (false, Some(false), Some(b)) = (attacker.is_player, attacker.is_class, attacker.basics) {
                let reflexes =
                    o.player_reflexes.or(if target.is_player { target.reflexes } else { None }).unwrap_or(2.0);
                let gate = 50.0 - 10.0 * (reflexes - 2.0);
                for (min, max) in b {
                    let mut hit = 0.0;
                    if (df_rolls() % 100.0) < gate
                        && min > 0.0
                        && calculate_successful_hit(attacker, target, chance, struck, rolls, &mut notes)
                    {
                        notes.hit = true;
                        hit = range(min, max, rolls);
                        damage += hit;
                    }
                    if hit > 0.0 {
                        damage += bonus_or_penalty_by_enemy_type(attacker, target);
                    }
                }
            } else if calculate_successful_hit(attacker, target, chance, struck, rolls, &mut notes) {
                notes.hit = true;
                damage =
                    hand_to_hand_attack_damage(attacker, target, damage_mods, attacker.is_player, rolls, hooks, None);
                let before = damage;
                damage = backstab_damage(damage, o.backstab_chance, rolls).0;
                if before > 0.0 && damage == before * 3.0 {
                    notes.backstab = true;
                }
            }
        }
        Some(w) => {
            if calculate_successful_hit(attacker, target, chance, struck, rolls, &mut notes) {
                notes.hit = true;
                damage = weapon_attack_damage(attacker, target, damage_mods, w, rolls, hooks);
                let before = damage;
                damage = backstab_damage(damage, o.backstab_chance, rolls).0;
                if before > 0.0 && damage == before * 3.0 {
                    notes.backstab = true;
                }
            }
        }
    }
    let poisoned = weapon.is_some_and(|w| damage > 0.0 && w.poison_type != -1.0);
    Blow { damage: damage.max(0.0), notes, struck_part: struck, poisoned }
}
