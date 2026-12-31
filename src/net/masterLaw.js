// @ts-check
// A Master's work: once a day, a Master of a craft makes a Legendary piece from three Perfect gems. The crafter chooses one
// affix from each gem, the service rolls their values in the Legendary band, and catalysts from three other pursuits are
// spent besides the recipe's goods. It carries no Legendary power and no enchantment. Pure: the service decides by it
// (server-account/src/masterWork.js), and the mint, the item law, the judge and the stations read it.
import { PROF_RANK_MAX, HEARTWOOD, PEARL, ARCANE_ESSENCE, trackOf } from './professionLaw.js';
import { gemPlaces, pieceShapeOf, takesGems } from './recipeLaw.js';
import { utcDay } from './marksLaw.js';
import { openGemLists, gemAffixKey, isSpellAffix } from '../systems/loot/gemAffixes.js';
import { newAffixesOpen } from './newAffixSwitch.js';
import { gemGrade, gemKind, isGemId } from '../systems/loot/gemGrades.js';
import { AFFIX_KINDS, AFFIX_RANGES } from '../systems/loot/lootRarity.js';
import { wearableItem } from '../systems/equip.js';
import { seededRng } from '../systems/wind/wind.js';

/** The rank a Master's work asks of the recipe's craft: Master. */
export const MASTER_RANK = PROF_RANK_MAX;
/** The lines a Master's work carries, one from each of its gems. */
export const MASTER_LINES = 3;
/** The grade each of its gems has. */
export const MASTER_GRADE = 'perfect';

/** The Arcane Essence a Master's work spends: a fifth of what the Stores hold of one material, so an active enchanter
 *  saves for it. A platinum ring disenchants into 21, or 42 for a Disenchanter. */
export const MASTER_ESSENCE = 1000;

/**
 * What a Master's work spends besides its recipe's goods and its gems, each from a pursuit of its own: the rarest find of
 * the gathering (Logging's Heartwood), the sea's own find (a Black Pearl) and Enchanting's Essence. Its name is the
 * material registry's. Spent as the recipe's goods are, a unit of any origin in a station's order (bagLaw.js
 * STATION_ORIGINS). Whatever it spends, a Master's work sells for gold or silver (server-account/src/masterWork.js).
 * @type {ReadonlyArray<Readonly<{ key: string, n: number, pursuit: string }>>}
 */
export const MASTER_CATALYSTS = Object.freeze([
  Object.freeze({ key: HEARTWOOD.key, n: 2, pursuit: 'gathering' }),
  Object.freeze({ key: PEARL.key, n: 3, pursuit: 'sea' }),
  Object.freeze({ key: ARCANE_ESSENCE.key, n: MASTER_ESSENCE, pursuit: 'enchanting' }),
]);

/** The UTC day a Master's work is counted on - one a character a day. @param {number} nowS */
export const masterDayOf = (nowS) => utcDay(nowS);

/** Whether a recipe takes a Master's work: a wearable piece of a material that holds three gems. No tool does. @param {any} r */
export const masterRecipe = (r) =>
  takesGems(r) && r.kind !== 'tool' && gemPlaces(r) === MASTER_LINES && wearableItem(pieceShapeOf(r));
/** The craft track a recipe's Master's work asks Master of (a Ring's is Jewelcrafting). @param {any} r */
export const masterTrackOf = (r) => trackOf(r?.profession);

/** The id of a gem a Master's work takes, off its key in the Stores, or null for any other. @param {unknown} key */
export function masterGemOf(key) {
  const id = typeof key === 'string' && key.startsWith('gem:') ? key.slice('gem:'.length) : null;
  return isGemId(id) && gemGrade(id) === MASTER_GRADE ? id : null;
}

/** @typedef {{ id: string, param?: any, key: string, spell: boolean }} MasterOption */
/**
 * The affixes a Master may choose from one gem for a recipe's piece: its Common ones, then its Prized ones. An enchantment
 * has no number, so it is not among them. `key` is the wire's form: the kind, or `kind:param`.
 * @param {any} r @param {unknown} gem the gem's key
 * @param {boolean} [newAffixes] whether the newer affixes may be chosen: here, by this page's switch
 * @returns {MasterOption[]}
 */
export function masterOptions(r, gem, newAffixes = newAffixesOpen()) {
  const id = masterGemOf(gem);
  const list = masterRecipe(r) && id ? openGemLists(pieceShapeOf(r), newAffixes)?.[String(gemKind(id))] : null;
  if (!list) return [];
  return [...list.common, ...list.prized]
    .filter((entry) => !AFFIX_KINDS[entry.id].crafted)
    .map((entry) => ({
      id: entry.id,
      ...(entry.param === undefined ? {} : { param: entry.param }),
      key: gemAffixKey(entry),
      spell: isSpellAffix(entry),
    }));
}
/** The affix a wire key names in a gem's list, or null for one the gem does not hold. @param {any} r @param {unknown} gem @param {unknown} key @param {boolean} [newAffixes] */
export const masterLineOf = (r, gem, key, newAffixes) =>
  typeof key === 'string' ? (masterOptions(r, gem, newAffixes).find((option) => option.key === key) ?? null) : null;

