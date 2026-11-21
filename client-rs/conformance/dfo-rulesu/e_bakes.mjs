// The deep's bakes as the host composes them (crates/dfo-rulesu deep_bakes): src/world/etherWatersBake.js waterFrameOf,
// DeepWatersBakes `of` and `adoptPlanes`' routing, worldBakes' choice; src/world/deepWater/deepWatersClient.js
// deepWatersLocationRects (its body read out of the source and run as written, its two ARENA2 readers - the pixel's class
// and the location's rect - stood in by tables); src/world/deepWater/deepWatersBakeCache.js rectsLookup and
// rectsFingerprint; src/world/deepWater/deepWatersPixel.js terrainLocalY and nearbyLocalYReader (the floor's
// neighbours' heights), with src/scenes/deepWater/deepWatersHost.js jobFor's neighbours.
import { readFileSync } from 'node:fs';
import { waterFrameOf, DeepWatersBakes, worldBakes, ETHER_FRAME } from '../../../src/world/etherWatersBake.js';
import { BAY_FRAME, PIXEL_LAND, PIXEL_SEA, PIXEL_MIXED } from '../../../src/world/deepWater/deepWatersBake.js';
import { rectsLookup, rectsFingerprint } from '../../../src/world/deepWater/deepWatersBakeCache.js';
import { terrainLocalY, nearbyLocalYReader } from '../../../src/world/deepWater/deepWatersPixel.js';
import { rulesuCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesuCases();
const rng = mulberry32(16);

// the frames: the Bay's, the Eltheric's box, and a continent's frame round the Bay
const TAM = { x0: -700, y0: -900, w: 2600, h: 2100 };
const xs = [-1, 0, 500, 999, 1000, 1899, 1900, -701, -700, ETHER_FRAME.x0, ETHER_FRAME.x0 + 5, ETHER_FRAME.x0 + ETHER_FRAME.w];
const ys = [-1, 0, 250, 499, 500, -900, 1199, 1200, ETHER_FRAME.y0, ETHER_FRAME.y0 + 3, ETHER_FRAME.y0 + ETHER_FRAME.h - 1];
add('frames', [ETHER_FRAME, BAY_FRAME], null);
const which = (f, tam) => (f === ETHER_FRAME ? 'ether' : f === BAY_FRAME ? 'bay' : f === tam ? 'tamriel' : 'other');
for (const ether of [false, true])
  for (const tam of [null, TAM])
    add('waterFrameOf', [xs, ys, ether, tam], ys.map((y) => xs.map((x) => which(waterFrameOf(x, y, ether, tam), tam))));
// DeepWatersBakes.of: the bake whose frame answers; adoptPlanes: each row to its bake
for (const ether of [false, true])
  for (const tam of [null, TAM]) {
    const bay = { n: 'bay', got: [], adoptPlanes: (r) => bay.got.push(...r.map((x) => x?.i ?? null)) };
    const eb = ether ? { n: 'ether', got: [], adoptPlanes: (r) => eb.got.push(...r.map((x) => x?.i ?? null)) } : null;
    const tb = tam ? { n: 'tamriel', frame: tam, got: [], adoptPlanes: (r) => tb.got.push(...r.map((x) => x?.i ?? null)) } : null;
    const b = new DeepWatersBakes(bay, eb, tb);
    const of = ys.map((y) => xs.map((x) => b.of(x, y)?.n ?? null));
    const rows = ['ether', 'tamriel', 'bay', undefined, 'x', null].map((f, i) => (f === null ? null : { i, ...(f ? { f } : {}) }));
    b.adoptPlanes(rows);
    add('bakes', [xs, ys, ether, tam, rows], [of, bay.got, eb?.got ?? null, tb?.got ?? null]);
  }
for (const bay of [null, { n: 'bay' }])
  for (const ether of [null, true, { rects: 1 }])
    for (const continent of [false, true]) {
      const w = worldBakes(bay, { ether, continent });
      add('worldBakes', [!!bay, ether === null ? null : ether === true ? 'none' : 'rects', continent], w === bay ? (bay ? 'bay' : null) : w.ether ? 'with-ether' : 'composed');
    }

// deepWatersLocationRects, as written, over stood-in readers
const src = readFileSync(new URL('../../../src/world/deepWater/deepWatersClient.js', import.meta.url), 'utf8');
const head = 'export function deepWatersLocationRects(woods, locations, maps, blocks, meets = () => false) {';
const at = src.indexOf(head);
const end = src.indexOf('\n}\n', at);
if (at < 0 || end < 0) throw new Error('deepWatersClient.js: deepWatersLocationRects not found');
const body = src.slice(at + head.length, end);
const locationRects = new Function('locationRectReader', 'classifyPixel', 'PIXEL_MIXED', 'PIXEL_LAND', 'woods', 'locations', 'maps', 'blocks', 'meets', body);
const classes = new Map();
const classOf = (x, y) => {
  const k = `${x},${y}`;
  if (!classes.has(k)) classes.set(k, [PIXEL_LAND, PIXEL_SEA, PIXEL_MIXED][Math.floor(rng() * 3)]);
  return classes.get(k);
};
const locations = [];
for (let i = 0; i < 60; i++) {
  const px = 100 + Math.floor(rng() * 40), py = 100 + Math.floor(rng() * 40);
  const loc =
    i % 11 === 5
      ? null
      : {
          id: i,
          spawned: i % 13 === 7,
          town: rng() < 0.5,
          rect: [px * 128, px * 128 + 64 + i, py * 128 - i, py * 128 + 90],
          shape: rng() < 0.4 ? [i & 255, (i * 7) & 255, 3, 200] : null,
        };
  locations.push([px, py, loc]);
}
const rows = locationRects(
  () => (loc) => ({ xMin: loc.rect[0], xMax: loc.rect[1], yMin: loc.rect[2], yMax: loc.rect[3], ...(loc.shape ? { shape: Uint8Array.from(loc.shape) } : {}) }),
  (_w, x, y) => classOf(x, y),
  PIXEL_MIXED,
  PIXEL_LAND,
  null,
  locations,
  null,
  null,
  (loc) => loc.town,
);
const plain = (r) => r.map((v) => (v instanceof Uint8Array ? [...v] : v));
add('locationRects', [locations, [...classes]], rows.map(plain));
add('rectsFingerprint', [rows.map(plain)], rectsFingerprint(rows));
add('rectsFingerprint', [[]], rectsFingerprint([]));
const look = rectsLookup(rows);
const asks = locations.map(([px, py]) => [px, py]).concat([[0, 0], [999, 499]]);
add('rectsLookup', [rows.map(plain), asks], asks.map(([x, y]) => {
  const r = look(x, y);
  return r && { ...r, ...(r.shape ? { shape: [...r.shape] } : {}) };
}));

// terrainLocalY and nearbyLocalYReader over a pixel's heights and its neighbours' (each grid by its seed: mulberry32's
// draws, each made a float32)
const N = 129;
const grid = (seed) => {
  const r = mulberry32(seed);
  return Array.from({ length: N * N }, () => Math.fround(r()));
};
const own = grid(1);
const nb = { w: grid(2), e: grid(3), s: null, n: grid(5) };
const pts = [];
for (let i = 0; i < 60; i++) pts.push([rng() * 900 - 40, rng() * 900 - 40]);
pts.push([0, 0], [819.2, 819.2], [-0.25, 400], [-0.26, 400], [819.45, 10], [819.46, 10], [400, -1], [400, 820.5], [-1, -1], [NaN, 3], [Infinity, 2]);
add('terrainLocalY', [1, pts], pts.map(([x, z]) => terrainLocalY(Float32Array.from(own), x, z)));
const f32 = (a) => (a ? Float32Array.from(a) : null);
const reader = nearbyLocalYReader(f32(own), { w: f32(nb.w), e: f32(nb.e), s: null, n: f32(nb.n) });
add('nearbyLocalY', [1, [2, 3, null, 5], pts], pts.map(([x, z]) => reader(x, z)));
add('nearbyLocalYBare', [1, pts], pts.map(([x, z]) => nearbyLocalYReader(f32(own))(x, z)));

// jobFor's neighbours: each built pixel's samples beside the pixel (w, e, s, n), null where none is built
const hostSrc = readFileSync(new URL('../../../src/scenes/deepWater/deepWatersHost.js', import.meta.url), 'utf8');
const nm = hostSrc.match(/neighbours: (\{ w: at\(px - 1, py\)[^\n]*?\}),\n/);
if (!nm) throw new Error('deepWatersHost.js: jobFor neighbours not found');
const neighbours = new Function('at', 'px', 'py', `return ${nm[1]};`);
const built = new Set(['10,10', '9,10', '11,10', '10,9', '-1,0', '0,1']);
for (const [px, py] of [[10, 10], [10, 11], [0, 0], [-1, 1], [12, 10]])
  add('neighbours', [[...built], px, py], neighbours((x, y) => (built.has(`${x},${y}`) ? `${x},${y}` : null), px, py));
console.log(`dfo-rulesu e_bakes: ${write('e_bakes.json')} cases`);
