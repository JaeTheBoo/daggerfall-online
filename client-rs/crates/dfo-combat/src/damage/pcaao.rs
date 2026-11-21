//! The Physical Combat And Armor Overhaul core (`src/combat/pcaao.js`), the hit and damage law the game runs by
//! default: its hit chain, its damage, its critical strike, its condition bands, and the armour, shield and hide
//! reductions. Every C# float is a float32 here as in the JS (`fround`), and Unity's half-to-even rounding is
//! [`unity_round`].
//!
//! Not ported: the equipment's wear (`pcaaoDamageEquipment`, the fading module, the warnings) and the monster weapons
//! the overhaul hands seventeen monsters' natural attacks (`pcaaoMonsterWeaponAssign`, which mints an item).

use dfo_motor::jsmath::fround as f;
use dfo_sheet::skills::id as sk;

use super::rules::{enemy_entity_group, ENEMY_GROUP_ANIMALS, ENEMY_GROUP_DAEDRA, ENEMY_GROUP_HUMANOID};
use super::rules::{ENEMY_GROUP_NONE, ENEMY_GROUP_UNDEAD};
use super::stock::{career_attack_modifier, expert_bits, races, weapon_material_modifier, Mods};
use super::stock::{hand_to_hand_max_damage, hand_to_hand_min_damage, ADRENALINE_RUSH_BIT, PROFICIENCY_HAND_TO_HAND};
use super::{clamp_js, dice100, idx, range, to_i32, ArmorPiece, Fighter, Hooks, Notes, Weapon};

/// The overhaul's module switches (`pcaaoModules`), as its ladder decides them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modules {
    pub enabled: bool,
    pub equipment_damage_enhanced: bool,
    pub fading_enchanted_items: bool,
    pub fixed_strength_damage_modifier: bool,
    pub armor_hit_formula_redone: bool,
    pub critical_strikes_increase_damage: bool,
    pub condition_based_effectiveness: bool,
    pub soft_material_requirements: bool,
    pub role_play_realism_archery: bool,
    pub meaner_monsters: bool,
}

/// The switches as a player sets them, before the ladder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    pub enabled: bool,
    pub equipment_damage_enhanced: bool,
    pub fading_enchanted_items: bool,
    pub fixed_strength_damage_modifier: bool,
    pub armor_hit_formula_redone: bool,
    pub critical_strikes_increase_damage: bool,
    pub condition_based_effectiveness: bool,
    pub soft_material_requirements: bool,
    /// Roleplay Realism loaded with its `advancedArchery` on.
    pub rr_advanced_archery: bool,
    /// Meaner Monsters on (its own switch, `meanerMonstersOn`).
    pub meaner_monsters: bool,
}

/// `pcaaoModules`: fading rides the enhanced wear; the critical, condition and soft-material modules ride the redone
/// armour formula; nothing stands with the overhaul off.
pub fn pcaao_modules(s: &Switches) -> Modules {
    let e = s.enabled;
    let enhanced = e && s.equipment_damage_enhanced;
    let redone = e && s.armor_hit_formula_redone;
    Modules {
        enabled: e,
        equipment_damage_enhanced: enhanced,
        fading_enchanted_items: enhanced && e && s.fading_enchanted_items,
        fixed_strength_damage_modifier: e && s.fixed_strength_damage_modifier,
        armor_hit_formula_redone: redone,
        critical_strikes_increase_damage: redone && e && s.critical_strikes_increase_damage,
        condition_based_effectiveness: redone && e && s.condition_based_effectiveness,
        soft_material_requirements: redone && e && s.soft_material_requirements,
        role_play_realism_archery: e && s.rr_advanced_archery,
        meaner_monsters: e && s.meaner_monsters,
    }
}

/// Unity's `Mathf.Round`: half to even.
pub fn unity_round(x: f64) -> f64 {
    let fl = x.floor();
    let d = x - fl;
    if d < 0.5 {
        fl
    } else if d > 0.5 {
        fl + 1.0
    } else if fl % 2.0 == 0.0 {
        fl
    } else {
        fl + 1.0
    }
}

/// `pcaaoDamageModifier`: `floor((strength - 50) / 10)`.
pub fn pcaao_damage_modifier(strength: f64) -> f64 {
    ((strength - 50.0) / 10.0).floor()
}

fn int(x: f64) -> f64 {
    x.trunc()
}

