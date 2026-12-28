// @ts-check
// The lore trace, kept. Building it (loreTrace.js buildLoreTrace) takes about half a second of the page's thread, and a
// returning boot over the same Bay and the same lore land gets the same answer. The trace is kept in the boot's
// IndexedDB store under a print of its inputs: the lore land's cells, the Bay as the build reads it, and
// LORE_CACHE_VERSION. A record that does not answer to its key, its sizes or its checksum is no record, and the boot
// builds the trace again. With no IndexedDB, or a store that fails, the boot builds and keeps nothing.
import { idbStore } from '../roadsCache.js';
import { BOOT_DB, BOOT_STORE, fnv32 } from './tamrielBootRecord.js';
import { BAY_H, BAY_W } from './tamrielFrame.js';

/** Moved whenever the trace's law moves (the Niben's carve, the seam, the borders' flood, the coarse squares): every
 *  kept trace is then built again. test/world/loretracecache.test.js holds the law's print under it. */
export const LORE_CACHE_VERSION = 8;

/** The store the boot keeps the trace in, or null where there is no IndexedDB.
 *  @param {any} [indexedDBRef] @param {any} [keyRange] IDBKeyRange, or one like it */
export const loreStore = (indexedDBRef = globalThis.indexedDB, keyRange = globalThis.IDBKeyRange) =>
  idbStore(indexedDBRef, { db: BOOT_DB, store: BOOT_STORE, keyRange });

/**
 * The Bay as the build reads it, three bytes a pixel in row order: 1 on land, then its height and its province. At sea
 * all three are 0, as the build reads neither there.
 * @param {import('./loreTrace.js').BayMap} bay
 */
export function bayBytes(bay) {
  const bytes = new Uint8Array(bay.width * bay.height * 3);
  for (let y = 0, index = 0; y < bay.height; y++)
    for (let x = 0; x < bay.width; x++, index += 3) {
      if (!bay.landAt(x, y)) continue;
      bytes[index] = 1;
      bytes[index + 1] = bay.heightAt(x, y);
      bytes[index + 2] = bay.provinceAt(x, y);
    }
  return bytes;
}
/**
 * The Bay's map off its bytes, on a thread that has none of the game's files.
 * @param {Uint8Array} bytes bayBytes' answer
 * @returns {import('./loreTrace.js').BayMap}
 */
export function bayOfBytes(bytes) {
  // BAY-OWN: the Bay's own map, in bayBytes' own grid
  const byteAt = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ field) => bytes[(y * BAY_W + x) * 3 + field];
  return {
    width: BAY_W,
    height: BAY_H,
    landAt: (x, y) => byteAt(x, y, 0) === 1,
    heightAt: (x, y) => byteAt(x, y, 1),
    provinceAt: (x, y) => byteAt(x, y, 2),
  };
}
/** A print of the Bay as the build reads it. @param {import('./loreTrace.js').BayMap} bay */
export const bayPrint = (bay) => fnv32(bayBytes(bay));

/**
 * A trace's key: the print of its inputs. @param {{ cells: string }} lore the lore land
 * @param {import('./loreTrace.js').BayMap} bay
 */
export const loreKey = (lore, bay) => `tamriel-lore:v${LORE_CACHE_VERSION}:${fnv32(lore.cells).toString(36)}:${bayPrint(bay).toString(36)}`;

/** @typedef {{ w: number, h: number, land: Uint8Array, province: Uint8Array, relief: Uint8Array, labels: Uint8Array, cellsPerUnit: number }} LoreTrace */

/** A trace's arrays' own checksum. @param {LoreTrace} trace */
export const loreSum = (trace) =>
  fnv32(trace.labels, fnv32(trace.relief, fnv32(trace.province, fnv32(trace.land, (trace.w * 65536 + trace.h) >>> 0))));

/**
 * The trace a kept record holds, or null when it does not answer to its key, its sizes or its checksum.
 * @param {any} record @param {string} key @returns {LoreTrace | null}
 */
export function loreTraceOfRecord(record, key) {
  if (!record || record.key !== key) return null;
  const { w, h, land, province, relief, labels, cellsPerUnit } = record;
  const arrays = [land, province, relief, labels];
  if (!arrays.every((array) => array instanceof Uint8Array) || !Number.isInteger(cellsPerUnit) || cellsPerUnit < 1) return null;
  const cells = w * h * cellsPerUnit * cellsPerUnit;
  if (land.length !== w * h || province.length !== w * h || relief.length !== cells || labels.length !== cells) return null;
  const trace = { w, h, land, province, relief, labels, cellsPerUnit };
  return loreSum(trace) === record.sum ? trace : null;
}

/** The kept trace for `key`, or null. @param {any} store @param {string} key */
export async function keptLoreTrace(store, key) {
  const record = store ? await store.get(key).catch(() => null) : null;
  return loreTraceOfRecord(record, key);
}

/** Every continent kept before this one: the lore traces of other inputs, and the picture traces the game drew before
 *  the lore land, each with the records kept beside it. A record is some 10 MB, so the store keeps one. */
export const RETIRED_RANGES = Object.freeze([
  Object.freeze(['tamriel-lore:', 'tamriel-lore:￿']),
  Object.freeze(['tamriel-boot:', 'tamriel-boot:￿']),
]);

/** Keep a trace under `key`, in place of every continent kept before it. @param {any} store @param {string} key @param {LoreTrace} trace */
export async function keepLoreTrace(store, key, trace) {
  if (!store) return null;
  const { w, h, land, province, relief, labels, cellsPerUnit } = trace;
  const record = { key, w, h, land, province, relief, labels, cellsPerUnit };
  return store.set(key, { ...record, sum: loreSum(record) }, { evict: RETIRED_RANGES }).catch(() => null);
}
