// @ts-check
// The roads' regions with land, kept beside the trace in IndexedDB: the scan at the roads' start (tamrielRoadsHost.js)
// asks every region of the lattice whether it holds land, and a returning boot over the same trace and the same ground
// takes the answers instead. No IndexedDB, a blocked one, a store that fails: the boot scans as it always did.
import { fnv32 } from './tamrielBootRecord.js';

export { fnv32 };

/** The store, the kept trace's key and the regions kept for it, once loadKeptLands has run. */
let _store = /** @type {any} */ (null);
let _traceKey = /** @type {string|null} */ (null);
let _lands = /** @type {{ ground: string, set: Set<string> }|null} */ (null);

/** Load the regions kept beside the trace `key` into memory, so the roads' start finds them. @param {any} store @param {string} key */
export async function loadKeptLands(store, key) {
  _store = store;
  _traceKey = key;
  const l = store ? await store.get(`${key}:lands`).catch(() => null) : null;
  _lands =
    l && l.key === key && typeof l.ground === 'string' && Array.isArray(l.lands)
      ? { ground: l.ground, set: new Set(l.lands) }
      : null;
}
/**
 * THE ROADS' REGIONS WITH LAND, KEPT - the predicate the roads' start hands regionsByNearness: the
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
