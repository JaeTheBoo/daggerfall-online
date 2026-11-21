// The Sky-Ketch's palette read, against the Rust (crates/dfo-rulesn ketch_palette): the real ketchPaletteRgb over made
// palette files (768 bytes, 776 with a header, a length that is no palette) and no game data at all. No ARENA2 data is
// read: the bytes are made here. ketchPaletteRgb asks once per process, so each case runs in its own import.
const { rulesnCases, mulberry32 } = await import('./cases.mjs');
const { add, write } = rulesnCases();
const rng = mulberry32(8811);
for (const n of [768, 776, 0, 767, 1000, null, 776, 768]) {
  const bytes = n == null ? null : Uint8Array.from({ length: n }, () => Math.floor(rng() * 256));
  const K = await import(`../../../src/scenes/ketch/ketchDeckHost.js?case=${Math.random()}`);
  const got = await K.ketchPaletteRgb(async () => { if (!bytes) throw new Error('no data'); return bytes; });
  add('palette', [bytes ? [...bytes] : null], got ? [...got] : null);
}
console.log(`dfo-rulesn k_ketch_palette: ${write('k_ketch_palette.json')} cases`);
