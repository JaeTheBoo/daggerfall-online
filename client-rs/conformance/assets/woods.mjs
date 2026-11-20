// WOODS.WLD as src/formats/woodsFile.js reads it: the header, FNV-1a of the heightmap, of the data offsets (u32), of
// every pixel's 5x5 large map data (x-major, as getLargeMapData returns data[x][y]) and of a few clamped range reads.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new WoodsFile();
  if (!f.load(readArena2(arena2, 'WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const large = new Uint8Array(1000 * 500 * 25);
  let n = 0;
  for (let y = 0; y < 500; y++) {
    for (let x = 0; x < 1000; x++) {
      const d = f.getLargeMapData(x, y);
      for (let i = 0; i < 5; i++) for (let j = 0; j < 5; j++) large[n++] = d[i][j];
    }
  }
  // [x, y, dim]: inside, at the clamped edges and past them.
  const ranges = [
    [0, 0, 3],
    [500, 250, 4],
    [998, 498, 4],
    [-2, -2, 3],
    [999, 0, 2],
  ];
  return {
    header: f.header,
    heightMap: fnv(f.heightMapBuffer),
    dataOffsets: fnv(f.dataOffsets),
    largeMapData: fnv(large),
    ranges: ranges.map(([x, y, dim]) => ({
      x,
      y,
      dim,
      small: fnv(f.getHeightMapValuesRange1Dim(x, y, dim)),
      large: fnv(f.getLargeHeightMapValuesRange(x, y, dim)),
    })),
  };
}
