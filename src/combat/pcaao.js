// ═══════════════════════════════════════════════════════════════════
// PCO1 - PHYSICAL COMBAT AND ARMOR OVERHAUL v1.44, THE MOD, 1:1
// (2026-09-12, Mac: "I want to implement this as our next integrated
// mod. The goal is 1:1 with complete parity").
//
// Kirk.O's Physical Combat And Armor Overhaul (Nexus; source
// github.com/magicono43/DFU-Mod_Physical-Combat-And-Armor-Overhaul)
// for Daggerfall Unity 1.1.1. THE LAW HERE IS THE SHIPPED v1.44 .dfmod
// Mac handed over, decompiled (ILSpy 8.2) - the repository's last
// single-file source is v1.40 and the DLL carries four versions of
// changes past it (the silver-weakness six, the VCEH mirror, the
// second and third monster damage pairs, the Ring of Namira dispatch).
// The v1.40 source names what the decompiler numbered (an enum member,
// a skill), and every method below cites the C# it restates by name.
//
// ── WHAT THE MOD IS ─────────────────────────────────────────────
//
// A MonoBehaviour that REPLACES FormulaHelper's combat formulas through
// FormulaHelper.RegisterOverride, one override per module switch:
//
//   equipmentDamageEnhanced   -> DamageEquipment (the mod's own
//                                "Believable Equipment Characteristics
//                                And Durability")
//   fadingEnchantedItems      -> a flag DamageEquipment reads: the
//                                PLAYER's enchanted gear is DESTROYED on
//                                breaking (LowerCondition with the item
//                                collection to remove it from)
//   fixedStrengthDamageModifier -> DamageModifier: (STR-50)/10, not /5
//   armorHitFormulaRedone     -> CalculateAttackDamage and every hit
//                                helper (the module that IS the overhaul:
//                                armour reduces damage instead of hit
//                                chance, skills decide the hit)
//   criticalStrikesIncreaseDamage, conditionBasedEffectiveness,
//   softMaterialRequirements  -> flags the overhaul reads; each is
//                                DEPENDENT on the module above it and
//                                stands down when that one is off,
//                                exactly as InitMod decides
//   + Roleplay Realism's archery (AdjustWeaponHitChanceMod /
//     AdjustWeaponAttackDamage), registered when THAT mod's
//     advancedArchery switch is on; and Ralzar's Meaner Monsters
//     (Kirk.O's edit), applied when that mod is loaded -
//     pcaaoMeanerMonsters.js. The port has no mod list, so both read
//     those mods' own switches on the Mods pane (MM1).
//
// ── HOW IT LANDS HERE ───────────────────────────────────────────
//
// combat/formulas.js grew DFU's RegisterOverride: a registry the three
// members the mod overrides (damageModifier, damageEquipment,
// calculateAttackDamage's CORE) consult first. installPcaao()
// registers this module's three (systems/worldTick.js calls it, and
// every host loads worldTick), and each registered arm reads the
// module switches LIVE and declines (returns undefined) when its
// module is off - so the Mods pane's switches apply without a restart,
// where DFU's need one. The port's tail of calculateAttackDamage
// (concealment, the Strikes payload, the Ring of Namira's struck
// hook, the HUD report - DISC10-D: the racial hit hook left for the
// strike sites) is DFU's CALLERS' work and
// runs after either core, as it does after either FormulaHelper.
//
// ── WHAT IS KEPT BUG FOR BUG ────────────────────────────────────
//
// Unity's Mathf.Round rounds half to EVEN (unityRound), and every
// float the C# computes is a float32 (Math.fround at each step), so a
// .5 lands where the mod's lands. Four Mathf.Clamp calls whose result
// the C# DISCARDS: three of them (the natural resistance's +-0.2, the
// critical strike's luck term, the shield chances) are discarded here
// too. The fourth, the hit chance's 3..97, is APPLIED - a RECORDED
// DEPARTURE (Ledger A, the PCO1 row; DISC19-D, Mac's call 2026-09-24):
// unclamped, a mid-skill character landed 0 blows in 2000 on a Vampire
// or a Lich, with no word said (pcaaoSuccessfulHit below). C# integer
// division truncates toward zero, and where an
// operand can be negative (a stat below 50, a level difference) the
// port truncates too. Random.Range(a, b) is b-exclusive; DFRandom.rand
// % 100 is the monster attack gate's own generator.
//
// What is NOT carried, and why: the two events the mod mirrors from the
// "Vanilla Combat Event Handler" mod (OnAttackDamageCalculated,
// OnSavingThrow) exist only to relay to OTHER mods and have no consumer
// here; the Debug.LogFormat of the soft-material multiplier is a Unity
// console line. Recorded in Combat-Arc PCO1.
// ═══════════════════════════════════════════════════════════════════

import { modSetting, modSettingIfDeclared } from '../systems/modSettings.js';
import { liveStat, steadyLuck } from '../systems/statMods.js';
import { skillValue, SKILLS } from '../systems/skills.js';
import { RACES } from '../systems/races.js';
import { SPECIAL_ABILITY_BITS } from '../systems/specialAdvantages.js';
import { WEAPONS, weaponMinDamage, weaponMaxDamage, weaponSkillUsed } from '../characters/weapons.js';
import {
  equipTableOf,
  lowerCondition,
  blowWear,
  slotForBodyPart,
  EQUIP_SLOTS,
  weaponProficiencyFlag,
} from '../systems/equip.js';
import {
  ARMOR_MATERIAL,
  MATERIAL_FAMILY,
  SHIELD_PARTS,
  familyOfNative,
  isPlate,
  isShieldTemplate,
  itemArmorValue,
} from '../systems/armorMaterials.js';
import { MAIL_GLOVES_TEMPLATE, rriNativeMaterialValue } from '../systems/roleplayRealismItems/rriItems.js';
import { conditionPercentage, itemLongName, shownItemName } from '../systems/item/itemInfo.js'; // L10N3e: and the short name, as shown
import { effectiveUnitWeightInKg } from '../systems/inventory.js';
import { templateByIndex } from '../systems/item/itemTemplates.js';
import { enchantChanceToHitMod, isEnchantedItem, entityImprovedAdrenalineRush } from '../systems/enchantments.js';
import { blindToHit } from '../systems/spell/potionEffects.js';
import { stampedTier } from '../systems/rarityTier.js'; // RARE-BREAK1: a piece off the rarity ladder, which the fading rule leaves alone (the leaf - RF1: no formula reads the ladder)
import {
  entityEnchantArmorMod,
  entityArmorPoints,
  entitySupport,
  weaponDamageMods,
  weaponBlowMods,
  weaponRollWithGear,
} from '../systems/entityMods.js'; // RF1: the enchantment channels and the port's points (AUDIT SET P-M1: read apart) (SET2: and the weapon's own and the blow's, read here too)
import { getItemHands, ITEM_HANDS } from '../characters/equipTable.js';
import { createWeapon } from './enemyEquipment.js';
import { clawMetalDamage } from './clawMetal.js'; // BAL6-GAUNTLETS: the beast's claws take its gauntlets' metal
import {
  registerFormulaOverride,
  handToHandMinDamage,
  handToHandMaxDamage,
  WEAPON_MATERIAL_MODIFIER,
  enemyEntityGroup,
  careerAttackModifier,
  ENEMY_GROUPS,
  dice100,
  materialIneffectiveText,
  backstabDamage,
  damageEquipment, // WEAR-VANILLA: DFU's DamageEquipment, the core's wear while the wear module is off
  silverDoubles, // RVN2: a Silver-scarred revenant's double gone, in this core as in the stock's
  noteBlowStep,
  heavyRollNoted,
  grazeNoted,
} from './formulas.js';
import { meanerMonstersOn } from './pcaaoMeanerMonsters.js';
import { hitChanceWithHeroAccuracy } from './heroAccuracy.js';
import { isFoeBlowAtPlayer, landsPastDodging } from './dodgeRoll.js';
import { evasiveGraze, temperedTurns } from './supportGuard.js';
import { ruthlessShare } from './criticalMight.js';
import { noteArmourCut } from './hitBeforeArmour.js';
import {
  RR_VENDOR,
  rrAdjustWeaponHitChanceMod,
  rrAdjustWeaponAttackDamage,
} from '../systems/roleplayRealism/rrRealism.js'; // AUDIT 68 S08-pcaao-archery-duplicate: RR's two archery members, one export

export { MEANER_MONSTERS, meanerMonstersRow, meanerMonstersOn } from './pcaaoMeanerMonsters.js';

// ── the vendor key, the manifest's own names ──────────────────────
export const PCAAO_VENDOR = 'pcaao';
export const PCAAO_VERSION = '1.44';

/** Unity's Mathf.Round: half to EVEN. Mathf.Round(2.5f) is 2 and
 *  Mathf.Round(3.5f) is 4; JS Math.round would say 3 and 4. */
export function unityRound(x) {
  const f = Math.floor(x);
  const d = x - f;
  if (d < 0.5) return f;
  if (d > 0.5) return f + 1;
  return f % 2 === 0 ? f : f + 1;
}
const F = Math.fround; // every C# float here is a float32
/** `(int)x` on a double or float: truncation toward zero. */
const int = (x) => Math.trunc(x);
/** Random.Range(min, max + 1) - the C#'s inclusive integer roll. */
const range = (min, max, rolls) => min + Math.floor(rolls() * (max + 1 - min));
/** Random.Range(0, n): n-EXCLUSIVE, and Unity answers min when n <= 0. */
const rangeExclusive = (n, rolls) => (n <= 0 ? 0 : Math.floor(rolls() * n));

// ── THE MODULE SWITCHES (Awake + InitMod) ─────────────────────────
/** InitMod's dependency ladder, as it decides the *ModuleCheck
 *  statics: fading needs enhanced equipment damage; the critical,
 *  condition and soft-material modules need the redone armour formula.
 *  `Enabled` is the port's - DFU enables a mod by listing it. `read` is
 *  the Mods pane's store by default; a test hands in its own. */
export function pcaaoModules(read = (k) => modSetting(PCAAO_VENDOR, k), other = modSettingIfDeclared) {
  const enabled = !!read('Enabled');
  const on = (k) => enabled && !!read(k);
  const equipmentDamageEnhanced = on('equipmentDamageEnhanced');
  const armorHitFormulaRedone = on('armorHitFormulaRedone');
  return Object.freeze({
    enabled,
    equipmentDamageEnhanced,
    fadingEnchantedItems: equipmentDamageEnhanced && on('fadingEnchantedItems'),
    fixedStrengthDamageModifier: on('fixedStrengthDamageModifier'),
    armorHitFormulaRedone,
    criticalStrikesIncreaseDamage: armorHitFormulaRedone && on('criticalStrikesIncreaseDamage'),
    conditionBasedEffectiveness: armorHitFormulaRedone && on('conditionBasedEffectiveness'),
    softMaterialRequirements: armorHitFormulaRedone && on('softMaterialRequirements'),
    // MM1 (Mac: no compatibility switches between mods): the two arms
    // Awake derives from OTHER mods - `GetMod("RoleplayRealism")` and
    // its `advancedArchery`, `GetMod("Meaner Monsters")` - read those
    // mods' own switches through `other`; a mod the port has not
    // vendored answers undefined, as one DFU has not loaded does.
    // AUDIT 68 S08-pcaao-rr-archery-dead-vendor-key: RR is vendored as
    // RR_VENDOR ('roleplay-realism'); the old 'roleplayRealism' key was
    // never declared, so the arm was dead. Loaded (Enabled) first, then
    // its switch, as Awake reads them.
    rolePlayRealismArchery: enabled && !!other(RR_VENDOR, 'Enabled') && !!other(RR_VENDOR, 'advancedArchery'),
    meanerMonsters: enabled && meanerMonstersOn(read, other),
  });
}

// ── entity readers, in the C#'s names ──────────────────────────────
const isPlayer = (e) => !!e?.isPlayer;
const isMonster = (e) => !!e && !e.isPlayer && e.isClass === false; // EntityTypes.EnemyMonster
const isClassEnemy = (e) => !!e && !e.isPlayer && e.isClass === true; // EntityTypes.EnemyClass
const stat = (e, k) => liveStat(e, k);
const skill = (e, id) => skillValue(e, id);
const hasAbility = (career, flag) => ((career?.abilityFlagsAndSpellPointsBitfield ?? 0) & flag) === flag;
const struckSlotItem = (e, part) => {
  const slot = slotForBodyPart(part);
  return slot !== EQUIP_SLOTS.None ? (equipTableOf(e)[slot] ?? null) : null;
};
const isShield = (item) => item?.group === 'Armor' && isShieldTemplate(item?.templateIndex);
/** The left hand's SHIELD, else null. THE SIXTH DEPARTURE (TWO-HANDS-SHIELD, 2026-10-17,
 *  bible/05-Combat/Physical-Combat-Overhaul.md): the C# takes whatever the hand holds
 *  (`ItemEquipTable.GetItem(EquipSlots.LeftHand)`) and never asks IsShield, so a weapon there - one waiting for H, or a
 *  pair's off weapon - rolled the shield's block at its weak spot, and an iron one (GetMaterialArmorValue reads its
 *  material 0 as leather's 3) blocked as a leather shield. A shield is DaggerfallUnityItem.GetIsShield (`isShield`). */
