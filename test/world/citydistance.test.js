// How far a map pixel stands from the nearest city (world/cityDistance.js), in the Bay and past it.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { cityDistanceAt, setCityMaps } from '../../src/world/cityDistance.js';
import { LOCATION_TYPES, mapPixelToLongitudeLatitude } from '../../src/formats/mapsFile.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { CAPITALS, capitalCentrePixel } from '../../src/world/tamrielCapitals.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';

/** A map row of `locationType` on pixel (x, y). */
const rowAt = (x, y, locationType = LOCATION_TYPES.TownCity) => {
  const place = mapPixelToLongitudeLatitude(x, y);
  return { longitude: place.x, latitude: place.y, locationType };
};
/** Maps of one region a list of rows, the first `base` of each the game's own. */
const mapsOf = (regions, base = Infinity) => ({
  regionCount: regions.length,
  getRegion: (region) => ({ mapTable: regions[region] }),
  baseLocationCount: (region) => Math.min(base, regions[region].length),
});

afterEach(() => {
  setCityMaps(null);
  setTamrielTrace(null);
  setTamrielFit(null);
});

test('the distance is to the nearest city, whichever region holds it', () => {
  setCityMaps(mapsOf([[rowAt(100, 100)], [rowAt(300, 100)]]));
  assert.equal(cityDistanceAt(100, 100), 0);
  assert.equal(cityDistanceAt(103, 104), 5);
  assert.equal(cityDistanceAt(290, 100), 10);
});

test('a town, a village and a row a pack added are no city', () => {
  const rows = [rowAt(100, 100), rowAt(200, 100, LOCATION_TYPES.TownHamlet), rowAt(200, 100, LOCATION_TYPES.TownVillage)];
  setCityMaps(mapsOf([rows]));
  assert.equal(cityDistanceAt(200, 100), 100);
  setCityMaps(mapsOf([[...rows, rowAt(200, 100)]], 3));
  assert.equal(cityDistanceAt(200, 100), 100);
});

test('no maps, no distance; new maps are read afresh', () => {
  assert.equal(cityDistanceAt(100, 100), null);
  setCityMaps(mapsOf([[rowAt(100, 100)]]));
  assert.equal(cityDistanceAt(110, 100), 10);
  setCityMaps(mapsOf([[rowAt(110, 100)]]));
  assert.equal(cityDistanceAt(110, 100), 0);
});

test('past the Bay no distance is known until the continent is loaded', () => {
  setCityMaps(mapsOf([[rowAt(1, 100)]]));
  assert.equal(cityDistanceAt(-300, 100), null);
});

test('past the Bay the cities are the continent\'s own, each capital one, and a Bay city counts where it is nearest', { skip: NO_ARENA2 }, async () => {
  const { maps } = await installLoreWorld();
  setCityMaps(maps);
  for (let index = 0; index < CAPITALS.length; index++) {
    const centre = capitalCentrePixel(index);
    assert.equal(cityDistanceAt(centre.px, centre.py), 0, CAPITALS[index].key);
  }
  const town = arenaPixels().stood.find(({ kind, bx, by }) => kind !== 'city-state' && cityDistanceAt(bx, by) > 5);
  assert.ok(town, 'a town past the Bay is no city');
  // a step over the Bay's edge adds a pixel at most to the way to a Bay city, whatever stands past the edge
  for (let x = 0; x < 1000; x += 25) {
    const [inside, past] = [cityDistanceAt(x, 499), cityDistanceAt(x, 500)];
    assert.ok(past <= inside + 1, `${x}: ${inside} in the Bay, ${past} past it`);
  }
});

test('a Bay pixel is measured to the Bay\'s cities alone, with the continent or without', { skip: NO_ARENA2 }, async () => {
  const oneCity = mapsOf([[rowAt(500, 250)]]);
  setCityMaps(oneCity);
  const before = cityDistanceAt(999, 499);
  await installLoreWorld();
  setCityMaps(oneCity);
  assert.equal(cityDistanceAt(999, 499), before);
});
