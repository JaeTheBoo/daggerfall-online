// Shared by the tail parts: -0, NaN and the infinities as strings; every other value as itself, deep.
export const enc = (x) => {
  if (typeof x === 'number') {
    if (Number.isNaN(x)) return 'NaN';
    if (x === Infinity) return 'Inf';
    if (x === -Infinity) return '-Inf';
    if (Object.is(x, -0)) return '-0';
    return x;
  }
  if (Array.isArray(x)) return x.map(enc);
  if (x && typeof x === 'object') return Object.fromEntries(Object.entries(x).map(([k, v]) => [k, enc(v)]));
  return x;
};

/** A module of src/ by its path under src/. */
export const src = (p) => new URL(`../../../src/${p}`, import.meta.url).href;
