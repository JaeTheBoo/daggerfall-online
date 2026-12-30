// RF1 (2026-09-14, Mac: "is there anything in the codebase that can
// benefit from a refactor. This is our first time going against parity
// with DFU ... Lets tackle each one at a time"): ENTITY MODIFIER
// CHANNELS - the one home for what a wearer carries, read once per
// channel by DFU's formulas.
//
// THE PROBLEM IT REMOVES. Loot rarity (LR1-LR4), the port's first
// departure from DFU's rules, had to add a term of its own INSIDE five
// verbatim formulas beside the enchantment fold's: the hit formula's
// armour line (`+ enchantArmorMod(target) - affixArmor(target, part)`),
// PCAAO's copy of it, the weapon damage roll, liveStat, skillValue, the
// saving throw and the carrying capacity. Two producers, two reads, at
// every site - and the next departure (a set bonus, a blessing, a
// difficulty mode) would be a third term at each of them.
//
// THE SHAPE. Every producer of a modifier is a FOLD: a function of the
// entity that answers one `mods` record of the channels below (or
// EMPTY when its switch is off). The folds are registered here
// (registerEntityFold), run together by computeEntityMods at the two
// seams a worn set changes - equip.js's listener (every equipItem /
// unequipItem and the save's rebuildEquipState) and the magic round
// (worldTick, after DFU's own enchantment fold) - and summed onto ONE
// cached field, `entity._mods`. A formula reads ONE accessor per
// channel; the accessor adds DFU's own enchantment channel (kept
// verbatim in enchantments.js with its min-set quirks) to the sum.
//
// THE CHANNELS (the port's; DFU's own live beside them):
//   armorParts[7]   armour points on that body part: a share off a blow's
//                   damage (pcaao.js), or off its chance to land (stock)
//   stats{name}     an attribute, by STAT_KEYS_ORDER name (liveStat)
//   skills{id}      a skill, by id (skillValue); gearSkills{id} its part off worn pieces, the folds registered as `gear`
//   resist{element} a saving-throw bonus per element name
//   weightMult      a fraction on the carrying capacity
//   standing[5]     LOOT14: standing with the five social groups (clothingStanding.js reads it into reactionMods)
//   warmth          LOOT14: degrees of clothing warmth (survival/needs.js hands it to the felt temperature)
//   dry             LOOT14: % less of the weather's soaking (the same)
//   coldDegrees, heatDegrees  degrees the cold and the heat are felt less
//   fatigueLess     LOOT15: % less of the minute's fatigue drain (scenes/shared.js fatigueLossMultiplierFor)
//   fallLess, airJumps  % less of a fall's damage (scenes/shared.js applyFallLanding), and jumps more in mid-air (motor.js)
//   runLess, roamMore  % slower to run on foot, and % faster away from a fight (skills.js runStrideOf)
//   magickaLess     % off the whole maximum magicka (chargen.js defineLiveMaxMagicka)
//   healthLess      % off the whole maximum health (chargen.js defineLiveMaxHealth)
//   support{kind}   what the affixes that add no damage give together, by kind (loot/supportPowers.js; entitySupport)
//   magicka         points on the maximum magicka, read beside Renown's (chargen.js defineLiveMaxMagicka), so a save takes
//                   both off (offlineVitals) and the magery's third is never taken of them (passiveSpecials.js)
// and, for the item in hand rather than the wearer:
//   weapon damage   registerWeaponDamageMod - a function over the
//                   weapon's rolled damage (calculateAttackDamage)
//
// statMods.js and skills.js stay import-free leaves: they read `entity._mods` directly, as they read `_enchantMods`.
//
// OFF IS DFU EXACTLY: with no fold registered, or every fold answering
// EMPTY, every accessor answers the enchantment channel alone.

import {
  enchantArmorMod,
  enchantArmorDisplayMod,
  enchantSkillMod,
  enchantWeightAllowanceMult,
} from './enchantments.js';
import { addEquipChangeListener } from './equip.js';
import { openBlowCeiling, closeBlowCeiling } from './powerCeiling.js'; // POWER-CEILING: the blow's powers multiplied, held under one product
import { NUMBER_BODY_PARTS } from './armorMaterials.js'; // one home for the seven (audit24's one-home ratchet)
export { NUMBER_BODY_PARTS };
/** LOOT14/LOOT15 (the Loot arc II, bible/06-Systems/Loot-II-Arc.md sections 6 and 7): the social groups a standing
 *  channel counts (FactionFile.SocialGroups 0..4), and the wardrobe's plain numbers, summed fold by fold. */
