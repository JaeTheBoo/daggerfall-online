// jungleNature.js jungleLayout past its tile pass (the graht-oaks, the roadside pairs, the canopy, the understorey, the
// floor) against the Rust (crates/dfo-rulesr jungle_layout over dfo-rulesg's tile pass). A pixel's samples are cases.mjs
// samplesOf, its tiles' records a seeded draw by 16-tile blocks (a few odd tiles), its tracks a seeded draw, its own flats a seeded list. A load hook gives a few tiles
// a place's fields (`openOf`, which only a place's pull sets, and which the Rust's tile pass takes as a closure the
// fixture leaves at none): the same tiles in the Rust. The flats are hashed; the pairs and the oaks' count in full.
const src = '../../../src/';
const { register } = await import('node:module');
const TAP = `const placeAt =`;
const hook = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('/world/terrain/jungleNature.js')) return r;
  const text = String(r.source);
  if (!text.includes(${JSON.stringify(TAP)})) throw new Error('jungleNature.js tap: no placeAt');
  return { ...r, source: text.replace(${JSON.stringify(TAP)}, 'globalThis.__fields?.(openOf, groundOf);' + ${JSON.stringify(TAP)}) };
}`;
register('data:text/javascript,' + encodeURIComponent(hook));
const J = await import(`${src}world/terrain/jungleNature.js`);
const { rulesrCases, mulberry32, samplesOf, fnvF64, fnvF32 } = await import('./cases.mjs');

const { add, write } = rulesrCases();
globalThis.__fields = (openOf, groundOf) => {
  for (let ti = 0; ti < openOf.length; ti++) if (groundOf[ti] && ti % 9 === 0) openOf[ti] = ti % 4 === 0 ? 1 : 0.5;
};

const NINES = [
  Array(9).fill(2), [1, 0.7, 0.2, 0.9, 0.6, 0.1, 0.5, 0.3, -0.2], [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.82],
  [-0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.3, -0.31], Array(9).fill(-3),
];
const RECORDS = [1, 2, 3, 1, 2, 2, 10, 0, 4, 51, 2, 1];
const PIXELS = [[300, 200], [5, 490], [999, 0], [1500, 300], [-300, 200], [4000, 2000], [640, 120], [77, 77]];
const flatList = (fs) => fs.flatMap((f) => [f.record, f.archive, f.x, f.y, f.z, f.wood ? 1 : 0, f.jungle ?? -1, f.js ?? -1]);
let k = 0;
for (const [px, py] of PIXELS) {
  for (const ni of [0, 1, 2, 3, 4]) {
    for (const canopy of [false, true]) {
      k++;
      if (ni >= 3 && canopy) continue;
      const seed = 300 + k, rng = mulberry32(seed);
      const lo = 0.03 + rng() * 0.02, amp = [0.005, 0.04, 0.15][k % 3];
      const hm = samplesOf(seed, px, py, lo, amp);
      const blocks = Array.from({ length: 64 }, () => RECORDS[Math.floor(rng() * RECORDS.length)]);
      const tm = new Uint8Array(128 * 128).map((_, i) => (rng() < 0.03 ? 0 : blocks[((i >> 11) << 3) | ((i & 127) >> 4)]));
      const paths = new Uint8Array(128 * 128).map(() => (rng() < 0.02 ? 1 : 0));
      const own = [];
      for (let i = 0; i < 120; i++) own.push({ record: 7 + (i % 3), archive: 504, x: rng() * 819, y: rng() * 30, z: rng() * 819 });
      const bits = (px >= 0 && py >= 0 && px < 1000 && py < 500) ? [Math.floor(rng() * 256) | 0x22, rng() < 0.5 ? Math.floor(rng() * 256) : 0] : null;
      let net = null;
      if (bits && k % 4) {
        net = { roads: new Uint8Array(500000), tracks: new Uint8Array(500000), rivers: new Uint8Array(500000), streams: new Uint8Array(500000) };
        net.roads[px + py * 1000] = bits[0];
        net.tracks[px + py * 1000] = bits[1];
      }
      const nine = NINES[ni];
      const out = J.jungleLayout(own, hm, tm, {
        jungle: { nine, canopy: canopy ? nine.map((v) => v + 0.1) : null, pois: [], paths: k % 2 ? paths : null, net },
        mapPixelX: px, mapPixelY: py, locationRect: null, beach: k % 5 === 0 ? hm.map((v, i) => (i % 3 ? v : 0.01)) : null,
      });
      add('jungleLayout', [px, py, seed, ni, canopy, k % 2 === 1, net ? bits : null, k % 5 === 0], {
        n: out.flats.length, flats: fnvF64(flatList(out.flats)), pairs: out.pairs, graht: fnvF32(out.graht), oaks: out.graht.length,
        kinds: [out.flats.filter((f) => f.jungle != null).length, out.flats.filter((f) => f.archive === 500 && f.jungle == null).length],
      });
    }
  }
}
console.log(`d_jungle: ${write('d_jungle.json')} cases`);
