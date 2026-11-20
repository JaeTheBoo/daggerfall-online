// Canonical JSON for the world readers' parts: keys sorted at every level, no whitespace, typed arrays as plain
// arrays, undefined members dropped. crates/dfo-assets/tests/canon/mod.rs writes the same text from the Rust structs,
// so a decoded record is compared by one FNV-1a hash of this text.
import { fnv } from './_util.mjs';

const encoder = new TextEncoder();

/** @param {any} v */
export function canon(v) {
  if (v === null || v === undefined) return 'null';
  if (ArrayBuffer.isView(v)) v = Array.from(/** @type {any} */ (v));
  if (Array.isArray(v)) return '[' + v.map(canon).join(',') + ']';
  if (v instanceof Map || v instanceof Set) throw new Error('canon: a Map or Set has no canonical form');
  if (typeof v === 'object') {
    const keys = Object.keys(v)
      .filter((k) => v[k] !== undefined)
      .sort();
    return '{' + keys.map((k) => JSON.stringify(k) + ':' + canon(v[k])).join(',') + '}';
  }
  return JSON.stringify(v);
}

/** FNV-1a of the canonical text's UTF-8 bytes. @param {any} v */
export const canonHash = (v) => fnv(encoder.encode(canon(v)));
