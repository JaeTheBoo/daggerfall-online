// The runtime's pure arithmetic (src/poi/poiRuntime.js): a material's look, sampler and glow, the book of looks, and
// a place's and its parts' matrices, boxes and lights, seeded, mirrored and past the Iliac Bay too.
// tests/poi_runtime.rs replays them bit for bit.
import { part, rng } from './enc.mjs';
import * as RT from '../../../src/poi/poiRuntime.js';
import { DEFAULT_MATERIAL } from '../../../src/poi/poiLaw.js';

const P = part('poi_runtime');
const R = rng(0x7e47);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const num = (lo, hi) => lo + R() * (hi - lo);

const MATS = [
  {}, structuredClone(DEFAULT_MATERIAL), { color: [0.5, 0.25, 1.5, -1] }, { color: ['0.5', null, 'x', true] },
  { alpha: 'cutout' }, { alpha: 'cutout', cutoff: 0.3333 }, { alpha: 'cutout', cutoff: null }, { alpha: 'blend', cutoff: 0.9 },
  { wrap: ['clamp'], filter: 'nearest' }, { wrap: [null, 'mirror'] }, { wrap: null, filter: null }, { texture: 'a'.repeat(64) },
  { emissive: 'b'.repeat(64) }, { emissiveColor: [2, 0.5, 0] }, { emissiveColor: [0, 0, 0] }, { emissiveColor: [-1, 0, '0.01'] },
  { color: [], emissiveColor: [] }, { texture: null, emissive: null, alpha: null }, { emissive: '' }, { color: [1, 1, 1, 1, 0.5] },
];
for (let i = 0; i < 60; i++) {
  const m = { color: [R(), R(), R(), pick([1, R()])], alpha: pick(['opaque', 'cutout', 'blend']), cutoff: pick([undefined, R()]) };
  if (R() < 0.5) m.emissiveColor = [num(0, 1.5), 0, R()];
  if (R() < 0.3) m.wrap = [pick(['repeat', 'clamp', 'mirror']), pick(['repeat', 'clamp'])];
  if (m.cutoff === undefined) delete m.cutoff;
  MATS.push(m);
}
for (const m of MATS) P.put('look', { m }, { look: RT.materialLook(m), emits: RT.emits(m), sampler: RT.samplerOf(m) });

const book = RT.createTextureBook();
const LOOKS = MATS.slice(0, 30).map(RT.materialLook);
const seq = [...LOOKS, ...LOOKS.slice(5, 15).reverse(), LOOKS[0]];
P.put('book', { looks: seq }, { records: seq.map((l) => book.recordOf(l)), size: book.size() });

const quat = () => {
  const q = [num(-1, 1), num(-1, 1), num(-1, 1), num(-1, 1)];
  const n = Math.hypot(...q) || 1;
  return R() < 0.15 ? [0, 0, 0, 1] : q.map((x) => x / n);
};
const v3 = (lo, hi) => [num(lo, hi), num(lo, hi), num(lo, hi)];
const arr = (m) => Array.from(m);
for (let i = 0; i < 80; i++) {
  const s = pick([1, 0.5, 2.75, num(0.01, 64), -1.5]);
  const place = { px: pick([120, -3000, 5000, 999]), py: pick([340, 4000, -7000]), x: num(0, 819.2), z: num(0, 819.2), r: quat(), s };
  const y = num(-50, 400);
  const parts = Array.from({ length: 1 + Math.floor(R() * 3) }, () => ({
    t: v3(-20, 20), r: quat(), s: R() < 0.2 ? [1, -1, 1] : v3(0.1, 4),
  }));
  const box = { min: v3(-5, 0), max: v3(0.5, 6) };
  const lights = Array.from({ length: Math.floor(R() * 3) }, () => ({
    t: v3(-10, 10), radius: num(0.5, 30), color: [R(), R(), R()], intensity: num(0, 8), flicker: pick([0, 0.5, true, 'candle']),
  }));
  const pm = RT.placeMatrix(place, y);
  const doc = { place, lights };
  P.put('place', { place, y, parts, box, doc }, {
    m: arr(pm),
    det: RT.det3(pm),
    parts: parts.map((p) => {
      const m = RT.partMatrix(pm, p);
      return { m: arr(m), det: RT.det3(m), box: RT.boxThrough(m, box.min, box.max) };
    }),
    lights: RT.lightsOf(doc, pm),
  });
}
P.put('place', { place: { x: 1, z: 2, r: [0, 0, 0, 1], s: 1 }, y: 0, parts: [], box: { min: [0, 0, 0], max: [0, 0, 0] }, doc: { place: { s: 1 } } },
  { m: arr(RT.placeMatrix({ x: 1, z: 2, r: [0, 0, 0, 1], s: 1 }, 0)), det: 1, parts: [], lights: [] });
console.log(`actors/poi_runtime: ${P.done()} cases`);
