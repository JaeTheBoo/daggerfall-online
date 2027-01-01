// @ts-check
// What only elites, the leaders of raids and bosses with a reward of their own give their Rare and Legendary pieces: a
// trade-off now and then in the place of a special affix, and a rare chaos roll. A door that drops such pieces calls
// bossPass after every draw of its own, so that those stay their seed's. A crafted piece's chaos is its gems'
// (src/net/gemCraftLaw.js).
import { pickByWeight } from '../../net/commonDraws.js';
import { isSpellAffix } from './gemAffixes.js';
import { TRADEOFF_IDS } from './tradeoffPicks.js';
import {
  DAMNED_IN,
  LEGENDARY_AFFIXES,
  SOCKET_EMPTY,
  addNumberLine,
  addProcLine,
  affixBand,
  cursePiece,
  isProcAffix,
  isTechniqueAffix,
  lootRarityOn,
  ownAffixes,
  replaceLine,
  socketCap,
  socketsOf,
  writeSockets,
} from './lootRarity.js';

/** @typedef {any} Item a piece of gear, as the ladder holds one */
/** @typedef {() => number} Rolls */

/** Of a thousand Rare or Legendary pieces from an elite or a boss, how many have a chaos roll. No luck changes it. */
export const DROP_CHAOS_PER_MILLE = 30;
/** One special affix in this many on such a piece is a trade-off. */
export const TRADEOFF_IN = 20;
/** The mark on a found piece with more enchantment points and no limit on its enchantments, the one mark chaos leaves. */
export const OVERCHARGED = 'overcharged';

let chaosPerMille = DROP_CHAOS_PER_MILLE;
let tradeoffIn = TRADEOFF_IN;
/** Tests only: the chance of a chaos roll, per mille, and one trade-off in how many (null puts the first back).
 *  @param {number|null} perMille @param {number} [oneIn] */
export function _setDropChaosForTests(perMille, oneIn = TRADEOFF_IN) {
  chaosPerMille = perMille ?? DROP_CHAOS_PER_MILLE;
  tradeoffIn = oneIn;
}

/** @template Entry @param {readonly Entry[]} list @param {Rolls} rolls @returns {Entry} */
const pickEven = (list, rolls) => list[Math.floor(rolls() * list.length)];

/** The range an affix rolled in, or null for one that no roll made: a Legendary's own, or a technique.
 *  @param {Item} item @param {number} index @returns {readonly number[]|null} */
const rolledRange = (item, index) => (isTechniqueAffix(item.affixes[index]) ? null : affixBand(item, index));
/** The places of the affixes that a roll made. @param {Item} item @returns {number[]} */
const rolledPlaces = (item) => [...item.affixes.keys()].filter((index) => rolledRange(item, index) !== null);
/** The places among these of special affixes, or all of them where none is. @param {Item} item @param {number[]} places */
function specialFirst(item, places) {
  const special = places.filter((index) => isProcAffix(item.affixes[index]));
  return special.length ? special : places;
}

const isTradeoff = (/** @type {any} */ line) => line?.id === 'tradeoff';
/** Put a trade-off in an affix's place, never a spell one beside another. @param {Item} item @param {number} index @param {Rolls} rolls */
function twist(item, index, rolls) {
  const besideSpell = item.affixes.some(
    (/** @type {any} */ line, /** @type {number} */ at) => at !== index && isSpellAffix(line),
  );
  const tradeoffs = TRADEOFF_IDS.map((param) => ({ id: 'tradeoff', param, value: 1 }));
  replaceLine(
    item,
    index,
    pickEven(
      tradeoffs.filter((line) => !(besideSpell && isSpellAffix(line))),
      rolls,
    ),
  );
}

/** The places of the affixes under the top of their range. @param {Item} item */
const underTheirTop = (item) =>
  rolledPlaces(item).filter(
    (index) => item.affixes[index].value < /** @type {readonly number[]} */ (rolledRange(item, index))[1],
  );

