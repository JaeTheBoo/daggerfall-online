// Shared helpers for the assets parts. Hashes are 32-bit FNV-1a, the same as crates/dfo-assets/tests/common.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

/** Reads an ARENA2 file by name, case-insensitively (the data ships upper case; Linux is case-sensitive). */
export function readArena2(arena2, name) {
  const hit = readdirSync(arena2).find((n) => n.toUpperCase() === name.toUpperCase());
  if (!hit) throw new Error(`ARENA2 has no ${name}`);
  const b = readFileSync(join(arena2, hit));
  return new Uint8Array(b.buffer, b.byteOffset, b.byteLength);
}

/** 32-bit FNV-1a over bytes (any typed array is read as its raw bytes), as a hex string. */
export function fnv(data) {
  const b = data instanceof Uint8Array ? data : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
  let h = 0x811c9dc5;
  for (let i = 0; i < b.length; i++) h = Math.imul(h ^ b[i], 0x01000193) >>> 0;
  return h.toString(16).padStart(8, '0');
}
