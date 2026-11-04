// WG2 THE SEAM ("The seam"): a published region's ground through the world's own
// readers - tamrielGround.js's byte and climate, landforms.js's shaper (gen2Units), terrainGen.js's water paint - and
// nothing at all with none installed. A bake made on another fit is refused, the region's edge eases into the world's
// ground, and a pixel outside it is the world's own. A pixel past the Bay (Black Marsh) beside the Bay's untouched.
// Pins mutation-checked (tools/mutants/wg2.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { gen2Install, gen2Byte, gen2Climate, gen2Units, gen2Stamp, gen2Regions, paintGen2Waters, gen2Shipped, gen2Beneath, BYTE_METRES, byteNearest } from '../../../src/world/gen2/gen2Ground.js';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { kernelUnits, REGION_BLEND_PX, regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { worldManifest } from '../../../src/world/gen2/manifest.js';
import { tamrielHeightByte, tamrielClimateAt, dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE, SCALED_OCEAN_ELEVATION } from '../../../src/world/terrain/terrainSampler.js';
import { byteMetres } from '../../../src/world/gen2/geology.js';
import { byteLawRows, BYTE_LAW_FILE, BYTE_LAW_OPEN, BYTE_LAW_CLOSE } from '../../../tools/wg2Bake.mjs';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { syntheticWoodsBytes } from '../../landformWorld.mjs';
import { groundWoods } from '../../../src/world/tamriel/tamrielGround.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { CLIMATES } from '../../../src/formats/mapsTables.js';

const bytes = readBake(`${BAKE_DIR}/blackmarsh-test.wg2.gz`), decoded = decodeBake(bytes), R = decoded.header.rect, fit = worldManifest().fit;
const lawAt = (x, y) => { gen2Install([], fit); dropGroundCache(); return [tamrielHeightByte(x, y), tamrielClimateAt(x, y)]; };

test('WG2 SEAM: with no region installed every hook answers nothing and the ground is the world\'s own, on the Bay and past it (mutants: a hook that answers outside a region)', () => {
  setTamrielFit(fit);
  gen2Install([], fit);
  assert.equal(gen2Regions().length, 0); assert.equal(gen2Stamp(), ''); assert.deepEqual(gen2Shipped(), []);
  for (const [x, y] of [[R.x + 40, R.y + 40], [500, 250]]) {
    assert.equal(gen2Byte(x, y, 9), undefined); assert.equal(gen2Climate(x, y), undefined); assert.equal(gen2Units(x + 0.5, y + 0.5, 99), undefined);
  }
});