/// `pcaaoProficiencyModifiers`: an expert weapon's stat-driven bonus by its skill; the bare hand's by five stats.
pub fn pcaao_proficiency_modifiers(attacker: &Fighter, weapon: Option<&Weapon>) -> Mods {
    let mut m = Mods::default();
    let expert = expert_bits(attacker);
    let s = &attacker.stats;
    match weapon {
        Some(w) => {
            if expert & to_i32(w.proficiency_flag) != 0 {
                match w.skill {
                    sk::ARCHERY => {
                        m.damage_mod = int(s.strength / 25.0) + int(s.agility / 25.0) + 1.0;
                        m.to_hit_mod = int(s.agility / 8.0) + int(s.speed / 20.0) + int(s.luck / 20.0);
                    }
                    sk::AXE => {
                        m.damage_mod = int(s.strength / 20.0) + int(s.agility / 33.0) + 1.0;
                        m.to_hit_mod = int(s.strength / 11.0) + int(s.agility / 11.0) + int(s.luck / 22.0);
                    }
                    sk::BLUNT_WEAPON => {
                        m.damage_mod = int(s.strength / 20.0) + int(s.endurance / 33.0) + 1.0;
                        m.to_hit_mod = int(s.strength / 10.0) + int(s.agility / 16.0) + int(s.luck / 16.0);
                    }
                    sk::LONG_BLADE => {
                        m.damage_mod = int(s.agility / 20.0) + int(s.strength / 33.0) + 1.0;
                        m.to_hit_mod = int(s.agility / 8.0) + int(s.speed / 20.0) + int(s.luck / 20.0);
                    }
                    sk::SHORT_BLADE => {
                        m.damage_mod = int(s.agility / 25.0) + int(s.speed / 25.0) + 1.0;
                        m.to_hit_mod = int(s.agility / 10.0) + int(s.speed / 14.0) + int(s.luck / 18.0);
                    }
                    _ => {}
                }
            }
        }
        None => {
            if expert & PROFICIENCY_HAND_TO_HAND != 0 {
                m.damage_mod = int(s.strength / 50.0)
                    + int(s.endurance / 50.0)
                    + int(s.agility / 50.0)
                    + int(s.speed / 50.0)
                    + 1.0;
                m.to_hit_mod = int(s.agility / 22.0)
                    + int(s.speed / 22.0)
                    + int(s.strength / 22.0)
                    + int(s.endurance / 22.0)
                    + int(s.luck / 22.0);
            }
        }
    }
    m
}

/// `pcaaoRacialModifiers`: per race and weapon skill, stat-driven, the C#'s else-if ladders; weaponless Khajiit and Nord.
pub fn pcaao_racial_modifiers(attacker: &Fighter, weapon: Option<&Weapon>) -> Mods {
    let mut m = Mods::default();
    let s = &attacker.stats;
    let race = attacker.race_id;
    let set = |m: &mut Mods, d: f64, h: f64| {
        m.damage_mod = d;
        m.to_hit_mod = h;
    };
    match weapon {
        Some(w) => {
            let ws = w.skill;
            if race == races::ARGONIAN {
                if ws == sk::SHORT_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 33.0) + int(s.speed / 33.0),
                        int(s.agility / 16.0) + int(s.speed / 33.0) + int(s.luck / 33.0),
                    );
                }
            } else if race == races::DARK_ELF {
                if ws == sk::LONG_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 25.0) + int(s.strength / 25.0),
                        int(s.agility / 25.0) + int(s.speed / 33.0) + int(s.luck / 33.0),
                    );
                } else if ws == sk::SHORT_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 50.0) + int(s.speed / 50.0),
                        int(s.agility / 33.0) + int(s.speed / 33.0) + int(s.luck / 33.0),
                    );
                }
            } else if race == races::KHAJIIT {
                if ws == sk::SHORT_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 33.0) + int(s.speed / 50.0),
                        int(s.agility / 20.0) + int(s.speed / 33.0) + int(s.luck / 50.0),
                    );
                }
            } else if race == races::NORD {
                if ws == sk::AXE {
                    set(
                        &mut m,
                        int(s.strength / 16.0) + int(s.agility / 33.0),
                        int(s.strength / 33.0) + int(s.agility / 33.0) + int(s.luck / 33.0),
                    );
                } else if ws == sk::BLUNT_WEAPON {
                    set(
                        &mut m,
                        int(s.strength / 25.0) + int(s.endurance / 25.0),
                        int(s.strength / 25.0) + int(s.agility / 33.0) + int(s.luck / 33.0),
                    );
                }
            } else if race == races::REDGUARD {
                if ws == sk::LONG_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 33.0) + int(s.strength / 50.0),
                        int(s.agility / 10.0) + int(s.speed / 25.0) + int(s.luck / 25.0),
                    );
                } else if ws == sk::BLUNT_WEAPON {
                    set(
                        &mut m,
                        int(s.strength / 33.0) + int(s.endurance / 33.0),
                        int(s.strength / 20.0) + int(s.agility / 25.0) + int(s.luck / 33.0),
                    );
                } else if ws == sk::AXE {
                    set(
                        &mut m,
                        int(s.strength / 16.0) + int(s.agility / 33.0),
                        int(s.strength / 33.0) + int(s.agility / 33.0) + int(s.luck / 33.0),
                    );
                } else if ws == sk::ARCHERY {
                    set(
                        &mut m,
                        int(s.strength / 50.0) + int(s.agility / 50.0),
                        int(s.agility / 25.0) + int(s.speed / 33.0) + int(s.luck / 33.0),
                    );
                }
            } else if race == races::WOOD_ELF {
                if ws == sk::SHORT_BLADE {
                    set(
                        &mut m,
                        int(s.agility / 33.0) + int(s.speed / 50.0),
                        int(s.agility / 20.0) + int(s.speed / 33.0) + int(s.luck / 50.0),
                    );
                } else if ws == sk::ARCHERY {
                    set(
                        &mut m,
                        int(s.strength / 25.0) + int(s.agility / 25.0),
                        int(s.agility / 10.0) + int(s.speed / 25.0) + int(s.luck / 25.0),
                    );
                }
            }
        }
        None => {
            if race == races::KHAJIIT {
                m.damage_mod =
                    int(s.strength / 33.0) + int(s.endurance / 33.0) + int(s.agility / 50.0) + int(s.speed / 50.0);
                m.to_hit_mod = int(s.agility / 25.0)
                    + int(s.speed / 50.0)
                    + int(s.strength / 50.0)
                    + int(s.endurance / 50.0)
                    + int(s.luck / 50.0);
            } else if race == races::NORD {
                m.damage_mod = int(s.strength / 33.0) + int(s.endurance / 50.0);
            }
        }
    }
    m
}