const leftHandShield = (e) => {
  const it = equipTableOf(e)[EQUIP_SLOTS.LeftHand] ?? null;
  return isShield(it) ? it : null;
};
const isArmorGroup = (item) => item?.group === 'Armor';
const nativeMaterial = (item) => item?.material ?? 0;
const weaponSkillOf = (weapon) => weaponSkillUsed(weapon?.templateIndex) ?? SKILLS.HandToHand;
const materialModifier = (weapon) => WEAPON_MATERIAL_MODIFIER[weapon?.material] ?? 0; // GetWeaponMaterialModifier
/** The mod's `item.shortName`, which DFU mints in the player's language
 *  (DaggerfallUnityItem.cs:551, :602). L10N3e: the port's item keeps its
 *  canonical name, so the warnings carry it as shown (shownItemName). */
const shortName = (item) => shownItemName(item) ?? templateByIndex(item?.templateIndex)?.name ?? 'Item';

/** shieldBlockSuccess - the mod's static, written by the overhaul's
 *  CalculateAttackDamage (or by DamageEquipment itself when the
 *  overhaul is off) and read by the reductions that follow. */
let shieldBlockSuccess = false;
export const _shieldBlockSuccess = () => shieldBlockSuccess;

// ── DamageModifier ────────────────────────────────────────────────
/** `(int)Mathf.Floor((strength - 50) / 10f)` - ten points a point,
 *  "fixes a bug in DFU 0.10.21, the strength modifier for damage is
 *  double what classic had". The overhaul's OWN damage always uses
 *  this (the class's static), whatever the module switch says; the
 *  switch decides whether FormulaHelper's callers get it too. */
export const pcaaoDamageModifier = (strength) => Math.floor((strength - 50) / 10);

// ── CalculateSwingModifiers / Proficiency / Racial ─────────────────
/** The swing table is DFU's own (StrikeUp -4/+10, DownRight -2/+5,
 *  DownLeft +2/-5, Down +4/-10): the callers' damageMod/toHitMod. */

/** CalculateProficiencyModifiers: `ExpertProficiencies &
 *  weapon.GetWeaponSkillUsed()`, then a STAT-DRIVEN bonus per weapon
 *  skill (DFU's is level-driven). Integer divisions of stats >= 0. */
export function pcaaoProficiencyModifiers(attacker, weapon) {
  const mods = { damageMod: 0, toHitMod: 0 };
  const expert = ((attacker.career?.weaponArmorShieldsBitfield ?? 0) >>> 16) & 0x3f;
  const S = (k) => stat(attacker, k);
  if (weapon) {
    if ((expert & weaponProficiencyFlag(weapon)) !== 0) {
      switch (weaponSkillOf(weapon)) {
        case SKILLS.Archery:
          mods.damageMod = int(S('strength') / 25) + int(S('agility') / 25) + 1;
          mods.toHitMod = int(S('agility') / 8) + int(S('speed') / 20) + int(S('luck') / 20);
          break;
        case SKILLS.Axe:
          mods.damageMod = int(S('strength') / 20) + int(S('agility') / 33) + 1;
          mods.toHitMod = int(S('strength') / 11) + int(S('agility') / 11) + int(S('luck') / 22);
          break;
        case SKILLS.BluntWeapon:
          mods.damageMod = int(S('strength') / 20) + int(S('endurance') / 33) + 1;
          mods.toHitMod = int(S('strength') / 10) + int(S('agility') / 16) + int(S('luck') / 16);
          break;
        case SKILLS.LongBlade:
          mods.damageMod = int(S('agility') / 20) + int(S('strength') / 33) + 1;
          mods.toHitMod = int(S('agility') / 8) + int(S('speed') / 20) + int(S('luck') / 20);
          break;
        case SKILLS.ShortBlade:
          mods.damageMod = int(S('agility') / 25) + int(S('speed') / 25) + 1;
          mods.toHitMod = int(S('agility') / 10) + int(S('speed') / 14) + int(S('luck') / 18);
          break;
        default:
          break;
      }
    }
  } else if ((expert & 4) !== 0) {
    // ProficiencyFlags.HandToHand
    mods.damageMod =
      int(S('strength') / 50) + int(S('endurance') / 50) + int(S('agility') / 50) + int(S('speed') / 50) + 1;
    mods.toHitMod =
      int(S('agility') / 22) +
      int(S('speed') / 22) +
      int(S('strength') / 22) +
      int(S('endurance') / 22) +
      int(S('luck') / 22);
  }
  return mods;
}

/** CalculateRacialModifiers: per race, per weapon skill, stat-driven -
 *  and the ELSE-IF ladders are the C#'s (a Dark Elf with a short blade
 *  takes the second arm, an Argonian with anything but a short blade
 *  takes nothing). Weaponless: Khajiit and Nord. */
export function pcaaoRacialModifiers(attacker, weapon, player) {
  const mods = { damageMod: 0, toHitMod: 0 };
  const S = (k) => stat(attacker, k);
  const race = player?.raceId ?? attacker.raceId;
  if (weapon) {
    const ws = weaponSkillOf(weapon);
    switch (race) {
      case RACES.Argonian:
        if (ws === SKILLS.ShortBlade) {
          mods.damageMod = int(S('agility') / 33) + int(S('speed') / 33);
          mods.toHitMod = int(S('agility') / 16) + int(S('speed') / 33) + int(S('luck') / 33);
        }
        break;
      case RACES.DarkElf:
        if (ws === SKILLS.LongBlade) {
          mods.damageMod = int(S('agility') / 25) + int(S('strength') / 25);
          mods.toHitMod = int(S('agility') / 25) + int(S('speed') / 33) + int(S('luck') / 33);
        } else if (ws === SKILLS.ShortBlade) {
          mods.damageMod = int(S('agility') / 50) + int(S('speed') / 50);
          mods.toHitMod = int(S('agility') / 33) + int(S('speed') / 33) + int(S('luck') / 33);
        }
        break;
      case RACES.Khajiit:
        if (ws === SKILLS.ShortBlade) {
          mods.damageMod = int(S('agility') / 33) + int(S('speed') / 50);
          mods.toHitMod = int(S('agility') / 20) + int(S('speed') / 33) + int(S('luck') / 50);
        }
        break;
      case RACES.Nord:
        if (ws === SKILLS.Axe) {
          mods.damageMod = int(S('strength') / 16) + int(S('agility') / 33);
          mods.toHitMod = int(S('strength') / 33) + int(S('agility') / 33) + int(S('luck') / 33);
        } else if (ws === SKILLS.BluntWeapon) {
          mods.damageMod = int(S('strength') / 25) + int(S('endurance') / 25);
          mods.toHitMod = int(S('strength') / 25) + int(S('agility') / 33) + int(S('luck') / 33);
        }
        break;
      case RACES.Orc:
        // Orcs swing on strength and endurance, never on agility: the Nord's axe and blunt rows with Endurance in
        // Agility's place.
        if (ws === SKILLS.Axe) {
          mods.damageMod = int(S('strength') / 16) + int(S('endurance') / 33);
          mods.toHitMod = int(S('strength') / 33) + int(S('endurance') / 33) + int(S('luck') / 33);
        } else if (ws === SKILLS.BluntWeapon) {
          mods.damageMod = int(S('strength') / 25) + int(S('endurance') / 25);
          mods.toHitMod = int(S('strength') / 25) + int(S('endurance') / 33) + int(S('luck') / 33);
        }
        break;
      case RACES.Redguard:
        if (ws === SKILLS.LongBlade) {
          mods.damageMod = int(S('agility') / 33) + int(S('strength') / 50);
          mods.toHitMod = int(S('agility') / 10) + int(S('speed') / 25) + int(S('luck') / 25);
        } else if (ws === SKILLS.BluntWeapon) {
          mods.damageMod = int(S('strength') / 33) + int(S('endurance') / 33);
          mods.toHitMod = int(S('strength') / 20) + int(S('agility') / 25) + int(S('luck') / 33);
        } else if (ws === SKILLS.Axe) {
          mods.damageMod = int(S('strength') / 16) + int(S('agility') / 33);
          mods.toHitMod = int(S('strength') / 33) + int(S('agility') / 33) + int(S('luck') / 33);
        } else if (ws === SKILLS.Archery) {
          mods.damageMod = int(S('strength') / 50) + int(S('agility') / 50);
          mods.toHitMod = int(S('agility') / 25) + int(S('speed') / 33) + int(S('luck') / 33);
        }
        break;
      case RACES.WoodElf:
        if (ws === SKILLS.ShortBlade) {
          mods.damageMod = int(S('agility') / 33) + int(S('speed') / 50);
          mods.toHitMod = int(S('agility') / 20) + int(S('speed') / 33) + int(S('luck') / 50);
        } else if (ws === SKILLS.Archery) {
          mods.damageMod = int(S('strength') / 25) + int(S('agility') / 25);
          mods.toHitMod = int(S('agility') / 10) + int(S('speed') / 25) + int(S('luck') / 25);
        }
        break;
      default:
        break;
    }
  } else if (race === RACES.Khajiit) {
    mods.damageMod = int(S('strength') / 33) + int(S('endurance') / 33) + int(S('agility') / 50) + int(S('speed') / 50);
    mods.toHitMod =
      int(S('agility') / 25) +
      int(S('speed') / 50) +
      int(S('strength') / 50) +
      int(S('endurance') / 50) +
      int(S('luck') / 50);
  } else if (race === RACES.Nord) {
    mods.damageMod = int(S('strength') / 33) + int(S('endurance') / 50);
  }
  return mods;
}

// ── the hit ───────────────────────────────────────────────────────
/** CalculateWeaponToHit: material modifier x2 + 2 ("that daedric sword
 *  will now give +14 to the wielder's hit chance, instead of +60"). */
export const pcaaoWeaponToHit = (weapon) => materialModifier(weapon) * 2 + 2;

/** CalculateArmorToHit: the struck part's ArmorValues entry, then the
 *  PLAYER reads `100 - Increased - Decreased` whatever the part, and a
 *  CLASS enemy reads a flat 60. A monster keeps its part's value.
 *  The port's armour points (an armour affix's, a set's) are not here: under this core armour takes its share off the
 *  damage, never the chance to be hit, and so do they (pcaaoArmorPointsReduction). The mod's own two channels keep the
 *  mod's own sign. */
export function pcaaoArmorToHit(target, struckBodyPart) {
  let result = 0;
  const values = target.armorValues ?? [];
  if (struckBodyPart <= values.length) result = values[struckBodyPart] ?? 0;
  if (isPlayer(target)) result = 100 - entityEnchantArmorMod(target);
  else if (isClassEnemy(target)) result = 60;
  return result;
}

/** CalculateAdrenalineRushToHit: below a SIXTH of max health (DFU's is
 *  an eighth), +8 or +12 improved (DFU's +5/+8). */
export function pcaaoAdrenalineRushToHit(attacker, target) {
  let mod = 0;
  const rushing = (e) =>
    hasAbility(e.career, SPECIAL_ABILITY_BITS.adrenalineRush) && (e.health ?? 0) < int((e.maxHealth ?? 0) / 6);
  if (rushing(attacker)) mod += entityImprovedAdrenalineRush(attacker) ? 12 : 8;
  if (rushing(target)) mod -= entityImprovedAdrenalineRush(target) ? 12 : 8;
  return mod;
}

/** CalculateStatDiffsToHit: luck/10, agility/4, speed/8 - and the
 *  target's luck above 50 costs the attacker, rounded (half to even). */
export function pcaaoStatDiffsToHit(attacker, target) {
  return (
    int((stat(attacker, 'luck') - stat(target, 'luck')) / 10) +
    int((stat(attacker, 'agility') - stat(target, 'agility')) / 4) +
    int((stat(attacker, 'speed') - stat(target, 'speed')) / 8) -
    unityRound(F((stat(target, 'luck') - 50) / 10))
  );
}

