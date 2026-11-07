// @ts-check
// WHERE A TOOL WORKS ON ITS NODE. An act's marks are laid on its node in the world as the act starts, and seen from
// wherever the eye stands after: a vein's five points on its rock (systems/mineAct.js MINE_POINTS), the knife's line
// on the body (systems/traceAct.js), the Basket's finds on the patch's ground (systems/herbAct.js BASKET_SPOTS), the
// patch's plants for the Sickle. Each mark is an offset from the node's centre (the act's `world`), so it moves with
// the land when the world's origin does. `faceDeg` turns one back into the angles the acts score by: what the act
// counts is unchanged, only where its points stand. Pure.
import { BASKET_SPOTS } from '../systems/herbAct.js';

const DEG = 180 / Math.PI;
const wrap = (degrees) => {
  let x = degrees % 360;
  if (x > 180) x -= 360;
  if (x <= -180) x += 360;
  return x;
};
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];

/** The bearing of `p` from the eye: degrees, yaw to the right (scenes/gatherHost.js aimAt's), pitch up. */
export function bearing(eye, point) {
  const dx = point[0] - eye[0],
    dy = point[1] - eye[1],
    dz = point[2] - eye[2];
  return { yaw: Math.atan2(dx, dz) * DEG, pitch: Math.atan2(dy, Math.hypot(dx, dz)) * DEG };
}

/** Where `p` stands against the node's centre `c` as the eye sees it: [yaw, pitch] degrees, an act's face's own. */
export function faceDeg(eye, point, centre) {
  const a = bearing(eye, point),
    b = bearing(eye, centre);
  return [wrap(a.yaw - b.yaw), a.pitch - b.pitch];
}

/** The look from the eye `deg` ([yaw, pitch]) off its bearing to `c`: a unit direction. */
export function lookOff(eye, centre, deg) {
  const b = bearing(eye, centre);
  const yaw = (b.yaw + deg[0]) / DEG,
    pitch = (b.pitch + deg[1]) / DEG;
  return [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)];
}

/** How far along the look `d` from `o` it first meets the box `min`-`max`, or null if it misses (or it is behind). */
export function lookBox(origin, direction, min, max) {
  let near = 0,
    far = Infinity;
  for (let i = 0; i < 3; i++) {
    if (Math.abs(direction[i]) < 1e-9) {
      if (origin[i] < min[i] || origin[i] > max[i]) return null;
      continue;
    }
    let a = (min[i] - origin[i]) / direction[i],
      b = (max[i] - origin[i]) / direction[i];
    if (a > b) [a, b] = [b, a];
    near = Math.max(near, a);
    far = Math.min(far, b);
    if (near > far) return null;
  }
  return near;
}

/** How far along the look `d` from `o` it meets the plane through `c` square to the way from the eye to `c`. */
function lookFacing(origin, direction, centre) {
  const n = sub(origin, centre);
  const length = Math.hypot(...n) || 1;
  const den = (direction[0] * n[0] + direction[1] * n[1] + direction[2] * n[2]) / length;
  return Math.abs(den) < 1e-6 ? length : Math.max(0, length / -den);
}

const along = (origin, direction, distance) => [origin[0] + direction[0] * distance, origin[1] + direction[1] * distance, origin[2] + direction[2] * distance];

/**
 * A vein's points on its rock, each where the look along it (its [yaw, pitch] off the centre's bearing) meets the
 * rock's box (`box`, world [x0, y0, z0, x1, y1, z1]); a look that misses the rock stops on the plane through the centre
 * square to the eye. Offsets from the centre `c`.
 * @param {number[]} eye @param {number[]} centre @param {number[]|null} box @param {ReadonlyArray<ReadonlyArray<number>>} points
 */
export function onRock(eye, centre, box, points) {
  return points.map((deg) => {
    const direction = lookOff(eye, centre, deg);
    const distance = box ? lookBox(eye, direction, box.slice(0, 3), box.slice(3, 6)) : null;
    return sub(along(eye, direction, distance ?? lookFacing(eye, direction, centre)), centre);
  });
}

/**
 * A knife's line on the body, each point where its look meets the body's top (the level of its centre, `c`): the line
 * lies along the body as the eye stood over it. Offsets from the centre.
 * @param {number[]} eye @param {number[]} centre @param {ReadonlyArray<ReadonlyArray<number>>} points
 */
export function onBody(eye, centre, points) {
  return points.map((deg) => {
    const direction = lookOff(eye, centre, deg);
    const distance = direction[1] < -1e-3 ? (centre[1] - eye[1]) / direction[1] : null;
    return sub(along(eye, direction, distance != null && distance > 0 ? distance : lookFacing(eye, direction, centre)), centre);
  });
}

/** How wide and how deep the Basket's finds lie across a patch, metres. */
export const SPOTS_ACROSS = 1.2;
export const SPOTS_DEEP = 0.8;

/**
 * The Basket's finds on the patch's ground: BASKET_SPOTS' fractions across the patch as the eye stood when the search
 * began - left to right, and the top of the panel the far side - at `ground` metres under the centre. Offsets from it.
 * @param {number[]} eye @param {number[]} centre @param {number} ground
 */
export function onGround(eye, centre, ground, spots = BASKET_SPOTS) {
  const b = bearing(eye, centre).yaw / DEG;
  const fwd = [Math.sin(b), 0, Math.cos(b)],
    right = [Math.cos(b), 0, -Math.sin(b)];
  return spots.map(([x, y]) => {
    const a = (x - 0.5) * SPOTS_ACROSS,
      ahead = (0.5 - y) * SPOTS_DEEP;
    return [right[0] * a + fwd[0] * ahead, -ground, right[2] * a + fwd[2] * ahead];
  });
}

/** A mark's place in the world: the act's centre now and the mark's offset from it. */
export const markAt = (world, offset) => (world && offset ? add(world, offset) : null);
