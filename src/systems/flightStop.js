// Where a missile's step stops, and how far it flies: the one law every flight takes, the hosts' (hostMagic.js and
// dungeonContext.js) and the game server's (game-server/src/missiles.js). It reads the collider, its cover and the
// terrain, and nothing a host draws with, so the server imports it alone.
import { struckPoints } from './spellcast.js';
import { coverDistance, coverStep, stepAt } from '../ai/cover.js';
import { groundHit } from '../player/groundRay.js';

/** How near the terrain must be for a missile's sphere to touch it: past the march's own grain, so the touch a step
 *  went to is met the next step. */
export const GROUND_TOUCH_M = 0.02;
const struckScratch = [];

/**
 * A missile's step, as `{ stop, advance }`, written into `out` where given: `stop` a distance along the unit ray
 * (Infinity for none), `advance` the share of the step to fly. A wall stops it at the step's whole reach (`swept`: by
 * touch), as DaggerfallMissile.cs casts for the displacement and its radius. Cover and the terrain are met by touch,
 * and short of the touch it flies only that far, so the bodies are tested there first. Cover a body in `bodies` stands
 * in stops it short of none. `reach` is the step's reach along the ray and `stepLen` its length: the radius is the rest.
 * @param {any} collider @param {number[]} pos @param {number[]} unit @param {number} reach @param {number} stepLen
 */
export function flightStop(collider, pos, unit, reach, stepLen, swept = false, bodies = null, out = null) {
  const radius = reach - stepLen;
  const holds = bodies?.length && collider.cover?.on() ? struckPoints(pos, unit, bodies, struckScratch) : null;
  const met = coverStep(coverDistance(collider, pos, unit, reach, false, holds), collider.raycast(pos, unit, reach), reach, radius, stepLen, swept, out);
  const ground = groundHit(pos, unit, Math.min(reach, met.stop), collider);
  if (!(ground < met.stop)) return met;   // no ground in reach, or a wall or cover met first
  if (ground <= radius + GROUND_TOUCH_M) return stepAt(out, ground, 1);
  return stepAt(out, Infinity, Math.min(met.advance, stepLen > 1e-9 ? Math.min(1, (ground - radius) / stepLen) : 1));
}