/** CalculateSkillsToHit: dodging halved (DFU quarters it), and WITHOUT
 *  the critical-strike module the classic crit roll - the player's at
 *  crit/3 for +crit/3, a monster's at crit for +crit/10.
 *  BAL2 (bible/05-Combat/Balance-Arc.md section 4): A DEPARTURE - one roll for every striker, the player's: crit/3 for
 *  +crit/3 (a monster's every-blow roll for a tenth was a nudge the player's own third outclassed).
 *  A foe's blow at a player takes no Dodging here: it rolls past the player's Dodging after the clamp (dodgeRoll.js). */
export function pcaaoSkillsToHit(attacker, target, rolls, modules, notes = null) {
  let mod = isFoeBlowAtPlayer(attacker, target) ? 0 : -int(skill(target, SKILLS.Dodging) / 2);
  if (!modules.criticalStrikesIncreaseDamage) {
    const crit = skill(attacker, SKILLS.CriticalStrike);
    if (dice100(int(crit / 3), rolls())) {
      mod += int(crit / 3);
      if (notes) notes.critical = true;
    } // BAL2: every striker's
  }
  return mod;
}

/** CalculateAdjustmentsToHit: the biography's avoid-hit against the
 *  player, +50 for a MONSTER target, -50 always - so a monster nets 0
 *  where DFU's +40 nets -10. */
export function pcaaoAdjustmentsToHit(target) {
  let mod = 0;
  if (isPlayer(target)) mod -= target.biographyAvoidHitMod ?? 0;
  if (isMonster(target)) mod += 50;
  return mod - 50;
}

/** CalculateSuccessfulHit: the seven terms summed, `Mathf.Clamp(num,
 *  3, 97)`, then Dice100.
 *
 *  DISC19-D (Discord, "In a dungeon that I cant hurt enemy's"; Mac's
 *  call 2026-09-24, option 1): THE CLAMP IS APPLIED. The mod's C#
 *  computes it and never assigns it, so a -10 was a certain miss - and
 *  with a monster's Dodging at 5 x level + 30 (halved), a skill-30
 *  character with steel landed 0 blows in 2000 on a Vampire or a Lich
 *  and was never told why: the mod's soft-material rule replaces
 *  DFU's "ineffective" refusal. Every blow now lands 3 in 100 at worst
 *  and misses 3 in 100 at best - DFU's own FormulaHelper clamp, which
 *  the stock core applies (formulas.js calculateSuccessfulHit), and the
 *  one the mod's author wrote. A RECORDED DEPARTURE from the mod
 *  (Ledger A, the PCO1 row); both directions ride this function, so a
 *  monster's certain hit on the player misses 3 in 100 too. */
export const PCAAO_HIT_CHANCE_MIN = 3;
export const PCAAO_HIT_CHANCE_MAX = 97;
export function pcaaoSuccessfulHit(attacker, target, chanceToHitMod, struckBodyPart, rolls, modules, notes = null) {
  if (!attacker || !target) return false;
  const chance =
    chanceToHitMod +
    pcaaoArmorToHit(target, struckBodyPart) +
    pcaaoAdrenalineRushToHit(attacker, target) +
    pcaaoBonusToHit(attacker, target) +
    enchantChanceToHitMod(attacker) -
    blindToHit(attacker) + // a potion's Blind, beside the striker's own modifier as in the stock core
    pcaaoStatDiffsToHit(attacker, target) +
    pcaaoSkillsToHit(attacker, target, rolls, modules, notes) +
    pcaaoAdjustmentsToHit(target);
  const clampedChance = Math.max(PCAAO_HIT_CHANCE_MIN, Math.min(PCAAO_HIT_CHANCE_MAX, chance));
  // not the mod's: a foe built against a high-level player misses it less often
  const heroChance = hitChanceWithHeroAccuracy(attacker, target, clampedChance, PCAAO_HIT_CHANCE_MAX);
  const roll = rolls();
  // not the mod's: a foe's blow at a player that would land can be dodged or graze, by the player's Dodging
  if (isFoeBlowAtPlayer(attacker, target))
    return landsPastDodging(heroChance, skill(target, SKILLS.Dodging), roll, notes, evasiveGraze(target));
  return dice100(heroChance, roll);
}

/** CalculateStruckBodyPart: the mod's twenty-slot table - feet likelier
 *  than the head, legs likelier than the hands. */
export const PCAAO_BODY_PARTS = Object.freeze([0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 5, 6, 6]);
export const pcaaoStruckBodyPart = (roll01) => PCAAO_BODY_PARTS[Math.floor(roll01 * PCAAO_BODY_PARTS.length)];

/** CriticalStrikeHandler: luck's term `Mathf.Floor((luck - 50) / 25f)`,
 *  its `Mathf.Clamp(num, -2, 2)` computed and discarded; the player rolls crit / (4 - luckTerm),
 *  a monster crit / (5 - luckTerm).
 *  BAL2 (bible/05-Combat/Balance-Arc.md section 4): A DEPARTURE - every striker rolls the player's crit / (4 - luckTerm):
 *  a foe's Critical Strike is the same skill as the player's and lands as often.
 *  The divisor never goes below 1: Luck past 100 would otherwise reach 4 - 4 and divide by nothing.
 *  A spell's or a potion's Luck counts only up to 100 here (steadyLuck). */
export function pcaaoCriticalStrike(attacker, rolls) {
  const luckTerm = Math.floor(F((steadyLuck(attacker) - 50) / 25));
  const crit = skill(attacker, SKILLS.CriticalStrike);
  return dice100(int(crit / critLuckDivisor(luckTerm)), rolls()); // BAL2: one roll for every striker
}

/** The crit roll's divisor, 4 - the Luck term, never below 1. @param {number} luckTerm */
export const critLuckDivisor = (luckTerm) => Math.max(1, 4 - luckTerm);

// ── damage ────────────────────────────────────────────────────────
/** The enemy group a blow on `target` reads its striker's Bonus to Hit and Phobia against: a player and a class foe
 *  (a Knight, a Nightblade) are humanoid, any other foe takes its career's group. A class foe's careerIndex is its
 *  class's, which the career switch would misfile as a monster's. */
export function pcaaoEnemyGroup(target) {
  if (isPlayer(target) || target.affinity === 'Human') return ENEMY_GROUPS.Humanoid;
  return enemyEntityGroup(target.careerIndex);
}

/** What a player's Bonus to Hit adds against its group: a share of the blow's damage, and points to hit. */
export const BONUS_TO_HIT_DAMAGE_SHARE = 0.1;
export const BONUS_TO_HIT_CHANCE = 5;

/** How `attacker`'s career reads `target`'s group: 1 Bonus to Hit, -1 Phobia, else 0. */
function enemyTypeModifier(attacker, target) {
  const flags = attacker.attackModifierFlags ?? attacker.career?.attackModifierFlags ?? null;
  const group = pcaaoEnemyGroup(target);
  if (flags == null || group === ENEMY_GROUPS.None) return 0;
  return careerAttackModifier(flags, group); // DFU decodes exclusively
}

/** The points a player's Bonus to Hit adds to its chance to hit a foe of its group, at every level. A departure: DFU's
 *  and the mod's Bonus to Hit never add to the chance. */
export function pcaaoBonusToHit(attacker, target) {
  if (!attacker || !target || !isPlayer(attacker)) return 0;
  return enemyTypeModifier(attacker, target) === 1 ? BONUS_TO_HIT_CHANCE : 0;
}

/** The mod's GetBonusOrPenaltyByEnemyType, on the career's Bonus/Phobia bits per enemy group (pcaaoEnemyGroup). A
 *  player's Bonus to Hit adds a tenth of the blow's `damage`, at least 1, at every level: the mod's WILLPOWER roll faded
 *  to nothing against a level-20 foe. Its Phobia and a foe's two arms are the mod's: a level-driven penalty, and a foe's
 *  WILLPOWER-driven random bonus (Range(0, n), n-exclusive). The integer divisions truncate toward zero. */
export function pcaaoBonusOrPenaltyByEnemyType(attacker, target, rolls, damage = 0) {
  if (!attacker || !target) return 0;
  const will = int((stat(attacker, 'willpower') - 50) / 5); // Mathf.Round of an int
  const aLevel = attacker.level ?? 1,
    tLevel = target.level ?? 1;
  const player = isPlayer(attacker);
  // the mod's roll is taken as it always was, so the blow's later rolls fall where they did
  const roll = rangeExclusive(Math.max(player ? 10 + will - int(tLevel / 2) : 5 + will + int(aLevel / 4), 0), rolls);
  const decoded = enemyTypeModifier(attacker, target);
  if (decoded === 1) return player ? Math.max(1, Math.round(damage * BONUS_TO_HIT_DAMAGE_SHARE)) : roll;
  if (decoded === -1) return -(player ? Math.max(int(tLevel / 2) - will, 0) : Math.max(tLevel - (aLevel + will), 0));
  return 0;
}

/** CalculateHandToHandAttackDamage: the player rolls DFU's own
 *  min..max, adds the modifier and the mod's STRENGTH term; a monster's
 *  `damageModifier` IS its summed attack damage. BAL6-GAUNTLETS: the
 *  beast's claws add its gauntlets' metal where a weapon's material
 *  modifier stands (after Strength, before the floor - combat/clawMetal.js).
 *  BAL10 (bible/05-Combat/Balance-Arc.md section 16): AND THE PORT'S BLOW MODIFIERS for a player's fists - where the
 *  weapon arm reads them (pcaaoWeaponAttackDamage: after the enemy-type term), never the beast's claws. `info` the host's
 *  word, the weapon arm's own. */
export function pcaaoHandToHandAttackDamage(attacker, target, damageModifier, player, rolls, info = undefined) {
  let damage = 0;
  if (player) {
    const h2h = skill(attacker, SKILLS.HandToHand);
    damage = range(handToHandMinDamage(h2h), handToHandMaxDamage(h2h), rolls);
    if (info?.wraps) damage = weaponDamageMods(info.wraps, damage); // HAND-WRAPS: the wraps' own lines over the fist's roll, as a weapon's over its own
    damage += damageModifier;
    damage += pcaaoDamageModifier(stat(attacker, 'strength'));
    damage += clawMetalDamage(attacker);
  } else {
    damage += damageModifier;
  }
  if (damage < 1) damage = 0;
  if (damage >= 1) damage += pcaaoBonusOrPenaltyByEnemyType(attacker, target, rolls, damage);
  if (player) damage = weaponBlowMods(null, damage, attacker, target, info); // BAL10: the fists' blow modifiers; the beast's claws too
  return damage;
}

/** MonsterCareers whose weapons silver doubles against (the six that
 *  joined the Skeletal Warrior): Werewolf, Ghost, Wraith, Vampire,
 *  Mummy, Wereboar. */
export const SILVER_DOUBLED_CAREERS = Object.freeze([9, 18, 23, 28, 19, 14]);
const SKELETAL_WARRIOR = 15;

/** CalculateWeaponAttackDamage: the roll, the Skeletal Warrior's edged
 *  halving and silver doubling, the six others' silver doubling, the
 *  strength term DOUBLED for a two-handed weapon and for a bow,
 *  the material modifier, the floor, the enemy-type term, the archery
 *  module. */
export function pcaaoWeaponAttackDamage(
  attacker,
  target,
  damageModifier,
  weaponAnimTime,
  weapon,
  rolls,
  modules,
  info = undefined,
) {
  // SET2: THE PORT'S OWN LAYERS, UNDER THIS CORE TOO. RF1 put the port's departures on the stock formula's weapon damage
  // (combat/formulas.js weaponAttackDamage: the weapon's own modifiers over its roll - a Loot Rarity damage affix - and
  // the blow modifiers over the whole blow - SIGIL1's sigil, SET3's sets), and this core, which replaces that one whole
  // and is ON BY DEFAULT (the redone armour formula), read neither: no damage affix and no sigil ever landed in a
  // default game. They are read here at the stock's own two places - the modifiers over the roll before the damage
  // modifier, the blow modifiers after the enemy-type term and before the archery module (the stock's mod hook).
  let damage =
    weaponDamageMods(
      weapon,
      weaponRollWithGear(
        range(weaponMinDamage(weapon.templateIndex), weaponMaxDamage(weapon.templateIndex), rolls),
        attacker,
        weapon,
        target,
        rolls,
      ), // the gear on its skill, in its roll as the fists'
    ) + damageModifier;
  if (!isPlayer(target)) {
    if (target.careerIndex === SKELETAL_WARRIOR) {
      if (((weapon.flags ?? 0) & 0x10) === 0) damage = int(damage / 2);
      if (weapon.material === 2 && silverDoubles(target)) damage *= 2; // RVN2: unless a veto keeps it plain (formulas.js)
    } else if (SILVER_DOUBLED_CAREERS.includes(target.careerIndex) && weapon.material === 2 && silverDoubles(target)) {
      damage *= 2;
    }
  }
  // BAL-ARCHERY: a bow takes the two-handed strength term even when BowLeftHandWithSwitching makes it LeftOnly.
  const bow = weapon.templateIndex === WEAPONS.Short_Bow || weapon.templateIndex === WEAPONS.Long_Bow;
  const twoHanded = getItemHands(weapon) === ITEM_HANDS.Both && !bow;
  damage +=
    bow || twoHanded
      ? pcaaoDamageModifier(stat(attacker, 'strength')) * 2
      : pcaaoDamageModifier(stat(attacker, 'strength'));
  damage += materialModifier(weapon);
  if (damage < 1) damage = 0;
  if (damage >= 1) damage += pcaaoBonusOrPenaltyByEnemyType(attacker, target, rolls, damage);
  damage = weaponBlowMods(weapon, damage, attacker, target, info); // SET2: the stock's place for them (formulas.js weaponAttackDamage) - before the mod hook
  if (modules.rolePlayRealismArchery) damage = rrAdjustWeaponAttackDamage(damage, weaponAnimTime, weapon);
  return damage;
}

