// A place's name off its region's record, each region read once for the session's maps.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { keptPlaceName } from '../../../src/ui/map/keptPlaceNames.js';

/** A maps file of `regions` (each its places' names) that holds one region at a time, and the regions it was made to read. */
function mapsOf(regions) {
  const reads = [];
  return { reads, regions, getRegion: (region) => (reads.push(region), regions[region] ? { mapNames: [...regions[region]] } : null) };
}

test('each region is read once, however the places asked for take turns', () => {
  const maps = mapsOf([['Aldleigh', 'Gothway'], ['Wayrest']]);
  const asked = [[0, 0], [1, 0], [0, 1], [1, 0]].map(([region, place]) => keptPlaceName(maps, region, place));
  assert.deepEqual([asked, maps.reads], [['Aldleigh', 'Wayrest', 'Gothway', 'Wayrest'], [0, 1]]);
});

test('a place laid in a region after its names were read is named, and one maps file never answers for another', () => {
  const maps = mapsOf([['Aldleigh']]);
  assert.equal(keptPlaceName(maps, 0, 0), 'Aldleigh');
  maps.regions[0].push('New Hold');
  assert.equal(keptPlaceName(maps, 0, 1), 'New Hold');
  assert.equal(keptPlaceName(mapsOf([['Sentinel']]), 0, 0), 'Sentinel');
});

test('a place no region holds has no name', () => {
  const maps = mapsOf([['Aldleigh']]);
  assert.deepEqual([keptPlaceName(maps, 0, 7), keptPlaceName(maps, 5, 0), keptPlaceName(undefined, 0, 0), keptPlaceName(maps, 0, undefined)], ['', '', '', '']);
});
