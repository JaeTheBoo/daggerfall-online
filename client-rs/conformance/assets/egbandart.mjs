// The Elite bands' dress (src/world/eliteGates/egBandArt.js): every picture each of the four bands paints, by record,
// as its albedo's and emission's hashes. Procedural: no ARENA2 bytes are read. Matched by
// crates/dfo-scene/tests/egbandart.rs.
import './_worldpins.mjs';
import { egBandArt } from '../../../src/world/eliteGates/egBandArt.js';
import { picture } from './_mesh.mjs';

export default async function () {
  return [0, 1, 2, 3].map((band) =>
    egBandArt(band).map(([rec, a]) => [rec, picture(a.albedo), picture(a.emission), !!a.cutout]),
  );
}
