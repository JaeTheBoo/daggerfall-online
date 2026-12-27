// @ts-check
// The IndexedDB database and store the boot keeps the continent's answers in, and the print their keys are made of. It
// imports nothing, so any page that reads what the game kept holds the same names.

/** The IndexedDB database and store the boot keeps the continent's answers in. */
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