export const STANDING_CHANNELS = 5;
export const WARDROBE_CHANNELS = Object.freeze([
  'warmth',
  'dry',
  'coldDegrees',
  'heatDegrees',
  'fatigueLess',
  'fallLess',
  'runLess',
  'roamMore',
  'airJumps',
  'magickaLess',
  'healthLess',
]);
/** The empty record every fold may answer; frozen, shared. */
export const EMPTY_MODS = Object.freeze({
  armorParts: Object.freeze(new Array(NUMBER_BODY_PARTS).fill(0)),
  stats: Object.freeze({}),
  skills: Object.freeze({}),
  gearSkills: Object.freeze({}),
  resist: Object.freeze({}),
  resistPast: Object.freeze({}), // per cent off what still lands of an element (lootRarity.js affixFold)
  weightMult: 0,
  standing: Object.freeze(new Array(STANDING_CHANNELS).fill(0)),
  ...Object.fromEntries(WARDROBE_CHANNELS.map((k) => [k, 0])),
  magicka: 0, // EG15: the maximum magicka's points
  healthPct: 0, // per cent on Daggerfall's own maximum health (chargen.js defineLiveMaxHealth reads it)
  support: Object.freeze({}),
  might: Object.freeze({}), // what the affixes that add damage give together, by kind (loot/damagePowers.js)
  statPct: Object.freeze({}), // per cent on an attribute's own points and the `stats` above (statMods.js liveStatTotal)
});
/** A fresh, writable record for a fold to fill. */
export const newMods = () => ({
  armorParts: new Array(NUMBER_BODY_PARTS).fill(0),
  stats: {},
  skills: {},
  gearSkills: {},
  resist: {},
  resistPast: {},
  weightMult: 0,
  standing: new Array(STANDING_CHANNELS).fill(0),
  ...Object.fromEntries(WARDROBE_CHANNELS.map((k) => [k, 0])),
  magicka: 0,
  healthPct: 0,
  support: {},
  might: {},
  statPct: {},
});

const _folds = new Map();
/** The names of the folds that read worn pieces. */
const _gearFolds = new Set();
/** Register a fold by name: `fn(entity) -> mods` (any channel may be
 *  absent). Re-registering a name replaces it; `null` removes it.
 *  `gear` marks a fold that reads worn pieces: its skill points are counted in `gearSkills` too. */
export function registerEntityFold(name, fn, { gear = false } = {}) {
  if (typeof fn === 'function') _folds.set(name, fn);
  else _folds.delete(name);
  if (gear && typeof fn === 'function') _gearFolds.add(name);
  else _gearFolds.delete(name);
}
export const entityFoldNames = () => [..._folds.keys()];

const _weaponMods = new Map();
/** Register a weapon-damage modifier by name: `fn(weapon, damage) -> damage`. */
export function registerWeaponDamageMod(name, fn) {
  if (typeof fn === 'function') _weaponMods.set(name, fn);
  else _weaponMods.delete(name);
}
const _blowMods = new Map();
/** SIGIL1: register a modifier over a WEAPON BLOW's whole damage - `fn(weapon, damage, attacker, target, info) -> damage`,
 *  read at the tail of FormulaHelper's weapon damage (after the strength, the material and the enemy-type term, before
 *  DFU's mod hook, its last line), where the
 *  attacker and the target are known: the online sigil (systems/sigil/sigil.js) is the one that needs them.
 *  SET2: `info` is what the striker's host knew and the formula could not - `{ unaware }`, the struck foe had not
 *  noticed the striker (its AI's `detected`, read where the foe RECORD is in hand: combat/playerWeapon.js foeUnaware).
 *  AUDIT MARTIAL L2 F7: `{ estimate: true }` - the Stats page's reading of a blow (combat/combatStats.js), no blow at all:
 *  a modifier answers it as it would the blow and KEEPS NOTHING - no fraction carried, no "next blow" window spent (the
 *  page ran every modifier some five hundred times a build, and its reading moved the real blows after it).
 *  Read under EITHER core - DFU's (combat/formulas.js weaponAttackDamage) and PCAAO's (combat/pcaao.js
 *  pcaaoWeaponAttackDamage). */
export function registerWeaponBlowMod(name, fn) {
  if (typeof fn === 'function') _blowMods.set(name, fn);
  else _blowMods.delete(name);
}
const NO_BLOW_INFO = Object.freeze({ unaware: false });
/** The blow's damage through every registered blow modifier, in registration order. POWER-CEILING: inside one product
 *  (powerCeiling.js) - each modifier asks blowRoom for its per cent, so together they stay under BLOW_MOST. */