/// `pcaaoWeaponToHit`: the material modifier x2 + 2.
pub fn pcaao_weapon_to_hit(weapon: &Weapon) -> f64 {
    weapon_material_modifier(weapon.material) * 2.0 + 2.0
}

/// `pcaaoArmorToHit`: the part's table entry; a player reads 100 less its armour channels, a class enemy a flat 60.
pub fn pcaao_armor_to_hit(target: &Fighter, struck_body_part: f64) -> f64 {
    let mut result = 0.0;
    if struck_body_part <= target.armor_values.len() as f64 {
        result = target.armor_value(struck_body_part);
    }
    if target.is_player {
        let m = idx(struck_body_part).and_then(|i| target.pcaao_armor_mod.get(i)).copied().unwrap_or(0.0);
        result = 100.0 - m;
    } else if target.is_class_enemy() {
        result = 60.0;
    }
    result
}

/// `pcaaoAdrenalineRushToHit`: under a sixth of health, +8 (+12 improved).
pub fn pcaao_adrenaline_rush_to_hit(attacker: &Fighter, target: &Fighter) -> f64 {
    let rushing = |e: &Fighter| {
        to_i32(e.ability_bitfield) & ADRENALINE_RUSH_BIT == ADRENALINE_RUSH_BIT && e.health < int(e.max_health / 6.0)
    };
    let mut m = 0.0;
    if rushing(attacker) {
        m += if attacker.improved_adrenaline_rush { 12.0 } else { 8.0 };
    }
    if rushing(target) {
        m -= if target.improved_adrenaline_rush { 12.0 } else { 8.0 };
    }
    m
}

/// `pcaaoStatDiffsToHit`: luck/10, agility/4, speed/8, less the target's luck past 50 rounded half to even.
pub fn pcaao_stat_diffs_to_hit(a: &Fighter, t: &Fighter) -> f64 {
    int((a.stats.luck - t.stats.luck) / 10.0)
        + int((a.stats.agility - t.stats.agility) / 4.0)
        + int((a.stats.speed - t.stats.speed) / 8.0)
        - unity_round(f((t.stats.luck - 50.0) / 10.0))
}

/// `pcaaoSkillsToHit`: Dodging halved; without the critical module every striker's crit/3 roll for +crit/3.
pub fn pcaao_skills_to_hit(
    a: &Fighter,
    t: &Fighter,
    rolls: &mut dyn FnMut() -> f64,
    modules: &Modules,
    notes: &mut Notes,
) -> f64 {
    let mut m = -int(t.skill(sk::DODGING) / 2.0);
    if !modules.critical_strikes_increase_damage {
        let crit = a.skill(sk::CRITICAL_STRIKE);
        if dice100(int(crit / 3.0), rolls()) {
            m += int(crit / 3.0);
            notes.critical = true;
        }
    }
    m
}

/// `pcaaoAdjustmentsToHit`: the biography against the player, +50 for a monster, -50 always.
pub fn pcaao_adjustments_to_hit(target: &Fighter) -> f64 {
    let mut m = 0.0;
    if target.is_player {
        m -= target.biography_avoid_hit_mod;
    }
    if target.is_monster() {
        m += 50.0;
    }
    m - 50.0
}

pub const PCAAO_HIT_CHANCE_MIN: f64 = 3.0;
pub const PCAAO_HIT_CHANCE_MAX: f64 = 97.0;

/// `pcaaoSuccessfulHit`: the seven terms, clamped 3..97, then Dice100.
pub fn pcaao_successful_hit(
    attacker: &Fighter,
    target: &Fighter,
    chance_to_hit_mod: f64,
    struck_body_part: f64,
    rolls: &mut dyn FnMut() -> f64,
    modules: &Modules,
    notes: &mut Notes,
) -> bool {
    let chance = chance_to_hit_mod
        + pcaao_armor_to_hit(target, struck_body_part)
        + pcaao_adrenaline_rush_to_hit(attacker, target)
        + attacker.enchant_to_hit
        + pcaao_stat_diffs_to_hit(attacker, target)
        + pcaao_skills_to_hit(attacker, target, rolls, modules, notes)
        + pcaao_adjustments_to_hit(target);
    dice100(clamp_js(chance, PCAAO_HIT_CHANCE_MIN, PCAAO_HIT_CHANCE_MAX), rolls())
}

/// `PCAAO_BODY_PARTS`: the overhaul's twenty-slot struck-part table.
pub const PCAAO_BODY_PARTS: [f64; 20] =
    [0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 5.0, 5.0, 5.0, 5.0, 6.0, 6.0];
/// `pcaaoStruckBodyPart`.
pub fn pcaao_struck_body_part(roll01: f64) -> f64 {
    idx((roll01 * 20.0).floor()).and_then(|i| PCAAO_BODY_PARTS.get(i)).copied().unwrap_or(f64::NAN)
}

