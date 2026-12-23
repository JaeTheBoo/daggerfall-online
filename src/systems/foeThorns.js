// @ts-check
// What a Thorned foe pays back to the player who strikes it: an elite's or a boss's trait (bossTraits.js) and a
// champion's (champions.js). Each sends back a share of the blow, so without a limit a build of few great blows meets
// more than its whole health in one, and a build of many quick blows meets as much a little later. The limit is on
// what the player takes, from every such foe together, so both kinds of build pay alike.
import { createHealthRate } from './healthRate.js';
import { playerDoor } from './playerDoor.js';

/** The most of a player's maximum health that foes' thorns take in any one second. */
export const FOE_THORNS_SHARE_A_SECOND = 0.05;

/** What foes' thorns sent each player lately. */
const paidBack = createHealthRate({ share: FOE_THORNS_SHARE_A_SECOND });
/** The foe whose thorns are landing on the player at this moment, or null. @type {any} */
let landingFoe = null;

/**
 * The most health foes' thorns may take from `player` in one second: at least a point, so the trait is always felt.
 * @param {any} player
 * @returns {number}
 */
export const foeThornsLimit = (player) => paidBack.most(player?.maxHealth);

/**
 * Lands on the player what a foe's thorns send back for one blow, held to the limit: nothing, once the limit is spent.
 * @param {any} foe the foe entity whose thorns they are
 * @param {number} amount what the foe's own share of the blow comes to
 * @param {(allowed: number) => void} land the host's way to hurt the player
 * @param {{ striker?: any, nowMs?: number }} [options] `striker` the player who struck, by default the running scene's;
 *   with none, as before a scene's first frame, there is no health to limit by and the whole amount lands
 */
export function landFoeThorns(foe, amount, land, { striker = playerDoor()?.player?.() ?? null, nowMs = performance.now() } = {}) {
  const allowed = striker ? paidBack.take(striker, amount, nowMs) : amount;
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
