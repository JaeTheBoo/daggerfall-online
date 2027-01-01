// @ts-check
// The craft's law for gems: every weapon, bow, Staff, piece of armour, garment, accessory and tool a station makes has three
// affixes. Each gem set at the craft decides one of them, by the odds of its grade, and a place without a gem gets a
// Minor one. Flawless and Perfect gems can roll chaos instead. The service rolls a piece once and signs what it rolled
// (src/net/productRecord.js), and the crafting screens read the same odds, so the two cannot differ.
import { GEM_IDS, gemKind, gemGrade, isGemId } from '../systems/loot/gemGrades.js';
import {
  gemListsFor,
  openGemLists,
  strengthRange,
  gemPlaceKey,
  isSpellAffix,
  isStrength,
  STRONGER,
  enchantmentOfKey,
  CHAOS_MARKS,
} from '../systems/loot/gemAffixes.js';
import { TRADEOFF_IDS } from '../systems/loot/tradeoffPicks.js';
import { AFFIX_RANGES, CURSE_DRAWBACKS, curseParams } from '../systems/loot/lootRarity.js';
import { isGatheringTool } from '../characters/gatheringSlots.js';
import { TECHNIQUE_PER_MILLE, techniquesFor } from '../combat/technique/techniqueRoster.js';
import { seededRng } from '../systems/wind/wind.js';
import { pickByWeight } from './commonDraws.js';
import { newAffixesOpen } from './newAffixSwitch.js';
import { gemPlaces, pieceShapeOf, GEMCUTTER, MASTERWORK } from './recipeLaw.js';

/** @typedef {import('../systems/loot/gemAffixes.js').Strength} Strength */
/** @typedef {import('../systems/loot/gemAffixes.js').GemRow} GemRow */
/** @typedef {{ group: string, templateIndex: number, material?: number }} PieceShape */
/** One affix a craft rolled. `gemTable` is the gem whose list it came from and `strength` how strong it came, which a
 *  later reroll and hone keep; a technique line has neither.
 *  @typedef {{ id: string, param?: string|number, value: number, gemTable?: string, strength?: Strength }} CraftedAffix */

/** Every crafted piece has this many affixes, whatever its gems. */
export const AFFIXES_A_PIECE = 3;
/** What a craft with gems came to. `affixes` are the piece's, in the order of its places; `marks` what chaos did to the
 * piece itself; `curse` its drawback; `results` what each gem rolled; `kept` the gems the crafter keeps (a Dud's);
 * `wild` the choices still open, each for the affix that stands at `at` until the player picks.
 * @typedef {{ affixes: CraftedAffix[], marks: string[], curse: { type: number, param: number }|null, results: { gem: string, result: string }[],
 *   kept: string[], wild: { at: number, offers: CraftedAffix[] }[] }} GemCraft
 */

// ── The odds ─────────────────────────────────────────────────────────

/** What a gem of each grade gives, of 100. Only the two best grades roll chaos. */
export const GEM_ODDS = Object.freeze({
  chipped: Object.freeze({ minor: 75, good: 20, strong: 4, prized: 1, chaos: 0 }),
  flawed: Object.freeze({ minor: 60, good: 30, strong: 8, prized: 2, chaos: 0 }),
  plain: Object.freeze({ minor: 45, good: 36, strong: 15, prized: 4, chaos: 0 }),
  flawless: Object.freeze({ minor: 22, good: 38, strong: 27, prized: 8, chaos: 5 }),
  perfect: Object.freeze({ minor: 8, good: 32, strong: 40, prized: 15, chaos: 5 }),
});
/** The five things a gem can roll, in the order a screen lists them. */
export const GEM_RESULTS = Object.freeze(/** @type {const} */ (['minor', 'good', 'strong', 'prized', 'chaos']));