// ── condition ─────────────────────────────────────────────────────
/** AlterDamageBasedOnWepCondition: the weapon's condition band scales
 *  its damage - a blunt weapon loses less. Mathf.Round, half to even.
 *  BAL1 (bible/05-Combat/Balance-Arc.md section 3): THE SHARP EDGE IS THE MOD'S WEAR'S REWARD. The bands over 75% (a
 *  blade x1.3 and x1.1, a blunt weapon x1.1) pay for keeping gear sharp against the mod's own fast wear; with that
 *  module off (WEAR-VANILLA, the port's default) and every weapon on the shared pool (WEAPON-POOL), a blade sat at
 *  x1.3 for hundreds of blows - a reward with no upkeep. `sharpEdge` (the mod's wear module) keeps them; without it
 *  the top reads the normal band, and the bands under it - worn gear's cost - stand whatever the wear. */
export function pcaaoAlterDamageBasedOnWepCondition(damage, bluntWep, weapon, sharpEdge = true) {
  const pct = conditionPercentage(weapon);
  const r = (m) => unityRound(F(damage * F(m)));
  if (pct >= 76 && !sharpEdge) return damage; // BAL1: no edge without the wear that earns it
  if (bluntWep) {
    if (pct >= 92) return r(1.1);
    if (pct >= 76) return damage;
    if (pct >= 61) return damage;
    if (pct >= 41) return r(0.9);
    if (pct >= 16) return r(0.8);
    if (pct >= 6) return r(0.65);
    if (pct > 5) return damage;
    return r(0.5);
  }
  if (pct >= 92) return r(1.3);
  if (pct >= 76) return r(1.1);
  if (pct >= 61) return damage;
  if (pct >= 41) return r(0.85);
  if (pct >= 16) return r(0.7);
  if (pct >= 6) return r(0.45);
  if (pct > 5) return damage;
  return r(0.25);
}
/** AlterArmorReducBasedOnItemCondition: the multiplier on an armour
 *  piece's reduction factor - worn armour reduces less. A null piece
 *  is 1.
 *  BAL1: the same edge - a piece over 75% reduces better (0.85, 0.95) only while the mod's wear is on; a monster's
 *  natural blow wears no armour at all with it off (WEAR-VANILLA), so the 0.85 was every fight's. */
export function pcaaoAlterArmorReducBasedOnItemCondition(armor, sharpEdge = true) {
  if (!armor) return 1;
  const pct = conditionPercentage(armor);
  if (pct >= 76 && !sharpEdge) return 1; // BAL1: no edge without the wear that earns it
  if (pct >= 92) return F(0.85);
  if (pct >= 76) return F(0.95);
  if (pct >= 61) return 1;
  if (pct >= 41) return F(1.1);
  if (pct >= 16) return F(1.2);
  if (pct >= 6) return F(1.35);
  if (pct <= 5) return F(1.5);
  return 1;
}

// ── the material ladders ──────────────────────────────────────────
/** ArmorMaterialIdentifier: a shield by its native material, 1..10
 *  (leather 1, chain 2, iron 3, steel and silver 4, elven 5, dwarven
 *  6, mithril and adamantium 7, ebony 8, orcish 9, daedric 10); any
 *  other piece GetMaterialArmorValue() / 2 (the artifact halving
 *  rides inside); nothing is 1. */
export function pcaaoArmorMaterialIdentifier(armor) {
  if (!armor) return 1;
  if (!isShield(armor)) return int(itemArmorValue(armor) / 2);
  switch (nativeMaterial(armor)) {
    case 0:
      return 1;
    case 256:
    case 259:
      return 2;
    case 512:
      return 3;
    case 513:
    case 514:
      return 4;
    case 515:
      return 5;
    case 516:
      return 6;
    case 517:
    case 518:
      return 7;
    case 519:
      return 8;
    case 520:
      return 9;
    case 521:
      return 10;
    default:
      return 1;
  }
}
/** ArmorMaterialModifierFinder: the armour's tier for the condition
 *  arithmetic, 1..8. */
export function pcaaoArmorMaterialModifierFinder(armor) {
  switch (nativeMaterial(armor)) {
    case 0:
      return 1;
    case 256:
    case 259:
    case 512:
      return 2;
    case 513:
    case 514:
      return 3;
    case 515:
      return 4;
    case 516:
    case 517:
    case 518:
      return 5;
    case 519:
      return 6;
    case 520:
      return 7;
    case 521:
      return 8;
    default:
      return 1;
  }
}
/** EqualizeMaterialConditions: a weapon's material 0..9 and an
 *  armour's 256..521 onto one 1..8 scale (iron, steel and silver, and
 *  leather, chain and iron plate, are all 1). */
export function pcaaoEqualizeMaterialConditions(item) {
  const m = nativeMaterial(item);
  if (m <= 9 && m >= 0) {
    switch (m) {
      case 0:
      case 1:
      case 2:
        return 1;
      case 3:
        return 2;
      case 4:
        return 3;
      case 5:
        return 4;
      case 6:
        return 5;
      case 7:
        return 6;
      case 8:
        return 7;
      case 9:
        return 8;
      default:
        return 1;
    }
  }
  if (m <= 521 && m >= 256) {
    switch (m) {
      case 256:
      case 259:
      case 512:
      case 513:
      case 514:
        return 1;
      case 515:
        return 2;
      case 516:
        return 3;
      case 517:
        return 4;
      case 518:
        return 5;
      case 519:
        return 6;
      case 520:
        return 7;
      case 521:
        return 8;
      default:
        return 1;
    }
  }
  return 1;
}
/** SpecificWeaponConditionDamage: a bow's string wears by its
 *  material tier alone. */
export function pcaaoSpecificWeaponConditionDamage(weapon, damageWep, materialValue) {
  if (weapon.templateIndex === WEAPONS.Long_Bow) return materialValue === 1 ? 1 : materialValue === 2 ? 2 : 3;
  if (weapon.templateIndex === WEAPONS.Short_Bow) return materialValue === 1 ? 1 : 2;
  return damageWep;
}

// ── the wear ──────────────────────────────────────────────────────
/** RARE-BREAK1 (2026-09-25, a player's report: "blue items break, yellow items disappear. is this intended?"; Mac:
 *  "Rarity loot breaks, not destroyed"): a piece that ROLLED its tier on the port's rarity ladder (LR1, systems/rarityTier.js -
 *  Magic, Rare, Legendary) is not one of the mod's enchanted items. A Rare or Legendary carries ONE DFU enchantment as
 *  the ladder's flavour, and that made the fading module take it whole on breaking while a Magic (affixes, no
 *  enchantment) broke and stayed. It breaks and stays, repairable, like every other piece; DFU's own enchanted loot
 *  (MAGIC.DEF, made and soul-bound items - no rolled tier) still fades as the mod says. */
export const pcaaoFades = (item) => isEnchantedItem(item) && !stampedTier(item); // AUDIT SET D3: and the Aetheric

/** LowerCondition(amount, owner, collection): the PLAYER's enchanted
 *  piece, under the fading module, is REMOVED from the pack when it
 *  breaks; everything else breaks as DFU's does. */
function wear(item, owner, amount, modules, say, rolls = Math.random) {
  const removeFrom = modules.fadingEnchantedItems && isPlayer(owner) && pcaaoFades(item) ? (owner.items ?? null) : null; // RARE-BREAK1
  lowerCondition(item, blowWear(amount, rolls), owner, say, removeFrom, shownItemName); // BALANCE1: the mod's amount, on the port's wear scale; L10N3e: the broken line names it as shown
}
/** ApplyConditionDamageThroughWeaponDamage: armour takes the damage
 *  (a shield as is, a piece doubled); a weapon takes `10 * damage /
 *  50`, a 40% roll turning 0 into 1, and a bow its own tier's wear. */
export function pcaaoApplyConditionDamageThroughWeaponDamage(
  item,
  owner,
  damage,
  bluntWep,
  shtbladeWep,
  missileWep,
  wepEqualize,
  modules,
  rolls,
  say,
) {
  if (isArmorGroup(item)) {
    wear(item, owner, isShield(item) ? damage : damage * 2, modules, say, rolls);
    return;
  }
  let amount = int((10 * damage) / 50);
  if (amount === 0 && dice100(40, rolls())) amount = 1;
  if (missileWep) amount = pcaaoSpecificWeaponConditionDamage(item, amount, wepEqualize);
  wear(item, owner, amount, modules, say, rolls);
}
/** ApplyConditionDamageThroughUnarmedDamage: a fist wears only
 *  armour - a shield half of it, a piece all of it. */
export function pcaaoApplyConditionDamageThroughUnarmedDamage(item, owner, damage, modules, say, rolls = Math.random) {
  if (!isArmorGroup(item)) return;
  wear(item, owner, isShield(item) ? int(damage / 2) : damage, modules, say, rolls);
}

/** WarningMessagePlayerEquipmentCondition: the player's gear speaks
 *  as it wears - at 48%, at 15%, and on any single blow that took 15
 *  points of its percentage - in the words the mod gives each kind of
 *  thing. HUD text for two seconds. */
export function pcaaoWarningMessagePlayerEquipmentCondition(item, startItemCondPer, say) {
  const pct = conditionPercentage(item);
  const lost = startItemCondPer - pct;
  if (pct > 49 && lost < 15) return;
  let a, b, c;
  if (isEnchantedItem(item)) {
    const n = item.customMagic != null ? shortName(item) : itemLongName(item);
    a = `My ${n} Is Flickering Slightly`;
    b = `My ${n} Is Going In And Out Of Existence`;
    c = `My ${n} Was Drained Significantly By That`;
  } else {
    const n = shortName(item);
    switch (item.templateIndex) {
      case 103:
      case 104:
      case 108:
      case 516:
      case 519:
      case MAIL_GLOVES_TEMPLATE:
        a = `My ${n} Are In Rough Shape`;
        b = `My ${n} Are Falling Apart`;
        c = `My ${n} Were Shredded Heavily By That`;
        break;
      case 113:
      case 114:
      case 116:
      case 117:
      case 118:
      case 119:
      case 120:
      case 121:
      case 122:
      case 123:
      case 127:
      case 128:
      case 513:
        a = `My ${n} Could Use A Sharpening`;
        b = `My ${n} Looks As Dull As A Butter Knife`;
        c = `My ${n} Lost A lot Of Edge From That Swipe`;
        break;
      case 115:
      case 124:
      case 125:
      case 126:
      case 514:
        a = `My ${n}'s Shaft Has Some Small Cracks`;
        b = `My ${n}'s Shaft Is Nearly Split In Two`;
        c = `My ${n} Shaft Was Cracked By That Swing`;
        break;
      case 129:
      case 130:
        a = `The Bowstring On My ${n} Is Losing Its Twang`;
        b = `The Bowstring On My ${n} Looks Ready To Snap`;
        c = `The Bowstring On My ${n} Nearly Snapped From That`;
        break;
      default:
        a = `My ${n} Is In Rough Shape`;
        b = `My ${n} Is Falling Apart`;
        c = `My ${n} Was Shredded Heavily By That`;
        break;
    }
  }
  if (pct === 48) say?.(a, 2);
  else if (pct === 15) say?.(b, 2);
  else if (lost >= 15) say?.(c, 2);
}

/** MaterialDifferenceDamageCalculation: how much of a blow's damage
 *  reaches a struck piece's condition - blunt weapons by their weight
 *  band, edged by the material difference, and a shield takes twice
 *  (blunt) or a third (edged). All C# integer arithmetic. */
