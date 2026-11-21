// tamrielLands.js (LANDS, forestQuantile, landKeyAt, landsNine, landGroundSet) and jungleNature.js's rule half
// (JUNGLE, canopySite, jungleStandNoise, canopySpecies, jungleWhole, gladeField, the tile pass) against the Rust
// (crates/dfo-rulesg lands, jungle_nature).
//
// The zone under a pixel is tamrielBiomes.js tamrielBiomeAt, which no crate ports: each lands case records the zone
// key of every pixel it reads, and the Rust feeds them back. Pixels sit on the Bay, at its edges and past it.
//
// The tile pass is jungleLayout's own: a load hook taps the real jungleLayout's tile arrays (share, mine, ground,
// slope, light, glade, open, foot), and its graht-oaks are the real grahtSites' over them. Heightmaps and tilemaps are
// made from a seeded die (cases.mjs mulberry32), so only the seed goes in the fixture; the arrays' answers are FNV-1a
// hashes of their bytes.
const src = '../../../src/';
const L = await import(`${src}world/tamriel/tamrielLands.js`);
const { tamrielBiomeAt } = await import(`${src}world/tamriel/tamrielBiomes.js`);
const { tamrielFrameInBay } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { register } = await import('node:module');
const TAP = `const placeAt =`;
const hook = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('/world/terrain/jungleNature.js')) return r;
  const text = String(r.source);
  if (!text.includes(${JSON.stringify(TAP)})) throw new Error('jungleNature.js tap: no placeAt');
  const line = 'globalThis.__jungleTiles = { whole, share, mine, ground: groundOf, g2: g2Of, light: lightOf, glade: gladeOf, open: openOf, foot: footOf };';
  return { ...r, source: text.replace(${JSON.stringify(TAP)}, line + ${JSON.stringify(TAP)}) };
}`;
register('data:text/javascript,' + encodeURIComponent(hook));
const J = await import(`${src}world/terrain/jungleNature.js`);
const { ecoOrigin } = await import(`${src}world/ecotone.js`);
const { rulesgCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesgCases();

// ── the table ──
add('lands', [], L.LANDS);
add('deadTrees', [], L.DEAD_TREES);
for (const p of [-0.5, 0, 0.004, 0.01, 0.015, 0.2, 0.333, 0.5, 0.875, 0.99, 0.995, 1, 1.5]) add('forestQuantile', [p], L.forestQuantile(p));

// ── the lookups ──
const frame = tamrielFrameInBay();
const zones = (px, py) => {
  const z = {};
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) z[`${px + dx},${py + dy}`] = tamrielBiomeAt(px + dx, py + dy)?.key ?? null;
  return z;
};
const PIXELS = [
  [100, 100], [500, 250], [999, 499], [0, 0], [999, 200], [1000, 200], [500, 499], [500, 500], // the Bay and its edges
  [1200, -200], [1500, 300], [900, 900], [1400, 100], [1100, 800], [2000, 600], [2600, 1200], [3000, 1800],
  [1800, -500], [-300, 200], [-862, -975], [5137, 2774], [5138, 2775], [-863, 100], [4000, -900], [2500, 2200],
];
const rng = mulberry32(7);
for (let i = 0; i < 40; i++) PIXELS.push([Math.floor(-900 + rng() * 6100), Math.floor(-1000 + rng() * 3800)]);
for (const [x, y] of PIXELS) {
  const z = zones(x, y);
  add('landKeyAt', [x, y, z], L.landKeyAt(x, y));
  add('landsNine', [x, y, z, frame], L.landsNine(x, y).map((c) => (c ? c.key : null)));
  for (const archive of [2, 3, 102, 103, 302, 402, 403, 4, 500])
    for (const snow of [false, true]) add('landGroundSet', [x, y, z, archive, snow], L.landGroundSet(x, y, archive, () => snow));
}

// ── the jungle's numbers ──
add('jungle', [], { JUNGLE: J.JUNGLE, palms: J.JUNGLE_PALMS, cover: J.JUNGLE_COVER, lattice: J.GLADE_LATTICE });
for (const [wx, wz] of [[0, 0], [2, 0], [1, 1], [3, 0], [-2, 0], [-3, 1], [128, -256], [254, 2], [-1024, -512]])
  add('canopySite', [wx, wz], J.canopySite(wx, wz));
const r2 = mulberry32(11);
for (let i = 0; i < 60; i++) {
  const px = Math.floor(-900 + r2() * 6100), py = Math.floor(-1000 + r2() * 3800);
  const tx = r2() * 128, tz = r2() * 128;
  const o = ecoOrigin(px, py);
  add('jungleStandNoise', [px, py, tx, tz], J.jungleStandNoise(o, tx, tz));
  const above = -20 + r2() * 180, light = r2(), draw = r2();
  add('canopySpecies', [px, py, tx, tz, above, light, draw], J.canopySpecies(o, tx, tz, above, light, draw));
}
const NINES = [
  Array(9).fill(2), Array(9).fill(-3), Array(9).fill(0.4), [1, 0.7, 0.2, 0.9, 0.6, 0.1, 0.5, 0.3, -0.2],
  [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.82], [-0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.31],
];
for (const n of NINES) add('jungleWhole', [n], J.jungleWhole(n));
for (const [px, py] of [[200, 150], [1500, 300], [-300, 200], [4000, 2000]]) {
  const g = J.gladeField(px, py);
  const r = mulberry32(px * 7 + py);
  const pts = [[0, 0], [127, 127], [128, 128], [64.5, 3.25]];
  for (let i = 0; i < 12; i++) pts.push([r() * 128, r() * 128]);
  add('gladeField', [px, py, pts], pts.map(([x, y]) => g(x, y)));
}

// ── the tile pass ──
// The real jungleLayout, tapped: a load hook adds one line before its `placeAt` that hands its tile arrays out. The
// file on disk is untouched; a renamed array fails the tap here, never silently.
const T = 128, H = 129;
const fnv = (arr) => {
  const b = new Uint8Array(arr.buffer, arr.byteOffset, arr.byteLength);
  let h = 0x811c9dc5;
  for (const c of b) h = Math.imul(h ^ c, 0x01000193) >>> 0;
  return h;
};
/** The case's heightmap and tilemap from its seed: a tilted plane plus `rough` noise, mostly DFU's dirt, grass and stone, with water and edges. */
const ground = (seed, rough, tilt) => {
  const r = mulberry32(seed);
  const hm = new Float32Array(H * H);
  for (let i = 0; i < H; i++) for (let j = 0; j < H; j++) hm[i * H + j] = 0.03 + tilt * i + rough * r();
  const tm = new Uint8Array(T * T);
  for (let i = 0; i < T * T; i++) {
    const u = r(), rec = u < 0.02 ? 0 : u < 0.08 ? 10 + Math.floor(r() * 3) : u < 0.1 ? 4 : 1 + Math.floor(r() * 3);
    tm[i] = rec | (Math.floor(r() * 4) << 6);
  }
  const paths = new Uint8Array(T * T);
  for (let i = 0; i < T * T; i++) paths[i] = r() < 0.05 ? 1 : 0;
  return { hm, tm, paths };
};
const TILE_CASES = [
  // px, py, nine, seed, rough, tilt, canopy, paths, beach
  [1500, 300, Array(9).fill(2), 1, 0.0002, 0.00001, true, false, false],
  [200, 150, [1, 0.7, 0.2, 0.9, 0.6, 0.1, 0.5, 0.3, -0.2], 2, 0.0003, 0.00002, false, true, false],
  [-300, 200, [0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 1.4], 3, 0.0004, 0, true, false, true],
  [4000, 2000, Array(9).fill(0.4), 4, 0.00005, 0.0001, false, false, false],
  [900, 900, Array(9).fill(-3), 5, 0.0002, 0, false, false, false],
  [2600, 1200, [-0.2, -0.1, 0, 0.1, 0.05, -0.05, 0.2, 0, -0.3], 6, 0.0001, 0.00003, true, true, false],
  [999, 499, Array(9).fill(1.2), 8, 0.02, 0, true, false, false],
];
for (const [px, py, nine, seed, rough, tilt, canopy, withPaths, withBeach] of TILE_CASES) {
  const { hm, tm, paths } = ground(seed, rough, tilt);
  const beach = withBeach ? hm.map((v, i) => (i % 3 ? v : 0.01)) : null;
  globalThis.__jungleTiles = null;
  const out = J.jungleLayout([], hm, tm, {
    mapPixelX: px,
    mapPixelY: py,
    locationRect: null,
    beach,
    jungle: { nine, pois: [], paths: withPaths ? paths : null, net: null, canopy: canopy ? nine : null },
  });
  const t = globalThis.__jungleTiles;
  const ans = t
    ? Object.fromEntries(Object.entries(t).map(([k, v]) => [k, typeof v === 'boolean' ? v : fnv(v)]))
    : null;
  add('jungleTiles', [px, py, nine, seed, rough, tilt, canopy, withPaths, withBeach], { tiles: ans, graht: fnv(out.graht), trees: out.graht.length });
}
console.log(`rulesg f_lands_jungle: ${write('f_lands_jungle.json')} cases`);
