// The starting spellbook by skill from Roleplay & Realism: Items (RoleplayRealismItemsMod.cs, Hazelnut & Ralzar, MIT,
// :900-1096): the mod's nine spells as classic records, and AssignSkillSpellbook, which hands an online character its
// first book (the mod is the room's whole online). A leaf of the spell cost and the skills alone, so the account
// service can hold a newborn's book to it (net/realm/birthBook.js) without the kits' item and combat factories.
import { classicCastingCost } from '../spellcost.js';
import { SKILLS } from '../skills.js';

// ---- the nine spells (:1001-1096) as classic records -----------------------
// The mod builds EffectBundleSettings; the port's spellbook and caster
// read SPELLS.STD-shaped records (formats/spellsStd.js), which is the
// same data the other way round - EntityEffectBroker
// .ClassicEffectRecordToEffectSettings (:950-977) maps durationBase/
// Mod/PerLevel, chanceBase/Mod/PerLevel and magnitudeBaseLow/High,
// LevelBase/High, PerLevel onto DurationBase/Plus/PerLevel, Chance...,
// MagnitudeBaseMin/Max, PlusMin/Max, PerLevel, and ClassicTargetIndex/
// ClassicElementIndex onto the two enums (:985-1027). A field the mod's
// initialiser leaves unset is the C# struct's 0, carried as 0 here.
// Each effect's classic key is its DFU class's MakeClassicKey.
const TARGET = Object.freeze({ CasterOnly: 0, ByTouch: 1, SingleTargetAtRange: 2 });
const ELEMENT = Object.freeze({ Shock: 3, Magic: 4 });
const EFFECT_KEY = Object.freeze({
  DamageHealth: [4, 0],
  Slowfall: [25, 255],
  LightNormal: [15, 255],
  CreateItem: [2, 255],
  HealHealth: [10, 8],
  HealFatigue: [10, 9],
  Levitate: [14, 255],
  Open: [17, 255],
});
const UNUSED_EFFECT = Object.freeze({
  type: -1,
  subType: -1,
  durationBase: 0,
  durationMod: 0,
  durationPerLevel: 0,
  chanceBase: 0,
  chanceMod: 0,
  chancePerLevel: 0,
  magnitudeBaseLow: 0,
  magnitudeBaseHigh: 0,
  magnitudeLevelBase: 0,
  magnitudeLevelHigh: 0,
  magnitudePerLevel: 0,
});
const effect = (key, { duration = [0, 0, 0], chance = [0, 0, 0], magnitude = [0, 0, 0, 0, 0] } = {}) => ({
  type: EFFECT_KEY[key][0],
  subType: EFFECT_KEY[key][1],
  durationBase: duration[0],
  durationMod: duration[1],
  durationPerLevel: duration[2],
  chanceBase: chance[0],
  chanceMod: chance[1],
  chancePerLevel: chance[2],
  magnitudeBaseLow: magnitude[0],
  magnitudeBaseHigh: magnitude[1],
  magnitudeLevelBase: magnitude[2],
  magnitudeLevelHigh: magnitude[3],
  magnitudePerLevel: magnitude[4],
});
/** The port's own indices for the nine, past every SPELLS.STD record. */
export const RRI_SPELL_INDEX_BASE = 990;
function spell(i, name, target, element, icon, effects) {
  const rec = {
    effects: [...effects, UNUSED_EFFECT, UNUSED_EFFECT].slice(0, 3).map((e) => ({ ...e })),
    element,
    rangeType: target,
    name,
    icon,
    index: RRI_SPELL_INDEX_BASE + i,
    rri: true,
  };
  rec.cost = classicCastingCost(rec);
  return Object.freeze(rec);
}
/** RoleplayRealismItemsModData.csv - the spell names. */
export const RRI_SPELLS = Object.freeze({
  minorShock: spell(0, 'Minor Shock', TARGET.ByTouch, ELEMENT.Shock, 37, [
    effect('DamageHealth', { magnitude: [2, 10, 1, 2, 1] }),
  ]), // "2-10 + 1-2 per 1 lev"
  arcaneArrow: spell(1, 'Arcane Arrow', TARGET.SingleTargetAtRange, ELEMENT.Magic, 57, [
    effect('DamageHealth', { magnitude: [5, 6, 1, 1, 2] }),
  ]),
  gentleFall: spell(2, 'Gentle Fall', TARGET.CasterOnly, ELEMENT.Magic, 31, [
    effect('Slowfall', { duration: [2, 1, 2] }),
  ]),
  candle: spell(3, 'Candle', TARGET.CasterOnly, ELEMENT.Magic, 22, [effect('LightNormal', { duration: [4, 4, 1] })]),
  knickKnack: spell(4, 'Knick-Knack', TARGET.CasterOnly, ELEMENT.Magic, 26, [
    effect('CreateItem', { duration: [4, 1, 2] }),
  ]),
  salveBruise: spell(5, 'Salve Bruise', TARGET.CasterOnly, ELEMENT.Magic, 13, [
    effect('HealHealth', { magnitude: [3, 6, 0, 0, 1] }),
  ]),
  smellingSalts: spell(6, 'Smelling Salts', TARGET.CasterOnly, ELEMENT.Magic, 10, [
    effect('HealFatigue', { magnitude: [3, 6, 0, 0, 1] }),
  ]),
  rise: spell(7, 'Rise', TARGET.CasterOnly, ELEMENT.Magic, 13, [effect('Levitate', { duration: [1, 1, 2] })]),
  knock: spell(8, 'Knock', TARGET.CasterOnly, ELEMENT.Magic, 3, [
    effect('Open', { duration: [1, 1, 0], chance: [8, 0, 2] }),
  ]),
});

