// @ts-check
// The province under a point tests only the rings whose box holds the point. These pins hold that shortcut to the
// answer of every ring tested in turn: at random points over the whole picture, at the rings' corners and the middles
// of their edges, and on and just past every side of every ring's box.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { provinceAt, provinceRings, inRing } from '../../src/world/tamriel/tamrielGeography.js';

/** The province by every ring tested in turn, the boxes aside. */
function everyRingProvince(x, y) {
  for (const province of provinceRings()) for (const ring of province.rings) if (inRing(ring, x, y)) return province;
  return null;
}
/** A seeded stream of numbers in [0, 1), so a failure names the same points every run. */
function seededRandom(seed) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  };
}
/** How far past a box's side, picture units, the side's probes also stand. */
const NUDGES = [0, 1e-9, -1e-9, 1e-3, -1e-3];

test('the province under a point is the same with the rings\' boxes as with every ring tested', () => {
  const corners = provinceRings().flatMap((province) => province.rings.flat());
  const xs = corners.map((corner) => corner.x),
    ys = corners.map((corner) => corner.y);
  const left = Math.min(...xs) - 5,
    right = Math.max(...xs) + 5,
    top = Math.min(...ys) - 5,
    bottom = Math.max(...ys) + 5;
  const random = seededRandom(7);
  /** @type {number[][]} */
  const probes = [];
  for (let i = 0; i < 40000; i++) probes.push([left + random() * (right - left), top + random() * (bottom - top)]);
  for (const province of provinceRings())
    for (const ring of province.rings) {
      for (let i = 0; i < ring.length; i++) {
        const a = ring[i],
          b = ring[(i + 1) % ring.length];
        probes.push([a.x, a.y], [(a.x + b.x) / 2, (a.y + b.y) / 2]);
      }
      const ringXs = ring.map((corner) => corner.x),
        ringYs = ring.map((corner) => corner.y);
      const sides = { minX: Math.min(...ringXs), maxX: Math.max(...ringXs), minY: Math.min(...ringYs), maxY: Math.max(...ringYs) };
      for (let i = 0; i < 40; i++) {
        const along = random();
        for (const nudge of NUDGES) {
          const y = sides.minY + along * (sides.maxY - sides.minY),
            x = sides.minX + along * (sides.maxX - sides.minX);
          probes.push([sides.minX + nudge, y], [sides.maxX + nudge, y], [x, sides.minY + nudge], [x, sides.maxY + nudge]);
        }
      }
    }
  let onLand = 0;
  const differ = [];
  for (const [x, y] of probes) {
    const expected = everyRingProvince(x, y);
    if (expected) onLand++;
    if (provinceAt(x, y) !== expected) differ.push(`${x},${y}: ${provinceAt(x, y)?.key} for ${expected?.key}`);
  }
  assert.deepEqual(differ.slice(0, 5), [], `${differ.length} of ${probes.length} points differ`);
  assert.ok(onLand > probes.length / 10 && onLand < probes.length - probes.length / 10, `land and sea both: ${onLand}`);
});
