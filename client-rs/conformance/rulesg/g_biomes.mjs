// tamrielBiomes.js (BIOMES, ASH_COUNTRY, wanderPoint, heartsAnchor, standSeeds, biomeAtPicture, biomeStamp, the cache,
// tamrielBiomeAt) against the Rust (crates/dfo-rulesg biomes).
//
// Two lands, as the JS's module state has them: first the AUTHORED land (no trace, the default fit: what the servers
// and Node read); then a TRACE made from the authored rings (each picture pixel's centre's province), the shipped relief
// laid on it (tamrielRelief.js loadRelief) and a fit of its own. Both are DFO's own data, no ARENA2. The Rust reads the
// made trace through dfo-terrain's LandLaw and Relief; the Waterfront canal (tamrielLand.js waterfrontCanal) is not
// ported there, so its box goes in the fixture.
//
// Pixels: a grid over the whole frame and past it, every city's and seed's pixel, the Bay's edges, NaN, the
// infinities, fractions and far-off numbers. A zone is written as its index in BIOMES (-1 for none).
const src = '../../../src/';
const B = await import(`${src}world/tamriel/tamrielBiomes.js`);
const { setTamrielTrace, waterfrontCanal, PROVINCE_OF_ID } = await import(`${src}world/tamriel/tamrielLand.js`);
const { setTamrielFit, tamrielFit, pictureToBay } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { provinceAt, CITIES } = await import(`${src}world/tamriel/tamrielGeography.js`);
const { loadRelief } = await import(`${src}world/tamriel/tamrielRelief.js`);
const { rulesgCases } = await import('./cases.mjs');

const { add, write } = rulesgCases();
const idx = (b) => (b ? B.BIOMES.indexOf(b) : -1);

// ── the table ──
add('biomes', [], B.BIOMES);
add('ashCountry', [], B.ASH_COUNTRY);
add('consts', [], { PEAKS_LIFT: B.PEAKS_LIFT, BIOME_WANDER: B.BIOME_WANDER, SEED_SNAP: B.SEED_SNAP, CITY_GROUND: B.CITY_GROUND, PEAKS_SEEK: B.PEAKS_SEEK, BIOME_CACHE_MAX: B.BIOME_CACHE_MAX, BIOMES_VERSION: B.BIOMES_VERSION, RED_MOUNTAIN: B.RED_MOUNTAIN });
const odd = [NaN, Infinity, -Infinity, -0, 0.5, -3.25, 1e9, -1e9, 1e15];
// A grid is [x0, x1, dx, y0, y1, dy], walked rows of y, each x0..x1 by repeated adds (the Rust walks it the same way).
const walk = ([x0, x1, dx, y0, y1, dy]) => {
  const out = [];
  for (let y = y0; y <= y1; y += dy) for (let x = x0; x <= x1; x += dx) out.push([x, y]);
  return out;
};
const WANDER_GRID = [-20, 340, 9.1, -20, 220, 7.3];
const wanderOdd = [];
for (const a of odd) for (const b of [0, 17.5, a]) wanderOdd.push([a, b], [b, a]);
const wander = [...walk(WANDER_GRID), ...wanderOdd];
add('wanderPoint', [WANDER_GRID, wanderOdd], wander.map(([x, y]) => B.wanderPoint(x, y)));

// ── the pixels ──
const PIXEL_GRID = [-1000, 5300, 41, -1100, 2900, 37];
const PIXEL_ODD = [[0, 0], [999, 499], [1000, 499], [999, 500], [-1, 0], [0, -1], [1000, 500], [-1, -1], [1234.5, 300.25], [-0, -5]];
for (const a of odd) for (const b of [700, -700, a]) PIXEL_ODD.push([a, b], [b, a]);
const PIXELS = [...walk(PIXEL_GRID), ...PIXEL_ODD];
const seedPixels = () => {
  const out = [];
  for (const c of CITIES) out.push(pictureToBay(c.at[0], c.at[1]).map(Math.floor));
  for (const b of B.BIOMES) for (const s of b.seeds) out.push(pictureToBay(s[0], s[1]).map(Math.floor));
  return out;
};
const PROVINCES = Object.values(PROVINCE_OF_ID).filter(Boolean);
const PICTURE_GRID = [-4, 324, 5.3, -4, 204, 4.7];
const PICTURE = walk(PICTURE_GRID);

function land(name) {
  const stood = {};
  for (const [p, list] of B.standSeeds()) stood[p] = list.map(([b, x, y, city]) => [idx(b), x, y, city]);
  add(`${name}:standSeeds`, [], stood);
  const hearts = [];
  for (const b of B.BIOMES) if (b.hearts) for (const p of PROVINCES) hearts.push([p, b.hearts.range, B.heartsAnchor(p, b.hearts.range)]);
  add(`${name}:heartsAnchor`, [], hearts);
  const own = seedPixels();
  add(`${name}:tamrielBiomeAt`, [PIXEL_GRID, PIXEL_ODD], PIXELS.map(([x, y]) => idx(B.tamrielBiomeAt(x, y))));
  add(`${name}:seedPixels`, [own], own.map(([x, y]) => idx(B.tamrielBiomeAt(x, y))));
  add(`${name}:cacheSize`, [], B.biomeCacheSize());
  for (const p of [...PROVINCES, 'Nowhere']) add(`${name}:biomeAtPicture`, [p, PICTURE_GRID], PICTURE.map(([x, y]) => idx(B.biomeAtPicture(p, x, y))));
}

// ── the authored land ──
land('authored');
const s0 = B.biomeStamp();
setTamrielFit({ ...tamrielFit() });   // the same numbers again: no move
const s1 = B.biomeStamp();
const sizeKept = B.biomeCacheSize();
B.dropBiomeCache();
add('authored:stamp', [], [s0, s1, sizeKept, B.biomeCacheSize()]);

// ── the made trace ──
const W = 320, H = 200, ID = Object.fromEntries(Object.entries(PROVINCE_OF_ID).map(([k, v]) => [v, Number(k)]));
const trace = { w: W, h: H, land: new Uint8Array(W * H), province: new Uint8Array(W * H) };
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
  const p = provinceAt(x + 0.5, y + 0.5)?.key;
  if (p) { trace.land[y * W + x] = 1; trace.province[y * W + x] = ID[p]; }
}
const relief = await loadRelief(trace);
if (!relief) throw new Error('g_biomes: the relief did not lay on the made trace');
setTamrielTrace({ ...trace, relief });
setTamrielFit({ ox: 46 * 18.9, oy: 52 * 18.9, ppu: 18.9 });
add('trace:fit', [], tamrielFit());
add('trace:stamp', [], B.biomeStamp() - s1);
add('trace:canal', [], waterfrontCanal());
land('trace');

console.log(`rulesg g_biomes: ${write('g_biomes.json')} cases`);
