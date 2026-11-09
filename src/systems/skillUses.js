// The page's rules for the skill uses the game server counts too (game-server/src/seatEvents.js and seatSenses.js),
// kept here so that the page and the server run one rule.
import { SKILLS } from './skills.js';

/** Whether a blow on a foe that faces away teaches Backstabbing. A watchful revenant turns to every blow. */
export function backstabCounts(/** @type {boolean} */ facingAway, /** @type {any} */ foe = null) {
  return !!facingAway && foe?.entity?.revenant?.edge?.watchful !== true;
}

/**
 * The uses a language check teaches (EnemySenses.cs:504-528): 3 for a foe talked down (DFU's raise over classic's
 * 1), 1 for a failed monster tongue, and none for a failed Etiquette or Streetwise.
 */
export function tongueUses(/** @type {boolean} */ pacified, /** @type {number} */ lang) {
  if (pacified) return 3;
  return lang !== SKILLS.Etiquette && lang !== SKILLS.Streetwise ? 1 : 0;
}

/**
 * The name of the dice a served room rolls a language check on (roomLoot.js seededRolls): one roll for each foe and
 * character, so the page can work it out. `foe` is the foe's number, `x` before it for a rest encounter's.
 */
export const tongueRollName = (/** @type {string} */ room, /** @type {string} */ foe, /** @type {string} */ ci) => `${room}|tongue|${foe}|${ci}`;
