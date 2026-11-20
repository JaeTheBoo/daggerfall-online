// The low-poly trees' crowns and trunks (dfo_terrain::lpt) against src/world/lptCrowns.js: the keys in order and the
// values as a hash of their 64-bit floats. Procedural: reads no ARENA2 bytes. Matched by crates/dfo-terrain/tests/lpt.rs.
import { LPT_CROWNS, LPT_TRUNKS } from '../../../src/world/lptCrowns.js';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';

const table = (t) => ({ keys: fnv(new TextEncoder().encode(Object.keys(t).join(','))), values: f64s(Object.values(t)), n: Object.keys(t).length });

export default async function () {
  return { crowns: table(LPT_CROWNS), trunks: table(LPT_TRUNKS) };
}
