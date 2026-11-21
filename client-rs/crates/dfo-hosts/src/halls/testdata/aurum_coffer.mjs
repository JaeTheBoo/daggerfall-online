// Makes aurum_coffer.json from the JS (scenes/aurumCacheHost.js): a made-up room, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/aurum_coffer.mjs
import { writeFileSync } from 'node:fs';
import { aurumCacheFoot, aurumCofferYaw } from '../../../../../../src/scenes/aurumCacheHost.js';

// a floor at y 0 (a step to y 0.2 past z 6), a wall at x 2, a door's box
const plane = (from, dir, len, axis, at) => {
  if (dir[axis] === 0) return Infinity;
  const d = (at - from[axis]) / dir[axis];
  return d >= 0 && d <= len ? d : Infinity;
};
const mesh = (from, dir, len) => Math.min(plane(from, dir, len, 1, from[2] > 6 ? 0.2 : 0), plane(from, dir, len, 0, 2));
const collider = {
  raycast: (from, dir, len) => mesh(from, dir, len),
  raycastHit: (from, dir, len) => { const d = mesh(from, dir, len); return Number.isFinite(d) ? { key: 'dungeon', dist: d } : null; },
  bucketBoxes: () => [{ min: [-1.6, 0, -0.4], max: [-0.9, 2, 0.4] }],
};
const piles = [
  { pos: [0, 0, 0], lawHalf: [0.3, 0.2], isFixed: false },
  { pos: [1.7, 0, 3], lawHalf: [0.25, 0.2], isFixed: false },
  { pos: [-4, 0, 6.5], lawHalf: [0.4, 0.3], isFixed: true },
  { pos: [-3, 0.2, 8], lawHalf: [0.3, 0.2], isFixed: false },
];
const cases = [];
for (const pile of [0, 0.3, 0.6, 0.99])
  for (const bearing of [0, 0.7, 1.6, 3.1, 4.4, 5.9]) {
    const foot = aurumCacheFoot(piles, { pile, bearing }, collider);
    cases.push({ pile, bearing, foot, yaw: foot ? aurumCofferYaw(piles, foot) : null });
  }
writeFileSync(new URL('./aurum_coffer.json', import.meta.url), JSON.stringify({ piles, cases }));