/** The results of a chaos roll, each by its share of 100. */
export const CHAOS_RESULTS = Object.freeze([
  Object.freeze({ id: 'wild', weight: 20 }),
  Object.freeze({ id: 'blessed', weight: 15 }),
  Object.freeze({ id: 'overcharged', weight: 10 }),
  Object.freeze({ id: 'twinned', weight: 10 }),
  Object.freeze({ id: 'setting', weight: 10 }),
  Object.freeze({ id: 'twisted', weight: 15 }),
  Object.freeze({ id: 'cursed', weight: 10 }),
  Object.freeze({ id: 'dud', weight: 5 }),
  Object.freeze({ id: 'cracked', weight: 5 }),
]);
/** Results a piece takes once: a second Twinned would be a fifth affix, a piece starts with one open socket at most, and
 *  it carries one curse at most. A gem that rolls one of them again rolls chaos again. */
const ONCE_A_PIECE = Object.freeze(['twinned', 'setting', 'cursed']);
/** How many affixes Wild shows, for the player to keep one. */
export const WILD_CHOICES = 3;

/** A gem's id from its key in the Stores (`gem:perfect-ruby`), or null for a key that is none of the forty gems. @param {unknown} key */
export function gemIdOfKey(key) {
  const id = typeof key === 'string' && key.startsWith('gem:') ? key.slice('gem:'.length) : null;
  return isGemId(id) ? id : null;
}

/** Whether a piece can start with an open socket. Clothing never does. @param {PieceShape} shape */
const holdsSocket = (shape) => shape.group === 'Weapons' || shape.group === 'Armor' || shape.group === 'Jewellery';

/**
 * The odds of one gem on a piece, of 100. Where the gem has no Prized affix for that gear, its share goes to Strong, and
 * so does chaos on a gathering tool, which never rolls it.
 * @param {string} gem a gem's id, `perfect-ruby` @param {PieceShape} shape
 * @param {boolean} [newAffixes] whether a craft may roll the newer affixes: here, by this page's switch
 * @returns {{ minor: number, good: number, strong: number, prized: number, chaos: number }}
 */
export function gemOddsOn(gem, shape, newAffixes = newAffixesOpen()) {
  const odds = GEM_ODDS[/** @type {keyof typeof GEM_ODDS} */ (gemGrade(gem))];
  const list = openGemLists(shape, newAffixes)?.[String(gemKind(gem))];
  if (list?.prized.length) return { ...odds };
  const chaos = isGatheringTool(shape) ? 0 : odds.chaos;
  return { ...odds, strong: odds.strong + odds.prized + odds.chaos - chaos, prized: 0, chaos };
}

/**
 * A gem's Common or Prized affixes on a piece, as this page's crafts roll them, each with its own chance of 100.
 * @param {string} kind a gem's kind, `ruby` @param {PieceShape} shape @param {'common'|'prized'} list
 * @returns {(GemRow & { chance: number })[]}
 */
export function listChances(kind, shape, list) {
  const rows = openGemLists(shape, newAffixesOpen())?.[kind]?.[list] ?? [];
  const total = rows.reduce((sum, entry) => sum + entry.weight, 0);
  return rows.map((entry) => ({ ...entry, chance: (100 * entry.weight) / total }));
}

/** The values an affix can come with at a strength. @param {{ id: string }} affix @param {Strength} strength */
export const affixRangeAt = (affix, strength) => strengthRange(affix.id, AFFIX_RANGES[affix.id], strength);

/**
 * Why the gems asked for a craft are refused, or null: `gems` where one is no gem, `places` where the piece's material
 * or, for a tool, the crafter's rank holds fewer.
 * @param {import('./recipeLaw.js').Recipe} recipe @param {unknown} gems the gems' keys, in the order of their places
 * @param {number} [rank] the crafter's; with none named, a tool is asked for the most it holds in any hands
 */
export function craftGemsRefusal(recipe, gems, rank) {
  if (!Array.isArray(gems) || !gems.every((key) => gemIdOfKey(key) !== null)) return 'gems';
  return gems.length > gemPlaces(recipe, rank) ? 'places' : null;
}

// ── The roll ─────────────────────────────────────────────────────────