test('WG2 SEAM: a region installed on its own fit stands its bytes, climate and ground inside, eases across its edge band and leaves the world outside; on another fit it is refused (mutants: the fit check, the blend, the climate\'s half, the units, the climate under the regions)', () => {
  setTamrielFit(fit);
  const inner = [R.x + 40, R.y + 40], edge = [R.x, R.y + 40], out = [R.x - 3, R.y + 40];
  const [lawIn] = lawAt(...inner), [lawEdge] = lawAt(...edge), [lawOut, climOut] = lawAt(...out);
  // a pixel whose climate the bake changes (the zone's and the bake's differ there)
  let other = null;
  for (let y = R.y + 10; y < R.y + R.h - 10 && !other; y += 3) for (let x = R.x + 10; x < R.x + R.w - 10 && !other; x += 3) if (lawAt(x, y)[1] !== decoded.climates[(y - R.y) * R.w + x - R.x]) other = [x, y];
  assert.ok(other, 'the bake moves some pixel\'s climate');
  const [, climOther] = lawAt(...other);
  assert.equal(gen2Install([bytes], { ...fit, ox: fit.ox + 1 }).length, 0, 'another fit: refused');
  assert.equal(gen2Install([bytes], fit).length, 1);
  dropGroundCache();
  const own = decoded.bytes[(inner[1] - R.y) * R.w + inner[0] - R.x];
  assert.equal(tamrielHeightByte(...inner), own, 'inside: the bake\'s byte');
  assert.notEqual(own, lawIn, 'and not the law\'s');
  assert.equal(tamrielClimateAt(...inner), decoded.climates[(inner[1] - R.y) * R.w + inner[0] - R.x]);
  assert.equal(tamrielClimateAt(...other), decoded.climates[(other[1] - R.y) * R.w + other[0] - R.x], 'the bake\'s climate, not the zone\'s');
  assert.equal(gen2Beneath(() => tamrielClimateAt(...other)), climOther, 'under the region: the zone\'s');
  assert.equal(gen2Beneath(() => tamrielHeightByte(...inner)), lawIn, 'under the region: the law\'s byte');
  assert.equal(tamrielHeightByte(...inner), own, 'and the bake\'s again after');
  // eased by the share at the byte's node (the pixel's south-east corner, one pixel in from the edge) in the far views' metres
  const ease = (t) => t * t * (3 - 2 * t), ownEdge = decoded.bytes[(edge[1] - R.y) * R.w], w = ease(1 / REGION_BLEND_PX);
  assert.equal(tamrielHeightByte(...edge), byteNearest(BYTE_METRES[lawEdge] + (BYTE_METRES[ownEdge] - BYTE_METRES[lawEdge]) * w), 'the edge pixel eased from the world\'s');
  assert.equal(tamrielHeightByte(...out), lawOut, 'outside: the world\'s own');
  assert.equal(tamrielClimateAt(...out), climOut);
  const r = gen2Regions()[0], p = [R.x + 30.3, R.y + 50.7];
  assert.equal(gen2Units(...p, 0), kernelUnits(r.heightAt(...p)));
  assert.equal(gen2Units(R.x - 0.1, R.y + 10, 77), undefined);
  assert.match(gen2Stamp(), /^blackmarsh-test:[0-9a-f]{8}$/);
  gen2Install([], fit); dropGroundCache();
});

test('WG2 SEAM: the byte table the seam reads is the far views\' height of every byte, as the bake tool writes it, and a height reads back the lowest nearest byte (mutants: the nearest\'s lower neighbour unread)', () => {
  for (let b = 0; b < 256; b++) assert.equal(BYTE_METRES[b], byteMetres(b), `byte ${b}: write it again with node tools/wg2Bake.mjs --byte-law`);
  assert.ok(readFileSync(BYTE_LAW_FILE, 'utf8').includes(`${BYTE_LAW_OPEN}${byteLawRows()}${BYTE_LAW_CLOSE}`), 'the rows the tool writes');
  for (let m = -5; m < 3400; m += 3.7) {
    let best = 0;
    for (let b = 1; b < 256; b++) if (Math.abs(BYTE_METRES[b] - m) < Math.abs(BYTE_METRES[best] - m)) best = b;
    assert.equal(byteNearest(m), best, `${m} m`);
  }
});

