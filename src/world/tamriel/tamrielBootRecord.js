// @ts-check
// The kept continent's record: where the boot keeps it, the print of its inputs, its arrays' own checksum, and the
// check a record must pass to be read. It imports nothing, so a page that only reads what the game kept (the staff's
// map) holds the same law as the boot that writes it (tamrielBootCache.js).

/** Moved whenever the trace's law (ui/tamrielTrace.js traceTamrielPicture), the relief's mask (tamrielRelief.js
 *  maskRelief) or the fit's (tamrielLand.js fitBayToPicture) moves - every kept continent is then built again.
 *  Version 2 is the trace that opens the Niben's mouth (ui/tamrielTrace.js openNiben). */
export const BOOT_CACHE_VERSION = 2;
/** The IndexedDB database and store the boot keeps the continent in. */
export const BOOT_DB = 'dfo-tamriel-boot';
export const BOOT_STORE = 'continent';

/** FNV-1a over bytes (or a string's char codes), from `h`. @param {ArrayLike<number>|string} data @param {number} [h] */
export function fnv32(data, h = 0x811c9dc5) {
  const str = typeof data === 'string';
  for (let i = 0; i < data.length; i++) {
    h ^= str ? /** @type {string} */ (data).charCodeAt(i) & 0xff : /** @type {ArrayLike<number>} */ (data)[i] & 0xff;
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return h >>> 0;
}

/** A trace's key: its inputs' print. @param {{ picture: ArrayLike<number>, picker: ArrayLike<number>, palette: ArrayLike<number>, relief: string|null }} inputs */
export function traceKey({ picture, picker, palette, relief }) {
  return `tamriel-boot:v${BOOT_CACHE_VERSION}:${fnv32(picture).toString(36)}:${fnv32(picker).toString(36)}:${fnv32(palette).toString(36)}:${relief === null ? 'none' : fnv32(relief).toString(36)}`;
}

/** A trace record's own key, and its version: the fits and the lands kept beside it carry a suffix and are no trace. */
export const TRACE_KEY_PATTERN = /^tamriel-boot:v(\d+):[0-9a-z]+:[0-9a-z]+:[0-9a-z]+:[0-9a-z]+$/;

/** A trace's arrays' own checksum. @param {{ w: number, h: number, land: Uint8Array, province: Uint8Array, relief?: Uint8Array|null }} trace */
export const traceSum = (trace) => fnv32(trace.relief ?? [], fnv32(trace.province, fnv32(trace.land, (trace.w * 65536 + trace.h) >>> 0)));

/**
 * The trace a kept record holds, or null: a record that does not answer to its key, its sizes or its checksum is none.
 * @param {any} record @param {string} key
 * @returns {{ w: number, h: number, land: Uint8Array, province: Uint8Array, relief: Uint8Array|null }|null}
 */
export function traceOfRecord(record, key) {
  if (!record || record.key !== key || !(record.land instanceof Uint8Array) || !(record.province instanceof Uint8Array)) return null;
  if (record.w * record.h !== record.land.length || record.land.length !== record.province.length) return null;
  if (record.relief !== null && (!(record.relief instanceof Uint8Array) || record.relief.length !== record.land.length * 4)) return null;
  if (traceSum(record) !== record.sum) return null;
  return { w: record.w, h: record.h, land: record.land, province: record.province, relief: record.relief };
}
