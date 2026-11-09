// @ts-check
// The skill lists a character's swaps gave up (skillSwap.js swapSkill), oldest first. The server keeps them as its own
// field (net/realm/saveOwners.js), so an heir recorded before its parent's swap may still carry the lists the parent
// held then (net/realm/birthClass.js), and nothing else. A list given up again moves to the end; past SWAP_KEPT_MAX
// the oldest goes.
import { SKILL_COUNT } from './skills.js';

/** The most lists a character keeps. */
export const SWAP_KEPT_MAX = 32;
/** How many skills each list holds: primary, major and minor. */
const LIST_SIZES = Object.freeze([3, 3, 6]);

/** Whether `entry` is three lists of skill ids, of 3, 3 and 6. @param {unknown} entry */
const entryOk = (entry) =>
  Array.isArray(entry) &&
  entry.length === LIST_SIZES.length &&
  LIST_SIZES.every(
    (size, i) =>
      Array.isArray(entry[i]) &&
      entry[i].length === size &&
      entry[i].every((/** @type {unknown} */ id) => Number.isInteger(id) && Number(id) >= 0 && Number(id) < SKILL_COUNT),
  );

/** The kept lists as a save or an answer carries them: the entries of the right shape, the last SWAP_KEPT_MAX, each a
 *  fresh copy. Anything else keeps none. @param {unknown} value @returns {number[][][]} */
export function keptListsOf(value) {
  if (!Array.isArray(value)) return [];
  return value
    .filter(entryOk)
    .slice(-SWAP_KEPT_MAX)
    .map((/** @type {number[][]} */ entry) => entry.map((list) => [...list]));
}

/** The kept lists once a swap gives up `career`'s three: those lists added at the end, an earlier copy of them
 *  dropped, and the oldest past SWAP_KEPT_MAX. @param {unknown} kept @param {any} career @returns {number[][][]} */
export function keptAfterSwap(kept, career) {
  const before = keptListsOf(kept);
  const lists = [career?.primarySkills, career?.majorSkills, career?.minorSkills];
  if (!entryOk(lists)) return before;
  const text = JSON.stringify(lists);
  return [...before.filter((entry) => JSON.stringify(entry) !== text), lists.map((list) => [...list])].slice(
    -SWAP_KEPT_MAX,
  );
}