test('WG2 SEAM: across a region\'s band the near ground is the world\'s own eased to the region\'s once, and at each byte\'s node it stands where the far view stands that byte (mutants: the law read over the regions\' bytes, the landforms read over them, the climate under them, the byte eased at the pixel\'s centre, the byte eased in bytes)', () => {
  setTamrielFit(fit);
  const hammerfell = readBake(`${BAKE_DIR}/hammerfell-test.wg2.gz`), H = decodeBake(hammerfell).header.rect;
  const wf = new WoodsFile();
  wf.load(syntheticWoodsBytes());
  const woods = groundWoods(wf), D = HEIGHTMAP_DIMENSION, M = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, SEA = SCALED_OCEAN_ELEVATION * STREAMING_TERRAIN_SCALE;
  const py = H.y + 30, pixels = [H.x - 1, H.x + 1, H.x + 3, H.x + 5, H.x + H.w - 7, H.x + H.w - 4, H.x + H.w - 2, H.x + H.w];
  const build = (px) => generatePixelTerrain({ woods, px, py, stride: 1, climateType: CLIMATES.Desert, landform: true, tilemap: new Uint8Array(128 * 128) }).samples;
  const metres = (samples, x, y) => samples[x * D + y] * M - SEA;
  gen2Install([], fit);
  dropGroundCache();
  const world = new Map(pixels.map((px) => [px, build(px)])), law = new Map(pixels.map((px) => [px, tamrielHeightByte(px, py)]));
  gen2Install([hammerfell], fit);
  dropGroundCache();
  const r = gen2Regions()[0];
  let eased = 0;
  try {
    for (const px of pixels) {
      const near = build(px), was = /** @type {Float32Array} */ (world.get(px));
      for (let x = 0; x <= 128; x += 16) for (let y = 0; y <= 128; y += 16) {
        const gx = px + x / 128, gy = py + 1 - y / 128, w = r.weight(gx, gy);
        const want = (1 - w) * metres(was, x, y) + w * r.heightAt(gx, gy);
        assert.ok(Math.abs(metres(near, x, y) - want) < 0.01, `(${gx}, ${gy}) at share ${w.toFixed(3)}: ${metres(near, x, y).toFixed(2)} m, the ease ${want.toFixed(2)} m`);
        if (w > 0 && w < 1) eased++;
      }
      // the byte's node, sample (128, 0): the near ground there is the ease of the world's own and the region's, the far
      // view's the ease of their bytes' far heights - apart by no more than the two ends are, and half a byte's step
      const wn = r.weight(px + 1, py + 1), byte = tamrielHeightByte(px, py), nodeNear = metres(near, 128, 0);
      const ends = (1 - wn) * Math.abs(metres(was, 128, 0) - BYTE_METRES[/** @type {number} */ (law.get(px))]) + (wn > 0 ? wn * Math.abs(r.heightAt(px + 1, py + 1) - BYTE_METRES[/** @type {number} */ (r.byteAt(px, py))]) : 0);
      const halfStep = Math.max(BYTE_METRES[byte + 1] - BYTE_METRES[byte], BYTE_METRES[byte] - BYTE_METRES[byte - 1]) / 2;
      assert.ok(Math.abs(nodeNear - BYTE_METRES[byte]) <= ends + halfStep + 0.01, `pixel ${px} at share ${wn.toFixed(3)}: near ${nodeNear.toFixed(1)} m, far ${BYTE_METRES[byte].toFixed(1)} m (byte ${byte}), the ends ${ends.toFixed(1)} m apart`);
    }
  } finally {
    gen2Install([], fit);
    dropGroundCache();
  }
  assert.ok(eased > 40, `${eased} samples in the band`);
});

test('WG2 SEAM: the region\'s lakes are water to the marching squares, a location\'s rect keeps its ground, and none is painted with no region (mutants: the paint\'s water test, the rect)', () => {
  setTamrielFit(fit);
  gen2Install([bytes], fit);
  const r = gen2Regions()[0], lake = decoded.fields.lake;
  let px = null;
  for (let k = 0; k < lake.data.length && !px; k++) {
    const x = R.x + Math.floor((k % lake.w) / decoded.header.res), y = R.y + Math.floor(((k / lake.w) | 0) / decoded.header.res);
    if (lake.data[k] && r.weight(x, y) >= 1 && r.waterAt(x + 0.5, y + 0.5)) px = [x, y];
  }
  assert.ok(px, 'a lake pixel inside');
  const D = HEIGHTMAP_DIMENSION, td = new Uint8Array(D * D).fill(1);
  const n = paintGen2Waters(td, px[0], px[1], null, D, null, 0);
  assert.ok(n > 0 && td.includes(0));
  const kept = new Uint8Array(D * D).fill(1);
  assert.ok(paintGen2Waters(kept, px[0], px[1], { xMin: -1, xMax: D, yMin: -1, yMax: D }, D, null, 0) < n, 'the rect kept');
  gen2Install([], fit);
  const none = new Uint8Array(D * D).fill(1);
  assert.equal(paintGen2Waters(none, px[0], px[1], null, D, null, 0), 0);
});

