// The lore trace kept (src/world/tamriel/loreTraceCache.js): under a print of its inputs, read back byte for byte, a
// record that does not answer to its key, its sizes or its checksum is none, and keeping one lets the others go. The
// boot (loreTrace.js preloadLoreTrace) builds once and takes the kept trace at the next boot. The law's print is held
// under LORE_CACHE_VERSION, so a law moved without it fails here.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { memoryIdb } from '../memoryIdb.mjs';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { buildLoreTrace, loreCells, loreTraceAlone, preloadLoreTrace } from '../../src/world/tamriel/loreTrace.js';
import {
  LORE_CACHE_VERSION,
  bayPrint,
  loreKey,
  loreStore,
  keptLoreTrace,
  keepLoreTrace,
  loreSum,
} from '../../src/world/tamriel/loreTraceCache.js';
import { fnv32 } from '../../src/world/tamriel/tamrielBootRecord.js';

/** IDBKeyRange.bound as the in-memory IndexedDB reads it. */
const keyRange = { bound: (lower, upper) => ({ lower, upper }) };
const storeOf = () => loreStore(memoryIdb(), keyRange);

const { width, cellsPerUnit } = LORE_LAND;
const cellsPerBayPixel = cellsPerUnit / LORE_LAND.bayPixelsPerUnit;
const cells = decodeLoreCells(LORE_LAND);
/** The fine cell under a Bay pixel's centre. @param {number} x @param {number} y */
const cellOf = (x, y) =>
  Math.floor(LORE_LAND.bayOrigin.y * cellsPerUnit + (y + 0.5) * cellsPerBayPixel) * width +
  Math.floor(LORE_LAND.bayOrigin.x * cellsPerUnit + (x + 0.5) * cellsPerBayPixel);
/** A Bay drawn from the lore land itself, its west half Breton and its east half Redguard. */
const bay = {
  width: 1000,
  height: 500,
  landAt: (x, y) => cells[cellOf(x, y)] > 0,
  heightAt: (x, y) => cells[cellOf(x, y)],
  provinceAt: (x) => (x < 500 ? 1 : 2),
};
/** A small trace of the lore trace's shape. */
function smallTrace() {
  const w = 4, h = 3, cellsPerUnit = 2;
  const land = Uint8Array.from({ length: w * h }, (_, i) => i % 2);
  const province = Uint8Array.from(land, (l, i) => l * (1 + (i % 9)));
  const relief = Uint8Array.from({ length: w * h * 4 }, (_, i) => (i * 7) % 251);
  const labels = Uint8Array.from(relief, (v) => (v ? 1 + (v % 9) : 0));
  return { w, h, land, province, relief, labels, cellsPerUnit };
}

test('lore cache: the key prints the lore land, the Bay as the build reads it and the version', () => {
  const key = loreKey(LORE_LAND, bay);
  assert.ok(key.startsWith(`tamriel-lore:v${LORE_CACHE_VERSION}:`));
  assert.notEqual(loreKey({ cells: `${LORE_LAND.cells}A` }, bay), key, 'the lore land in the print');
  const print = bayPrint(bay);
  const changed = (reads) => bayPrint({ ...bay, ...reads });
  assert.notEqual(changed({ landAt: (x, y) => bay.landAt(x, y) !== (x === 600 && y === 250) }), print, 'a land pixel');
  const land = [...Array(1000).keys()].find((x) => bay.landAt(x, 250));
  const sea = [...Array(1000).keys()].find((x) => !bay.landAt(x, 250));
  assert.notEqual(changed({ heightAt: (x, y) => bay.heightAt(x, y) + (x === land && y === 250 ? 1 : 0) }), print, 'a height on land');
  assert.notEqual(changed({ provinceAt: (x, y) => (x === land && y === 250 ? 3 : bay.provinceAt(x)) }), print, 'a province on land');
  assert.equal(changed({ heightAt: (x, y) => bay.heightAt(x, y) + (x === sea && y === 250 ? 1 : 0) }), print, 'a height at sea is not read');
});