/**
 * Why a choice is refused, or null: `recipe` (no Master's work makes its piece), `gems` (not three Perfect gems), `count`
 * (not one affix a gem), `line` (one its gem does not hold), `twice` (an affix chosen twice), `spell` (a second spell
 * affix).
 * @param {any} r @param {unknown} gems the gems' keys @param {unknown} keys the affix chosen from each, in the gems' order
 * @param {boolean} [newAffixes] as masterOptions
 */
export function masterChoiceRefusal(r, gems, keys, newAffixes) {
  if (!masterRecipe(r)) return 'recipe';
  if (!Array.isArray(gems) || gems.length !== MASTER_LINES || !gems.every((gem) => masterGemOf(gem))) return 'gems';
  if (!Array.isArray(keys) || keys.length !== MASTER_LINES) return 'count';
  const lines = keys.map((key, at) => masterLineOf(r, gems[at], key, newAffixes));
  if (lines.some((line) => !line)) return 'line';
  if (new Set(keys).size !== keys.length) return 'twice';
  return lines.filter((line) => line?.spell).length > 1 ? 'spell' : null;
}

/** A line's Legendary band, [lo, hi] - the top no Master's line passes. @param {string} id */
export const masterBand = (id) => AFFIX_RANGES[id]?.legendary ?? null;

/**
 * The roll: each chosen line's value in the Legendary band, off the service's seed, in the order chosen. Null for a choice
 * the law refuses. The service's alone, once: the record signs what it rolled (masterRecordLines).
 * @param {any} r @param {unknown} gems @param {unknown} keys @param {number} seed @param {boolean} [newAffixes] as masterOptions
 * @returns {{ id: string, param?: any, value: number }[] | null}
 */
export function rollMasterLines(r, gems, keys, seed, newAffixes) {
  if (masterChoiceRefusal(r, gems, keys, newAffixes) || !Number.isSafeInteger(seed)) return null;
  const rolls = seededRng(seed >>> 0);
  return /** @type {string[]} */ (keys).map((key, at) => {
    const option = /** @type {MasterOption} */ (masterLineOf(r, /** @type {string[]} */ (gems)[at], key, newAffixes));
    const [lo, hi] = /** @type {number[]} */ (masterBand(option.id));
    const value = lo + Math.floor(rolls() * (hi + 1 - lo));
    return { id: option.id, ...(option.param === undefined ? {} : { param: option.param }), value };
  });
}

/** AUDIT HORIZONTAL B1: a line's wire key, as the station chose it - `kind` or `kind:param`. @param {{ id: string, param?: any }} a */
export const masterKeyOf = (a) => (a.param === undefined ? a.id : `${a.id}:${a.param}`);
/** AUDIT HORIZONTAL B1: THE LINES AS THE RECORD SIGNS THEM (`l`) - the service's roll, each `[kind, value]` or `[kind,
 *  value, param]`. Every reader takes the values from here, never a roll of today's tables: a band moved, or a line gone
 *  from a group's pool, leaves a made piece the piece its record names. @param {{ id: string, param?: any, value: number }[]} lines */
export const masterRecordLines = (lines) =>
  lines.map((a) => (a.param === undefined ? [a.id, a.value] : [a.id, a.value, a.param]));
const LINE_WORD_RE = /^[a-z][A-Za-z]{0,23}$/;
/** Whether a record's `l` is a Master's lines in shape: MASTER_LINES of them, each a kind's word, a whole value and a param
 *  (a word or a whole number) or none, no line twice. The shape alone - the law of the day it was made was the service's. @param {unknown} l */
export function masterRecordLinesValid(l) {
  if (!Array.isArray(l) || l.length !== MASTER_LINES) return false;
  const seen = new Set();
  for (const x of l) {
    if (
      !Array.isArray(x) ||
      x.length < 2 ||
      x.length > 3 ||
      typeof x[0] !== 'string' ||
      !LINE_WORD_RE.test(x[0]) ||
      !Number.isSafeInteger(x[1])
    )
      return false;
    if (
      x.length === 3 &&
      !(typeof x[2] === 'string' ? LINE_WORD_RE.test(x[2]) : Number.isSafeInteger(x[2]) && x[2] >= 0)
    )
      return false;
    seen.add(x.length === 3 ? `${x[0]}:${x[2]}` : x[0]);
  }
  return seen.size === l.length;
}
/** A record's `l` as the piece carries its lines (`{ id, param?, value }`, lootRarity's affix), or null for one of no shape.
 *  @param {unknown} l @returns {{ id: string, param?: any, value: number }[] | null} */
export function masterLinesOfRecord(l) {
  if (!masterRecordLinesValid(l)) return null;
  return /** @type {any[][]} */ (l).map(([id, value, ...p]) => (p.length ? { id, param: p[0], value } : { id, value }));
}

/** Whether a piece is a Master's work: a Legendary of no record, made (its provenance the service's). @param {any} item */
export const isMasterWork = (item) =>
  item?.rarity === 'legendary' && !item.legendary && typeof item.provenance === 'string';
/** A Master's work's lines as one string - the judge holds a piece's to its record's. @param {any[]} lines */
export const masterSignature = (lines) =>
  Array.isArray(lines) ? lines.map((a) => `${a?.id}:${a?.param ?? ''}:${a?.value}`).join('|') : '';