/**
 * What a craft's roll knows so far of the piece: what it is, the lists it rolls from, the affixes it has, whether one is
 * a spell affix, the chaos results it may not take again, and whether a Gemcutter's second roll is still to come.
 * @typedef {{ shape: PieceShape, newAffixes: boolean, lists: NonNullable<ReturnType<typeof gemListsFor>>, rolls: () => number, taken: Set<string>,
 *   spellTaken: boolean, chaosDone: Set<string>, rollsMinorAgain: boolean }} RollState
 */

/** A whole number in a range, both ends in it. @param {readonly number[]} range @param {() => number} rolls */
export const valueIn = ([low, high], rolls) => low + Math.floor(rolls() * (high + 1 - low));

/** One list row as an affix at a strength. @param {GemRow} entry @param {string} gemTable @param {Strength} strength @param {() => number} rolls @param {boolean} [highest] @returns {CraftedAffix} */
function affixFrom(entry, gemTable, strength, rolls, highest = false) {
  const range = affixRangeAt(entry, strength);
  return {
    id: entry.id,
    ...(entry.param === undefined ? {} : { param: entry.param }),
    value: highest ? range[1] : valueIn(range, rolls),
    gemTable,
    strength,
  };
}

/** Mark an affix as one the piece has. @template {CraftedAffix} Affix @param {Affix} affix @param {RollState} state @returns {Affix} */
function take(affix, state) {
  state.taken.add(gemPlaceKey(affix));
  if (isSpellAffix(affix)) state.spellTaken = true;
  return affix;
}

/** The rows of a list the piece can still take. @param {readonly GemRow[]} rows @param {RollState} state */
const openRows = (rows, state) =>
  rows.filter((entry) => !state.taken.has(gemPlaceKey(entry)) && !(state.spellTaken && isSpellAffix(entry)));

/** A Common affix of a gem at a strength, or null where the piece has them all. @param {string} kind @param {Strength} strength @param {RollState} state */
function rollCommon(kind, strength, state) {
  const open = openRows(state.lists[kind].common, state);
  return open.length ? affixFrom(pickByWeight(open, state.rolls()), kind, strength, state.rolls) : null;
}

/** A Common affix of any gem at a strength: a gem drawn evenly, then one of its rows. @param {Strength} strength @param {RollState} state @returns {CraftedAffix} */
function rollCommonOfAny(strength, state) {
  const kinds = GEM_IDS.filter((kind) => openRows(state.lists[kind].common, state).length);
  const kind = kinds[Math.floor(state.rolls() * kinds.length)];
  return /** @type {CraftedAffix} */ (rollCommon(kind, strength, state));
}

/** A gem's own Common affix, or any gem's where its own list has nothing left. @param {string} kind @param {Strength} strength @param {RollState} state */
const rollOwnCommon = (kind, strength, state) => rollCommon(kind, strength, state) ?? rollCommonOfAny(strength, state);

/** A Prized affix of a gem, or a Strong one where the piece can take none. @param {string} kind @param {RollState} state @param {boolean} [highest] */
function rollPrized(kind, state, highest = false) {
  const open = openRows(state.lists[kind].prized, state);
  if (!open.length) return rollOwnCommon(kind, 'strong', state);
  return affixFrom(pickByWeight(open, state.rolls()), kind, 'prized', state.rolls, highest);
}

/** One of the eight trade-offs the piece does not have. @param {string} kind @param {RollState} state @returns {CraftedAffix} */
function rollTradeoff(kind, state) {
  const open = openRows(
    TRADEOFF_IDS.map((param) => ({ id: 'tradeoff', param, weight: 1 })),
    state,
  );
  return affixFrom(open[Math.floor(state.rolls() * open.length)], kind, 'twisted', state.rolls);
}

/** A chaos result the piece can still take. @param {RollState} state */
function rollChaosResult(state) {
  const open = CHAOS_RESULTS.filter(
    (result) => !state.chaosDone.has(result.id) && !(result.id === 'setting' && !holdsSocket(state.shape)),
  );
  const result = pickByWeight(open, state.rolls()).id;
  if (ONCE_A_PIECE.includes(result)) state.chaosDone.add(result);
  return result;
}

