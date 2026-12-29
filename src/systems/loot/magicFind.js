// @ts-check
// Magic Find (supportAffixes.js) adds to its wearer's Luck in the one roll that says how rare a piece an enemy drops is.
// It never changes how many pieces there are, and what counts is the gear its wearer has on as the enemy dies. A body's
// loot is rolled before that, as the enemy appears or in a shared room, so each roll is remembered with its piece. As the
// enemy dies the same roll is read again with Magic Find added, and a piece that comes out rarer is made anew.
import {
  applyRarity,
  lastPass,
  moreSocketsPass,
  rarityRank,
  rarityTierAt,
  socketPass,
  techniquePass,
} from './lootRarity.js';

/** A piece's roll: the piece as it was before, where on the ladder the roll fell, and what it was rolled against.
 *  @typedef {{ plain: any, roll: number, source: any }} CarriedRoll */

/** The rolls of the pieces that living enemies carry, by the piece. @type {WeakMap<object, CarriedRoll>} */
const carried = new WeakMap();

/** Remembers the roll a piece is about to take. @param {any} piece @param {number} roll @param {any} source */
export function rememberRoll(piece, roll, source) {
  carried.set(piece, { plain: structuredClone(piece), roll, source });
}

/**
 * An enemy died to a player with `magicFind` points: the pieces it carries that their Magic Find makes rarer are made
 * anew, in place. Each roll counts once, so a body asked again answers nothing.
 * @param {any[]|null|undefined} items the body's list @param {number} magicFind @param {() => number} rolls
 * @returns {any[]} the pieces made anew
 */
export function findRarer(items, magicFind, rolls) {
  /** @type {any[]} */
  const found = [];
  for (const [index, piece] of (items ?? []).entries()) {
    const was = piece ? carried.get(piece) : undefined;
    if (!was) continue;
    carried.delete(piece);
    const tier = rarityTierAt({ ...was.source, luck: was.source.luck + magicFind }, was.roll);
    if (tier === rarityTierAt(was.source, was.roll)) continue;
    const rarer = applyRarity(was.plain, tier, rolls, null, { family: was.source.family ?? null });
    if (rarityRank(rarer) <= rarityRank(piece)) continue; // a sort of piece that no Legendary is made of
    /** @type {any[]} */ (items)[index] = rarer;
    found.push(rarer);
  }
  lastPass(found, rolls);
  socketPass(found, rolls);
  moreSocketsPass(found, rolls);
  techniquePass(found, rolls);
  return found;
}
