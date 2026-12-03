// @ts-check
// ═══════════════════════════════════════════════════════════════════
// AUDIT RELEASE R4-4 (bible/01-Overview/audits/Audit-Release-R4.md; the owner: "Take care of exclusions and gaps") - THE
// BOOT'S CONTINENT, KEPT. Every boot, a returning one too, traced the picture (TMAP00I0 + TAMRIEL2), masked the
// relief and fitted the Bay to the picture - the same answers from the same inputs, some 0.5-1 s of the page's thread.
// They are kept in IndexedDB under a print of their inputs - the two pictures' bytes, the palette the trace reads them
// through, the relief's own data, and BOOT_CACHE_VERSION (moved whenever the trace's, the relief's mask's or the fit's
// law moves: test/world/smoothland.test.js holds each law's print under it) - and a returning boot takes them:
//   - the trace and its relief: one record a print, its arrays' own checksum checked on load (a record that does not
//     answer to its key, its sizes or its checksum is no record - the boot builds as it always did);
//   - the fit: kept beside the trace, a record a print of the Bay's land as the fit samples it (fitBayToPicture's own
//     masks), so a fit is only ever taken for the very land it was made on;
//   - the roads' regions with land (scenes/tamrielRoadsHost.js, the scan at the roads' start): kept beside the trace under
//     a print of the ground they were scanned on - the fit, the Bay's own bytes, GROUND_ROLL_VERSION and BIOMES_VERSION
//     (moved whenever a law of the ground past the Bay moves - test/world/audittesa2r_roads.test.js R6) - and the lattice.
// No IndexedDB, a blocked one, a store that fails: the boot builds as it always did, and keeps nothing.
// ═══════════════════════════════════════════════════════════════════
import { idbStore } from '../roadsCache.js';
import {
  BOOT_CACHE_VERSION,
  BOOT_DB as DB,
  BOOT_STORE as STORE,
  fnv32,
  traceKey,
  traceSum as sumOf,
  traceOfRecord,
} from './tamrielBootRecord.js';

export { BOOT_CACHE_VERSION, fnv32, traceKey };

/** The store, or null where there is no IndexedDB. @param {any} [indexedDBRef] */
export const bootStore = (indexedDBRef = globalThis.indexedDB) => idbStore(indexedDBRef, { db: DB, store: STORE });

/** The kept trace for `key`, or null - a record that does not answer to its key, its sizes or its checksum is none.
 *  @param {any} store @param {string} key */
export async function keptTrace(store, key) {
  const record = store ? await store.get(key).catch(() => null) : null;
  return traceOfRecord(record, key);
}

/** Keep a trace under `key` (its relief with it). @param {any} store @param {string} key @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array, relief?: Uint8Array|null }} t */
export async function keepTrace(store, key, t) {
  if (!store) return null;
  const v = { key, w: t.w, h: t.h, land: t.land, province: t.province, relief: t.relief ?? null };
  return store.set(key, { ...v, sum: sumOf(v) }).catch(() => null);
}

/** The fits kept for a trace's key (the Bay's land's print -> the fit), loaded with the trace so the fit, which is
 *  asked synchronously, finds them. @type {Map<string, Map<string, any>>} */
const _fits = new Map();
/** Load the fits kept for `key` into memory. @param {any} store @param {string} key */
export async function loadFits(store, key) {
  const v = store ? await store.get(`${key}:fits`).catch(() => null) : null;
  const m = new Map();
  if (v && v.key === key && Array.isArray(v.fits))
    for (const [land, fit] of v.fits) if (typeof land === 'string' && fit && typeof fit === 'object') m.set(land, fit);
  _fits.set(key, m);
  _store = store;
  _traceKey = key;
  const l = store ? await store.get(`${key}:lands`).catch(() => null) : null;
  _lands =
    l && l.key === key && typeof l.ground === 'string' && Array.isArray(l.lands)
      ? { ground: l.ground, set: new Set(l.lands) }
      : null;
  return m;
}
let _store = /** @type {any} */ (null);
let _traceKey = /** @type {string|null} */ (null);
let _lands = /** @type {{ ground: string, set: Set<string> }|null} */ (null);
/**
 * AUDIT RELEASE R4-4: THE ROADS' REGIONS WITH LAND, KEPT - the predicate the roads' start hands regionsByNearness: the
 * kept answer where this boot's trace was kept and the ground's print (`ground`, with the lattice) is the one it was
 * scanned on; else `scan` itself, region by region in the lattice's order, its answers kept when the last is asked.
 * @param {{ lattice: { x0: number, y0: number, cols: number, rows: number }, scan: (r: { i: number, j: number }) => boolean, ground: string }} o
 * @returns {(r: { i: number, j: number }) => boolean}
 */
export function keptLandRegions({ lattice, scan, ground }) {
  const print = `${ground}|${lattice.x0},${lattice.y0},${lattice.cols},${lattice.rows}`;
  const kept = _traceKey && _lands?.ground === print ? _lands.set : null;
  if (kept) return (r) => kept.has(`${r.i},${r.j}`);
  const found = new Set(),
    total = lattice.cols * lattice.rows,
    key = _traceKey;
  let asked = 0;
  return (r) => {
    const has = scan(r);
    if (has) found.add(`${r.i},${r.j}`);
    if (++asked === total && key && key === _traceKey) {
      _lands = { ground: print, set: found };
      _store?.set(`${key}:lands`, { key, ground: print, lands: [...found] }).catch(() => null);
    }
    return has;
  };
}
/** The fit kept for a trace's key and the Bay's land's print, or null. @param {string|undefined} key @param {string} land */
export const keptFit = (key, land) => (key ? (_fits.get(key)?.get(land) ?? null) : null);
/** Keep a fit (in memory now, in the store when it answers). @param {string|undefined} key @param {string} land @param {any} fit */
export function keepFit(key, land, fit) {
  if (!key || !fit) return;
  const m = _fits.get(key) ?? new Map();
  m.set(land, fit);
  _fits.set(key, m);
  _store?.set(`${key}:fits`, { key, fits: [...m] }).catch(() => null);
}
