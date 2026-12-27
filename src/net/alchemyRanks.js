// @ts-check
/**
 * The XP an Alchemy track holds at each rank, 0 to 100: the bigger of 2 x rank² and Old School RuneScape's XP for level
 * r + 1, scaled so Master is 100,000 and rounded. 2 x rank² holds ranks 1 to 78, so a potion is worth a few early
 * ranks, not dozens; from 79 each rank costs about a tenth more than the last. Written out, not computed: a browser and
 * the service must agree on every rank, and Math.pow need not round alike on every engine. A leaf: no imports.
 * @type {readonly number[]}
 */
export const ALCHEMY_RANK_XP = Object.freeze([
  0, 2, 8, 18, 32, 50, 72, 98, 128, 162,
  200, 242, 288, 338, 392, 450, 512, 578, 648, 722,
  800, 882, 968, 1058, 1152, 1250, 1352, 1458, 1568, 1682,
  1800, 1922, 2048, 2178, 2312, 2450, 2592, 2738, 2888, 3042,
  3200, 3362, 3528, 3698, 3872, 4050, 4232, 4418, 4608, 4802,
  5000, 5202, 5408, 5618, 5832, 6050, 6272, 6498, 6728, 6962,
  7200, 7442, 7688, 7938, 8192, 8450, 8712, 8978, 9248, 9522,
  9800, 10082, 10368, 10658, 10952, 11250, 11552, 11858, 12168, 12500,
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
 * The most XP one discovery gives. Half a rank's step reaches it at rank 50, so an effect held back for a higher rank,
 * where half a rank is thousands of XP, is worth no more there.
 */
export const ALCHEMY_DISCOVERY_XP_MOST = 100;

/**
 * The XP a new effect's first potion gives at a rank: half the XP from that rank to the next, rounded up, and at most
 * ALCHEMY_DISCOVERY_XP_MOST. Master gets none.
 * @param {number} rank the brewer's Alchemy rank, 0 to 100
 * @returns {number} the XP the discovery gives
 */
export function alchemyDiscoveryXp(rank) {
  if (!Number.isSafeInteger(rank) || rank < 0 || rank >= ALCHEMY_RANK_XP.length - 1) return 0;
  return Math.min(ALCHEMY_DISCOVERY_XP_MOST, Math.ceil((ALCHEMY_RANK_XP[rank + 1] - ALCHEMY_RANK_XP[rank]) / 2));
}
