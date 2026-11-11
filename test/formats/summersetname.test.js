// The High Elves' province is called the Summerset Isles everywhere a player reads it. A save or quest written before
// the rename names it "Sumurset Isle", and that name still finds the same region.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { REGION_NAMES, PROVINCE_REGION_NAMES, FORMER_REGION_NAMES, regionIndexOfName, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { patchRegionIndex } from '../../src/formats/mapsFile.js';
import { PROVINCES } from '../../src/world/tamriel/tamrielGeography.js';
import { PROVINCE_NAMES } from '../../src/ui/provinceMap.js';

const SUMMERSET_THEATRE = 5;

test('SUMMERSET: the province is the Summerset Isles on the map, the race picture and the region, and its former name still finds it (mutants: the former name unread)', () => {
  const summersetRegion = regionOfTheatre(SUMMERSET_THEATRE);
  assert.equal(REGION_NAMES[summersetRegion], 'Summerset Isles');
  assert.equal(PROVINCE_REGION_NAMES[SUMMERSET_THEATRE - 1], 'Summerset Isles');
  assert.equal(PROVINCES.find((province) => province.key === 'Sumurset')?.name, 'Summerset Isles', 'the map and the intro');
  assert.equal(PROVINCE_NAMES.HighElf, 'Summerset Isles', 'the race picture');
  assert.equal(REGION_NAMES.includes('Sumurset Isle'), false, 'no region carries the old name');

  assert.equal(regionIndexOfName('Summerset Isles'), summersetRegion);
  assert.equal(regionIndexOfName('Sumurset Isle'), summersetRegion, 'a save from before the rename');
  assert.equal(FORMER_REGION_NAMES['Sumurset Isle'], 'Summerset Isles');
  assert.equal(regionIndexOfName('Daggerfall'), REGION_NAMES.indexOf('Daggerfall'), 'every other name as it was');
  assert.equal(regionIndexOfName('Nowhere'), -1);
  assert.equal(patchRegionIndex(0, 'Sumurset Isle'), summersetRegion, 'a legacy save index patched by the old name');
});