/// `pcaaoCriticalStrike`: every striker rolls crit / (4 - the luck term).
pub fn pcaao_critical_strike(attacker: &Fighter, rolls: &mut dyn FnMut() -> f64) -> bool {
    let luck_term = f((attacker.stats.luck - 50.0) / 25.0).floor();
    let crit = attacker.skill(sk::CRITICAL_STRIKE);
    dice100(int(crit / (4.0 - luck_term)), rolls())
}

/// `pcaaoBonusOrPenaltyByEnemyType`: a Willpower-driven random bonus and a level-driven penalty on the career's bits.
/// Draws one roll whenever the attacker and target both exist (the bonus roll, `Range(0, n)`).
pub fn pcaao_bonus_or_penalty_by_enemy_type(
    attacker: &Fighter,
    target: &Fighter,
    rolls: &mut dyn FnMut() -> f64,
) -> f64 {
    let will = int((attacker.stats.willpower - 50.0) / 5.0);
    let (a_level, t_level) = (attacker.level, target.level);
    let (bonus, penalty) = if attacker.is_player {
        ((10.0 + will - int(t_level / 2.0)).max(0.0), (int(t_level / 2.0) - will).max(0.0))
    } else {
        ((5.0 + will + int(a_level / 4.0)).max(0.0), (t_level - (a_level + will)).max(0.0))
    };
    let bonus = if bonus <= 0.0 { 0.0 } else { (rolls() * bonus).floor() };
    let group = if target.is_player {
        ENEMY_GROUP_HUMANOID
    } else {
        enemy_entity_group(target.career_index.unwrap_or(f64::NAN))
    };
    let Some(flags) = attacker.attack_modifier_flags else { return 0.0 };
    if group == ENEMY_GROUP_NONE {
        return 0.0;
    }
    let decoded = career_attack_modifier(flags, group);
    if decoded == 1.0 {
        bonus
    } else if decoded == -1.0 {
        -penalty
    } else {
        0.0
    }
}

/// `pcaaoHandToHandAttackDamage`: the player's span, the swing's modifier, the overhaul's Strength term and the claws'
/// metal; a monster's `damage_modifier` is its summed attack. The floor, the enemy-type term, the fists' blow
/// modifiers.
pub fn pcaao_hand_to_hand_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    damage_modifier: f64,
    player: bool,
    rolls: &mut dyn FnMut() -> f64,
    hooks: &Hooks,
    wraps: Option<&dyn Fn(f64) -> f64>,
) -> f64 {
    let mut damage = 0.0;
    if player {
        let h2h = attacker.skill(sk::HAND_TO_HAND);
        damage = range(hand_to_hand_min_damage(h2h), hand_to_hand_max_damage(h2h), rolls);
        if let Some(w) = wraps {
            damage = w(damage);
        }
        damage += damage_modifier;
        damage += pcaao_damage_modifier(attacker.stats.strength);
        damage += attacker.claw_metal;
    } else {
        damage += damage_modifier;
    }
    if damage < 1.0 {
        damage = 0.0;
    }
    if damage >= 1.0 {
        damage += pcaao_bonus_or_penalty_by_enemy_type(attacker, target, rolls);
    }
    if player && !attacker.in_beast_form {
        damage = (hooks.blow)(damage);
    }
    damage
}

/// `SILVER_DOUBLED_CAREERS`: Werewolf, Ghost, Wraith, Vampire, Mummy, Wereboar.
pub const SILVER_DOUBLED_CAREERS: [f64; 6] = [9.0, 18.0, 23.0, 28.0, 19.0, 14.0];
const SKELETAL_WARRIOR: f64 = 15.0;

/// `pcaaoWeaponAttackDamage`: the roll, the Skeletal Warrior's halving and silver doubling, the six others' silver,
/// Strength (doubled two-handed and for a bow), the material, the floor, the enemy-type term, the blow modifiers, the
/// archery hook (`hooks.adjust_damage`, applied only with that module on).
pub fn pcaao_weapon_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    damage_modifier: f64,
    weapon: &Weapon,
    rolls: &mut dyn FnMut() -> f64,
    modules: &Modules,
    hooks: &Hooks,
) -> f64 {
    let mut damage = (hooks.weapon_damage)(range(weapon.min_damage, weapon.max_damage, rolls)) + damage_modifier;
    if !target.is_player {
        let career = target.career_index.unwrap_or(f64::NAN);
        if career == SKELETAL_WARRIOR {
            if to_i32(weapon.flags) & 0x10 == 0 {
                damage = int(damage / 2.0);
            }
            if weapon.material == 2.0 {
                damage *= 2.0;
            }
        } else if SILVER_DOUBLED_CAREERS.contains(&career) && weapon.material == 2.0 {
            damage *= 2.0;
        }
    }
    let strength = pcaao_damage_modifier(attacker.stats.strength);
    damage += if weapon.is_bow || weapon.two_handed { strength * 2.0 } else { strength };
    damage += weapon_material_modifier(weapon.material);
    if damage < 1.0 {
        damage = 0.0;
    }
    if damage >= 1.0 {
        damage += pcaao_bonus_or_penalty_by_enemy_type(attacker, target, rolls);
    }
    damage = (hooks.blow)(damage);
    if modules.role_play_realism_archery {
        damage = (hooks.adjust_damage)(damage);
    }
    damage
}

