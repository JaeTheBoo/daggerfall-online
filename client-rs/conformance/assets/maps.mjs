// MAPS.BSA, CLIMATE.PAK and POLITIC.PAK as src/formats/mapsFile.js reads them: every region (canonical JSON hash of
// its names and map table) and every location in it (readClassicLocation: no world-data door; canonical JSON hash of
// the whole DFLocation, lazy members included). Plus the PAK buffers, every pixel's climate/politic/region answer, and
// the FALL.EXE tables.
import { MapsFile, REGION_NAMES, REGION_RACES, REGION_TEMPLES, RMB_BLOCK_PREFIXES } from '../../../src/formats/mapsFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { canonHash } from './_canon.mjs';

export default function (arena2) {
  const f = new MapsFile();
  const ok = f.load(readArena2(arena2, 'MAPS.BSA'), readArena2(arena2, 'CLIMATE.PAK'), readArena2(arena2, 'POLITIC.PAK'));
  if (!ok) throw new Error('MAPS.BSA did not load');
  const regions = [];
  for (let r = 0; r < f.regionCount; r++) {
    const reg = f.getRegion(r);
    if (!reg) {
      regions.push({ name: f.getRegionName(r), ok: false });
      continue;
    }
    const locations = [];
    for (let l = 0; l < reg.locationCount; l++) {
      const loc = f.readClassicLocation(r, l);
      locations.push(
        loc
          ? {
              ok: true,
              hash: canonHash(loc),
              blockNames: loc.exterior.exteriorData.blockNames.length,
              dungeonBlocks: loc.dungeon.blocks?.length ?? 0,
              locationIdFast: f.readLocationIdFast(r, l),
            }
          : { ok: false },
      );
    }
    const { name, locationCount, mapNames, mapTable } = reg;
    regions.push({ name, ok: true, locationCount, hash: canonHash({ name, locationCount, mapNames, mapTable }), locations });
  }
  const climate = new Int32Array(1000 * 500);
  const politic = new Int32Array(1000 * 500);
  const regionAt = new Int32Array(1000 * 500);
  for (let y = 0; y < 500; y++) {
    for (let x = 0; x < 1000; x++) {
      climate[y * 1000 + x] = f.getClimateIndex(x, y);
      politic[y * 1000 + x] = f.getPoliticIndex(x, y);
      regionAt[y * 1000 + x] = f.getRegionIndexAt(x, y);
    }
  }
  return {
    regionCount: f.regionCount,
    climatePak: fnv(f.climatePak.buffer),
    politicPak: fnv(f.politicPak.buffer),
    climateIndex: fnv(climate),
    politicIndex: fnv(politic),
    regionIndexAt: fnv(regionAt),
    regionNames: [...REGION_NAMES],
    regionRaces: [...REGION_RACES],
    regionTemples: [...REGION_TEMPLES],
    rmbBlockPrefixes: [...RMB_BLOCK_PREFIXES],
    regionIndexOf: REGION_NAMES.map((n) => f.getRegionIndex(n)),
    regions,
  };
}
