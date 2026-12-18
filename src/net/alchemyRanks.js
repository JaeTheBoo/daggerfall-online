// @ts-check
// Alchemy's rank curve. Every other track climbs 10 x rank²; Alchemy climbs the way Old School RuneScape's skills
// level, each rank about a tenth dearer than the last, so the first ranks come in a few potions and the last ones take
// most of the time. The table is written out rather than computed: a browser and the account service must agree on
// every rank, and Math.pow with a fractional exponent need not round alike on every engine. A leaf: no imports.

/**
 * The XP an Alchemy track holds at each rank, 0 to 100. Rank r is OSRS's XP for level r + 1, scaled so Master is
 * 100,000, rounded, and never less than r, so each rank still needs more than the last. Rank 93 holds half of Master's.
 * @type {readonly number[]}
 */
export const ALCHEMY_RANK_XP = Object.freeze([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
  10, 11, 12, 13, 15, 17, 20, 22, 25, 28,
  32, 35, 40, 44, 49, 55, 61, 68, 76, 84,
  93, 104, 115, 127, 141, 156, 173, 191, 212, 234,
  259, 287, 317, 350, 387, 428, 473, 522, 577, 638,
  705, 778, 860, 950, 1049, 1158, 1279, 1413, 1560, 1723,
  1902, 2101, 2320, 2562, 2829, 3123, 3449, 3808, 4204, 4642,
  5126, 5660, 6249, 6900, 7618, 8411, 9287, 10254, 11321, 12500,
  13801, 15237, 16824, 18575, 20508, 22643, 25000, 27602, 30476, 33648,
  37150, 41017, 45287, 50000, 55205, 60951, 67295, 74300, 82034, 90572,
  100000,
]);

/**
 * The Alchemy rank an XP total reaches: the highest rank whose XP it holds, 0 to 100.
 * @param {number} xp the track's XP; anything not finite counts as 0, and anything past Master's as Master's
 * @returns {number} the rank, 0 to 100
 */
export function alchemyRankOfXp(xp) {
  const held = Number.isFinite(xp) ? Math.floor(xp) : 0;
  let rank = 0;
  while (rank < ALCHEMY_RANK_XP.length - 1 && ALCHEMY_RANK_XP[rank + 1] <= held) rank++;
  return rank;
}

/**
 * The XP a new effect's first potion gives at a rank: half the XP from that rank to the next, rounded up, so finding an
 * effect is worth half a rank wherever the brewer stands. Master gets none.
 * @param {number} rank the brewer's Alchemy rank, 0 to 100
 * @returns {number} the XP the discovery gives
 */
export function alchemyDiscoveryXp(rank) {
  if (!Number.isSafeInteger(rank) || rank < 0 || rank >= ALCHEMY_RANK_XP.length - 1) return 0;
  return Math.ceil((ALCHEMY_RANK_XP[rank + 1] - ALCHEMY_RANK_XP[rank]) / 2);
}
