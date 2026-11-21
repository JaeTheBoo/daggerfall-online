// scenes/ambientLifeHost.js's worlds (crates/dfo-rulesv ambient_world): streamedWorld and benchWorld (ground, wet,
// roof, boxes) and colliderRoof, over stub hosts: a height table, the sea's surface, a tile table, a collider whose ray
// down answers a drawn distance, and built pixels with buildings at their scene origins.
const src = '../../../src/';
const A = await import(`${src}scenes/ambientLifeHost.js`);
const { rulesvCases, mulberry32 } = await import('./cases.mjs');
const c = rulesvCases();
const rnd = mulberry32(0xa3b1);
const pick = (a) => a[Math.floor(rnd() * a.length)];

const HEIGHTS = [NaN, Infinity, -5, -0.5, 0, 0.5, 3, 40];
const TILES = [null, undefined, 0, 1, 2, 3, 4, 5, 8, 0x40, 0x41, 0x80, 0x83, 0xff, 255, 64, 100];
for (let n = 0; n < 160; n++) {
  const h = pick(HEIGHTS), sea = pick([-1, 0, 2]), tile = pick(TILES), dist = pick([Infinity, NaN, 0, 1.5, 30, 200]);
  const collider = { raycastHit: (from, dir, reach, _f, hit) => { hit.dist = dist <= reach ? dist : Infinity; return hit; } };
  const built = new Map(
    Array.from({ length: Math.floor(rnd() * 3) }, (_, i) => [
      i,
      { px: i, py: -i, buildings: Array.from({ length: Math.floor(rnd() * 3) }, () => ({ aabb: { min: [rnd() * 9, 0, rnd() * 9], max: [10 + rnd() * 9, 6, 10 + rnd() * 9] } })) },
    ]),
  );
  const state = { pixelTranslation: (px, py, out) => { out[0] = px * 100; out[1] = 2; out[2] = py * 100; return out; } };
  const w = A.streamedWorld(() => h, () => sea, () => (tile === undefined ? null : { tile }), collider, built, state);
  const top = pick([10, 300]);
  const args = [h, sea, tile ?? null, dist, top, [...built.values()]];
  c.add('streamed', args, { ground: w.ground(1, 2), wet: w.wet(1, 2), roof: w.roof(1, 2, top), boxes: w.boxes() });
  const b = A.benchWorld(() => h, () => tile, collider, []);
  c.add('bench', [h, tile ?? null, dist, top], { ground: b.ground(0, 0), wet: b.wet(0, 0), roof: b.roof(0, 0, top) });
}
console.log(`e_ambient_world.json: ${c.write('e_ambient_world.json')} cases`);