export function pcaaoMaterialDifferenceDamageCalculation(
  item,
  matDifference,
  atkStrength,
  damage,
  bluntWep,
  wepWeight,
  shieldCheck,
) {
  const m = nativeMaterial(item);
  let d = damage,
    s = atkStrength,
    diff = matDifference;
  if (bluntWep) {
    if (shieldCheck) d *= 2;
    if (m === 0) d = int(d / 4);
    else if (m === 256 || m === 259) d *= 2;
    if (wepWeight >= 7 && wepWeight <= 9) {
      s = int(s / 5);
      d = d * 3 + s;
      return int(d / 3);
    }
    if (wepWeight >= 4 && wepWeight <= 6) {
      s = int(s / 5);
      d = d * 2 + s;
      return int(d / 3);
    }
    if (wepWeight >= 10 && wepWeight <= 12) {
      s = int(s / 5);
      d = d * 4 + s;
      return int(d / 3);
    }
    if (wepWeight >= 1 && wepWeight <= 3) {
      s = int(s / 5);
      d += s;
      return int(d / 4);
    }
    if (wepWeight >= 13 && wepWeight <= 35) {
      s = int(s / 5);
      d = d * 5 + s;
      return int(d / 3);
    }
    if (wepWeight >= 36) {
      s = int(s / 5);
      d = d * 7 + s;
      return int(d / 3);
    }
    s = int(s / 20);
    d = int(d / 2) + s;
    return int(d / 5);
  }
  if (shieldCheck) d = int(d / 3);
  if (m === 256 || m === 259) d = int(d / 2);
  if (diff < 0) {
    diff = -diff;
    diff++;
    s = int(s / 10);
    d = d * diff + s;
    return int(d / 2);
  }
  if (diff === 0) {
    s = int(s / 10);
    d += s;
    return int(d / 2);
  }
  s = int(s / 10);
  d = int(d / diff) + s;
  return int(d / 3);
}

/** DamageEquipment - the "Believable Equipment Characteristics And
 *  Durability" module. Without the overhaul, the shield block is the
 *  plain "does the shield cover the struck part" test; with it, the
 *  overhaul's roll already decided `shieldBlockSuccess`. The attacker's
 *  weapon wears by its kind (blunt +STR/10 over its tier, a dagger or
 *  tanto +STR/30 over a heavy tier, other short blades lighter, a bow
 *  by its string), the player is warned, and the struck side - the
 *  blocking shield or the struck part's piece - wears by the material
 *  difference. A fist wears the struck piece alone. Always false: the
 *  C# returns false on every path. */
export function pcaaoDamageEquipment(
  attacker,
  target,
  damage,
  weapon,
  struckBodyPart,
  { rolls = Math.random, say = null, modules = pcaaoModules() } = {},
) {
  let liveStrength = stat(attacker, 'strength');
  let matDifference = 0;
  let bluntWep = false,
    shtbladeWep = false,
    missileWep = false;
  let wepEqualize = 1,
    wepWeight = 1;
  let startItemCondPer = 0;
  if (!modules.armorHitFormulaRedone) {
    const shield = leftHandShield(target);
    shieldBlockSuccess = false;
    if (shield) {
      for (const part of SHIELD_PARTS.get(shield.templateIndex) ?? []) {
        if (shieldBlockSuccess) break;
        if (part === struckBodyPart) shieldBlockSuccess = true;
      }
    }
  }
  if (weapon && damage > 0) {
    const wepMatModifier = materialModifier(weapon) + 2;
    let wepDamage = damage;
    wepEqualize = pcaaoEqualizeMaterialConditions(weapon);
    wepDamage *= wepEqualize;
    const ws = weaponSkillOf(weapon);
    if (ws === SKILLS.BluntWeapon) {
      wepDamage += int(liveStrength / 10);
      const wepMatDiv = F(F(wepEqualize * F(0.2)) + 1);
      wepDamage = Math.ceil(F(wepDamage / wepMatDiv));
      bluntWep = true;
      wepWeight = Math.ceil(effectiveUnitWeightInKg(weapon));
      startItemCondPer = conditionPercentage(weapon);
      pcaaoApplyConditionDamageThroughWeaponDamage(
        weapon,
        attacker,
        wepDamage,
        bluntWep,
        shtbladeWep,
        missileWep,
        wepEqualize,
        modules,
        rolls,
        say,
      );
    } else if (ws === SKILLS.ShortBlade) {
      const heavy = weapon.templateIndex === WEAPONS.Dagger || weapon.templateIndex === WEAPONS.Tanto;
      wepDamage += int(liveStrength / 30);
      const wepMatDiv = F(F(wepEqualize * F(heavy ? 0.9 : 0.3)) + 1);
      wepDamage = Math.ceil(F(wepDamage / wepMatDiv));
      shtbladeWep = true;
      startItemCondPer = conditionPercentage(weapon);
      pcaaoApplyConditionDamageThroughWeaponDamage(
        weapon,
        attacker,
        wepDamage,
        bluntWep,
        shtbladeWep,
        missileWep,
        wepEqualize,
        modules,
        rolls,
        say,
      );
    } else if (ws === SKILLS.Archery) {
      missileWep = true;
      startItemCondPer = conditionPercentage(weapon);
      pcaaoApplyConditionDamageThroughWeaponDamage(
        weapon,
        attacker,
        wepDamage,
        bluntWep,
        shtbladeWep,
        missileWep,
        wepEqualize,
        modules,
        rolls,
        say,
      );
    } else {
      wepDamage += int(liveStrength / 10);
      const wepMatDiv = F(F(wepEqualize * F(0.2)) + 1);
      wepDamage = Math.ceil(F(wepDamage / wepMatDiv));
      startItemCondPer = conditionPercentage(weapon);
      pcaaoApplyConditionDamageThroughWeaponDamage(
        weapon,
        attacker,
        wepDamage,
        bluntWep,
        shtbladeWep,
        missileWep,
        wepEqualize,
        modules,
        rolls,
        say,
      );
    }
    if (isPlayer(attacker)) pcaaoWarningMessagePlayerEquipmentCondition(weapon, startItemCondPer, say);
    const struck = shieldBlockSuccess ? leftHandShield(target) : struckSlotItem(target, struckBodyPart);
    if (struck) {
      let d = damage * pcaaoEqualizeMaterialConditions(struck);
      matDifference = pcaaoArmorMaterialModifierFinder(struck) - wepMatModifier;
      d = pcaaoMaterialDifferenceDamageCalculation(
        struck,
        matDifference,
        liveStrength,
        d,
        bluntWep,
        wepWeight,
        shieldBlockSuccess,
      );
      startItemCondPer = conditionPercentage(struck);
      pcaaoApplyConditionDamageThroughWeaponDamage(
        struck,
        target,
        d,
        bluntWep,
        shtbladeWep,
        missileWep,
        wepEqualize,
        modules,
        rolls,
        say,
      );
      if (isPlayer(target)) pcaaoWarningMessagePlayerEquipmentCondition(struck, startItemCondPer, say);
    }
    return false;
  }
  if (!weapon && damage > 0) {
    const struck = shieldBlockSuccess ? leftHandShield(target) : struckSlotItem(target, struckBodyPart);
    if (struck) {
      let d = damage * pcaaoEqualizeMaterialConditions(struck);
      const armorMod = pcaaoArmorMaterialModifierFinder(struck);
      liveStrength = int(liveStrength / 5);
      const div = F(F(armorMod * F(shieldBlockSuccess ? 0.4 : 0.2)) + 1);
      d = Math.ceil(F((d + liveStrength) / div));
      startItemCondPer = conditionPercentage(struck);
      pcaaoApplyConditionDamageThroughUnarmedDamage(struck, target, d, modules, say, rolls);
      if (isPlayer(target)) pcaaoWarningMessagePlayerEquipmentCondition(struck, startItemCondPer, say);
    }
    return false;
  }
  return false;
}

// ── the reductions ────────────────────────────────────────────────
/** What a row of a reduction table lets through at a piece's condition: `Mathf.Min(base * cond, cap)`, in float32. */
const rowKept = ([base, cap], cond) => Math.min(F(base * cond), F(cap));
/** The row of plain leather and of plain chain, by the family a metal of the light or the mail set belongs to. */
const PLAIN_ROW = Object.freeze({ [MATERIAL_FAMILY.Leather]: 1, [MATERIAL_FAMILY.Chain]: 2 });
/**
 * The first row `armor`'s cut may come from, where `ownRow` is the last. A departure: the mod reads a light or a mail
 * metal at its own row alone, but rows 1 and 2 are leather's and chain's, each strong against one kind of blow. There
 * light Steel stops half of what light Iron does. So these metals take the best row from their plain one's to their own.
 */
const firstRowOf = (armor, ownRow) =>
  isPlate(nativeMaterial(armor)) ? (PLAIN_ROW[familyOfNative(rriNativeMaterialValue(armor))] ?? ownRow) : ownRow;
/** A blow after a reduction table: `Mathf.Round(damage * (kept - naturalDamResist))`, the round half to even, at the row
 *  from `firstRow` to `ownRow` that lets the least through. A row the table lacks lets the whole blow through. */
const table = (rows, ownRow, damage, cond, nat, firstRow = ownRow) => {
  let kept = rowKept(rows[ownRow] ?? [1, 1], cond);
  for (let row = firstRow; row < ownRow; row++) kept = Math.min(kept, rowKept(rows[row], cond));
  return afterKept(kept, damage, nat);
};
/** What a blow is once a piece lets `kept` of it through and the natural resistance takes its part. */
const afterKept = (kept, damage, nat) => unityRound(F(damage * F(F(kept) - nat)));
// [base, cap] by armour material 1..10
const UNARMED_ROWS = {
  1: [0.9, 0.95],
  2: [0.84, 0.95],
  3: [0.8, 0.92],
  4: [0.72, 0.89],
  5: [0.66, 0.86],
  6: [0.58, 0.83],
  7: [0.52, 0.8],
  8: [0.46, 0.76],
  9: [0.36, 0.7],
  10: [0.3, 0.65],
};
const BLUNT_ROWS = {
  1: [0.72, 0.89],
  2: [0.88, 0.95],
  3: [0.92, 0.95],
  4: [0.84, 0.93],
  5: [0.8, 0.9],
  6: [0.72, 0.87],
  7: [0.64, 0.84],
  8: [0.56, 0.78],
  9: [0.48, 0.7],
  10: [0.4, 0.58],
};
const EDGED_ROWS = {
  1: [0.88, 0.95],
  2: [0.72, 0.89],
  3: [0.86, 0.9],
  4: [0.78, 0.88],
  5: [0.74, 0.85],
  6: [0.66, 0.82],
  7: [0.58, 0.78],
  8: [0.5, 0.73],
  9: [0.42, 0.56],
  10: [0.34, 0.46],
};
const SHIELD_UNARMED_ROWS = {
  1: [0.59, 0.79],
  2: [0.55, 0.75],
  3: [0.49, 0.69],
  4: [0.45, 0.65],
  5: [0.43, 0.63],
  6: [0.39, 0.59],
  7: [0.35, 0.55],
  8: [0.33, 0.44],
  9: [0.29, 0.37],
  10: [0.25, 0.31],
};
const SHIELD_BLUNT_ROWS = {
  1: [0.74, 0.84],
  2: [0.7, 0.8],
  3: [0.64, 0.72],
  4: [0.58, 0.68],
  5: [0.54, 0.64],
  6: [0.5, 0.6],
  7: [0.46, 0.56],
  8: [0.42, 0.5],
  9: [0.38, 0.45],
  10: [0.34, 0.39],
};
const SHIELD_EDGED_ROWS = {
  1: [0.7, 0.8],
  2: [0.66, 0.76],
  3: [0.6, 0.68],
  4: [0.54, 0.64],
  5: [0.5, 0.6],
  6: [0.46, 0.56],
  7: [0.42, 0.52],
  8: [0.38, 0.46],
  9: [0.34, 0.41],
  10: [0.3, 0.36],
};
const AVERAGE_SHIELD_ROWS = {
  1: [0.68, 0.81],
  2: [0.64, 0.77],
  3: [0.58, 0.7],
  4: [0.52, 0.66],
  5: [0.49, 0.62],
  6: [0.45, 0.61],
  7: [0.41, 0.54],
  8: [0.38, 0.47],
  9: [0.34, 0.41],
  10: [0.3, 0.35],
};
const AVERAGE_ARMOR_ROWS = {
  1: [0.83, 0.93],
  2: [0.81, 0.93],
  3: [0.86, 0.92],
  4: [0.78, 0.9],
  5: [0.73, 0.87],
  6: [0.65, 0.84],
  7: [0.58, 0.81],
  8: [0.51, 0.76],
  9: [0.42, 0.65],
  10: [0.35, 0.56],
};
/** The mod's rows for a piece of armour that is no shield, by the kind of blow. */
const ARMOR_ROWS = Object.freeze({
  unarmed: UNARMED_ROWS,
  blunt: BLUNT_ROWS,
  edged: EDGED_ROWS,
  average: AVERAGE_ARMOR_ROWS,
});
const STEEL_PLATE_ROWS = { unarmed: [0.68, 0.88], blunt: [0.72, 0.89], edged: [0.7, 0.87], average: [0.7, 0.88] };
const STEEL_MAIL_ROWS = { unarmed: [0.72, 0.89], blunt: [0.75, 0.91], edged: [0.72, 0.88], average: [0.73, 0.89] };
/**
 * What a player's plate and mail let through in the first metals: [base, cap] by the family, the metal and the kind of
 * blow. A departure: by the mod's rows Iron plate stops less than Iron mail, and mail less than Brigandine. These put
 * plate first, mail second and Brigandine third in every metal, over all blows, and stop no kind of blow less than the
 * mod's rows do. A foe's armour keeps the mod's rows, so no foe is harder to hurt.
 */