test('WG2 SEAM: a shore\'s distance reads its point\'s ground and slope once, however many of its waters ask - and answers what it answered (mutant: the point\'s reads not kept)', () => {
  const r = regionSampler(decoded), lake = decoded.fields.lake;
  let px = null;
  for (let k = 0; k < lake.data.length && !px; k++) {
    const x = R.x + Math.floor((k % lake.w) / decoded.header.res), y = R.y + Math.floor(((k / lake.w) | 0) / decoded.header.res);
    if (lake.data[k] && r.weight(x, y) >= 1 && r.weight(x + 1, y + 1) >= 1) px = [x, y];
  }
  assert.ok(px, 'a lake\'s pixel');
  const plain = regionSampler(decoded), was = [];
  for (let a = 0; a <= 128; a += 4) for (let b = 0; b <= 128; b += 4) was.push(plain.shoreDistance(px[0] + a / 128, px[1] + 1 - b / 128));
  let heights = 0, slopes = 0, most = 0, lakes = 0;
  const H = r.heightAt, SL = r.slopeAt;
  r.heightAt = (x, y) => { heights++; return H(x, y); };
  r.slopeAt = (x, y) => { slopes++; return SL(x, y); };
  const now = [];
  for (let a = 0; a <= 128; a += 4) for (let b = 0; b <= 128; b += 4) {
    const h0 = heights, s0 = slopes;
    now.push(r.shoreDistance(px[0] + a / 128, px[1] + 1 - b / 128));
    most = Math.max(most, heights - h0, slopes - s0);
    if (heights > h0) lakes++;
  }
  assert.ok(lakes > 100, `${lakes} points a lake's cell reaches`);
  assert.equal(most, 1, 'one read of each a point');
  assert.deepEqual(now, was);
});

test('WG2 SEAM: a bake is fetched under the app\'s root, never under the page\'s /play/ (an SPA fallback answers that with a page, not a bake) (mutants: the root)', async () => {
  const { bakeUrl } = await import('../../../src/scenes/gen2Host.js');
  const { APP_ROOT } = await import('../../../src/systems/appRoot.js');
  assert.equal(bakeUrl('hammerfell-test.wg2'), new URL('worldgen2/hammerfell-test.wg2.gz', APP_ROOT).href);
  assert.doesNotMatch(bakeUrl('hammerfell-test.wg2'), /\/play\/worldgen2\//);
});

test('WG2 THE INSTALLED GROUND: a published bake stands only when its bytes are its row\'s print - a stale or cached file is left out - and a room never stands a test region (mutants: the print unread, the room\'s test regions)', async () => {
  const { gen2Files, bakeMismatch } = await import('../../../src/scenes/gen2Host.js');
  const { bakePrint } = await import('../../../src/world/gen2/bakeCodec.js');
  const bytes = readBake(`${BAKE_DIR}/hammerfell-test.wg2.gz`);
  const m = { ...worldManifest(), published: [{ id: 'hammerfell-test', bake: 'hammerfell-test.wg2', print: bakePrint(bytes) }] };
  assert.equal(bakeMismatch('hammerfell-test.wg2', bytes, m), null, 'its own bytes');
  const stale = bytes.slice();
  stale[stale.length - 1] ^= 1;
  assert.match(String(bakeMismatch('hammerfell-test.wg2', stale, m)), new RegExp(`^print [0-9a-f]{8}, published ${bakePrint(bytes)}$`), 'a stale file');
  assert.equal(bakeMismatch('blackmarsh-test.wg2', stale, m), null, 'a test region has no row to be held to');
  assert.ok(gen2Files('?wg2=hammerfell-test').includes('hammerfell-test.wg2'), 'a developer walks it');
  assert.ok(!gen2Files('?online&wg2=hammerfell-test').includes('hammerfell-test.wg2'), 'a room does not');
  assert.match(readFileSync(new URL('../../../src/scenes/gen2Host.js', import.meta.url), 'utf8'), /const bytes = await gunzipped\(new Uint8Array\(await res\.arrayBuffer\(\)\)\), wrong = bakeMismatch\(file, bytes\);\n\s+if \(wrong\) throw new Error\(wrong\);/);
});
