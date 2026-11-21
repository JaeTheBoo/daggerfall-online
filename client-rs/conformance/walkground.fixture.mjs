// The online motor's floor: src/scenes/world.js heightAt stands the body on terrainSurface.js walkGroundAt over the
// held pixel's samples, and the game server replays the same motor on the same floor. crates/dfo-app's
// online/ground.rs replays these cases through dfo-terrain's walk_ground_at and must match every bit.
// The samples and points come from one xorshift32 drawn the same way in the Rust test; only the answers are written.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { walkGroundAt } from '../../src/world/terrain/terrainSurface.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';

let s = 0x9e3779b9;
const next = () => {
  s ^= s << 13; s >>>= 0;
  s ^= s >>> 17;
  s ^= s << 5; s >>>= 0;
  return s;
};
const d = HEIGHTMAP_DIMENSION;
const samples = new Float32Array(d * d);
for (let i = 0; i < samples.length; i++) samples[i] = (next() % 10000) / 10000;
const hex = (v) => {
  const b = new DataView(new ArrayBuffer(8));
  b.setFloat64(0, v);
  return b.getBigUint64(0).toString(16).padStart(16, '0');
};
const points = [[0, 0], [TERRAIN_SIZE - 1e-9, TERRAIN_SIZE - 1e-9], [TERRAIN_SIZE / 2, 0]];
for (let i = 0; i < 509; i++) points.push([((next() % 1000000) / 1000000) * TERRAIN_SIZE, ((next() % 1000000) / 1000000) * TERRAIN_SIZE]);
const cases = points.map(([x, z]) => [hex(x), hex(z), hex(walkGroundAt(samples, x, z))]);
const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'walkground');
mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'walkground.json'), JSON.stringify({ dim: d, size: TERRAIN_SIZE, cases }) + '\n');
console.log(`walkground: ${cases.length} cases`);