export function weaponBlowMods(weapon, damage, attacker, target, info = NO_BLOW_INFO) {
  let d = damage;
  const was = openBlowCeiling();
  // AUDIT SET L6: a modifier that throws is skipped, as every other seam here skips one - a blow modifier now reaches a
  // second foe's whole damage door and death (SET3's Cleave), and a throw there aborted the swing that carried it
  try {
    for (const fn of _blowMods.values()) {
      try {
        const next = fn(weapon, d, attacker, target, info ?? NO_BLOW_INFO);
        if (Number.isFinite(next)) d = next;
      } catch (e) {
        console.warn('[entityMods] a blow modifier threw', e?.message ?? e);
      }
    }
  } finally {
    closeBlowCeiling(was);
  }
  return d;
}

const _wholeBlowMods = new Map();
/**
 * @typedef {{ times?: number, wraps?: any }} WholeBlowInfo how many times larger the blow was before armour, and a
 *   fist's wraps
 */
/**
 * Registers by `name` a modifier over a player's whole blow, `fn(weapon, damage, attacker, target, info) -> damage`: read
 * at the tail of the damage formula, once the critical strike, the backstab and the armour are in the number. The
 * modifiers of `registerWeaponBlowMod` come before all three and share one ceiling. What is not a function removes it.
 * @param {string} name
 * @param {((weapon: any, damage: number, attacker: any, target: any, info: WholeBlowInfo) => number) | null} fn
 */
export function registerWholeBlowMod(name, fn) {
  if (typeof fn === 'function') _wholeBlowMods.set(name, fn);
  else _wholeBlowMods.delete(name);
}
/**
 * The whole blow's damage through every such modifier, in registration order. One that throws is passed over.
 * @param {any} weapon null for a fist @param {number} damage @param {any} attacker @param {any} target
 * @param {WholeBlowInfo} [info]
 */
export function wholeBlowMods(weapon, damage, attacker, target, info = {}) {
  let whole = damage;
  for (const fn of _wholeBlowMods.values()) {
    try {
      const next = fn(weapon, whole, attacker, target, info);
      if (Number.isFinite(next)) whole = next;
    } catch (e) {
      console.warn('[entityMods] a whole blow modifier threw', e?.message ?? e);
    }
  }
  return whole;
}

/** The channels that hold a plain number for each kind or name. */
const KIND_CHANNELS = Object.freeze(['support', 'might', 'statPct']);
/** Run every fold and sum the channels onto `entity._mods`. Called at
 *  every equip change and every magic round; cheap for an entity that
 *  wears nothing the folds care about. */
export function computeEntityMods(entity) {
  if (!entity) return EMPTY_MODS;
  const out = newMods();
  for (const [name, fn] of _folds) {
    let m;
    try {
      m = fn(entity);
    } catch (e) {
      console.warn('[entityMods] a fold threw', e);
      continue;
    }
    if (!m) continue;
    if (Array.isArray(m.armorParts))
      for (let i = 0; i < NUMBER_BODY_PARTS; i++) out.armorParts[i] += m.armorParts[i] | 0;
    for (const [k, v] of Object.entries(m.stats ?? {})) out.stats[k] = (out.stats[k] ?? 0) + (v | 0);
    const worn = _gearFolds.has(name);
    for (const [k, v] of Object.entries(m.skills ?? {})) {
      out.skills[k] = (out.skills[k] ?? 0) + (v | 0);
      if (worn) out.gearSkills[k] = (out.gearSkills[k] ?? 0) + (v | 0);
    }
    for (const [k, v] of Object.entries(m.resist ?? {})) out.resist[k] = (out.resist[k] ?? 0) + (v | 0);
    for (const [k, v] of Object.entries(m.resistPast ?? {}))
      out.resistPast[k] = (out.resistPast[k] ?? 0) + (Number(v) || 0);
    out.weightMult += Number(m.weightMult) || 0;
    if (Array.isArray(m.standing))
      for (let g = 0; g < STANDING_CHANNELS; g++) out.standing[g] += Number(m.standing[g]) || 0; // LOOT14
    for (const k of WARDROBE_CHANNELS) out[k] += Number(m[k]) || 0;
    out.healthPct += m.healthPct | 0;
    out.magicka += m.magicka | 0; // EG15: whole points
    for (const channel of KIND_CHANNELS)
      for (const [k, v] of Object.entries(m[channel] ?? {}))
        out[channel][k] = (out[channel][k] ?? 0) + (Number(v) || 0);
  }
  entity._mods = out;
  return out;
}
export const entityModsOf = (entity) => entity?._mods ?? EMPTY_MODS;
/**
 * What the affixes of `kind` that add no damage (loot/supportAffixes.js) give `entity` together, 0 for none.
 * @param {any} entity @param {string} kind @returns {number}
 */
