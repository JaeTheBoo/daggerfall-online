// @ts-check
// A Master's work: once a day, a Master of a craft makes a piece from three Perfect gems and chooses the affix each gem
// gives. It is a Rare Masterwork like any other, with the same ranges, and catalysts from three other pursuits are spent
// besides the recipe's goods. Pure: the service decides by it (server-account/src/masterWork.js), and the stations read it.
// The mint, the item law and the judge also read the older kind here: a Legendary whose record signs its three lines.
import { PROF_RANK_MAX, HEARTWOOD, PEARL, ARCANE_ESSENCE, trackOf } from './professionLaw.js';
import { gemPlaces, pieceShapeOf, takesGems } from './recipeLaw.js';
import { utcDay } from './marksLaw.js';
import { openGemLists, gemAffixKey, isSpellAffix } from '../systems/loot/gemAffixes.js';
import { newAffixesOpen } from './newAffixSwitch.js';
import { affixRangeAt, raiseWeakest, rollTechnique, valueIn } from './gemCraftLaw.js';
import { gemGrade, gemKind, isGemId } from '../systems/loot/gemGrades.js';
import { AFFIX_KINDS, AFFIX_RANGES } from '../systems/loot/lootRarity.js';
import { wearableItem } from '../systems/equip.js';
import { seededRng } from '../systems/wind/wind.js';

/** The rank a Master's work asks of the recipe's craft: Master. */
export const MASTER_RANK = PROF_RANK_MAX;
/** The affixes a Master chooses, one from each of the gems. */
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

/** @typedef {{ id: string, param?: any, key: string, spell: boolean, prized: boolean }} MasterOption */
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
      prized: list.prized.includes(entry),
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

/** The range a chosen affix's value rolls in, [lo, hi]: the Rare one, whose top is any craft's top. @param {string} id */
export const masterBand = (id) => AFFIX_RANGES[id]?.rare ?? null;

/** The strength a chosen affix has at its value, which a later reroll and hone keep. @param {MasterOption} option @param {number} value
 *  @returns {import('./gemCraftLaw.js').Strength} */
function strengthAt(option, value) {
  if (option.prized) return 'prized';
  return value >= affixRangeAt(option, 'strong')[0] ? 'strong' : 'good';
}

/** The roll, the service's alone and once: each chosen affix's value in the Rare range, in the order chosen, then what every
 *  Masterwork gets: its weakest affix one strength higher, and a Rare weapon's or gauntlets' chance of a technique. Null for
 *  a choice the law refuses.
 *  @param {any} r @param {unknown} gems @param {unknown} keys @param {number} seed @param {boolean} [newAffixes] as masterOptions
 *  @returns {import('./gemCraftLaw.js').CraftedAffix[] | null} */
export function rollMasterLines(r, gems, keys, seed, newAffixes) {
  if (masterChoiceRefusal(r, gems, keys, newAffixes) || !Number.isSafeInteger(seed)) return null;
  const rolls = seededRng(seed >>> 0);
  const chosen = /** @type {string[]} */ (keys).map((key, at) => {
    const gem = /** @type {string[]} */ (gems)[at];
    const option = /** @type {MasterOption} */ (masterLineOf(r, gem, key, newAffixes));
    const value = valueIn(/** @type {number[]} */ (masterBand(option.id)), rolls);
    return {
      id: option.id,
      ...(option.param === undefined ? {} : { param: option.param }),
      value,
      gemTable: /** @type {string} */ (gemKind(/** @type {string} */ (masterGemOf(gem)))),
      strength: strengthAt(option, value),
    };
  });
  return [...raiseWeakest(chosen, rolls), ...rollTechnique(pieceShapeOf(r), 'rare', rolls)];
}

/** The keys of the affixes a Master chose, off the piece's: all but a technique, which nobody chooses.
 *  @param {readonly { id: string, param?: any }[]} affixes */
export const masterKeysOf = (affixes) => affixes.filter((affix) => affix.id !== 'technique').map(gemAffixKey);

// ── The older kind: a Legendary of three lines ───────────────────────

const LINE_WORD_RE = /^[a-z][A-Za-z]{0,23}$/;
/** Whether a record's `l` is an older Master's work's lines in shape: MASTER_LINES of them, each `[kind, value]` or `[kind,
 *  value, param]` - a word, a whole number, and a word or a whole number - and none twice. The shape alone: a made piece
 *  stays what its record signs, whatever the ranges and the lists are today. @param {unknown} l */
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

/** An older Master's work's lines as one string: the judge holds a piece's to its record's. @param {any[]} lines */
export const masterSignature = (lines) =>
  Array.isArray(lines) ? lines.map((a) => `${a?.id}:${a?.param ?? ''}:${a?.value}`).join('|') : '';