/// `pcaaoAlterDamageBasedOnWepCondition`: the condition band's multiplier, a blunt weapon's gentler; the bands over 75%
/// only with the mod's wear (`sharp_edge`).
pub fn pcaao_alter_damage_based_on_wep_condition(damage: f64, blunt: bool, pct: f64, sharp_edge: bool) -> f64 {
    let r = |m: f64| unity_round(f(damage * f(m)));
    if pct >= 76.0 && !sharp_edge {
        return damage;
    }
    if blunt {
        return if pct >= 92.0 {
            r(1.1)
        } else if pct >= 61.0 {
            damage
        } else if pct >= 41.0 {
            r(0.9)
        } else if pct >= 16.0 {
            r(0.8)
        } else if pct >= 6.0 {
            r(0.65)
        } else if pct > 5.0 {
            damage
        } else {
            r(0.5)
        };
    }
    if pct >= 92.0 {
        r(1.3)
    } else if pct >= 76.0 {
        r(1.1)
    } else if pct >= 61.0 {
        damage
    } else if pct >= 41.0 {
        r(0.85)
    } else if pct >= 16.0 {
        r(0.7)
    } else if pct >= 6.0 {
        r(0.45)
    } else if pct > 5.0 {
        damage
    } else {
        r(0.25)
    }
}

/// `pcaaoAlterArmorReducBasedOnItemCondition`: the multiplier on a piece's reduction factor (1 for none).
pub fn pcaao_alter_armor_reduc_based_on_item_condition(armor: Option<&ArmorPiece>, sharp_edge: bool) -> f64 {
    let Some(a) = armor else { return 1.0 };
    let pct = a.condition_pct;
    if pct >= 76.0 && !sharp_edge {
        1.0
    } else if pct >= 92.0 {
        f(0.85)
    } else if pct >= 76.0 {
        f(0.95)
    } else if pct >= 61.0 {
        1.0
    } else if pct >= 41.0 {
        f(1.1)
    } else if pct >= 16.0 {
        f(1.2)
    } else if pct >= 6.0 {
        f(1.35)
    } else if pct <= 5.0 {
        f(1.5)
    } else {
        1.0
    }
}

/// A reduction table: `[base, cap]` by armour material 1..10.
pub type Rows = [[f64; 2]; 10];
pub const UNARMED_ROWS: Rows = [
    [0.9, 0.95],
    [0.84, 0.95],
    [0.8, 0.92],
    [0.72, 0.89],
    [0.66, 0.86],
    [0.58, 0.83],
    [0.52, 0.8],
    [0.46, 0.76],
    [0.36, 0.7],
    [0.3, 0.65],
];
pub const BLUNT_ROWS: Rows = [
    [0.72, 0.89],
    [0.88, 0.95],
    [0.92, 0.95],
    [0.84, 0.93],
    [0.8, 0.9],
    [0.72, 0.87],
    [0.64, 0.84],
    [0.56, 0.78],
    [0.48, 0.7],
    [0.4, 0.58],
];
pub const EDGED_ROWS: Rows = [
    [0.88, 0.95],
    [0.72, 0.89],
    [0.86, 0.9],
    [0.78, 0.88],
    [0.74, 0.85],
    [0.66, 0.82],
    [0.58, 0.78],
    [0.5, 0.73],
    [0.42, 0.56],
    [0.34, 0.46],
];
pub const SHIELD_UNARMED_ROWS: Rows = [
    [0.59, 0.79],
    [0.55, 0.75],
    [0.49, 0.69],
    [0.45, 0.65],
    [0.43, 0.63],
    [0.39, 0.59],
    [0.35, 0.55],
    [0.33, 0.44],
    [0.29, 0.37],
    [0.25, 0.31],
];
pub const SHIELD_BLUNT_ROWS: Rows = [
    [0.74, 0.84],
    [0.7, 0.8],
    [0.64, 0.72],
    [0.58, 0.68],
    [0.54, 0.64],
    [0.5, 0.6],
    [0.46, 0.56],
    [0.42, 0.5],
    [0.38, 0.45],
    [0.34, 0.39],
];
pub const SHIELD_EDGED_ROWS: Rows = [
    [0.7, 0.8],
    [0.66, 0.76],
    [0.6, 0.68],
    [0.54, 0.64],
    [0.5, 0.6],
    [0.46, 0.56],
    [0.42, 0.52],
    [0.38, 0.46],
    [0.34, 0.41],
    [0.3, 0.36],
];
pub const AVERAGE_SHIELD_ROWS: Rows = [
    [0.68, 0.81],
    [0.64, 0.77],
    [0.58, 0.7],
    [0.52, 0.66],
    [0.49, 0.62],
    [0.45, 0.61],
    [0.41, 0.54],
    [0.38, 0.47],
    [0.34, 0.41],
    [0.3, 0.35],
];
pub const AVERAGE_ARMOR_ROWS: Rows = [
    [0.83, 0.93],
    [0.81, 0.93],
    [0.86, 0.92],
    [0.78, 0.9],
    [0.73, 0.87],
    [0.65, 0.84],
    [0.58, 0.81],
    [0.51, 0.76],
    [0.42, 0.65],
    [0.35, 0.56],
];