/**
 * What a chaos roll can do to a dropped piece: its share of 100, whether the piece has room for it, and the deed. A result
 * with no room is never drawn, so the others take its share.
 * @type {readonly { id: string, weight: number, fits: (item: Item) => boolean, take: (item: Item, rolls: Rolls) => void }[]}
 */
export const DROP_CHAOS_RESULTS = Object.freeze([
  {
    id: 'blessed',
    weight: 20,
    fits: (item) => underTheirTop(item).length > 0,
    take: (item, rolls) => {
      const index = pickEven(specialFirst(item, underTheirTop(item)), rolls);
      const [, value] = /** @type {readonly number[]} */ (rolledRange(item, index));
      replaceLine(item, index, { ...item.affixes[index], value });
    },
  },
  {
    id: 'overcharged',
    weight: 15,
    fits: () => true,
    take: (item) => {
      item.chaos = [OVERCHARGED];
    },
  },
  {
    id: 'twinned',
    weight: 15,
    fits: (item) => item.rarity === 'rare' && ownAffixes(item).length < LEGENDARY_AFFIXES,
    take: (item, rolls) => {
      const hasSpecial = item.affixes.some((/** @type {any} */ line) => isProcAffix(line) || isTradeoff(line));
      if (hasSpecial || !addProcLine(item, rolls)) addNumberLine(item, rolls);
    },
  },
  {
    id: 'setting',
    weight: 15,
    fits: (item) => socketsOf(item).length < socketCap(item),
    take: (item) => writeSockets(item, [...socketsOf(item), SOCKET_EMPTY]),
  },
  {
    id: 'twisted',
    weight: 20,
    fits: (item) => !item.affixes.some(isTradeoff) && rolledPlaces(item).length > 0,
    take: (item, rolls) => twist(item, pickEven(specialFirst(item, rolledPlaces(item)), rolls), rolls),
  },
  {
    id: 'cursed',
    weight: 15,
    // a curse pays with one more affix, or with a better value
    fits: (item) =>
      item.exalted !== true && (ownAffixes(item).length < LEGENDARY_AFFIXES || underTheirTop(item).length > 0),
    take: (item, rolls) => {
      cursePiece(item, rolls, { damned: rolls() * DAMNED_IN < 1 });
    },
  },
]);

/**
 * Give a piece one chaos result it has room for, in place.
 * @param {Item} item @param {Rolls} rolls @returns {string} the result's id
 */
export function rollDropChaos(item, rolls) {
  const result = pickByWeight(
    DROP_CHAOS_RESULTS.filter((entry) => entry.fits(item)),
    rolls(),
  );
  result.take(item, rolls);
  return result.id;
}

/** Each special affix that a roll made has one chance in {@link TRADEOFF_IN} to be a trade-off, and a piece has one at most.
 *  @param {Item} item @param {Rolls} rolls */
function rollTradeoff(item, rolls) {
  for (const index of rolledPlaces(item).filter((place) => isProcAffix(item.affixes[place]))) {
    if (rolls() * tradeoffIn < 1) return twist(item, index, rolls);
  }
}

/**
 * The last pass over what an elite, a raid's leader or a boss drops, in place: trade-offs, then the chaos roll. It takes
 * the Rare and the Legendary pieces and passes over the rest.
 * @template {readonly Item[]|null|undefined} Pieces @param {Pieces} pieces @param {Rolls} [rolls]
 * @returns {Pieces} the same pieces
 */
export function bossPass(pieces, rolls = Math.random) {
  if (!lootRarityOn()) return pieces;
  for (const item of pieces ?? []) {
    if ((item?.rarity !== 'rare' && item?.rarity !== 'legendary') || !Array.isArray(item.affixes)) continue;
    rollTradeoff(item, rolls);
    if (rolls() * 1000 < chaosPerMille) rollDropChaos(item, rolls);
  }
  return pieces;
}