const PLAYER_ROWS = Object.freeze({
  [MATERIAL_FAMILY.Plate]: {
    [ARMOR_MATERIAL.Iron]: { unarmed: [0.72, 0.9], blunt: [0.72, 0.89], edged: [0.72, 0.88], average: [0.72, 0.89] },
    [ARMOR_MATERIAL.Steel]: STEEL_PLATE_ROWS,
    [ARMOR_MATERIAL.Silver]: STEEL_PLATE_ROWS,
    [ARMOR_MATERIAL.Elven]: { unarmed: [0.63, 0.85], blunt: [0.72, 0.88], edged: [0.66, 0.84], average: [0.67, 0.86] },
  },
  [MATERIAL_FAMILY.Chain]: {
    [ARMOR_MATERIAL.Iron]: { unarmed: [0.75, 0.91], blunt: [0.75, 0.91], edged: [0.72, 0.89], average: [0.74, 0.9] },
    [ARMOR_MATERIAL.Steel]: STEEL_MAIL_ROWS,
    [ARMOR_MATERIAL.Silver]: STEEL_MAIL_ROWS,
    [ARMOR_MATERIAL.Elven]: { unarmed: [0.66, 0.87], blunt: [0.72, 0.89], edged: [0.72, 0.87], average: [0.7, 0.88] },
    [ARMOR_MATERIAL.Dwarven]: { unarmed: [0.62, 0.86], blunt: [0.72, 0.88], edged: [0.7, 0.85], average: [0.68, 0.86] },
  },
});
/** The row of PLAYER_ROWS a piece reads against `kind`, or null: plain leather and chain, Brigandine and the better
 *  metals, both armour artifacts' among them, keep the mod's rows. A shield never comes here: its block has its own. */
const playerRowOf = (armor, kind) =>
  isPlate(nativeMaterial(armor))
    ? (PLAYER_ROWS[familyOfNative(rriNativeMaterialValue(armor))]?.[nativeMaterial(armor)]?.[kind] ?? null)
    : null;
export const PCAAO_REDUCTION_ROWS = Object.freeze({
  UNARMED_ROWS,
  BLUNT_ROWS,
  EDGED_ROWS,
  SHIELD_UNARMED_ROWS,
  SHIELD_BLUNT_ROWS,
  SHIELD_EDGED_ROWS,
  AVERAGE_SHIELD_ROWS,
  AVERAGE_ARMOR_ROWS,
});

const condOf = (item, modules) =>
  modules.conditionBasedEffectiveness
    ? pcaaoAlterArmorReducBasedOnItemCondition(item, modules.equipmentDamageEnhanced)
    : 1; // BAL1: the edge rides the mod's wear

/** A blow of `kind` ('unarmed', 'blunt', 'edged', or their 'average') after one piece of armour that is no shield.
 *  `onPlayer`: a player wears it, so its first metals read PLAYER_ROWS. */
function armourCut(item, ownRow, kind, damage, naturalDamResist, modules, onPlayer) {
  const cond = condOf(item, modules);
  const raised = onPlayer ? playerRowOf(item, kind) : null;
  if (raised) return afterKept(rowKept(raised, cond), damage, naturalDamResist);
  return table(ARMOR_ROWS[kind], ownRow, damage, cond, naturalDamResist, firstRowOf(item, ownRow));
}

/** ShieldDamageReductionCalculation: the blocking shield's row, by the
 *  attack's kind. */
export function pcaaoShieldDamageReductionCalculation(
  shield,
  shieldMaterial,
  atkStrength,
  damage,
  bluntWep,
  wepWeight,
  unarmedCheck,
  naturalDamResist,
  modules,
) {
  const cond = condOf(shield, modules);
  const rows = unarmedCheck ? SHIELD_UNARMED_ROWS : bluntWep ? SHIELD_BLUNT_ROWS : SHIELD_EDGED_ROWS;
  return table(rows, shieldMaterial, damage, cond, naturalDamResist);
}
/** PercentageReductionCalculationWithUnarmed: a fist against a piece
 *  (or the blocking shield); `onPlayer` as armourCut's. */
export function pcaaoPercentageReductionCalculationWithUnarmed(
  item,
  armorMaterial,
  atkStrength,
  damage,
  shieldCheck,
  naturalDamResist,
  modules,
  onPlayer = false,
) {
  if (shieldCheck)
    return pcaaoShieldDamageReductionCalculation(
      item,
      armorMaterial,
      atkStrength,
      damage,
      false,
      1,
      true,
      naturalDamResist,
      modules,
    );
  return armourCut(item, armorMaterial, 'unarmed', damage, naturalDamResist, modules, onPlayer);
}
/** PercentageReductionCalculationWithWeapon: a weapon against a piece
 *  (or the blocking shield) - blunt and edged read different rows; `onPlayer` as armourCut's. */
export function pcaaoPercentageReductionCalculationWithWeapon(
  item,
  armorMaterial,
  atkStrength,
  damage,
  bluntWep,
  wepWeight,
  shieldCheck,
  naturalDamResist,
  modules,
  onPlayer = false,
) {
  if (shieldCheck)
    return pcaaoShieldDamageReductionCalculation(
      item,
      armorMaterial,
      atkStrength,
      damage,
      bluntWep,
      wepWeight,
      false,
      naturalDamResist,
      modules,
    );
  return armourCut(item, armorMaterial, bluntWep ? 'blunt' : 'edged', damage, naturalDamResist, modules, onPlayer);
}
/** PercentageReductionAverage: the shield-or-under-armour comparison's
 *  yardstick, over a nominal 100; `onPlayer` as armourCut's. */
export function pcaaoPercentageReductionAverage(
  item,
  armorMaterial,
  damage,
  naturalDamResist,
  shieldQuickCheck,
  modules,
  onPlayer = false,
) {
  if (shieldQuickCheck)
    return table(AVERAGE_SHIELD_ROWS, armorMaterial, damage, condOf(item, modules), naturalDamResist);
  return armourCut(item, armorMaterial, 'average', damage, naturalDamResist, modules, onPlayer);
}
/** CalculateArmorDamageReductionWithWeapon / ...WithUnarmed: the
 *  blocking shield, else the struck part's piece, else the natural
 *  resistance alone. */
export function pcaaoArmorDamageReductionWithWeapon(
  attacker,
  target,
  damage,
  weapon,
  struckBodyPart,
  naturalDamResist,
  modules,
) {
  const liveStrength = stat(attacker, 'strength');
  let bluntWep = false,
    wepWeight = 1;
  if (weaponSkillOf(weapon) === SKILLS.BluntWeapon) {
    bluntWep = true;
    wepWeight = Math.ceil(effectiveUnitWeightInKg(weapon));
  }
  if (shieldBlockSuccess) {
    const shield = leftHandShield(target);
    return pcaaoPercentageReductionCalculationWithWeapon(
      shield,
      pcaaoArmorMaterialIdentifier(shield),
      liveStrength,
      damage,
      bluntWep,
      wepWeight,
      true,
      naturalDamResist,
      modules,
    );
  }
  const armor = struckSlotItem(target, struckBodyPart);
  if (armor)
    return pcaaoPercentageReductionCalculationWithWeapon(
      armor,
      pcaaoArmorMaterialIdentifier(armor),
      liveStrength,
      damage,
      bluntWep,
      wepWeight,
      false,
      naturalDamResist,
      modules,
      isPlayer(target),
    );
  return unityRound(F(damage * F(1 - naturalDamResist)));
}
export function pcaaoArmorDamageReductionWithUnarmed(
  attacker,
  target,
  damage,
  struckBodyPart,
  naturalDamResist,
  modules,
) {
  const liveStrength = stat(attacker, 'strength');
  if (shieldBlockSuccess) {
    const shield = leftHandShield(target);
    return pcaaoPercentageReductionCalculationWithUnarmed(
      shield,
      pcaaoArmorMaterialIdentifier(shield),
      liveStrength,
      damage,
      true,
      naturalDamResist,
      modules,
    );
  }
  const armor = struckSlotItem(target, struckBodyPart);
  if (armor)
    return pcaaoPercentageReductionCalculationWithUnarmed(
      armor,
      pcaaoArmorMaterialIdentifier(armor),
      liveStrength,
      damage,
      false,
      naturalDamResist,
      modules,
      isPlayer(target),
    );
  return unityRound(F(damage * F(1 - naturalDamResist)));
}

/** PVP-GUARD (the PvP rework): what of a nominal 100 the piece over `part` keeps from a blow of `kind` ('edged', 'blunt',
 *  'unarmed') - its row, its condition and the natural resistance, as a monster's blow reads them; a shield's block is left
 *  out (the relay rolls none). Bare, the natural resistance alone. */
export function pcaaoPartKept(target, part, kind, naturalDamResist, modules) {
  const armor = struckSlotItem(target, part);
  if (!armor) return unityRound(F(100 * F(1 - naturalDamResist)));
  const ownRow = pcaaoArmorMaterialIdentifier(armor);
  return armourCut(armor, ownRow, kind, 100, naturalDamResist, modules, isPlayer(target));
}
/**
 * What all of `target`'s armour keeps from a blow of `kind`, per cent: pcaaoPartKept averaged over the body parts as
 * often as a blow picks each. `cut` is what else takes from each part's share (its armour points); nothing by default.
 * @param {any} target @param {string} kind 'edged', 'blunt' or 'unarmed' @param {any} modules
 * @param {(kept: number, part: number) => number} [cut] @returns {number}
 */
export function pcaaoArmorKept(target, kind, modules, cut = (kept) => kept) {
  const natural = pcaaoNaturalDamageResistance(target);
  const sum = PCAAO_BODY_PARTS.reduce(
    (n, part) => n + cut(pcaaoPartKept(target, part, kind, natural, modules), part),
    0,
  );
  return sum / PCAAO_BODY_PARTS.length;
}

/** PercentageReductionCalculationForMonsters: the innate hide of a
 *  monster that wears nothing on the struck part - the C# switches on
 *  `enemyGroup + 1`: Animals 1.0; Undead - the Skeletal Warrior 0.8;
 *  Humanoid - the Gargoyle 1.21 blunt / 0.71 else, the Spriggan 0.66
 *  blunt / 1.26 else; Daedra - the Daedroth 0.95, the Fire Daedra 1,
 *  the Frost Daedra 1.04 blunt / 0.84, the Daedra Lord 0.95; None -
 *  the Ice Atronach 1.4 blunt / 1, the Iron Atronach 0.6 blunt / 0.9.
 *  Each less the natural resistance, rounded half to even. */
export function pcaaoPercentageReductionCalculationForMonsters(attacker, target, damage, bluntWep, naturalDamResist) {
  const r = (m) => unityRound(F(damage * F(F(m) - naturalDamResist)));
  const c = target.careerIndex;
  switch (enemyEntityGroup(c)) {
    case ENEMY_GROUPS.Animals:
      return r(1);
    case ENEMY_GROUPS.Undead:
      return c === 15 ? r(0.8) : r(1);
    case ENEMY_GROUPS.Humanoid:
      if (c === 22) return bluntWep ? r(1.21) : r(0.71);
      if (c === 2) return bluntWep ? r(0.66) : r(1.26);
      return r(1);
    case ENEMY_GROUPS.Daedra:
      if (c === 27) return r(0.95);
      if (c === 26) return r(1);
      if (c === 25) return bluntWep ? r(1.04) : r(0.84);
      if (c === 31) return r(0.95);
      return r(1);
    case ENEMY_GROUPS.None:
      if (c === 38) return bluntWep ? r(1.4) : r(1);
      if (c === 36) return bluntWep ? r(0.6) : r(0.9);
      return r(1);
    default:
      return r(1);
  }
}