test('lore cache: a kept trace comes back byte for byte; a record whose key, sizes or checksum do not answer is none', async () => {
  assert.equal(loreStore(null), null, 'no IndexedDB, no store');
  const store = storeOf();
  const trace = smallTrace();
  assert.equal(await keptLoreTrace(store, 'k'), null, 'nothing kept yet');
  await keepLoreTrace(store, 'k', trace);
  const back = await keptLoreTrace(store, 'k');
  assert.deepEqual([back.w, back.h, back.cellsPerUnit], [4, 3, 2]);
  for (const name of ['land', 'province', 'relief', 'labels']) assert.ok(Buffer.from(back[name]).equals(Buffer.from(trace[name])), name);
  assert.equal(await keptLoreTrace(store, 'other'), null, 'another key, none');
  const raw = await store.get('k');
  const broken = [
    ['its key', { ...raw, key: 'else' }],
    ['its sizes', { ...raw, cellsPerUnit: 1 }],
    ['its checksum', { ...raw, labels: Uint8Array.from(raw.labels, (v, i) => (i ? v : v + 1)) }],
    ['an array missing', { ...raw, labels: null }],
  ];
  for (const [what, record] of broken) {
    await store.set('k', record);
    assert.equal(await keptLoreTrace(store, 'k'), null, what);
  }
});

test('lore cache: keeping a trace lets every continent kept before it go, and nothing else', async () => {
  const store = storeOf();
  for (const key of ['tamriel-boot:v2:a:b:c:none', 'tamriel-boot:v2:a:b:c:none:fits', 'tamriel-lore:v0:a:b', 'tamriel-lore:v0:a:b:lands', 'roads:v9'])
    await store.set(key, { key });
  const key = 'tamriel-lore:v1:c:d';
  await keepLoreTrace(store, key, smallTrace());
  for (const gone of ['tamriel-boot:v2:a:b:c:none', 'tamriel-boot:v2:a:b:c:none:fits', 'tamriel-lore:v0:a:b', 'tamriel-lore:v0:a:b:lands'])
    assert.equal(await store.get(gone), null, gone);
  assert.deepEqual(await store.get('roads:v9'), { key: 'roads:v9' }, 'another cache stays');
  assert.ok(await keptLoreTrace(store, key), 'the new one stands');
});

test('lore cache: the boot builds and keeps once, then takes the kept trace; with no store it builds', async () => {
  const store = storeOf();
  const first = await preloadLoreTrace(bay, { store });
  const key = loreKey(LORE_LAND, bay);
  assert.equal(first.trace.cacheKey, key);
  assert.ok(await keptLoreTrace(store, key), 'kept');
  // a kept record with a marked cell: the next boot answers with it, so it was taken, not built
  const raw = await store.get(key);
  const labels = Uint8Array.from(raw.labels);
  labels[0] = 7;
  await store.set(key, { ...raw, labels, sum: loreSum({ ...raw, labels }) });
  const second = await preloadLoreTrace(bay, { store });
  assert.equal(second.trace.labels[0], 7, 'taken from the store');
  assert.deepEqual(second.fit, first.fit);
  const none = await preloadLoreTrace(bay, { store: null });
  assert.equal(none.trace.cacheKey, undefined, 'no store, no key');
  assert.equal(none.trace.labels[0], first.trace.labels[0]);
});

test('lore cache: the trace law answers as it did under LORE_CACHE_VERSION', () => {
  const trace = buildLoreTrace(LORE_LAND, bay);
  const print = fnv32(trace.labels, fnv32(trace.relief, fnv32(trace.province, fnv32(trace.land)))).toString(36);
  const PRINTS = Object.freeze({ 1: 'r5jile', 2: 'mirru0', 3: '1j8yx38', 4: '6q4eo0', 5: '16eur1o', 6: '148lyj6', 7: 'nkrwfg', 8: '1kdn83s' });
  assert.equal(print, PRINTS[LORE_CACHE_VERSION], `the trace answers otherwise than under LORE_CACHE_VERSION ${LORE_CACHE_VERSION}: move it and record '${print}' under the new number`);
});

test('lore cache: the trace with no Bay is the lore land\'s own coasts, the Niben carved and the causeway raised, isles past the provinces sea, a coarse square a map square', () => {
  const alone = loreTraceAlone(LORE_LAND), carved = loreCells(LORE_LAND);
  assert.deepEqual([alone.w, alone.h, alone.cellsPerUnit], [LORE_LAND.pictureWidth, LORE_LAND.pictureHeight, cellsPerUnit]);
  let isles = 0;
  for (let index = 0; index < carved.length; index += 997) {
    const owned = alone.labels[index] > 0;
    if (!owned && carved[index]) isles++;
    assert.ok(!owned || carved[index] > 0, `label ${index} on land`);
    assert.equal(alone.relief[index], owned ? carved[index] : 0, `cell ${index}`);
  }
  assert.equal(isles, 0, "every isle the bend keeps is a province's");
});
