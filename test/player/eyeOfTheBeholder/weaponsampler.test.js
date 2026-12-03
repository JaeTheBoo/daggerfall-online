// The held picture's sampler (src/player/eyeOfTheBeholder/layeredWeapon.js samplePicture): the colour it answers for a
// px is the plain rule's - the mean of its opaque samples where a third of them are - whatever map lays the picture on
// the screen; a px over air under a straight map costs four asks of the map, not hundreds; and it makes no new pair or
// colour for a sample.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { samplePicture } from '../../../src/player/eyeOfTheBeholder/layeredWeapon.js';

/** The rule as it is said, with nothing spared: every sample asked, a new pair each. */
function plain(img, x, y, n, at, spread = 0) {
  let k = 0, R = 0, G = 0, B = 0;
  const offs = spread > 0 ? [0, -spread, spread, -spread / 2, spread / 2] : [0];
  for (let sy = 0; sy < n; sy++) for (let sx = 0; sx < n; sx++) for (const o of offs) {
    const [px, py] = at(x + (sx + 0.5) / n + o, y + (sy + 0.5) / n), X = Math.round(px), Y = Math.round(py);
    if (X < 0 || Y < 0 || X >= img.width || Y >= img.height) continue;
    const q = (Y * img.width + X) * 4;
    if (img.colors[q + 3] <= 127) continue;
    k++; R += img.colors[q]; G += img.colors[q + 1]; B += img.colors[q + 2];
    break;
  }
  return k * 3 >= n * n ? [R / k, G / k, B / k] : null;
}

/** A seeded roll in [0, 1). */
function rolls(seed) {
  let a = seed >>> 0;
  return () => ((a = (Math.imul(a, 1664525) + 1013904223) >>> 0) / 4294967296);
}

/** A picture of a thin thing with holes in it, its alphas on both sides of the opaque line (127 is air, 128 is not). */
function picture(rand) {
  const W = 12 + Math.floor(rand() * 60), H = 5 + Math.floor(rand() * 30), colors = new Uint8Array(W * H * 4);
  const ALPHAS = [0, 100, 127, 128, 200, 255];
  const mid = Math.floor(rand() * H), thick = 1 + Math.floor(rand() * 3);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const on = Math.abs(y - mid) < thick ? rand() > 0.15 : rand() > 0.97;
    colors.set([Math.floor(rand() * 256), Math.floor(rand() * 256), Math.floor(rand() * 256), on ? ALPHAS[2 + Math.floor(rand() * 4)] : ALPHAS[Math.floor(rand() * 3)]], (y * W + x) * 4);
  }
  return { width: W, height: H, colors };
}

/** A map that keeps lines straight: the picture turned, stretched each way and moved, as a weapon's line lays it. */
function straightMap(rand, img) {
  const th = rand() * Math.PI * 2, ux = Math.cos(th), uy = Math.sin(th), along = 0.15 + rand() * 1.9, across = 0.15 + rand() * 1.9;
  const qx = 8 + rand() * 30, qy = 8 + rand() * 30, gx = rand() * img.width, gy = rand() * img.height, sg = rand() < 0.5 ? 1 : -1;
  const at = (x, y) => {
    const ex = x - qx, ey = y - qy, s = (ex * ux + ey * uy) / along, v = ((-ex * uy + ey * ux) / across) * sg;
    return [gx + ux * s - uy * v, gy + uy * s + ux * v];
  };
  return { at, n: Math.max(3, Math.min(12, Math.ceil(2 / Math.min(along, across)))) };
}

const same = (a, b) => (a === null || b === null ? a === b : a[0] === b[0] && a[1] === b[1] && a[2] === b[2]);

