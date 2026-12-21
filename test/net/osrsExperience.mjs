// @ts-check
// Old School RuneScape's experience formula, which Alchemy's rank curve (src/net/alchemyRanks.js) is sized from, and the
// curve Alchemy climbed before its ranks 1 to 78 took 2 x rank², which migration 0248 moves each character off.

/**
 * OSRS's total XP for level L (oldschool.runescape.wiki/w/Experience): a quarter of the sum of floor(l + 300 x 2^(l/7)).
 * @param {number} level the OSRS level, 1 up
 * @returns {number} the XP that level holds
 */
export function osrsXp(level) {
  let sum = 0;
  for (let l = 1; l < level; l++) sum += Math.floor(l + 300 * 2 ** (l / 7));
  return Math.floor(sum / 4);
}

/** The XP OSRS's level 101 holds: Alchemy's Master stands for that level. */
const LEVEL_101_XP = osrsXp(101);
/** Alchemy's Master in XP. */
const MASTER_XP = 100000;

/**
 * OSRS's XP for level rank + 1, scaled so level 101 is Alchemy's Master, rounded.
 * @param {number} rank the Alchemy rank, 0 to 100
 * @returns {number} the scaled XP
 */
export function osrsScaledXp(rank) {
  return Math.round((MASTER_XP * osrsXp(rank + 1)) / LEVEL_101_XP);
}

/**
 * The XP an Alchemy rank held on the curve before migration 0248: OSRS's scaled XP, never less than the rank.
 * @param {number} rank the Alchemy rank, 0 to 100
 * @returns {number} the XP that rank held then
 */
export function formerAlchemyRankXp(rank) {
  return Math.max(rank, osrsScaledXp(rank));
}
