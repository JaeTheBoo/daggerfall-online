// @ts-check
// When a foe's death is a kill. Most die for good as they fall. A Troll's body lies a while and gets up again unless a
// spell burns it (systems/enemyExpansion/dexTroll.js), so its fall is no kill yet: what the fall owes waits on the foe,
// is told once its body burns, and is never told for a body that rose. The game server keeps the same rule for the
// foes it holds (game-server/src/killPay.js). A pool tells every death through here, and what counts a pack's kills
// asks here whether a foe is dead for good, and which foe stands in a risen one's place.
import { reportPlayerKill } from '../systems/playerKills.js';
import { tellFoeFell } from '../systems/foeFalls.js';
import { renownFoeDied, renownFoeStruck } from '../net/renownTracker.js';
import { eventTagOf } from './gsEventTag.js';

/** @typedef {{ kind?: string, fx?: any }} KillWord what a kill's listeners are told of it (playerKills.js) */

/** Whether `foe` is a quest's own. @param {any} foe */
export const questsFoe = (foe) => !!(foe.isQuestFoe || foe._questMarker || foe.questBehaviour != null || foe._pupQuest);
/** Whether `foe` counts as it falls, whatever rises after: its quest or its world event has it dead by then. @param {any} foe */
const countsAtFall = (foe) => questsFoe(foe) || eventTagOf(foe) != null;

/** The player's own kill is told, and the Renown of whoever fought the foe. */
function tellKill(/** @type {any} */ foe, /** @type {KillWord|null} */ mine, /** @type {number} */ fellAt) {
  if (mine) reportPlayerKill(foe.entity, { ...mine, foe });
  renownFoeDied(foe, fellAt);
}

/**
 * `foe` fell, `mine` what is told of the player's own killing blow, or null for anyone else's. One whose body `rises`
 * keeps what its fall owes until the body burns.
 * @param {any} foe @param {KillWord|null} mine @param {boolean} rises @param {number} [now]
 */
export function foeFelled(foe, mine, rises, now = Date.now()) {
  tellFoeFell(foe);
  if (!rises || countsAtFall(foe)) return tellKill(foe, mine, now);
  // another page may have said whose blow it was before the body fell here
  foe._killOwed = { mine: mine ?? foe._killOwed?.mine ?? null, at: now };
}

/**
 * Another machine's word that the player's blow felled `foe`, a copy of its own: told now, or owed until its body burns.
 * @param {any} foe @param {KillWord} mine @param {boolean} rises @param {number} [now]
 */
export function foeSlainByMe(foe, mine, rises, now = Date.now()) {
  if (rises && !countsAtFall(foe)) foe._killOwed = { mine, at: foe._killOwed?.at ?? now };
  else reportPlayerKill(foe.entity, { ...mine, foe });
}

/**
 * The body of `foe` burnt, so it never gets up: what its fall owes is told, as of its fall. With `byMe` the player's
 * spell burnt it, and the player is one of those who fought it. Its picture went as it fell, so a kill effect plays on
 * the ground alone.
 * @param {any} foe @param {boolean} [byMe]
 */
export function foeKilledForGood(foe, byMe = false) {
  const owed = foe._killOwed;
  if (!owed) return;
  foe._killOwed = null;
  if (byMe) renownFoeStruck(foe, owed.at);
  tellKill(foe, owed.mine && { ...owed.mine, fx: owed.mine.fx ? { ...owed.mine.fx, batch: null } : null }, owed.at);
}

/** Whether `foe` is dead and never gets up: its body lies, or it has no health, and its fall owes nothing. @param {any} foe */
export const killedForGood = (foe) => !!foe?.dead && !foe._killOwed && (!!foe.corpse || (Number(foe.entity?.health) || 0) <= 0);

/** Whether `foe` is out of its fight: dead, with no body that may yet get up. @param {any} foe */
export const goneForGood = (foe) => !!foe.dead && !foe.corpsePrefab?.down;

/** The foe that stands for `foe` now: itself, or the one its body rose as. @param {any} foe */
export function standingNow(foe) {
  let now = foe;
  while (now._roseAs) now = now._roseAs;
  return now;
}