/** SpecialWeaponCheckForMonsters + MonsterWeaponAssign: the seventeen
 *  monsters whose natural attack the overhaul treats as a WEAPON blow
 *  for the wear and the reduction - each assigned the weapon its
 *  sprite carries (a Skeletal Warrior's steel war axe, a Daedra Lord's
 *  daedric broadsword...). ItemBuilder.CreateWeapon(template, material). */
export const MONSTER_WEAPON = Object.freeze({
  15: [128, 1],
  7: [119, 1],
  12: [127, 4],
  24: [127, 8],
  27: [127, 8],
  21: [115, 6],
  32: [115, 6],
  33: [115, 6],
  8: [122, 3],
  16: [126, 1],
  22: [125, 1],
  36: [124, 1],
  38: [121, 3],
  23: [119, 5],
  25: [126, 9],
  26: [118, 9],
  31: [118, 9],
});
export const SPECIAL_WEAPON_MONSTERS = Object.freeze([
  7, 8, 12, 15, 16, 21, 22, 23, 24, 25, 26, 27, 31, 32, 33, 36, 38,
]);
export const pcaaoSpecialWeaponCheckForMonsters = (attacker) => SPECIAL_WEAPON_MONSTERS.includes(attacker?.careerIndex);
export function pcaaoMonsterWeaponAssign(attacker, rolls = Math.random) {
  const row = MONSTER_WEAPON[attacker?.careerIndex];
  return row ? createWeapon(row[0], row[1], rolls) : null;
}

/** ArmorStruckVerification: did the blow land on the shield, or on a
 *  piece. */
export function pcaaoArmorStruckVerification(target, struckBodyPart) {
  if (shieldBlockSuccess) return true;
  return !!struckSlotItem(target, struckBodyPart);
}

/** ShieldBlockChanceCalculation: a strong spot (a part the shield
 *  covers) blocks at the shield's base chance bent by the six stats,
 *  a weak spot at its smaller one. The C# computes both `Mathf.Clamp` calls (7..95 and
 *  0..50) and discards them; this game applies them, a departure, so stats past 100 never make a
 *  block certain. Buckler 30/20, Round 35/10, Kite 45/5, Tower
 *  55/-5; the C#'s default, 40/0, was anything else in the hand - kept as written, and handed a shield alone since the
 *  sixth departure (`leftHandShield`). A shield's Guarding (systems/loot/supportAffixes.js) counts inside both clamps. */
export function pcaaoShieldBlockChanceCalculation(target, shieldStrongSpot, shield, rolls) {
  let strong = 0,
    weak = 0;
  const guarding = entitySupport(target, 'guarding');
  const d = (k) => stat(target, k) - 50;
  const agi = d('agility'),
    spd = d('speed'),
    str = d('strength'),
    end = d('endurance'),
    wil = d('willpower'),
    luk = d('luck');
  switch (shield.templateIndex) {
    case 109:
      strong = 30;
      weak = 20;
      break;
    case 110:
      strong = 35;
      weak = 10;
      break;
    case 111:
      strong = 45;
      weak = 5;
      break;
    case 112:
      strong = 55;
      weak = -5;
      break;
    default:
      strong = 40;
      weak = 0;
      break;
  }
  if (shieldStrongSpot) {
    let n = F(strong);
    n = F(n + F(agi * F(0.3)));
    n = F(n + F(spd * F(0.3)));
    n = F(n + F(str * F(0.3)));
    n = F(n + F(end * F(0.2)));
    n = F(n + F(wil * F(0.1)));
    n = F(n + F(luk * F(0.1)));
    return dice100(clampChance(unityRound(n) + guarding, SHIELD_STRONG_MIN, SHIELD_STRONG_MAX), rolls());
  }
  let n = F(weak);
  n = F(n + F(agi * F(0.3)));
  n = F(n + F(spd * F(0.2)));
  n = F(n + F(str * F(0.2)));
  n = F(n + F(end * F(0.1)));
  n = F(n + F(wil * F(0.1)));
  n = F(n + F(luk * F(0.1)));
  return dice100(clampChance(unityRound(n) + guarding, 0, SHIELD_WEAK_MAX), rolls());
}
/** The strong spot's block chance bounds, and the weak spot's top: the C#'s own `Mathf.Clamp` bounds. */
export const SHIELD_STRONG_MIN = 7;
export const SHIELD_STRONG_MAX = 95;
export const SHIELD_WEAK_MAX = 50;
const clampChance = (n, lo, hi) => Math.max(lo, Math.min(hi, n));
/** CompareShieldToUnderArmor: the shield reduces only when its average
 *  reduction over 100 is at least as good as the piece under it
 *  (bare skin reduces by the natural resistance alone). */
export function pcaaoCompareShieldToUnderArmor(target, struckBodyPart, naturalDamResist, modules) {
  const shield = leftHandShield(target);
  const shieldReduced = pcaaoPercentageReductionAverage(
    shield,
    pcaaoArmorMaterialIdentifier(shield),
    100,
    naturalDamResist,
    true,
    modules,
  );
  const under = struckSlotItem(target, struckBodyPart);
  const underReduced = under
    ? pcaaoPercentageReductionAverage(
        under,
        pcaaoArmorMaterialIdentifier(under),
        100,
        naturalDamResist,
        false,
        modules,
        isPlayer(target),
      )
    : unityRound(F(100 * F(1 - naturalDamResist)));
  return shieldReduced <= underReduced;
}

/** The natural damage resistance: endurance x0.002, strength x0.001,
 *  willpower x0.001 above 50, float32. The C# computes `Mathf.Clamp(-0.2, 0.2)` and discards it; this game
 *  applies it, a departure, so stats past 100 never add resistance past 0.2. Below 100 it never binds. */
export function pcaaoNaturalDamageResistance(target) {
  let n = F((stat(target, 'endurance') - 50) * F(0.002));
  n = F(n + F((stat(target, 'strength') - 50) * F(0.001)));
  n = F(n + F((stat(target, 'willpower') - 50) * F(0.001)));
  return Math.max(-NATURAL_RESIST_MAX, Math.min(NATURAL_RESIST_MAX, n));
}
/** The most natural damage resistance gives either way: the C#'s own clamp. */
export const NATURAL_RESIST_MAX = F(0.2);

/** The armour points that would halve a blow: `points` take points / (points + this) off it, so each more takes a
 *  little less and none ever takes a blow whole. */
export const ARMOR_POINTS_TO_HALVE = 100;
/** What `points` armour points leave of `damage`, before any rounding. @param {number} damage @param {number} points */
export const afterArmorPoints = (damage, points) =>
  points > 0 ? (damage * ARMOR_POINTS_TO_HALVE) / (ARMOR_POINTS_TO_HALVE + points) : damage;
/**
 * A blow after the port's armour points on the part it struck: an armour affix's, a set's, an heirloom's and the
 * Firmament's. A departure, since the mod has no such points. The cut rounds up or down by chance, as often as its
 * fraction says: behind good armour a foe's blow is 2 or 3 points before its scale, where plain rounding would lose
 * most of a small cut. A blow that hurt keeps at least 1.
 * @param {any} target @param {number} struckBodyPart @param {number} damage @param {() => number} rolls
 * @returns {number}
 */
export function pcaaoArmorPointsReduction(target, struckBodyPart, damage, rolls) {
  const points = isPlayer(target) ? entityArmorPoints(target, struckBodyPart) : 0;
  if (!(points > 0) || !(damage > 0)) return damage;
  return Math.max(1, Math.floor(afterArmorPoints(damage, points) + rolls()));
}

// ── CalculateAttackDamage, the overhaul ───────────────────────────
/**
 * The mod's CalculateAttackDamage(attacker, target, enemyAnimStateRecord,
 * weaponAnimTime, weapon), on the port's option bag: `damageMod` and
 * `toHitMod` are the caller's swing modifiers (the mod's own table is
 * DFU's), `backstabSkill` the striker's Backstabbing at a foe's back (0
 * otherwise; hostCombat.js backstabSkillOf), `weaponAnimTime` the bow's draw in
 * milliseconds. Returns the damage the port's tail then carries on.
 * `notes` is the HUD's report (hit / critical / backstab /
 * ineffective), written as the C# decides each. `onStruck` is handed
 * the body part the blow was rolled at, as the stock core's tail reads
 * its own (WIDGET-RECOIL).
 */