/** The affixes of a chaos result; none for Wild, whose choices roll last so that they repeat nothing. @param {string} result @param {string} kind @param {RollState} state */
function chaosAffixes(result, kind, state) {
  const common = (/** @type {Strength} */ strength) => take(rollOwnCommon(kind, strength, state), state);
  if (result === 'wild') return [];
  if (result === 'blessed') return [take(rollPrized(kind, state, true), state)];
  if (result === 'twinned') return [common('good'), common('good')];
  if (result === 'setting') return [common('good')];
  if (result === 'twisted') return [take(rollTradeoff(kind, state), state)];
  if (result === 'cursed') return [common('strong')];
  return [common('minor')];
}

/**
 * What one gem gives: its affixes, and the chaos result where it rolled one.
 * @param {string} gem @param {RollState} state @returns {{ gem: string|null, result: string, affixes: CraftedAffix[] }}
 */
function rollGem(gem, state) {
  const kind = /** @type {string} */ (gemKind(gem));
  const odds = gemOddsOn(gem, state.shape, state.newAffixes);
  const wheel = GEM_RESULTS.map((id) => ({ id, weight: odds[id] }));
  let rolled = pickByWeight(wheel, state.rolls()).id;
  if (rolled === 'minor' && state.rollsMinorAgain) {
    state.rollsMinorAgain = false;
    rolled = pickByWeight(wheel, state.rolls()).id;
  }
  if (rolled === 'chaos') {
    const result = rollChaosResult(state);
    return { gem, result, affixes: chaosAffixes(result, kind, state) };
  }
  const affix = rolled === 'prized' ? rollPrized(kind, state) : rollOwnCommon(kind, rolled, state);
  return { gem, result: rolled, affixes: [take(affix, state)] };
}

/** A Masterwork's weakest affix one strength stronger, its value rolled again there. @param {CraftedAffix[]} affixes @param {() => number} rolls */
export function raiseWeakest(affixes, rolls) {
  const weakest =
    affixes.find((affix) => affix.strength === 'minor') ?? affixes.find((affix) => affix.strength === 'good');
  if (!weakest) return affixes;
  const strength = /** @type {Strength} */ (STRONGER[/** @type {'minor'|'good'} */ (weakest.strength)]);
  return affixes.map((affix) =>
    affix === weakest ? { ...affix, strength, value: valueIn(affixRangeAt(affix, strength), rolls) } : affix,
  );
}

/** The rarity a crafted piece's affixes give it: Magic where every one is Minor, else Rare. @param {readonly CraftedAffix[]} affixes */
export const craftedRarity = (affixes) =>
  affixes.every((affix) => affix.id === 'technique' || affix.strength === 'minor') ? 'magic' : 'rare';

/** A weapon's or gauntlets' technique, by the odds a found piece of its rarity has. @param {PieceShape} shape @param {'magic'|'rare'} rarity @param {() => number} rolls @returns {CraftedAffix[]} */
export function rollTechnique(shape, rarity, rolls) {
  const techniques = techniquesFor(shape);
  if (!techniques.length || rolls() * 1000 >= TECHNIQUE_PER_MILLE[rarity]) return [];
  const param = techniques[Math.floor(rolls() * techniques.length)];
  return [{ id: 'technique', param, value: valueIn(AFFIX_RANGES.technique[rarity], rolls) }];
}

/** The drawback of a cursed piece, one that undoes none of its affixes. @param {PieceShape} shape @param {readonly CraftedAffix[]} affixes @param {() => number} rolls */
function rollCurse(shape, affixes, rolls) {
  const piece = {
    ...shape,
    affixes,
    enchantments: affixes.filter((affix) => affix.id === 'enchantment').map((affix) => enchantmentOfKey(affix.param)),
  };
  const open = CURSE_DRAWBACKS.filter((entry) => curseParams(entry, piece).length);
  const drawback = open[Math.floor(rolls() * open.length)];
  const params = curseParams(drawback, piece);
  return { type: drawback.type, param: params[Math.floor(rolls() * params.length)] };
}