export const entitySupport = (entity, kind) => entityModsOf(entity).support?.[kind] ?? 0;
/**
 * What the affixes of `kind` that add damage (loot/damageAffixes.js) give `entity` together, 0 for none.
 * @param {any} entity @param {string} kind @returns {number}
 */
export const entityMight = (entity, kind) => entityModsOf(entity).might?.[kind] ?? 0;
addEquipChangeListener(computeEntityMods); // every equipItem/unequipItem, and the save's rebuildEquipState

// ── the accessors: ONE read per channel, DFU's channel included ─────
/** AUDIT SET P-M1: the port's armour POINTS on a struck part alone - an armour affix's, a set's - protection, positive. */
export const entityArmorPoints = (entity, bodyPart) => entityModsOf(entity).armorParts?.[bodyPart] ?? 0;
/** DFU's two enchantment channels alone (FormulaHelper.cs:1158's Increased + Decreased) - for a core that reads them
 *  apart from the port's points (PCAAO's player term). */
export const entityEnchantArmorMod = (entity) => enchantArmorMod(entity);
/** The hit formula's armour modifier for a struck part
 *  (FormulaHelper.cs:1158's Increased + Decreased, MINUS the port's
 *  points on that part). */
export const entityArmorMod = (entity, bodyPart) => enchantArmorMod(entity) - entityArmorPoints(entity, bodyPart);
/** The paperdoll's number for a part (RefreshArmourValues' Decreased
 *  MINUS Increased, PLUS the port's points - the doll's numbers rise
 *  as armour improves). */
export const entityArmorDisplayMod = (entity, bodyPart) =>
  enchantArmorDisplayMod(entity) + (entityModsOf(entity).armorParts?.[bodyPart] ?? 0);
/** The skill modifier (EnhancesSkill's channel plus the port's). */
export const entitySkillMod = (entity, skillId) =>
  enchantSkillMod(entity, skillId) + (entityModsOf(entity).skills?.[skillId] ?? 0);
/** The attribute modifier (the port's; DFU's own stat mods ride
 *  activeEffects, which liveStat sums itself). */
export const entityStatMod = (entity, stat) => entityModsOf(entity).stats?.[stat] ?? 0;
/** The carrying-capacity multiplier (IncreasedWeightAllowance's plus the port's). */
export const entityWeightMult = (entity) => enchantWeightAllowanceMult(entity) + (entityModsOf(entity).weightMult ?? 0);
/** The saving-throw bonus over the elements a spell carries, by name. */
export function entityResistMod(entity, elements) {
  const r = entityModsOf(entity).resist;
  let out = 0;
  for (const el of elements ?? []) if (r?.[el]) out += r[el];
  return out;
}
/** The per cent worn resistance past the saving throw takes off what lands of a spell of `elements`: the most of them. */
export const entityResistPast = (entity, elements) =>
  Math.max(0, ...(elements ?? []).map((el) => entityModsOf(entity).resistPast?.[el] ?? 0));
/** What the striker's gear adds to a weapon's own roll before its modifiers (systems/weaponMastery.js
 *  weaponGearAdd registers it; both cores read it here, off the import cycle a direct read would make). */
let _rollAdd = null;
export function registerWeaponRollAdd(fn) {
  _rollAdd = typeof fn === 'function' ? fn : null;
}
export const weaponRollAdd = (attacker, weapon, target, rolls) =>
  _rollAdd ? Number(_rollAdd(attacker, weapon, target, rolls)) || 0 : 0;
/** The weapon's roll with its gear, remembering the share that was the weapon's own. A blow wears its weapon by a
 *  tenth of its damage (formulas.js damageEquipment); without the share, a geared hit wore the blade many times the
 *  base rate. damageEquipment takes the share (takeWeaponWearShare) and wears the blade by that part alone. */
let _wearShare = 1;
export function weaponRollWithGear(roll, attacker, weapon, target, rolls) {
  const add = weaponRollAdd(attacker, weapon, target, rolls);
  _wearShare = add > 0 ? Math.max(0, roll) / Math.max(1, roll + add) : 1;
  return roll + add;
}
/** The share of the last rolled blow that was the weapon's own (1 with no gear), and back to 1 - read once per blow. */
export function takeWeaponWearShare() {
  const share = _wearShare;
  _wearShare = 1;
  return share;
}
/** The weapon's rolled damage through every registered modifier, in
 *  registration order. */
export function weaponDamageMods(weapon, damage) {
  let d = damage;
  for (const fn of _weaponMods.values()) d = fn(weapon, d);
  return d;
}
