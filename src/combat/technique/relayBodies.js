// @ts-check
// Where the bodies stand that the relay runs: a gate's boss, its crystals and its host, and the grounded Dwarven Dragon.
// No scene lists them among its enemies, so each fight says where its own are, and a technique that goes off with no
// swing tells its host of a hit only where one of them is in reach.
import { bodyRadius } from './techniqueBlow.js';

/** Each fight's own bodies, by the fight. @type {Map<string, () => any[]>} */
const standing = new Map();

/** Says how to ask a fight for the bodies that stand in it now. @param {string} fight @param {() => any[]} bodies */
export function setRelayBodies(fight, bodies) {
  standing.set(fight, bodies);
}

/** Whether a body the relay runs stands with its edge within `metres` of a place on the ground.
 *  @param {number[] | null | undefined} at @param {number} metres */
export function relayBodyWithin(at, metres) {
  if (!at) return false;
  for (const bodies of standing.values())
    for (const body of bodies())
      if (body && Math.hypot(body.ai.feet[0] - at[0], body.ai.feet[2] - at[2]) - bodyRadius(body) <= metres)
        return true;
  return false;
}