fn reduce(damage: f64, base: f64, cap: f64, cond: f64, nat: f64) -> f64 {
    unity_round(f(damage * f(f(f(base * cond).min(f(cap))) - nat)))
}

/// One table's reduction of `damage` by armour material `material` (an unlisted material reduces by 1).
pub fn table(rows: &Rows, material: f64, damage: f64, cond: f64, nat: f64) -> f64 {
    match idx(material).filter(|m| (1..=10).contains(m)) {
        Some(m) => reduce(damage, rows[m - 1][0], rows[m - 1][1], cond, nat),
        None => reduce(damage, 1.0, 1.0, cond, nat),
    }
}

fn cond_of(piece: Option<&ArmorPiece>, modules: &Modules) -> f64 {
    if modules.condition_based_effectiveness {
        pcaao_alter_armor_reduc_based_on_item_condition(piece, modules.equipment_damage_enhanced)
    } else {
        1.0
    }
}

/// The kind of a blow, for the reduction rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowKind {
    Edged,
    Blunt,
    Unarmed,
}

/// `pcaaoPartKept`: what of 100 the piece over a part keeps from a blow of `kind` (bare: the natural resistance alone).
pub fn pcaao_part_kept(piece: Option<&ArmorPiece>, kind: BlowKind, nat: f64, modules: &Modules) -> f64 {
    let Some(a) = piece else { return unity_round(f(100.0 * f(1.0 - nat))) };
    let rows = match kind {
        BlowKind::Unarmed => &UNARMED_ROWS,
        BlowKind::Blunt => &BLUNT_ROWS,
        BlowKind::Edged => &EDGED_ROWS,
    };
    table(rows, a.material_id, 100.0, cond_of(Some(a), modules), nat)
}

/// `pcaaoNaturalDamageResistance`: endurance x0.002, strength and willpower x0.001 past 50, float32.
pub fn pcaao_natural_damage_resistance(t: &Fighter) -> f64 {
    let mut n = f((t.stats.endurance - 50.0) * f(0.002));
    n = f(n + f((t.stats.strength - 50.0) * f(0.001)));
    f(n + f((t.stats.willpower - 50.0) * f(0.001)))
}

/// `pcaaoPercentageReductionCalculationForMonsters`: a monster's hide where it wears nothing on the struck part.
pub fn pcaao_percentage_reduction_for_monsters(target: &Fighter, damage: f64, blunt: bool, nat: f64) -> f64 {
    let r = |m: f64| unity_round(f(damage * f(f(m) - nat)));
    let c = target.career_index.unwrap_or(f64::NAN);
    let g = enemy_entity_group(c);
    if g == ENEMY_GROUP_ANIMALS {
        r(1.0)
    } else if g == ENEMY_GROUP_UNDEAD {
        if c == 15.0 {
            r(0.8)
        } else {
            r(1.0)
        }
    } else if g == ENEMY_GROUP_HUMANOID {
        if c == 22.0 {
            r(if blunt { 1.21 } else { 0.71 })
        } else if c == 2.0 {
            r(if blunt { 0.66 } else { 1.26 })
        } else {
            r(1.0)
        }
    } else if g == ENEMY_GROUP_DAEDRA {
        if c == 27.0 || c == 31.0 {
            r(0.95)
        } else if c == 25.0 {
            r(if blunt { 1.04 } else { 0.84 })
        } else {
            r(1.0)
        }
    } else if c == 38.0 {
        r(if blunt { 1.4 } else { 1.0 })
    } else if c == 36.0 {
        r(if blunt { 0.6 } else { 0.9 })
    } else {
        r(1.0)
    }
}

/// `SPECIAL_WEAPON_MONSTERS`: the monsters whose natural attack the overhaul strikes as a weapon (not ported: a blow
/// from one returns `None` from [`pcaao_attack_damage`]).
pub const SPECIAL_WEAPON_MONSTERS: [f64; 17] =
    [7.0, 8.0, 12.0, 15.0, 16.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 31.0, 32.0, 33.0, 36.0, 38.0];

/// `pcaaoShieldBlockChanceCalculation`: the shield's base chance on a strong or weak spot, bent by six stats.
pub fn pcaao_shield_block_chance(
    target: &Fighter,
    strong_spot: bool,
    shield_template: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> bool {
    let s = &target.stats;
    let (agi, spd, st, end, wil, luk) =
        (s.agility - 50.0, s.speed - 50.0, s.strength - 50.0, s.endurance - 50.0, s.willpower - 50.0, s.luck - 50.0);
    let (strong, weak) = if shield_template == 109.0 {
        (30.0, 20.0)
    } else if shield_template == 110.0 {
        (35.0, 10.0)
    } else if shield_template == 111.0 {
        (45.0, 5.0)
    } else if shield_template == 112.0 {
        (55.0, -5.0)
    } else {
        (40.0, 0.0)
    };
    let w = if strong_spot { [0.3, 0.3, 0.3, 0.2, 0.1, 0.1] } else { [0.3, 0.2, 0.2, 0.1, 0.1, 0.1] };
    let mut n = f(if strong_spot { strong } else { weak });
    for (d, k) in [agi, spd, st, end, wil, luk].into_iter().zip(w) {
        n = f(n + f(d * f(k)));
    }
    dice100(unity_round(n), rolls())
}

/// One overhaul blow's outcome.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PcaaoBlow {
    pub damage: f64,
    pub notes: Notes,
    /// The struck part, -1 where the core returned before rolling one.
    pub struck_part: f64,
    /// The weapon's poison was inflicted (and cleared).
    pub poisoned: bool,
    /// "This Weapon Is Not Very Effective Against This Creature." is said.
    pub weak_weapon: bool,
    /// The target's shield took the blow.
    pub shield_blocked: bool,
}

