// mapDirectory.js against the Rust (crates/dfo-rulesf systems::map::map_directory), over a made maps object: the
// directory reads only each region's count and map table. A place past the Bay (x 1200) is no pixel of this map.
import { buildMapDict, locationSummaryAt, hasLocation } from '../../../src/systems/map/mapDirectory.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rnd = mulberry32(5);
const regions = [];
for (let r = 0; r < 6; r++) {
  if (r === 3) { regions.push(null); continue; }
  const n = Math.floor(rnd() * 12);
  const table = Array.from({ length: n }, () => {
    const x = Math.floor(rnd() * 30), y = Math.floor(rnd() * 20);
    return { mapId: (Math.floor(rnd() * 8) << 20) | (y * 1000 + x), longitude: 0, locationType: Math.floor(rnd() * 15),
      discovered: rnd() < 0.5, latitude: 0, dungeonType: Math.floor(rnd() * 255), key: 0, locationId: 0 };
  });
  regions.push({ name: `R${r}`, locationCount: n + (r === 2 ? 2 : 0), mapNames: table.map((_, i) => `L${i}`), mapTable: table });
}
const maps = { regionCount: regions.length, getRegion: (i) => regions[i] };
const dict = buildMapDict(maps);
add('dict', [regions], [...dict.values()]);
const ask = [[0, 0], [5, 3], [1000, 3], [999, 499], [1200, 10], [-1, 2], [2.5, 3], [3, 500]];
for (let i = 0; i < 400; i++) ask.push([Math.floor(rnd() * 32), Math.floor(rnd() * 22)]);
for (const [x, y] of ask) add('at', [x, y], [locationSummaryAt(dict, x, y), hasLocation(dict, x, y)]);
console.log(`b_map_directory: ${write('b_map_directory.json')} cases`);
