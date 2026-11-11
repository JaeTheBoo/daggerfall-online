// The snow cover host keeps the four lattice points about the cell its last ask stood in (a meadow asks thousands of
// blades of one cell). These hold that a kept cell answers what a fresh lookup answers: across cells, when a point's
// line is written or replaced, when a point comes or goes, and for each of the three lines.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createSnowCoverHost, flatDraw, SNOW_COVER } from '../../src/scenes/snowCoverHost.js';
import { coverAtHeight, latticeKey } from '../../src/systems/weather/snowpack.js';
import { snowCoverAt } from '../../src/render/snowCoverGlsl.js';
import { ecoOrigin } from '../../src/world/ecotone.js';
import { SEA_LEVEL_M } from '../../src/systems/weather/airTemperature.js';

const PIX = 819.2, MAP_H = 500, S = SNOW_COVER.spacing;
function rig() {
  const state = { compensation: [0, 0, 0], mapOrigin: { x: 200, y: 100 }, current: { x: 200, y: 100 }, pixelTranslation: (px, py, out = [0, 0, 0]) => { out[0] = (px - 200) * PIX; out[1] = 0; out[2] = -(py - 100) * PIX; return out; } };
  const host = createSnowCoverHost({ renderer: { tileArrays: new Map() }, climateAt: () => 0, mapHeight: MAP_H, stateOf: () => state, builtOf: () => new Map(), owns: () => true, markReskin: () => {}, markRebuild: () => {}, now: () => NaN });
  host.tick({ px: 200, py: 100 });
  return host;
}
/** The bilinear the host's lineAt is, off a fresh lookup of each point (bare ground where none stands). */
function fresh(host, x, z, which, bare) {
  const lines = host._lines, fi = x / PIX / S, fj = (MAP_H - z / PIX) / S, i0 = Math.floor(fi), j0 = Math.floor(fj), u = fi - i0, v = fj - j0;
  const of = (i, j) => lines.get(latticeKey(i, j))?.[which] ?? bare;
  const a = of(i0, j0), b = of(i0 + 1, j0), c = of(i0, j0 + 1), d = of(i0 + 1, j0 + 1);
  return [0, 1, 2].map((k) => (a[k] * (1 - u) + b[k] * u) * (1 - v) + (c[k] * (1 - u) + d[k] * u) * v);
}

test('the lattice step the fresh lookup uses is the host\'s', () => {
  const host = rig();
  // one point set alone: the line a cell away is its bilinear with bare ground, the host's own answer
  host._lines.set(latticeKey(100, 50), { target: new Float32Array(3), shown: Float32Array.from([10, 20, 30]), build: new Float32Array(3) });
  const bare = host.lineAt(0, 0, [0, 0, 0]);   // far from every point: bare ground
  const x = (100 * S + 0.25 * S) * PIX, z = (MAP_H - (50 * S + 0.25 * S)) * PIX;
  assert.deepEqual(host.lineAt(x, z, [0, 0, 0]), fresh(host, x, z, 'shown', bare));
  assert.notDeepEqual(host.lineAt(x, z, [0, 0, 0]), bare, 'the point is read');
});

test('a kept cell answers as a fresh lookup: over many asks of one cell and of its neighbours, each line, a line written in place, replaced, a point come and gone', () => {
  const host = rig();
  const bare = [...host.lineAt(0, 0, [0, 0, 0])];
  const put = (i, j, v) => host._lines.set(latticeKey(i, j), { target: Float32Array.from(v.map((n) => n + 1)), shown: Float32Array.from(v), build: Float32Array.from(v.map((n) => n + 2)) });
  for (let j = 48; j <= 52; j++) for (let i = 98; i <= 102; i++) put(i, j, [i * 3 + j, i * 5 + j * 2, i * 7 + j * 3]);
  const at = (fi, fj) => [fi * S * PIX, (MAP_H - fj * S) * PIX];
  const same = (fi, fj, which, why) => { const [x, z] = at(fi, fj); assert.deepEqual(host.lineAt(x, z, [0, 0, 0], which), fresh(host, x, z, which, bare), why); };
  let n = 0;
  for (const which of ['shown', 'target', 'build']) for (let k = 0; k < 600; k++) { same(99 + ((k * 0.137) % 3), 49 + ((k * 0.291) % 3), which, `${which} ${k}`); n++; }
  assert.equal(n, 1800);
  // written in place (the frame eases a shown line): the same array, new numbers
  host._lines.get(latticeKey(100, 50)).shown[1] = 9999;
  same(100.3, 50.6, 'shown', 'a line written in place');
  // a point's line replaced by another array, with no ask of the lines between
  const held = host._lines;
  same(100.3, 50.6, 'shown', 'the cell kept');
  held.get(latticeKey(101, 50)).shown = Float32Array.from([1, 2, 3]);
  same(100.3, 50.6, 'shown', 'a line replaced');
  // a point gone and a point come: asked through the host's lines, as every writer but the host does
  host._lines.delete(latticeKey(100, 51));
  same(100.3, 50.6, 'shown', 'a point gone reads bare');
  put(100, 51, [7, 8, 9]);
  same(100.3, 50.6, 'shown', 'a point come is read');
});

test('a blade is buried as the drawn cover says at its own place, the same blade the same way, pixel after pixel', () => {
  const host = rig();
  const bare = [...host.lineAt(0, 0, [0, 0, 0])];
  for (let j = 40; j <= 60; j++) for (let i = 90; i <= 110; i++) host._lines.set(latticeKey(i, j), { target: new Float32Array(3), shown: Float32Array.from([i - 100, 100 + j, 200 + i]), build: new Float32Array(3) });
  let buried = 0, asked = 0;
  for (const p of [{ px: 200, py: 100 }, { px: 201, py: 100 }, { px: 200, py: 101 }, { px: 200, py: 100 }]) {
    for (let k = 0; k < 300; k++) {
      const lx = (k * 53.3) % PIX, lz = (k * 31.7) % PIX, altitude = 60 + (k % 7) * 20;
      const x = p.px * PIX + lx, z = (MAP_H - 1 - p.py) * PIX + lz;
      const c = snowCoverAt(coverAtHeight(fresh(host, x, z, 'shown', bare), altitude), lx, lz, ...ecoOrigin(p.px, p.py));
      const want = c > 0 && c >= flatDraw(p.px, p.py, lx, lz);
      assert.equal(host.buries(p, lx, lz, SEA_LEVEL_M + altitude), want, `pixel ${p.px},${p.py} blade ${k}`);
      asked++;
      if (want) buried++;
    }
  }
  assert.ok(buried > 100 && buried < asked - 100, `a thinning meadow: ${buried} of ${asked}`);
});
