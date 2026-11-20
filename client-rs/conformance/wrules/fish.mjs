// The passive fish's species and placement (world/passiveFish.js) against the Rust port:
// conformance/fixtures/wrules/fish.json. Each rolling case records its roll stream (a seeded mulberry32) as its first
// argument, so the Rust replays the same draws.
import * as F from '../../../src/world/passiveFish.js';
import { climateToBiome } from '../../../src/world/underwater/underwaterDecorations.js';
import { wrulesCases } from './cases.mjs';

const { add, write } = wrulesCases();

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function rolled(name, seed, args, run) {
  const r = mulberry32(seed);
  const list = [];
  const answer = run(() => {
    const v = r();
    list.push(v);
    return v;
  });
  add(name, [list, ...args], answer);
}
let seed = 100;

// The water columns both sides read: a pure function of the point.
const column = (x, z) => {
  const d = ((Math.abs(Math.floor(x)) * 7 + Math.abs(Math.floor(z)) * 13) % 120) - 10;
  return d < 0 ? null : { oceanY: 5, seafloorY: 5 - d, depth: d };
};
const renderedSeafloorY = (col, x) => col.seafloorY + (Math.abs(Math.floor(x * 3)) % 3) * 0.25;
const frameOf = (roll) => ({ column, renderedSeafloorY, roll });

const sp = (s) => [
  s.templateIndex, s.itemName, s.textureArchive, s.textureRecord, s.spawnWeight, s.billboardHeight, s.billboardAspect,
  s.textureName, s.cruiseSpeedMultiplier, s.fleeSpeedMultiplier, s.minSchoolSize, s.maxSchoolSize, s.minHeightMultiplier,
  s.maxHeightMultiplier, s.fleeDartHoldMin, s.fleeDartHoldMax, s.biomes, s.minDepthFraction, s.maxDepthFraction,
];
add('catalog', [], F.PASSIVE_FISH_SPECIES.map(sp));
// The constructor's clamps.
for (const args of [
  [1, 'a', 2, 3, 0.5, 1.5, 't', 1, 1, 0, -3, 0, 0.9, 0.2, 0.01, 0.02, 0.05, 0.01],
  [2, 'b', 2, 3, 0.5, 1.5, 't', 1, 1, 5, 2, 7, -1, 2, 2, 1, 3, 1],
  [3, 'c', 2, 3, 0.5, 1.5, 't', 1, 1, 2, 4, 0x3f, 0.3, 0.6, 1, 1, 1.6, 2.8],
  [4, 'd', 2, 3, NaN, 1.5, 't', 1, 1, NaN, 4, 1, NaN, 0.6, NaN, 1, NaN, 2.8],
]) add('passiveFishSpecies', [args], sp(F.passiveFishSpecies(...args)));
for (const t of [9000, 9001, 9004, 9007, 9008, 0, NaN]) {
  add('speciesOfTemplate', [t], F.speciesOfTemplate(t)?.templateIndex ?? null);
  add('isFishTemplateIndex', [t], F.isFishTemplateIndex(t));
}
const CLIMATES = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 0, 500, -1];
for (const c of CLIMATES) add('climateToBiome', [c], climateToBiome(c));
const DEPTHS = [0, 0.1, 0.35, 0.36, 0.4, 0.5, 0.6, 0.62, 0.9, 1, 1.3, -0.1, NaN];
for (let i = 0; i < 7; i++) for (const d of DEPTHS) {
  add('depthWeight01', [i, d], F.depthWeight01(F.PASSIVE_FISH_SPECIES[i], d));
  for (const b of [1, 2, 4, 8, 16, 32, 0]) add('effectiveWeight', [i, b, d], F.effectiveWeight(F.PASSIVE_FISH_SPECIES[i], b, d));
}
const SETS = [[0, 1, 2, 3, 4, 5, 6], [], [6], [0, 5], [1, 3]];
for (const set of SETS) for (const c of CLIMATES) for (const d of [0, 0.3, 0.7, 1, NaN]) {
  const list = set.map((i) => F.PASSIVE_FISH_SPECIES[i]);
  rolled('pickSpecies', seed++, [set, c, d], (r) => F.pickSpecies(list, c, d, r)?.templateIndex ?? null);
}
for (const set of SETS) for (let k = 0; k < 4; k++) {
  const list = set.map((i) => F.PASSIVE_FISH_SPECIES[i]);
  rolled('pickSpeciesByWeight', seed++, [set], (r) => F.pickSpeciesByWeight(list, r)?.templateIndex ?? null);
}
for (let k = 0; k < 8; k++) rolled('insideUnitCircle', seed++, [], (r) => F.insideUnitCircle(r));
add('insideUnitCircle', [Array(128).fill(0.99)], F.insideUnitCircle(() => 0.99)); // every try outside: the centre
const VS = [[0, 0, 0], [1, 0, 0], [0, 0, 1], [-1, 0, 0], [0.3, -0.4, 2], [-0.3, 0.4, -2], [1e-6, 0, 0], [0, 0, -3], [0.2, 0.9, 0.1], [1, 1e-4, 0]];
for (const a of VS) for (const b of VS) for (const t of [0, 0.25, 1, 2, -1, NaN]) add('vector3Slerp', [a, b, t], F.vector3Slerp(a, b, t));
for (const a of VS) for (const n of [[0, 1, 0], [1, 0, 0], [0.6, 0.8, 0], [0, 0, 0]]) add('reflect3', [a, n], F.reflect3(a, n));
for (const f of [0, 1, 3, 1.5, 0.05, 6, -2, NaN, 1e30, 0.0166667]) add('scaledAttemptsPerPixel', [f], F.scaledAttemptsPerPixel(f));
for (const n of [0, 1, 2, 5, 8, 16, -10, NaN]) add('schoolRadius', [n], F.schoolRadius(n));
for (let i = 0; i < 7; i++) for (const h of [1, 0.5, NaN]) add('fishBillboardSize', [i, h], F.fishBillboardSize(F.PASSIVE_FISH_SPECIES[i], h));
const PLACES = [[0, 0], [3, 7], [1.5, 1], [9, 2], [-5000.2, -8000.7], [250000.4, 130000.9], [1e7, -3e6], [12, 0], [NaN, 0]];
for (const [x, z] of PLACES) for (const [fc, sc] of [[1.2, 1.4], [0.5, 0.5], [40, 40]]) {
  const r = F.resolveColumnRange({ column, renderedSeafloorY }, x, z, fc, sc);
  add('resolveColumnRange', [x, z, fc, sc], r && { minY: r.minY, maxY: r.maxY, oceanY: r.oceanY, depth: r.column.depth });
}
for (let i = 0; i < 7; i++)
  for (const [lo, hi, oy] of [[-100, 3, 5], [-30, 3, 5], [-5, -4, 5], [3, -5, 5], [-200, 0, 0]])
    for (const w of [200, 100, 0, NaN])
      rolled('pickFishY', seed++, [lo, hi, oy, i, w], (r) => F.pickFishY(lo, hi, oy, F.PASSIVE_FISH_SPECIES[i], w, r));