test('the sampler answers the plain rule\'s colour for every px, under any straight map, with and without a spread', () => {
  const rand = rolls(20261116);
  let asked = 0, hit = 0;
  for (let c = 0; c < 60; c++) {
    const img = picture(rand), { at, n } = straightMap(rand, img), spread = [0, 0.25, 0.3, 0.7][c % 4];
    const flat = Object.assign((x, y) => at(x, y), { flat: true });
    for (let y = 0; y < 48; y++) for (let x = 0; x < 48; x++) {
      const want = plain(img, x, y, n, at, spread);
      const got = samplePicture(img, x, y, n, flat, spread);
      assert.ok(same(got, want), `picture ${c} px ${x},${y} n ${n} spread ${spread}: ${got && [...got]} for ${want}`);
      // and the same with the map not said to be straight: no px is passed over
      assert.ok(same(samplePicture(img, x, y, n, at, spread), want), `picture ${c} px ${x},${y}: the long way`);
      asked++;
      if (want) hit++;
    }
  }
  assert.ok(hit > 2000 && asked - hit > 50_000, `${hit} px drawn and ${asked - hit} of air among ${asked}`);
});

test('a px over air under a straight map costs four asks of the map; one that reaches the picture is sampled whole', () => {
  const W = 40, H = 9, colors = new Uint8Array(W * H * 4);
  for (let x = 0; x < W; x++) colors.set([200, 10, 10, 255], (4 * W + x) * 4);   // a line along the middle row
  const img = { width: W, height: H, colors };
  let asks = 0;
  const map = (x, y) => { asks++; return [x - 10, y - 10]; };   // the picture's own px, moved ten right and ten down
  const straight = Object.assign((x, y) => map(x, y), { flat: true });
  // far from the picture: null, and only the box's four corners asked
  assert.equal(samplePicture(img, 2, 2, 12, straight, 0.25), null);
  assert.equal(asks, 4, 'the corners of the px\'s box');
  // the same px with the map not said to be straight: every sample is asked, and fails
  asks = 0;
  assert.equal(samplePicture(img, 2, 2, 12, map, 0.25), null);
  assert.equal(asks, 12 * 12 * 5, 'every sample at every offset');
  // on the line: sampled whole, the four corners first
  asks = 0;
  assert.deepEqual([...samplePicture(img, 20, 14, 6, straight, 0)], [200, 10, 10]);
  assert.equal(asks, 4 + 6 * 6);
  // a px whose samples only reach the line at its edge is not passed over: the box is the samples' whole reach
  asks = 0;
  const edge = Object.assign((x, y) => { asks++; return [x - 10, (y - 10) * 0.2 + 3.4]; }, { flat: true });   // squeezed: rows 3.4 to 3.6
  const got = samplePicture(img, 20, 10, 4, edge, 0), want = plain(img, 20, 10, 4, (x, y) => [x - 10, (y - 10) * 0.2 + 3.4], 0);
  assert.ok(same(got, want) && want !== null, 'the rounding takes the samples onto the line');
});

test('a map with a fold in it is never passed over, and answers the plain rule', () => {
  const rand = rolls(7);
  for (let c = 0; c < 12; c++) {
    const img = picture(rand), gx = rand() * img.width, gy = rand() * img.height, cm = 0.3 + rand();
    const at = (x, y) => { const s = (20 - y) / cm; return [gx + Math.abs(s) * 0.9 + (x - 20) * 0.1, gy + (x - 20) / cm]; };   // a bow's limb, both ways
    for (let y = 0; y < 40; y++) for (let x = 0; x < 40; x++) assert.ok(same(samplePicture(img, x, y, 5, at, 0.4), plain(img, x, y, 5, at, 0.4)));
  }
});

test('a sample makes no new pair and a px no new colour: the answer is read at once', () => {
  const W = 8, H = 8, colors = new Uint8Array(W * H * 4).fill(255);
  const img = { width: W, height: H, colors }, pair = [0, 0];
  const at = Object.assign((x, y) => { pair[0] = x; pair[1] = y; return pair; }, { flat: true });   // a map that hands back its own pair, as the weapon's do
  const a = samplePicture(img, 2, 2, 3, at, 0.25), first = [...a];
  colors.set([10, 20, 30, 255], (5 * W + 5) * 4);
  for (let y = 4; y < 7; y++) for (let x = 4; x < 7; x++) colors.set([10, 20, 30, 255], (y * W + x) * 4);
  const b = samplePicture(img, 5, 5, 3, at, 0);
  assert.deepEqual(first, [255, 255, 255]);
  assert.deepEqual([...b], [10, 20, 30]);
  assert.equal(a, b, 'one colour, handed back in place');
});
