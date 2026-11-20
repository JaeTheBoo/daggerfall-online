// Shared by the realm parts: the recorder and the number encoding the Rust tests read.
//
// A case is `{ fn, args, out }` (or `{ fn, args, throws: message }` when the JS threw). Numbers JSON cannot hold are
// written as strings: "NaN", "Inf", "-Inf", "-0"; `undefined` as { "$u": 1 }. JSON.stringify writes every other
// number as its shortest round-trip digits, so the Rust side reads them back bit for bit.

/** Deep-copies `v` into JSON-safe form with the encodings above. Functions and symbols become { "$fn": 1 }. */
export function enc(v, seen = new Set()) {
  if (v === undefined) return { $u: 1 };
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return 'NaN';
    if (v === Infinity) return 'Inf';
    if (v === -Infinity) return '-Inf';
    if (Object.is(v, -0)) return '-0';
    return v;
  }
  if (typeof v === 'bigint') return { $big: String(v) };
  if (typeof v === 'function' || typeof v === 'symbol') return { $fn: 1 };
  if (v === null || typeof v !== 'object') return v;
  if (seen.has(v)) return { $cycle: 1 };
  seen.add(v);
  let r;
  if (v instanceof Map) r = { $map: [...v].map(([k, x]) => [enc(k, seen), enc(x, seen)]) };
  else if (v instanceof Set) r = { $set: [...v].map((x) => enc(x, seen)) };
  else if (ArrayBuffer.isView(v)) r = { $bytes: Array.from(v, (x) => enc(x, seen)) };
  else if (Array.isArray(v)) r = Array.from(v, (x) => enc(x, seen));
  else {
    r = {};
    for (const k of Object.keys(v)) r[k] = enc(v[k], seen);
  }
  seen.delete(v);
  return r;
}

/** The recorder a part receives. `call` runs `fn(...args)` and records its answer (or its throw). */
export function recorder() {
  const cases = [];
  return {
    cases,
    call(name, fn, ...args) {
      const a = enc(args);
      try {
        const out = fn(...args);
        cases.push({ fn: name, args: a, out: enc(out) });
        return out;
      } catch (e) {
        cases.push({ fn: name, args: a, throws: String(e?.message ?? e) });
        return undefined;
      }
    },
    /** Records an answer worked out by the part itself (a state after several steps, a class's view). */
    note(name, args, out) {
      cases.push({ fn: name, args: enc(args), out: enc(out) });
    },
  };
}

/** xorshift128 on 32-bit words: the same draws on the Rust side (tests/common/mod.rs `Xs128`). */
export function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

/** Pixels past the Iliac Bay for TAMRIEL-WIDE cases: Morrowind, Black Marsh, Elsweyr, Skyrim and the far south-west. */
export const PAST_BAY = [[1400, 300], [1600, 900], [1200, 1100], [900, -400], [-300, 700]];