/** The roll of a craft: each gem's affixes in the order of their places, a Minor one for each place left, a Masterwork's
 *  raise, Wild's choices, then a technique. The service's alone, once; the piece's record signs it.
 *  @param {{ recipe: import('./recipeLaw.js').Recipe, gems: readonly string[], quality: number, spec50?: string|null, newAffixes?: boolean, seed: number }} craft
 *    `gems` the keys in the Stores, `spec50` the crafter's choice at rank 50, `newAffixes` whether the crafter may roll
 *    the newer affixes @returns {GemCraft} */
export function rollGemCraft({ recipe, gems, quality, spec50 = null, newAffixes = true, seed }) {
  const shape = pieceShapeOf(recipe);
  const lists = openGemLists(shape, newAffixes);
  if (!lists || craftGemsRefusal(recipe, gems))
    throw new TypeError('rollGemCraft was asked for a craft the law refuses');
  const rolls = seededRng(seed >>> 0);
  /** @type {RollState} */
  const state = {
    shape,
    newAffixes,
    lists,
    rolls,
    taken: new Set(),
    spellTaken: false,
    chaosDone: new Set(),
    rollsMinorAgain: recipe.kind === 'jewel' && spec50 === GEMCUTTER,
  };
  const ids = gems.map((key) => /** @type {string} */ (gemIdOfKey(key)));
  const rolled = ids.map((gem) => rollGem(gem, state));
  for (let place = ids.length; place < AFFIXES_A_PIECE; place += 1)
    rolled.push({ gem: null, result: 'minor', affixes: [take(rollCommonOfAny('minor', state), state)] });

  // Wild's choices come after every other gem, so that none of them repeats an affix the piece has
  /** @type {CraftedAffix[]} */
  let affixes = [];
  /** @type {GemCraft['wild']} */
  const wild = [];
  for (const { result, affixes: own } of rolled) {
    if (result !== 'wild') affixes = [...affixes, ...own];
    else {
      const offers = Array.from({ length: WILD_CHOICES }, () => take(rollCommonOfAny('strong', state), state));
      wild.push({ at: affixes.length, offers });
      affixes = [...affixes, offers[0]];
    }
  }
  if (quality === MASTERWORK) affixes = raiseWeakest(affixes, rolls);
  const results = rolled.filter((entry) => entry.gem !== null).map(({ gem, result }) => ({ gem: String(gem), result }));
  const offered = wild.flatMap((choice) => choice.offers); // the drawback undoes none of what the player may still pick
  const curse = results.some((entry) => entry.result === 'cursed')
    ? rollCurse(shape, [...affixes, ...offered], rolls)
    : null;
  affixes = [...affixes, ...rollTechnique(shape, craftedRarity(affixes), rolls)];
  return {
    affixes,
    marks: results
      .map((entry) => entry.result)
      .filter((result) => CHAOS_MARKS.includes(result))
      .sort(),
    curse,
    results,
    kept: results.filter((entry) => entry.result === 'dud').map((entry) => `gem:${entry.gem}`),
    wild,
  };
}

/**
 * A craft with the player's pick for one of its Wild gems. The other affixes stand.
 * @param {readonly CraftedAffix[]} affixes @param {{ at: number, offers: CraftedAffix[] }} wild @param {number} choice
 */
export const withWildChoice = (affixes, wild, choice) =>
  affixes.map((affix, index) => (index === wild.at ? wild.offers[choice] : affix));

// ── What chaos leaves on the piece ───────────────────────────────────

/** What each Overcharged gem adds of the piece's base points, in percent. */
export const OVERCHARGED_PERCENT = 10;
/** The share of its points a Cracked gem leaves a piece. */
export const CRACKED_SHARE = 0.75;

