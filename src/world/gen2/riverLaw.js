// @ts-check
// WG2 THE RIVER'S LAW: a river's width and depth for what it carries, its
// course made from its cells, and the nearest point of any course (a river's, a road's) - one home the bake, the
// decoder, the sampler and the editor all read, so a course is one thing on every thread. A leaf: exact, no imports.

/** A river's width and depth for its discharge, metres - exact (square roots only). @param {number} discharge */
export const riverWidth = (discharge) => 2.4 * Math.sqrt(discharge) + 1.5;
export const riverDepth = (discharge) => 0.45 * Math.sqrt(Math.sqrt(discharge)) + 0.3;

/** A river's course from its cells' points ({ x, y, q, s }): Chaikin-smoothed twice, its ends kept, each point given
 *  its width and depth. The bake keeps the cells; this law makes the course again on decode, the same on any machine. */
export function riverCourse(raw) {
  return chaikin(chaikin(raw)).map((point) => ({ ...point, w: riverWidth(point.q), d: riverDepth(point.q) }));
}

/** One pass of Chaikin's corner cutting, ends kept; every number on a point is cut alike (a monotone surface stays so). */
function chaikin(pts) {
  if (pts.length < 3) return pts;
  const out = [pts[0]];
  const mix = (a, b, fraction) => ({ x: a.x + (b.x - a.x) * fraction, y: a.y + (b.y - a.y) * fraction, q: a.q + (b.q - a.q) * fraction, s: a.s + (b.s - a.s) * fraction });
  for (let i = 0; i + 1 < pts.length; i++) { out.push(mix(pts[i], pts[i + 1], 0.25)); out.push(mix(pts[i], pts[i + 1], 0.75)); }
  out.push(pts[pts.length - 1]);
  return out;
}

/** A road's shoulder past its edge, metres: its ease back to the ground. */
export const ROAD_SHOULDER_M = 4;
/** The nearest point of a course ([x, y, z] points, world pixels) to a world point: its distance in world pixels and the
 *  course's z there, or null for an empty course. @param {number[][]} pts @param {number} x @param {number} y */
export function nearCourse(pts, x, y) {
  let best = null, bestSquared = Infinity;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [startX, startY, startZ] = pts[i], [endX, endY, endZ] = pts[i + 1], spanX = endX - startX, spanY = endY - startY, lengthSquared = spanX * spanX + spanY * spanY;
    let along = lengthSquared > 0 ? ((x - startX) * spanX + (y - startY) * spanY) / lengthSquared : 0;
    if (along < 0) along = 0; else if (along > 1) along = 1;
    const dx = x - startX - spanX * along, dy = y - startY - spanY * along, distanceSquared = dx * dx + dy * dy;
    if (distanceSquared < bestSquared) { bestSquared = distanceSquared; best = { d: Math.sqrt(distanceSquared), z: startZ + (endZ - startZ) * along }; }
  }
  return best;
}
