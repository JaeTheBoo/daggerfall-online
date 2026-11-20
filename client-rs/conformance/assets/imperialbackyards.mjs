// A fabric building's yard (dfo_scene::makers::imperial_backyards) as imperialBackyards.js surveys it, from its door
// and from its record's origin, for every building of a few of the Imperial City's own cells. Procedural: no ARENA2
// bytes. Matched by crates/dfo-scene/tests/imperialbackyards.rs.
import './_worldpins.mjs';
import { fabricBackyard, fabricRecordOrigin } from '../../../src/world/imperialBackyards.js';
import { fabricCellBuildings } from '../../../src/world/imperialFabricBuildings.js';
import { f64s } from './_mesh.mjs';

export const CELLS = [[66, 90], [68, 93], [104, 72], [132, 110]];
const yard = (y) => (y ? f64s([...y.lot, y.turn]) : null);

export default async function () {
  const out = [];
  for (const [r, c] of CELLS) {
    for (const b of fabricCellBuildings(r, c)) {
      const origin = fabricRecordOrigin(r, c, b);
      out.push({ r, c, key: b.plot.key >>> 0, edge: b.door.edge, at: b.door.at, origin, door: yard(fabricBackyard(b)), record: yard(fabricBackyard(b, origin)) });
    }
  }
  return out;
}