for (let i = 0; i < 7; i++) for (const [x, z] of PLACES) for (const w of [200, 60])
  rolled('resolveFishPosition', seed++, [x, z, i, w], (r) => {
    const p = F.resolveFishPosition(frameOf(r), x, z, F.PASSIVE_FISH_SPECIES[i], w);
    return p && { pos: p.pos, depth: p.column.depth };
  });
for (const [x, z] of PLACES) for (const rad of [5, 1.2, 0.5]) for (const existing of [null, [], [[x + 2, -20, z]], [[x, -20, z], [x + 3, -25, z + 1]]])
  rolled('pickSchoolmatePosition', seed++, [[x, -20, z], rad, existing], (r) => {
    const p = F.pickSchoolmatePosition(frameOf(r), [x, -20, z], rad, existing);
    return p && { pos: p.pos, depth: p.column.depth };
  });
const RAYS = [
  [[0, 1, -5], [0, 0, 1]],
  [[0, 5, 0], [0, -1, 0]],
  [[0, -5, 0], [0, 1, 0]],
  [[0, 1, 0], [1, 0, 0]], // inside
  [[3, 1, 3], [-0.7071, 0, -0.7071]],
  [[0, 3, -5], [0, -0.2, 0.98]],
  [[0.2, 10, 0.1], [0, -1, 0]],
  [[5, 1, 5], [1, 0, 0]], // away
  [[-5000, 1, -8005], [0, 0, 1]],
];
for (const [o, d] of RAYS) for (const feet of [[0, 0, 0], [-5000, 0, -8000]]) for (const [rad, h] of [[0.5, 2], [1, 1.5], [0.4, 0.2]])
  add('rayUprightCapsule', [o, d, 10, feet, rad, h], F.rayUprightCapsule(o, d, 10, feet, rad, h));
add('fishConsts', [], [F.FISH_TEMPLATE_INDICES, F.FISH_ITEM_GROUP, F.DEPTH_EDGE_SOFTNESS, F.FISH_TEXTURE_ARCHIVE, F.MAX_LIVE_FISH_LIMIT, F.MINIMUM_SWIM_DEPTH]);
for (const [a, b] of [[0, 1], [2, 2], [5, 2], [-1, 3], [0, NaN]]) {
  rolled('rangeInt', seed++, [a, b], (r) => F.rangeInt(a, b, r));
  rolled('rangeFloat', seed++, [a, b], (r) => F.rangeFloat(a, b, r));
}

console.log('fish.json', write('fish.json'));
