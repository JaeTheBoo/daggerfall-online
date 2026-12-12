// What raises a seat's attributes on the server: only an effect the server itself took. The page writes the save's
// list of effects (src/net/realm/sheetSlice.js), so a told entry could lift Strength past any spell; a seat's record
// reads none of the kinds that raise an attribute (toldOff), but the needs' entry, which its page runs and whose
// boons are a table's: it is held to what the needs can give. A Fortify the seat casts on itself or drinks lands on its
// magic target with the room's dice (seatMagic.js selfCast), runs the room's rounds as a foe's spell's effects do, and
// goes with the character to its next room. The sheet every roll reads wears what the target holds (wearBuffs).
import { isFortifyAttribute } from '../../src/systems/effects.js';
import { BOON } from '../../src/systems/survival/needs.js';

/** An effect of a self cast or a bottle that the server takes onto the seat's target: a Fortify Attribute. */
export const isBuffEffect = (/** @type {any} */ e) => !!e && isFortifyAttribute(e);
/** A live entry such an effect lands as (effects.js applySpell). */
export const isBuffEntry = (/** @type {any} */ a) => a?.kind === 'fortifyAttribute' && !a.ended;

/** What a drink adds to Personality at the most (survival/needs.js: the drink makes a little friendlier). */
export const DRINK_FRIENDLY_TOP = 5;
/**
 * The most the needs raise each attribute: a boon's points, Well fed's, Quenched's, Well rested's and Thriving's
 * (needs.js BOON), and a drink's on Personality.
 */
export const NEEDS_TOP = Object.freeze(
  Object.values(BOON).reduce(
    (top, gives) => {
      for (const [stat, v] of Object.entries(gives)) top[stat] = Math.max(top[stat] ?? 0, v);
      return top;
    },
    /** @type {Record<string, number>} */ ({ personality: DRINK_FRIENDLY_TOP }),
  ),
);
/** The needs' map as the needs can make it: what lowers whole, and what raises up to the needs' most for the stat. */
export const needsHeld = (/** @type {any} */ mods) =>
  Object.fromEntries(
    Object.entries(mods && typeof mods === 'object' ? mods : {})
      .map(([k, v]) => [k, Number(v) < 0 ? v : Math.min(Number(v) || 0, NEEDS_TOP[k] ?? 0)])
      .filter(([, v]) => v !== 0),
  );

/** A map of stat mods with only what lowers. */
const lowersOnly = (/** @type {any} */ mods) => Object.fromEntries(Object.entries(mods && typeof mods === 'object' ? mods : {}).filter(([, v]) => Number(v) < 0));

/**
 * The record's list without what the page told of an attribute raised: no Fortify, no artifact's gain, no raised
 * ceiling, a disease's or a poison's map held to what it takes away, and the needs' to what the needs give (a boon
 * is five points of a stat its table names, so a told entry lifts no stat past an honest one). A curse's entry is the record's
 * own, clipped to its table already, its raised ceiling with it (character.js clipCurses). The wards are read on their own (seatMagic.js
 * savedWards). Answers how many entries raised something.
 * @param {any} sheet
 */
export function toldOff(sheet) {
  const list = Array.isArray(sheet?.activeEffects) ? sheet.activeEffects : [];
  let raised = 0;
  const kept = [];
  for (const a of list) {
    if (!a || typeof a !== 'object') continue;
    if (a.kind === 'fortifyAttribute' || a.kind === 'artifact') {
      raised++;
      continue;
    }
    const entry = { ...a };
    if (entry.statMaxMods && a.kind !== 'racialOverride') {
      delete entry.statMaxMods;
      raised++;
    }
    if (a.kind === 'disease' || a.kind === 'poison') entry.statMods = lowersOnly(a.statMods);
    if (a.kind === 'survival') entry.statMods = needsHeld(a.statMods);
    kept.push(entry);
  }
  if (sheet) sheet.activeEffects = kept;
  return raised;
}

/**
 * The sheet wears the buffs its magic target holds now, and no other: each live Fortify the server took, the same
 * entries, so the rolls read their magnitudes and the rounds end them. Nothing where either is missing.
 * @param {any} sheet @param {any} target
 */
export function wearBuffs(sheet, target) {
  if (!sheet || !target || !Array.isArray(sheet.activeEffects)) return;
  const buffs = (target.activeEffects ?? []).filter(isBuffEntry);
  const had = sheet.activeEffects.filter((/** @type {any} */ a) => a?.kind === 'fortifyAttribute');
  if (!buffs.length && !had.length) return;
  sheet.activeEffects = [...sheet.activeEffects.filter((/** @type {any} */ a) => a?.kind !== 'fortifyAttribute'), ...buffs];
}
