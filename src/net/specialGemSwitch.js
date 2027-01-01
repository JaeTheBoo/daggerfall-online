// @ts-check
// What the Admins' switches say of special gems (jewelParts.js), as the account service last said it with the gathering
// tables: which of the seventy-six do nothing, and whether elites and champions carry Unknown Gems. The page holds the
// last word heard, and so does each thread of the game server. A gem whose switch is off stays in its socket. Before
// the first word, and offline, every gem works and no enemy carries one, for only the service can keep its record.
let closed = new Set();
let areFound = false;

/** Takes the service's word: `closedGems` the ids that are off, `unknownGems` whether they are found and refined. What it
 *  does not say stays as it was. @param {{ closedGems?: unknown, unknownGems?: unknown } | null | undefined} word */
export function setSpecialGemWord(word) {
  const { closedGems, unknownGems } = word ?? {};
  if (Array.isArray(closedGems)) closed = new Set(closedGems.filter((id) => typeof id === 'string'));
  if (typeof unknownGems === 'boolean') areFound = unknownGems;
}

/** Whether a special gem's effect works here now. @param {string} gemId */
export const specialGemWorks = (gemId) => !closed.has(gemId);
/** Whether elites and champions carry Unknown Gems here now. */
export const unknownGemsFound = () => areFound;
