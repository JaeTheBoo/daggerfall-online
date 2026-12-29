// @ts-check
// The trade-offs by their ids, and which of those a player wears work, as a choice: how many at once, and the list of
// picks a save, a wear frame and the equipment page hold. What they do is tradeoffs.js's and their words are
// tradeoffWords.js's. A leaf: a frame's reader needs no more of them.

/** The eight trade-offs of a Twisted gem. Overchannel is also a piece's one spell affix (gemAffixes.js isSpellAffix). */
export const TRADEOFF_IDS = Object.freeze([
  'glassEdge',
  'overchannel',
  'heavySet',
  'bloodPrice',
  'longFuse',
  'gambler',
  'bloodCasting',
  'bloodOath',
]);

/** How many trade-offs work on a character at once. */
export const TRADEOFFS_AT_ONCE = 2;

/**
 * A list of picks as a save, a frame or the page may hold it: known trade-offs, each once, TRADEOFFS_AT_ONCE at most.
 * @param {unknown} picks @returns {string[]}
 */
export const tradeoffPicksOf = (picks) =>
  Array.isArray(picks)
    ? [...new Set(picks.filter((id) => TRADEOFF_IDS.includes(id)))].slice(0, TRADEOFFS_AT_ONCE)
    : [];
