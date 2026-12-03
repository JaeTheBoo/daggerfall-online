// A Volley's fall: where each of its shafts starts, where it lands and when it goes, from the disc's centre and the
// archer's feet. The technique runner looses the shafts it gives (combat/techniques.js), and the game server flies the
// same ones (game-server/src/shots.js), so one rule makes both.
import { rayHit } from '../../player/groundRay.js';

const along = (origin, dir, distance) => [
  origin[0] + dir[0] * distance,
  origin[1] + dir[1] * distance,
  origin[2] + dir[2] * distance,
];

/** `n` points spread evenly over a disc of `radius` about `centre` (a sunflower's spiral, so no two shafts fall on one
 *  spot), turned by `turn` (0..1) so two volleys do not fall alike. */
export function volleyPoints(centre, radius, n, turn = 0) {
  const out = [];
  const golden = Math.PI * (3 - Math.sqrt(5));
  for (let i = 0; i < n; i++) {
    const ring = radius * Math.sqrt((i + 0.5) / n),
      angle = i * golden + turn * Math.PI * 2;
    out.push([centre[0] + Math.cos(angle) * ring, centre[1], centre[2] + Math.sin(angle) * ring]);
  }
  return out;
}

/** When the shaft at `place` of a rain technique's `n` goes, in seconds after the loose. */
export const volleyShaftAt = (tech, place, n) => tech.delay + (n > 1 ? (tech.spread * place) / (n - 1) : 0);

/**
 * A rain technique's `n` shafts on `centre`, turned by `turn`, for an archer at `feet`: `{ height, shafts }`, each shaft
 * `{ at, from, dir, to }` with `at` its seconds after the loose. They fall from the technique's height in the open and
 * from under the ceiling indoors, each pulled down its own line to short of a beam or a wall over its point, so none
 * starts inside one.
 * @param {any} tech @param {number[]} centre @param {number[]} feet @param {number} n @param {number} turn @param {any} collider
 */
export function volleyShafts(tech, centre, feet, n, turn, collider) {
  let height = tech.height;
  try {
    const up = collider?.raycast?.([centre[0], centre[1] + 0.3, centre[2]], [0, 1, 0], tech.height);
    if (Number.isFinite(up)) height = Math.max(1.6, up + 0.3 - 0.4);
  } catch {
    /* the sky */
  }
  const flat = Math.hypot(feet[0] - centre[0], feet[2] - centre[2]);
  const toMe = flat > 1e-6 ? [(feet[0] - centre[0]) / flat, (feet[2] - centre[2]) / flat] : [0, 0];
  const shafts = volleyPoints(centre, tech.radius, n, turn).map((point, i) => {
    let from = [point[0] + toMe[0] * height * 0.25, centre[1] + height, point[2] + toMe[1] * height * 0.25]; // they come in from the archer's side
    const base = [point[0], point[1] + 0.3, point[2]],
      back = [from[0] - base[0], from[1] - base[1], from[2] - base[2]],
      backLength = Math.hypot(back[0], back[1], back[2]) || 1,
      backward = [back[0] / backLength, back[1] / backLength, back[2] / backLength];
    const blocked = rayHit(base, backward, backLength, collider);
    if (Number.isFinite(blocked)) from = along(base, backward, Math.max(0.6, blocked - 0.4));
    const drop = [point[0] - from[0], point[1] - from[1], point[2] - from[2]],
      dropLength = Math.hypot(drop[0], drop[1], drop[2]) || 1;
    return {
      at: volleyShaftAt(tech, i, n),
      from,
      dir: [drop[0] / dropLength, drop[1] / dropLength, drop[2] / dropLength],
      to: point,
    };
  });
  return { height, shafts };
}
