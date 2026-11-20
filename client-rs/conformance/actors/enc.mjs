// Shared by every conformance/actors/*.mjs part: the number encoding, a seeded stream and the part writer.
// Each case is `{ f, a, r }`: the law, its inputs and the JS's answer. Numbers JSON cannot hold are strings:
// "NaN", "Inf", "-Inf", "-0". Parts write conformance/fixtures/actors/<part>.json; crates/dfo-actors/tests/<part>.rs
// replays them.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

export const OUT = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'actors');

export const enc = (v) => {
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return 'NaN';
    if (v === Infinity) return 'Inf';
    if (v === -Infinity) return '-Inf';
    if (Object.is(v, -0)) return '-0';
    return v;
  }
  if (v instanceof Set) return [...v].map(enc);
  if (ArrayBuffer.isView(v)) return Array.from(v, enc);
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v === undefined ? null : v;
};

/** xorshift128 on 32-bit words: the seeded stream tests/common/mod.rs `rng` runs too. */
export function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

/** A part's case list; `done()` writes it and refuses a file over 1 MB. */
export function part(name) {
  const cases = [];
  return {
    put: (f, a, r) => cases.push({ f, a: enc(a), r: enc(r) }),
    done() {
      mkdirSync(OUT, { recursive: true });
      const text = JSON.stringify(cases);
      if (text.length > 1_000_000) throw new Error(`actors/${name}.json is ${text.length} bytes: over 1 MB`);
      writeFileSync(join(OUT, `${name}.json`), text);
      return cases.length;
    },
  };
}
