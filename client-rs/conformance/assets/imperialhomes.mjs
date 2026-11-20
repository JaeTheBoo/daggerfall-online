// The Imperial City's fabric homes (dfo_scene::makers::imperial_homes) as imperialHomes.js lays them: each slice's
// candidates, buildings and doors. Procedural: no ARENA2 bytes. Matched by crates/dfo-scene/tests/imperialhomes.rs.
import './_worldpins.mjs';
import { fabricHomesIn, homeCandidates } from '../../../src/world/imperialHomes.js';
import { f64s } from './_mesh.mjs';

export const SLICES = [312, 287, 337, 211, 413, 160, 0];

export default async function () {
  return SLICES.map((s) => {
    const h = fabricHomesIn(s);
    return {
      candidates: homeCandidates(s).map((p) => p.key >>> 0),
      buildings: h.buildings.map((b) => [b.key, b.type, b.quality, b.factionId]),
      doors: f64s(h.doors.flatMap((d) => [d.key, d.x, d.z, d.nx, d.nz])),
    };
  });
}
