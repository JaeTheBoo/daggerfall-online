// @ts-check
// What a Thorned foe pays back to the player who strikes it: an elite's or a boss's trait (bossTraits.js) and a
// champion's (champions.js). Each sends back a share of the blow, so without a limit a build of few great blows meets
// more than its whole health in one, and a build of many quick blows meets as much a little later. The limit is on
// what the player takes, from every such foe together, so both kinds of build pay alike.
import { playerDoor } from './playerDoor.js';

/** The most of a player's maximum health that foes' thorns take in any one second. */
export const FOE_THORNS_SHARE_A_SECOND = 0.05;
/** How long a payback counts against the limit (milliseconds). */
const LIMIT_WINDOW_MS = 1000;

/** What foes' thorns sent each player within the last window. @type {WeakMap<object, { at: number, sent: number }[]>} */
const recentThorns = new WeakMap();
/** The foe whose thorns are landing on the player at this moment, or null. @type {any} */
let landingFoe = null;

/**
 * The most health foes' thorns may take from `player` in one second: at least a point, so the trait is always felt.
 * @param {any} player
 * @returns {number}
 */
export const foeThornsLimit = (player) => Math.max(1, Math.floor((player?.maxHealth ?? 0) * FOE_THORNS_SHARE_A_SECOND));

/**
 * How much of `amount` the limit lets through to `striker` now, counted against it.
 * @param {any} striker @param {number} amount @param {number} nowMs
 */
function takeAllowance(striker, amount, nowMs) {
  const recent = (recentThorns.get(striker) ?? []).filter(({ at }) => nowMs - at < LIMIT_WINDOW_MS);
  const sent = recent.reduce((total, payback) => total + payback.sent, 0);
  const allowed = Math.max(0, Math.min(amount, foeThornsLimit(striker) - sent));
  recentThorns.set(striker, allowed > 0 ? [...recent, { at: nowMs, sent: allowed }] : recent);
  return allowed;
}

/**
 * Lands on the player what a foe's thorns send back for one blow, held to the limit: nothing, once the limit is spent.
 * @param {any} foe the foe entity whose thorns they are
 * @param {number} amount what the foe's own share of the blow comes to
 * @param {(allowed: number) => void} land the host's way to hurt the player
 * @param {{ striker?: any, nowMs?: number }} [options] `striker` the player who struck, by default the running scene's;
 *   with none, as before a scene's first frame, there is no health to limit by and the whole amount lands
 */
export function landFoeThorns(foe, amount, land, { striker = playerDoor()?.player?.() ?? null, nowMs = performance.now() } = {}) {
  const allowed = striker ? takeAllowance(striker, amount, nowMs) : amount;
  if (!(allowed > 0)) return;
  const outer = landingFoe;
  landingFoe = foe;
  try {
    land(allowed);
  } finally {
    landingFoe = outer;
  }
}

/**
 * The foe whose thorns are landing on the player at this moment, or null: the damage door leaves the player's last
 * point to it (playerEntity.js hurtPlayer), and the balance log names it.
 * @returns {any}
 */
export const foeThornsLanding = () => landingFoe;
