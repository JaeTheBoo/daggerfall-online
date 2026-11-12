// What a page lets its player reach is what the player's eyes see: a swing lands on a foe whose middle the eye
// sees (scenes/dungeonContext.js canSee), and a click opens a container the eye sees a part of. The server's rules
// about where a player stands draw their lines here, from the body the server believes, so that no rule is
// stricter than the page it judges. A wall between the two stands on every line.
import { EYE_HEIGHT } from '../../src/player/motor.js';

/** The height over a body's feet of its chest, where the first line starts. */
export const CHEST_M = 1;

/**
 * Whether a body whose feet are at `feet` sees one of `marks`: a line from its chest to each, then from its eyes.
 * `clear(p, q)` answers whether no wall stands on the line from `p` to `q`.
 * @param {(p: number[], q: ArrayLike<number>) => boolean} clear
 * @param {ArrayLike<number>} feet @param {ArrayLike<number>[]} marks
 */
export function bodySees(clear, feet, marks) {
  const chest = [feet[0], feet[1] + CHEST_M, feet[2]];
  if (marks.some((mark) => clear(chest, mark))) return true;
  const eyes = [feet[0], feet[1] + EYE_HEIGHT, feet[2]];
  return marks.some((mark) => clear(eyes, mark));
}

/**
 * A point's marks as a body at `feet` looks at it: the point, then one `side` metres to each side of it, flat
 * across the line between the two. A post on the line hides the point and neither side.
 * @param {ArrayLike<number>} feet @param {ArrayLike<number>} at @param {number} side
 */
export function marksAcross(feet, at, side) {
  const flat = Math.hypot(at[0] - feet[0], at[2] - feet[2]) || 1;
  const sx = (-(at[2] - feet[2]) / flat) * side;
  const sz = ((at[0] - feet[0]) / flat) * side;
  return [at, [at[0] + sx, at[1], at[2] + sz], [at[0] - sx, at[1], at[2] - sz]];
}

/**
 * Whether a foe whose feet are at `p` is near enough a striker at `feet` to swing at: within `reach` across the
 * ground and `up` in height between their feet, or within `reach` from the striker's eyes to the foe's middle, as
 * its page measures it. A small foe overhead is near by the second and not by the first.
 * @param {ArrayLike<number>} feet @param {ArrayLike<number>} p @param {number} half the foe's middle over its feet
 */
export function swingNear(feet, p, half, reach, up) {
  const ground = Math.hypot(p[0] - feet[0], p[2] - feet[2]);
  if (ground > reach) return false;
  return Math.abs(p[1] - feet[1]) <= up || Math.hypot(ground, p[1] + half - feet[1] - EYE_HEIGHT) <= reach;
}