/**
 * A piece's enchantment points after chaos: a share of its base for each Overcharged gem, then a quarter off for each
 * Cracked one.
 * @param {number} points the points its material gives @param {number} base the points of its kind @param {unknown} marks
 */
export function chaosPoints(points, base, marks) {
  if (!Array.isArray(marks)) return points;
  const count = (/** @type {string} */ mark) => marks.filter((entry) => entry === mark).length;
  let left = points + Math.floor((base * OVERCHARGED_PERCENT * count('overcharged')) / 100);
  for (let crack = 0; crack < count('cracked'); crack += 1) left = Math.floor(left * CRACKED_SHARE);
  return left;
}

// ── The record ───────────────────────────────────────────────────────

/** An affix as a record signs it: `[gem, strength, kind, value]`, and its param where it has one. @param {readonly CraftedAffix[]} affixes */
export const gemLinesOf = (affixes) =>
  affixes.map((affix) => [
    affix.gemTable ?? '',
    affix.strength ?? '',
    affix.id,
    affix.value,
    ...(affix.param === undefined ? [] : [affix.param]),
  ]);

const KIND_RE = /^[a-z][A-Za-z]{0,23}$/;
const PARAM_RE = /^[A-Za-z][A-Za-z0-9-]{0,31}(:-?\d{1,3})?$/;
/** The most lines a crafted piece has: its three, a Twinned gem's fourth, and a technique. */
const LINES_MOST = AFFIXES_A_PIECE + 2;
/** The most affixes besides a technique: a Twinned gem gives two. */
export const AFFIXES_MOST = AFFIXES_A_PIECE + 1;
/** Whether one of a record's lines has the shape of an affix. @param {any} line */
function lineValid(line) {
  if (!Array.isArray(line) || line.length < 4 || line.length > 5) return false;
  const [gemTable, strength, id, value, param] = line;
  if (id === 'technique' ? gemTable !== '' || strength !== '' : !GEM_IDS.includes(gemTable) || !isStrength(strength))
    return false;
  if (typeof id !== 'string' || !KIND_RE.test(id) || !Number.isSafeInteger(value) || value < 1) return false;
  if (line.length === 4) return true;
  return typeof param === 'string' ? PARAM_RE.test(param) : Number.isSafeInteger(param) && param >= 0;
}

/**
 * A record's lines as the piece carries them, or null for ones of no shape. The shape alone is asked: the odds and the
 * lists of the day were the service's, and a made piece stays what its record says when they change.
 * @param {unknown} lines @returns {CraftedAffix[]|null}
 */
export function affixesOfGemLines(lines) {
  if (!Array.isArray(lines) || lines.length < AFFIXES_A_PIECE || lines.length > LINES_MOST) return null;
  if (!lines.every(lineValid)) return null;
  return lines.map(([gemTable, strength, id, value, param]) => ({
    id,
    ...(param === undefined ? {} : { param }),
    value,
    ...(gemTable ? { gemTable, strength } : {}),
  }));
}

/** Whether marks are chaos results that stay with a piece: three gems' at most, and one curse and one open socket at most. @param {unknown} marks */
export const gemMarksValid = (marks) =>
  Array.isArray(marks) &&
  marks.length > 0 &&
  marks.length <= AFFIXES_A_PIECE &&
  marks.every((mark) => CHAOS_MARKS.includes(mark)) &&
  ['cursed', 'setting'].every((once) => marks.filter((mark) => mark === once).length <= 1);

/**
 * What a piece's affixes may never lose: the gem and the strength of each, whatever a reroll or a hone made of it since,
 * and its chaos marks. The judge holds a piece's to its record's.
 * @param {unknown} affixes @param {unknown} marks
 */
export const gemSignature = (affixes, marks) =>
  [
    (Array.isArray(affixes) ? affixes : [])
      .filter((affix) => affix?.gemTable !== undefined)
      .map((affix) => `${affix.gemTable}:${affix.strength}`)
      .sort()
      .join(','),
    (Array.isArray(marks) ? [...marks] : []).sort().join(','),
  ].join('|');
