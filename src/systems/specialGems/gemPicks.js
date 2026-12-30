// @ts-check
// The player's choice among the special gems they wear: a list of effects, as a save and a wear frame hold it. An
// effect's own key in it is one they turned on, the latest last. A key behind a minus is one they turned off. What the
// choice comes to on worn gear is workingGems.js's. A leaf: a frame's reader needs no more of them.
import { SPECIAL_GEMS } from '../../net/specialGemLaw.js';

/** How many effects work at once from each type of gem. A technique takes a key press, so it counts towards none. */
export const GEMS_AT_ONCE = Object.freeze({ weapon: 3, armour: 3, accessory: 2 });
/** @typedef {keyof typeof GEMS_AT_ONCE} GemPlace */

/** Before an effect's key, in the list: turned off. */
const OFF = '-';
/** The word of an effect turned off. @param {string} effect */
export const turnedOff = (effect) => `${OFF}${effect}`;

/** Every word a list may hold. */
const WORDS = new Set(
  SPECIAL_GEMS.filter((gem) => gem.type !== 'technique').flatMap(({ effect }) => [effect, turnedOff(effect)]),
);
/** The effect a word is of. @param {string} word */
const effectOf = (word) => (word.startsWith(OFF) ? word.slice(OFF.length) : word);

/**
 * A choice as a save, a frame or the page may hold it: known effects, each once, by the word that stands first.
 * @param {unknown} picks @returns {string[]}
 */
export function heldGemPicks(picks) {
  const seen = new Set();
  return (Array.isArray(picks) ? picks : []).filter((word) => {
    if (!WORDS.has(word) || seen.has(effectOf(word))) return false;
    seen.add(effectOf(word));
    return true;
  });
}

/** A choice with one word in place of any its effect had, at the end. @param {string[]} picks @param {string} word */
export const withPick = (picks, word) => [...picks.filter((held) => effectOf(held) !== effectOf(word)), word];
