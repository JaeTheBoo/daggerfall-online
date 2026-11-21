// The deep's fog column (crates/dfo-rulesu fog_column): src/scenes/world.js dwLocate (a world point to the built pixel
// under it and its local point - read out of the source, it is inside bootWorld, and run as written) and
// src/scenes/deepWater/deepWatersPlayer.js rawColumnAt as fogPresentation reads it, driven through the real
// createDeepWatersPlayer with the host's rawWaterColumn stood in by a formula both sides share.
import { readFileSync } from 'node:fs';
import { TERRAIN_SIZE } from '../../../src/world/terrain/terrainSampler.js';
import { createDeepWatersPlayer } from '../../../src/scenes/deepWater/deepWatersPlayer.js';
import { rulesuCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesuCases();
const src = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
const m = src.match(/ {2}function dwLocate\(x, z\) \{\n([\s\S]*?)\n {2}\}\n/);
if (!m) throw new Error('world.js: dwLocate not found');
const makeLocate = new Function('state', 'built', 'TERRAIN_SIZE', '_dwLocT', `return function dwLocate(x, z) {\n${m[1]}\n};`);

const rng = mulberry32(61);
const state = {
  compensation: [1234.5, -3.25, -987.125],
  mapOrigin: { x: 140, y: 220 },
  // a pixel's translation: its offset from the origin's, and a height of its own
  pixelTranslation: (px, py, out = [0, 0, 0]) => {
    out[0] = (px - 140) * TERRAIN_SIZE + 1234.5;
    out[1] = ((px * 7 + py * 3) % 11) * 1.5 - 3.25;
    out[2] = -(py - 220) * TERRAIN_SIZE - 987.125 + (py % 2 ? 0.0625 : 0);
    return out;
  },
};
const built = new Map();
for (let py = 218; py <= 222; py++) for (let px = 138; px <= 142; px++) if ((px + py) % 4) built.set(`${px},${py}`, { px, py });
add('consts', [], [TERRAIN_SIZE, state.compensation, [state.mapOrigin.x, state.mapOrigin.y], [...built.keys()]]);
const locate = makeLocate(state, built, TERRAIN_SIZE, [0, 0, 0]);
const pts = [];
for (let i = 0; i < 300; i++) pts.push([1234.5 + (rng() * 5 - 2.5) * TERRAIN_SIZE, -987.125 + (rng() * 5 - 2.5) * TERRAIN_SIZE]);
pts.push([1234.5, -987.125], [1234.5 + TERRAIN_SIZE, -987.125], [1234.4, -987.2], [NaN, 0]);
add('dwLocate', [pts], pts.map(([x, z]) => {
  const a = locate(x, z);
  return a && [a.entry.px, a.entry.py, a.lx, a.lz, a.baseY];
}));

// the host's column, a formula: none on a pixel whose px + py is a multiple of 3, else the sea 5 over the pixel's
// ground and a depth that swings with the local point
const rawWaterColumn = (entry, lx, lz, baseY) => {
  if ((entry.px + entry.py) % 3 === 0) return null;
  const depth = ((lx * 0.01 + lz * 0.003 + entry.px) % 20) - 2;
  const oceanY = baseY + 5;
  return { oceanY, depth, seafloorY: oceanY - depth, renderedSeafloorY: oceanY - depth - 1 };
};
const player = createDeepWatersPlayer({
  host: { rawWaterColumn, waterColumn: rawWaterColumn, wallBuckets: null },
  locate,
  seaY: () => 2,
  terrainGroundAt: () => -Infinity,
  collider: {},
  settings: () => ({}),
});
const frames = [];
for (let i = 0; i < 400; i++) {
  const [x, z] = pts[i % pts.length];
  const cx = x + (rng() - 0.5) * 3, cz = z + (rng() - 0.5) * 3;
  const cy = rng() * 30 - 15;
  frames.push({
    camera: [x, cy + (rng() - 0.3) * 2, z],
    centre: [cx, cy, cz],
    swimming: rng() < 0.5,
    playing: rng() < 0.9 ? undefined : false,
  });
}
add('fogPresentation', [frames], frames.map((f) => player.fogPresentation(f)));
console.log(`dfo-rulesu f_fog: ${write('f_fog.json')} cases`);
