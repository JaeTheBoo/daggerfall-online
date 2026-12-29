// @ts-check
// What the newer affixes that a character wears add up to (supportPowers.js, damagePowers.js). Every worn line of a kind
// is summed at what it pays and held to the kind's top. All of it sleeps for another player's stand-in, with loot rarity
// off, and in any fight with a player. The page and the game server read the same totals: the server from the seat's record.
import { playerInPvpFight } from '../../combat/pvpPotions.js';
import { equipTableOf } from '../equip.js';
import { ownPowers } from '../ownPowers.js';
import { setsDueling } from '../sigil/sigilSets.js';
import { lineWorth } from './lineWorth.js';
import { countedPieces, lootRarityOn, readLines, validAffix } from './lootRarity.js';

/** What a kind is summed under: the kind, and its param where it has one (`swornElement.fire`). @param {any} line */
const totalKey = (line) => (line.param === undefined ? line.id : `${line.id}.${line.param}`);

/** The lines of a piece that `counts` keeps, as the loot's readers read them. @param {any} piece @param {(line: any) => boolean} counts @returns {any[]} */
export const linesThat = (piece, counts) => readLines(piece).filter((line) => counts(line) && validAffix(line));

/**
 * The totals of the lines `entity` wears that `counts` keeps, each at its top at most, or null where none works.
 * @param {any} entity @param {(line: any) => boolean} counts @param {(id: string, param?: any) => number} mostOf
 * @returns {Record<string, number> | null}
 */
export function wornTotals(entity, counts, mostOf) {
  if (!ownPowers(entity) || !lootRarityOn() || setsDueling() || playerInPvpFight()) return null;
  /** @type {Record<string, number>} */
  const totals = {};
  for (const piece of countedPieces(Object.values(equipTableOf(entity)).filter(Boolean)))
    for (const line of linesThat(piece, counts)) {
      const key = totalKey(line);
      const total = (totals[key] ?? 0) + lineWorth(line.id, line.param, line.value);
      totals[key] = Math.min(mostOf(line.id, line.param), total);
    }
  return totals;
}

/**
 * What the weapon that struck, or a fist's wraps, gives of a kind that a weapon carries for its own hits alone, in points
 * and at its top at most.
 * @param {any} held @param {string} id @param {number} most @returns {number}
 */
export function heldTotal(held, id, most) {
  if (!held || !lootRarityOn() || setsDueling() || playerInPvpFight()) return 0;
  const total = linesThat(held, (line) => line?.id === id).reduce((sum, line) => sum + line.value, 0);
  return Math.min(most, total);
}