export function pcaaoAttackDamage(
  attacker,
  target,
  {
    weapon: weaponIn = null,
    damageMod = 0,
    toHitMod = 0,
    backstabSkill = 0,
    weaponAnimTime = 0,
    rolls = Math.random,
    dfRand = () => Math.floor(Math.random() * 32768),
    onMonsterHit = null,
    onInflictPoison = null,
    say = null,
    playerReflexes = null,
    notes = null,
    modules = pcaaoModules(),
    unaware = false,
    onStruck = null,
    blowShare = null,
    wraps = null,
    bladeless = false,
  } = {},
) {
  if (!attacker || !target) return 0;
  let weapon = weaponIn;
  let damageModifiers = 0,
    damage = 0,
    chanceToHitMod = 0,
    strikerBackstabSkill = 0;
  let skillID = 0;
  let unarmedAttack = false,
    weaponAttack = false,
    bluntWep = false,
    critSuccess = false;
  let critDamMulti = F(1),
    critHitAddi = 0,
    matReqDamMulti = F(1);
  const AITarget = isPlayer(target) ? null : target;
  const AIAttacker = isPlayer(attacker) ? null : attacker;
  // an enemy's weapon loses to its own natural attack when that averages higher
  if (AIAttacker && weapon) {
    const wepAvg = int((weaponMinDamage(weapon.templateIndex) + weaponMaxDamage(weapon.templateIndex)) / 2);
    const b = AIAttacker.basics ?? {};
    if (int(((b.minDamage ?? 0) + (b.maxDamage ?? 0)) / 2) > wepAvg) weapon = null;
  }
  const struckWith = weapon; // WEAR-VANILLA: the weapon the blow is struck with - never a monster's stand-in below
  if (weapon) {
    if (modules.softMaterialRequirements) {
      if ((target.minMetalToHit ?? -1) > weapon.material) {
        let m = F((target.minMetalToHit ?? -1) - weapon.material);
        m = m <= 0 ? F(1) : F(F(Math.min(F(m * F(0.2)), F(0.9)) - 1) * -1);
        matReqDamMulti = m;
      }
      skillID = weaponSkillOf(weapon);
      if (skillID === SKILLS.BluntWeapon) bluntWep = true;
    } else {
      if ((target.minMetalToHit ?? -1) > weapon.material) {
        if (isPlayer(attacker)) say?.(materialIneffectiveText());
        if (notes) notes.ineffective = true;
        return 0;
      }
      skillID = weaponSkillOf(weapon);
      if (skillID === SKILLS.BluntWeapon) bluntWep = true;
    }
  } else {
    skillID = SKILLS.HandToHand;
  }
  // BAL2 (bible/05-Combat/Balance-Arc.md section 4): A DEPARTURE - ONE RULE FOR EVERY STRIKER. The mod gave the player
  // half his skill again to hit and a foe its skill alone, and the player's crit twice the foe's damage and two and a
  // half times its aim; a foe's Long Blade and Critical Strike are the same skills as the player's and are read the same
  // way now (a duel was always both players'). The armour term is NOT made one rule: the player's flat 100 is the mod's
  // premise (armour reduces damage, never the chance to be hit), and every even version of it eases the fight.
  chanceToHitMod = Math.ceil(F(skill(attacker, skillID) * F(1.5)));
  if (modules.criticalStrikesIncreaseDamage) {
    critSuccess = pcaaoCriticalStrike(attacker, rolls) && !temperedTurns(attacker, target, rolls);
    if (critSuccess) {
      const crit = skill(attacker, SKILLS.CriticalStrike);
      critDamMulti = F(F(F(int(crit / 5) * F(0.05)) + 1) + ruthlessShare(attacker, target));
      if (notes) notes.ruthless = true;
      critHitAddi = int(crit / 4);
      chanceToHitMod += critHitAddi;
      if (notes) notes.critical = true;
    }
  }
  if (isPlayer(attacker)) {
    damageModifiers += damageMod; // CalculateSwingModifiers(ScreenWeapon)
    chanceToHitMod += toHitMod;
    const prof = pcaaoProficiencyModifiers(attacker, weapon);
    damageModifiers += prof.damageMod;
    chanceToHitMod += prof.toHitMod;
    const racial = pcaaoRacialModifiers(attacker, weapon, attacker);
    damageModifiers += racial.damageMod;
    chanceToHitMod += racial.toHitMod;
    // CalculateBackstabChance(player, null, enemyAnimStateRecord), minus its to-hit: a departure (backstabLaw.js)
    strikerBackstabSkill = backstabSkill;
  }
  const struckBodyPart = pcaaoStruckBodyPart(rolls());
  onStruck?.(struckBodyPart); // WIDGET-RECOIL: the part this core rolled, to the port's tail (the Shield Widget's "on shield" Recoil)
  if (skillID === SKILLS.HandToHand) {
    unarmedAttack = true;
    if (isPlayer(attacker) || isClassEnemy(AIAttacker)) {
      if (pcaaoSuccessfulHit(attacker, target, chanceToHitMod, struckBodyPart, rolls, modules, notes)) {
        if (notes) notes.hit = true;
        damage = pcaaoHandToHandAttackDamage(attacker, target, damageModifiers, isPlayer(attacker), rolls, {
          unaware: !!unaware,
          wraps,
        }); // BAL10: the host's word, for the fists' blow modifiers; HAND-WRAPS: and the wraps' lines (formulas.js)
      }
    } else if (AIAttacker) {
      if (pcaaoSpecialWeaponCheckForMonsters(attacker)) {
        unarmedAttack = false;
        weaponAttack = true;
        weapon = pcaaoMonsterWeaponAssign(attacker, rolls);
        skillID = weaponSkillOf(weapon);
        if (skillID === SKILLS.BluntWeapon) bluntWep = true;
      }
      const b = AIAttacker.basics ?? {};
      const spans = [
        [b.minDamage ?? 0, b.maxDamage ?? 0],
        [b.minDamage2 ?? 0, b.maxDamage2 ?? 0],
        [b.minDamage3 ?? 0, b.maxDamage3 ?? 0],
      ];
      const reflexes = playerReflexes ?? (isPlayer(target) ? target.reflexes : null) ?? 2;
      const reflexesChance = 50 - 10 * (reflexes - 2);
      for (const [min, max] of spans) {
        if (
          dfRand() % 100 < reflexesChance &&
          min > 0 &&
          pcaaoSuccessfulHit(attacker, target, chanceToHitMod, struckBodyPart, rolls, modules, notes)
        ) {
          if (notes) notes.hit = true;
          const hit = range(min, max, rolls);
          if (hit > 0 && onMonsterHit) onMonsterHit(attacker, target, hit);
          damage += hit;
        }
      }
      if (damage >= 1) damage = pcaaoHandToHandAttackDamage(attacker, target, damage, false, rolls);
    }
  } else if (weapon) {
    weaponAttack = true;
    chanceToHitMod += pcaaoWeaponToHit(weapon);
    if (modules.rolePlayRealismArchery)
      chanceToHitMod = rrAdjustWeaponHitChanceMod(chanceToHitMod, weaponAnimTime, weapon);
    if (pcaaoSuccessfulHit(attacker, target, chanceToHitMod, struckBodyPart, rolls, modules, notes)) {
      if (notes) notes.hit = true;
      damage = pcaaoWeaponAttackDamage(attacker, target, damageModifiers, weaponAnimTime, weapon, rolls, modules, {
        unaware: !!unaware,
      });
    }
    if (damage > 0 && !bladeless && (weapon.poisonType ?? -1) !== -1) {
      if (onInflictPoison) onInflictPoison(attacker, target, weapon.poisonType);
      weapon.poisonType = -1;
    }
  }
  damage = Math.max(0, damage);
  // what the blow rolled before any step below; each step is noted for the report's listeners, never read back
  if (notes) notes.rolled = damage;
  // the backstab joins the roll as a step of its own, so the critical strike below multiplies it with the rest
  damage = backstabDamage(damage, strikerBackstabSkill, say, notes);
  const beforeCritical = damage;
  if (critSuccess) damage = unityRound(F(damage * critDamMulti));
  noteBlowStep(notes, 'critical', beforeCritical, damage);
  // The heavy cut weighs the whole hit, its critical with it: laid on the roll alone, it would leave the critical's
  // points the foe's whole scale. Only this core's critical adds damage, so the stock core cuts the roll.
  damage = heavyRollNoted(attacker, target, damage, notes);
  const preMatReq = F(damage);
  damage = unityRound(F(damage * matReqDamMulti));
  const postMatReq = F(damage);
  noteBlowStep(notes, 'material', preMatReq, postMatReq);
  if (modules.softMaterialRequirements && isPlayer(attacker) && preMatReq > 0 && F(postMatReq / preMatReq) <= F(0.45)) {
    say?.('This Weapon Is Not Very Effective Against This Creature.', 1);
  }
  const naturalDamResist = pcaaoNaturalDamageResistance(target);
  const shield = leftHandShield(target);
  let shieldStrongSpot = false;
  shieldBlockSuccess = false;
  if (shield) {
    for (const part of SHIELD_PARTS.get(shield.templateIndex) ?? []) {
      if (shieldStrongSpot) break;
      if (part === struckBodyPart) shieldStrongSpot = true;
    }
    shieldBlockSuccess = pcaaoShieldBlockChanceCalculation(target, shieldStrongSpot, shield, rolls);
    if (shieldBlockSuccess)
      shieldBlockSuccess = pcaaoCompareShieldToUnderArmor(target, struckBodyPart, naturalDamResist, modules);
  }
  if (modules.conditionBasedEffectiveness && isPlayer(attacker) && weapon) {
    const unworn = damage;
    damage = pcaaoAlterDamageBasedOnWepCondition(damage, bluntWep, weapon, modules.equipmentDamageEnhanced); // BAL1: the edge rides the mod's wear
    noteBlowStep(notes, 'condition', unworn, damage);
  }
  if (damage < 1) return damage;
  // The CLASS's own DamageEquipment (`DamageEquipment(attacker, target,
  // num2, weapon, num10)` - the static, not FormulaHelper's), so the
  // overhaul always wears gear its way, PRE-reduction, whatever the
  // equipmentDamageEnhanced switch registered for DFU's own path.
  // WEAR-VANILLA (2026-10-01, the repair triage: "Disable the modded feature that increases durability loss. Vanilla
  // values work fine"): A DEPARTURE - only while that module is on. Off (the port's default, modSettings.js), the blow
  // wears what FormulaHelper's DamageEquipment says, below the reduction.
  // TWO-HANDS (AUDIT 2, bible/05-Combat/Two-Hands.md): THE OFF HAND'S SHARE (formulas.js `blowShare`), laid here ahead of
  // either wear - the formula's tail shared the blow after this core had worn the gear by the whole roll - and said
  // (`notes.shared`), so the tail does not share it twice
  const shared = (d) => (blowShare && d > 0 ? blowShare(d) : d);
  if (blowShare && notes) notes.shared = true;
  if (modules.equipmentDamageEnhanced && !bladeless)
    pcaaoDamageEquipment(attacker, target, shared(damage), weapon, struckBodyPart, { rolls, say, modules });
  const unarmoured = damage;
  if (AITarget && isMonster(AITarget)) {
    if (!pcaaoArmorStruckVerification(target, struckBodyPart))
      damage = pcaaoPercentageReductionCalculationForMonsters(attacker, target, damage, bluntWep, naturalDamResist);
    else if (unarmedAttack)
      damage = pcaaoArmorDamageReductionWithUnarmed(
        attacker,
        target,
        damage,
        struckBodyPart,
        naturalDamResist,
        modules,
      );
    else if (weaponAttack)
      damage = pcaaoArmorDamageReductionWithWeapon(
        attacker,
        target,
        damage,
        weapon,
        struckBodyPart,
        naturalDamResist,
        modules,
      );
  } else if (unarmedAttack) {
    damage = pcaaoArmorDamageReductionWithUnarmed(attacker, target, damage, struckBodyPart, naturalDamResist, modules);
  } else if (weaponAttack) {
    damage = pcaaoArmorDamageReductionWithWeapon(
      attacker,
      target,
      damage,
      weapon,
      struckBodyPart,
      naturalDamResist,
      modules,
    );
  }
  // the armour's cut takes in a shield's block and the body's own resistance, as the reductions above weigh them
  noteBlowStep(notes, 'armour', unarmoured, damage);
  const unpointed = damage;
  damage = pcaaoArmorPointsReduction(target, struckBodyPart, damage, rolls);
  noteBlowStep(notes, 'armourPoints', unpointed, damage);
  noteArmourCut(notes, unarmoured, damage);
  if (notes && shieldBlockSuccess) notes.shieldBlocked = true;
  const unshared = damage;
  damage = shared(damage);
  noteBlowStep(notes, 'offHand', unshared, damage);
  damage = grazeNoted(damage, notes);
  // WEAR-VANILLA, the module off: FormulaHelper's DamageEquipment (formulas.js damageEquipment, Roleplay Realism's slot
  // inside it), with the weapon the blow was struck with - a monster's stand-in is the overhaul's device, so a claw
  // wears no armour, as in DFU - and (AUDIT ECON W1) by the damage that WENT THROUGH, after the reduction above. DFU's
  // armour turns a blow aside and the blow wears nothing; the overhaul's lets nearly every blow land and takes its
  // share off it instead, so the share it took wears nothing either. Fed the damage before the reduction, gear wore 1.3
  // to 2.5 times DFU's rate a swing (a level-20 player in Daedric lost 2.5 times DFU's armour to a Knight's swing);
  // after it, 0.7 to 1.2 times. The duel reads its blow the same way (scenes/world.js, the defender's own damage). The
  // rest of the overhaul - the hit, the damage, the reduction - is untouched.
  if (!modules.equipmentDamageEnhanced)
    damageEquipment(attacker, target, damage, struckWith, struckBodyPart, { rolls, say, bladeless });
  // The Ring of Namira's payload (the C# dispatches it here for an
  // enemy's blow on the player) is the port's struck hook at the tail
  // of formulas.calculateAttackDamage, fed this very damage.
  return damage;
}

// ── RegisterOverride ──────────────────────────────────────────────
/** InitMod: the three FormulaHelper members the mod registers, each
 *  reading its module switch live and declining (undefined) when it is
 *  off, so the stock member stands. Idempotent; `read` for tests. */
export function installPcaao({ read = null, other = null } = {}) {
  const modules = () => pcaaoModules(read ?? undefined, other ?? undefined);
  registerFormulaOverride('damageModifier', (strength) =>
    modules().fixedStrengthDamageModifier ? pcaaoDamageModifier(strength) : undefined,
  );
  registerFormulaOverride('damageEquipment', (attacker, target, damage, weapon, struckBodyPart, opts = {}) => {
    const m = modules();
    if (!m.equipmentDamageEnhanced) return undefined;
    pcaaoDamageEquipment(attacker, target, damage, weapon, struckBodyPart, { ...opts, modules: m });
    return false;
  });
  registerFormulaOverride('calculateAttackDamage', (attacker, target, opts = {}) => {
    const m = modules();
    if (!m.armorHitFormulaRedone) return undefined;
    return pcaaoAttackDamage(attacker, target, { ...opts, modules: m });
  });
  // AC-COMPARE: the table the core above draws a blow's part from (pcaaoAttackDamage's pcaaoStruckBodyPart), on the
  // core's own switch - a reader that weighs the parts (the enhanced pack's overall armour) follows the core in force
  registerFormulaOverride('struckBodyPartTable', () =>
    modules().armorHitFormulaRedone ? PCAAO_BODY_PARTS : undefined,
  );
  // AUDIT PCO1: InitMod's archery arm registers AdjustWeaponHitChanceMod
  // and AdjustWeaponAttackDamage on FormulaHelper whatever the armour
  // module says, so DFU's STOCK CalculateAttackDamage bends a bow's hit
  // and damage by the draw when the redone formula is off. The port's
  // stock path consults these two names (formulas.js); the overhaul's
  // own core reads the switch directly.
  registerFormulaOverride('adjustWeaponHitChanceMod', (attacker, target, hitChanceMod, weaponAnimTime, weapon) =>
    modules().rolePlayRealismArchery ? rrAdjustWeaponHitChanceMod(hitChanceMod, weaponAnimTime, weapon) : undefined,
  );
  registerFormulaOverride('adjustWeaponAttackDamage', (attacker, target, damage, weaponAnimTime, weapon) =>
    modules().rolePlayRealismArchery ? rrAdjustWeaponAttackDamage(damage, weaponAnimTime, weapon) : undefined,
  );
  return true;
}
export function uninstallPcaao() {
  registerFormulaOverride('damageModifier', null);
  registerFormulaOverride('damageEquipment', null);
  registerFormulaOverride('calculateAttackDamage', null);
  registerFormulaOverride('struckBodyPartTable', null); // AC-COMPARE
  registerFormulaOverride('adjustWeaponHitChanceMod', null);
  registerFormulaOverride('adjustWeaponAttackDamage', null);
}