// ---- AssignSkillSpells (:916-968) -------------------------------------------
/** A classic pick is a SPELLS.STD index (UESP lists them at Daggerfall:SPELLS.STD_indices). */
export function assignSkillSpells(spells, skill, primary, spellsByIndex) {
  const classic = (id) => {
    const sp = spellsByIndex?.get?.(id);
    if (sp) spells.push(sp);
  };
  switch (skill) {
    case SKILLS.Alteration:
      spells.push(RRI_SPELLS.gentleFall);
      if (primary) classic(38); // Jumping
      return;
    case SKILLS.Destruction:
      spells.push(RRI_SPELLS.arcaneArrow);
      if (primary) spells.push(RRI_SPELLS.minorShock);
      return;
    case SKILLS.Illusion:
      spells.push(RRI_SPELLS.candle);
      if (primary) classic(44); // Chameleon
      return;
    case SKILLS.Mysticism:
      spells.push(RRI_SPELLS.knock);
      spells.push(RRI_SPELLS.knickKnack);
      if (primary) {
        classic(1);
        classic(94);
      } // Fenrik's Door Jam, Recall!
      return;
    case SKILLS.Restoration:
      spells.push(RRI_SPELLS.salveBruise);
      if (primary) {
        spells.push(RRI_SPELLS.smellingSalts);
        classic(97);
      } // Balyna's Balm
      return;
    case SKILLS.Thaumaturgy:
      classic(2); // Buoyancy
      if (primary) spells.push(RRI_SPELLS.rise);
      return;
    default:
      return;
  }
}
/** AssignSkillSpellbook (:900-914): StartGameBehaviour.AssignStartingSpells'
 *  replacement - the three primary skills (primary: true) then the three
 *  major. Answers the spell list. */
export function assignSkillSpellbook(career, spellsByIndex) {
  const spells = [];
  for (const skill of career?.primarySkills ?? []) assignSkillSpells(spells, skill, true, spellsByIndex);
  for (const skill of career?.majorSkills ?? []) assignSkillSpells(spells, skill, false, spellsByIndex);
  return spells;
}
