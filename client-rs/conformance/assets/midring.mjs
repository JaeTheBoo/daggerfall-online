// The middle ring and the far field (dfo_terrain::midring) against src/world/terrain/midRingGrid.js with no landforms
// and no relief (the Bay's WOODS.WLD as WoodsFile reads it): pixels' samples, whole rings and a band, the normals, and
// far fields with and without a climate reader. Hashes only. Matched by crates/dfo-terrain/tests/midring.rs.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import * as M from '../../../src/world/terrain/midRingGrid.js';
import { fnv, readArena2 } from './_util.mjs';

export const PIXELS = [[207, 213], [110, 160], [-30, 100], [1100, -40]];
export const RINGS = [[207, 213, 14, 8], [500, 250, 2, 4], [995, 10, 3, 8]];
export const FIELDS = [[25, 26, 4], [0, 0, 3], [124, 62, 2]];
export const climate = (x, y) => ((x * 7 + y * 3) % 5 === 0 ? undefined : 220 + ((x + y) & 15));

export default function (arena2) {
  const woods = new WoodsFile();
  if (!woods.load(readArena2(arena2, 'WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const rings = RINGS.map(([bx, by, radius, sub]) => {
    const h = M.buildMidRingHeights({ woods, baseX: bx, baseY: by, radius, sub });
    const side = M.midRingSide(radius, sub);
    const band = M.buildMidRingHeights({ woods, baseX: bx, baseY: by, radius, sub, rows: [1, 2 * radius + 1] });
    return { side, heights: fnv(h), band: fnv(band), normals: fnv(M.midRingNormals(h, side, sub)) };
  });
  const fields = FIELDS.flatMap(([cx, cy, radius]) =>
    [null, climate].map((climateAt) => {
      const f = M.buildFarFieldBytes({ woods, baseCX: cx, baseCY: cy, radius, seaByte: 3, climateAt: climateAt && ((x, y) => climateAt(x, y) ?? M.FAR_CLIMATE_ASK) });
      return [fnv(f.high), fnv(f.low), fnv(f.clim), fnv(f.ground)];
    }),
  );
  return { pixels: PIXELS.map(([px, py]) => fnv(M.midRingPixel(woods, px, py))), rings, fields };
}