/// The options of one blow, as `calculateAttackDamage` hands them to the overhaul.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PcaaoOpts {
    pub damage_mod: f64,
    pub to_hit_mod: f64,
    pub backstab_chance: f64,
    pub player_reflexes: Option<f64>,
}

/// `pcaaoAttackDamage`, the overhaul's whole blow with the equipment's wear left out (its rolls are drawn after the
/// damage is known, so the damage is the JS's either way; with `equipment_damage_enhanced` on the JS wears armour before
/// the reduction reads its condition: hand the worn condition). `blow_share` is a pair's off-hand share
/// (src/combat/twoHands/handsLaw.js offHandDamage). `None` for a blow of a [`SPECIAL_WEAPON_MONSTERS`] monster's natural attack.
#[allow(clippy::too_many_arguments)]
pub fn pcaao_attack_damage(
    attacker: &Fighter,
    target: &Fighter,
    weapon_in: Option<&Weapon>,
    o: &PcaaoOpts,
    modules: &Modules,
    rolls: &mut dyn FnMut() -> f64,
    df_rolls: &mut dyn FnMut() -> f64,
    hooks: &Hooks,
    wraps: Option<&dyn Fn(f64) -> f64>,
    blow_share: Option<&dyn Fn(f64) -> f64>,
) -> Option<PcaaoBlow> {
    let mut out = PcaaoBlow { struck_part: -1.0, ..PcaaoBlow::default() };
    let mut weapon = weapon_in.copied();
    let ai_attacker = !attacker.is_player;
    if ai_attacker {
        if let Some(w) = weapon {
            let avg = int((w.min_damage + w.max_damage) / 2.0);
            let b = attacker.basics.unwrap_or_default();
            if int((b[0].0 + b[0].1) / 2.0) > avg {
                weapon = None;
            }
        }
    }
    let mut mat_req = f(1.0);
    let mut blunt = false;
    let skill_id = match &weapon {
        Some(w) => {
            if modules.soft_material_requirements {
                if target.min_metal_to_hit > w.material {
                    let m = f(target.min_metal_to_hit - w.material);
                    mat_req = if m <= 0.0 { f(1.0) } else { -f(f(m * f(0.2)).min(f(0.9)) - 1.0) };
                }
            } else if target.min_metal_to_hit > w.material {
                out.notes.ineffective = true;
                out.damage = 0.0;
                return Some(out);
            }
            if w.skill == sk::BLUNT_WEAPON {
                blunt = true;
            }
            w.skill
        }
        None => sk::HAND_TO_HAND,
    };
    let mut chance = f(attacker.skill(skill_id) * f(1.5)).ceil();
    let mut crit_success = false;
    let mut crit_mult = f(1.0);
    if modules.critical_strikes_increase_damage {
        crit_success = pcaao_critical_strike(attacker, rolls);
        if crit_success {
            let crit = attacker.skill(sk::CRITICAL_STRIKE);
            crit_mult = f(f(int(crit / 5.0) * f(0.05)) + 1.0);
            chance += int(crit / 4.0);
            out.notes.critical = true;
        }
    }
    let mut damage_mods = 0.0;
    let mut backstab = 0.0;
    if attacker.is_player {
        damage_mods += o.damage_mod;
        chance += o.to_hit_mod;
        let prof = pcaao_proficiency_modifiers(attacker, weapon.as_ref());
        damage_mods += prof.damage_mod;
        chance += prof.to_hit_mod;
        let racial = pcaao_racial_modifiers(attacker, weapon.as_ref());
        damage_mods += racial.damage_mod;
        chance += racial.to_hit_mod;
        backstab = o.backstab_chance;
        chance += backstab;
    }
    let part = pcaao_struck_body_part(rolls());
    out.struck_part = part;
    let mut damage = 0.0;
    let mut unarmed = false;
    let mut weapon_attack = false;
    let backstab_of = |d: f64, rolls: &mut dyn FnMut() -> f64, notes: &mut Notes| {
        let after = super::stock::backstab_damage(d, backstab, rolls).0;
        if d > 0.0 && after == d * 3.0 {
            notes.backstab = true;
        }
        after
    };
    if skill_id == sk::HAND_TO_HAND {
        unarmed = true;
        if attacker.is_player || attacker.is_class_enemy() {
            if pcaao_successful_hit(attacker, target, chance, part, rolls, modules, &mut out.notes) {
                out.notes.hit = true;
                damage = pcaao_hand_to_hand_attack_damage(
                    attacker,
                    target,
                    damage_mods,
                    attacker.is_player,
                    rolls,
                    hooks,
                    wraps,
                );
                damage = backstab_of(damage, rolls, &mut out.notes);
            }
        } else {
            if SPECIAL_WEAPON_MONSTERS.contains(&attacker.career_index.unwrap_or(f64::NAN)) {
                return None;
            }
            let b = attacker.basics.unwrap_or_default();
            let reflexes = o.player_reflexes.or(if target.is_player { target.reflexes } else { None }).unwrap_or(2.0);
            let gate = 50.0 - 10.0 * (reflexes - 2.0);
            for (min, max) in b {
                if (df_rolls() % 100.0) < gate
                    && min > 0.0
                    && pcaao_successful_hit(attacker, target, chance, part, rolls, modules, &mut out.notes)
                {
                    out.notes.hit = true;
                    damage += range(min, max, rolls);
                }
            }
            if damage >= 1.0 {
                damage = pcaao_hand_to_hand_attack_damage(attacker, target, damage, false, rolls, hooks, None);
            }
        }
    } else if let Some(w) = &weapon {
        weapon_attack = true;
        chance += pcaao_weapon_to_hit(w);
        if modules.role_play_realism_archery {
            chance = (hooks.adjust_hit)(chance);
        }
        if pcaao_successful_hit(attacker, target, chance, part, rolls, modules, &mut out.notes) {
            out.notes.hit = true;
            damage = pcaao_weapon_attack_damage(attacker, target, damage_mods, w, rolls, modules, hooks);
            damage = backstab_of(damage, rolls, &mut out.notes);
        }
        if damage > 0.0 && w.poison_type != -1.0 {
            out.poisoned = true;
        }
    }
    damage = damage.max(0.0);
    if crit_success {
        damage = unity_round(f(damage * crit_mult));
    }
    let pre = f(damage);
    damage = unity_round(f(damage * mat_req));
    let post = f(damage);
    if modules.soft_material_requirements && attacker.is_player && pre > 0.0 && f(post / pre) <= f(0.45) {
        out.weak_weapon = true;
    }
    let nat = pcaao_natural_damage_resistance(target);
    if let Some(sh) = &target.shield {
        let strong = sh.covers.contains(&part);
        out.shield_blocked = pcaao_shield_block_chance(target, strong, sh.template_index, rolls);
        if out.shield_blocked {
            let shield_reduced =
                table(&AVERAGE_SHIELD_ROWS, sh.piece.material_id, 100.0, cond_of(Some(&sh.piece), modules), nat);
            let under = struck_piece(target, part);
            let under_reduced = match under {
                Some(a) => table(&AVERAGE_ARMOR_ROWS, a.material_id, 100.0, cond_of(Some(a), modules), nat),
                None => unity_round(f(100.0 * f(1.0 - nat))),
            };
            out.shield_blocked = shield_reduced <= under_reduced;
        }
    }
    if modules.condition_based_effectiveness && attacker.is_player {
        if let Some(w) = &weapon {
            damage = pcaao_alter_damage_based_on_wep_condition(
                damage,
                blunt,
                w.condition_pct,
                modules.equipment_damage_enhanced,
            );
        }
    }
    if damage < 1.0 {
        out.damage = damage;
        return Some(out);
    }
    let reduce_unarmed = |damage: f64| -> f64 {
        if out.shield_blocked {
            let sh = target.shield.as_ref().map(|s| s.piece);
            let m = sh.map_or(1.0, |p| p.material_id);
            return table(&SHIELD_UNARMED_ROWS, m, damage, cond_of(sh.as_ref(), modules), nat);
        }
        match struck_piece(target, part) {
            Some(a) => table(&UNARMED_ROWS, a.material_id, damage, cond_of(Some(a), modules), nat),
            None => unity_round(f(damage * f(1.0 - nat))),
        }
    };
    let reduce_weapon = |damage: f64, w: &Weapon| -> f64 {
        let blunt = w.skill == sk::BLUNT_WEAPON;
        if out.shield_blocked {
            let sh = target.shield.as_ref().map(|s| s.piece);
            let m = sh.map_or(1.0, |p| p.material_id);
            let rows = if blunt { &SHIELD_BLUNT_ROWS } else { &SHIELD_EDGED_ROWS };
            return table(rows, m, damage, cond_of(sh.as_ref(), modules), nat);
        }
        match struck_piece(target, part) {
            Some(a) => {
                let rows = if blunt { &BLUNT_ROWS } else { &EDGED_ROWS };
                table(rows, a.material_id, damage, cond_of(Some(a), modules), nat)
            }
            None => unity_round(f(damage * f(1.0 - nat))),
        }
    };
    let reduced = if !target.is_player && target.is_monster() {
        let struck = out.shield_blocked || struck_piece(target, part).is_some();
        if !struck {
            pcaao_percentage_reduction_for_monsters(target, damage, blunt, nat)
        } else if unarmed {
            reduce_unarmed(damage)
        } else if weapon_attack {
            weapon.as_ref().map_or(damage, |w| reduce_weapon(damage, w))
        } else {
            damage
        }
    } else if unarmed {
        reduce_unarmed(damage)
    } else if weapon_attack {
        weapon.as_ref().map_or(damage, |w| reduce_weapon(damage, w))
    } else {
        damage
    };
    out.damage = match blow_share {
        Some(s) if reduced > 0.0 => s(reduced),
        _ => reduced,
    };
    Some(out)
}

fn struck_piece(target: &Fighter, part: f64) -> Option<&ArmorPiece> {
    idx(part).and_then(|i| target.armor.get(i)).and_then(|a| a.as_ref())
}
