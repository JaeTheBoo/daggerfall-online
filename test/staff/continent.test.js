// The staff's map draws Tamriel as the player's game does: the lore land the game ships, the held map's own lines cut
// at the Bay, names where the game hangs them, and the Bay's own water and regions under the game's rules.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { continentInk, continentTrace } from '../../staff/app/continent.js';
import { bayRect, placeWords, pictureToWorld } from '../../staff/app/worldFrame.js';
import { landOfWoods, bayRegions } from '../../staff/app/bayLand.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { PakFile, PAK_WIDTH, PAK_HEIGHT } from '../../src/formats/pakFile.js';
import { REGION_NAMES } from '../../src/formats/mapsTables.js';
import { regionOfPolitic } from '../../src/formats/politicRegion.js';
import { MapsFile } from '../../src/formats/mapsFile.js';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_ARENA2 = !!ARENA2 && ['WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK', 'MAPS.BSA'].every((name) => existsSync(join(ARENA2, name)));
const realSkip = HAVE_ARENA2 ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const readArena = (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
/** The walk's slices one turn of the event loop apart, so a long walk never deepens the stack. */
const turnScheduler = (run) => setImmediate(() => run(null));

afterEach(() => setTamrielTrace(null));

/** A small continent past the Bay where the authored map has open ocean: two provinces side by side, on the picture grid. */
function twoProvinceTrace() {
  const w = 320;
  const h = 200;
  const land = new Uint8Array(w * h);
  const province = new Uint8Array(w * h);
  for (let y = 140; y < 195; y++) {
    for (let x = 270; x < 315; x++) {
      land[y * w + x] = 1;
      province[y * w + x] = x < 292 ? 9 : 4;
    }
  }
  return { w, h, land, province };
}

test('a trace is drawn as the game inks it: closed land, lines cut at the Bay, names from the trace, and places named from it too', async () => {
  const trace = twoProvinceTrace();
  const ink = await continentInk(trace, { schedule: turnScheduler });
  assert.ok(ink.land.length >= 1 && ink.land.every((ring) => ring.length > 2 && ring[0].join() === ring[ring.length - 1].join()), 'the land is closed rings');
  assert.ok(ink.borders.length >= 1, 'the two provinces part along a border');
  assert.deepEqual(ink.provinces.map((province) => province.name).sort(), [provinceByKey('Imperial').name, provinceByKey('Morrowind').name].sort());
  const box = bayRect();
  for (const run of [...ink.coast, ...ink.borders])
    for (const [x, y] of run) assert.ok(!(x > box.x0 + 1e-6 && x < box.x1 - 1e-6 && y > box.y0 + 1e-6 && y < box.y1 - 1e-6), 'no line inside the Bay');
  const [worldX, worldY] = pictureToWorld(305.5, 170.5);
  assert.equal(placeWords(worldX, worldY), provinceByKey('Morrowind').name, 'a place past the Bay is named from the trace');
  setTamrielTrace(null);
  assert.equal(placeWords(worldX, worldY), 'Padomaic Ocean', 'and from the authored shape once the trace is gone');
});

test('the Bay\'s regions are drawn from POLITIC.PAK as the held map reads it: borders between land of two regions, a name at each region\'s middle', () => {
  const width = 1000;
  const height = 500;
  const land = new Uint8Array(width * height);
  for (let y = 100; y < 200; y++) for (let x = 100; x < 300; x++) land[y * width + x] = 1;
  const politic = new PakFile();
  // the file is read one column on, as MapsFile reads it: region 16 west of x 200, region 17 east of it
  for (let y = 0; y < PAK_HEIGHT; y++) for (let x = 0; x < PAK_WIDTH; x++) politic.setValue(x, y, 128 + (x - 1 < 200 ? 16 : 17));
  const regions = bayRegions({ w: width, h: height, land }, politic.encode());
  assert.equal(regions.borders.length, 1, 'one border, along x 200');
  assert.ok(regions.borders[0].every((point) => Math.abs(point.x - 200) < 1e-9));
  assert.deepEqual(regions.names.map((region) => region.name), [REGION_NAMES[16], REGION_NAMES[17]]);
  assert.ok(Math.abs(regions.names[0].x - 150) < 1e-9 && Math.abs(regions.names[1].x - 250) < 1e-9);
  assert.equal(bayRegions({ w: width, h: height, land }, null), null, 'no file, no regions');
});

test('the Bay\'s water is the game\'s one rule: the ocean line in the heights, and the ocean CLIMATE.PAK names', { skip: realSkip }, async () => {
  const { isWaterPixel } = await import('../../src/ui/overworldModel.js');
  const { WoodsFile } = await import('../../src/formats/woodsFile.js');
  const woodsBytes = readArena('WOODS.WLD');
  const climateBytes = readArena('CLIMATE.PAK');
  const bay = landOfWoods(woodsBytes, climateBytes);
  const woods = new WoodsFile();
  woods.load(woodsBytes);
  const climate = new PakFile();
  climate.load(climateBytes);
  let differ = 0;
  for (let y = 0; y < bay.h; y++) {
    for (let x = 0; x < bay.w; x++) {
      const climateValue = climate.getValue(x + 1, y);
      const water = isWaterPixel(climateValue, woods.getHeightMapValue(x, y));
      if (water === (bay.land[y * bay.w + x] === 1)) differ += 1;
    }
  }
  assert.equal(differ, 0, 'every pixel as isWaterPixel says');
  assert.ok(bay.oceanFromClimate);
});

test('the Bay\'s regions on the player\'s own files match MapsFile\'s', { skip: realSkip }, async () => {
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const maps = new MapsFile();
  maps.load(readArena('MAPS.BSA'), readArena('CLIMATE.PAK'), readArena('POLITIC.PAK'));
  const bay = landOfWoods(readArena('WOODS.WLD'), readArena('CLIMATE.PAK'));
  const regions = bayRegions(bay, readArena('POLITIC.PAK'));
  assert.ok(regions.borders.length > 40, `the Bay's borders (${regions.borders.length})`);
  assert.ok(regions.names.length > 40 && regions.names.every((region) => REGION_NAMES.includes(region.name)));
  assert.ok(regions.names.some((region) => region.name === 'Daggerfall'));
  for (const [x, y] of [[207, 213], [500, 120], [800, 300], [40, 400]]) {
    const named = regions.names.find((region) => region.name === REGION_NAMES[maps.getRegionIndexAt(x, y)]);
    if (bay.land[y * bay.w + x]) assert.ok(named, `${x},${y}'s region is named`);
  }
});

test("the page's region rule is MapsFile's, for every value POLITIC.PAK can hold", () => {
  const regionOfMapsFile = (politicIndex) => MapsFile.prototype.getRegionIndexAt.call({ getPoliticIndex: () => politicIndex }, 0, 0);
  for (let politicIndex = 0; politicIndex < 256; politicIndex++) {
    assert.equal(regionOfPolitic(politicIndex), regionOfMapsFile(politicIndex), `politic value ${politicIndex}`);
  }
  assert.deepEqual([regionOfPolitic(64), regionOfPolitic(233), regionOfPolitic(3)], [31, 16, 0], 'the sea coast, the bad value, out of range');
});

test('the page draws the lore land the game ships: nine provinces, closed coasts, no line inside the Bay, and its places named from it', async () => {
  const { LORE_LAND } = await import('../../src/world/tamriel/loreLandData.js');
  const trace = await continentTrace();
  assert.deepEqual([trace.w, trace.h], [LORE_LAND.pictureWidth, LORE_LAND.pictureHeight]);
  const ink = await continentInk(trace, { schedule: turnScheduler });
  assert.equal(ink.provinces.length, 9);
  assert.ok(ink.land.length >= 5 && ink.land.every((ring) => ring[0].join() === ring[ring.length - 1].join()), 'the coast closes into rings');
  // a point on the Bay's edge is rounded to a hundredth of a unit (continent.js pictureRound)
  const box = bayRect();
  const edge = 0.006;
  for (const run of [...ink.coast, ...ink.borders])
    for (const [x, y] of run) assert.ok(!(x > box.x0 + edge && x < box.x1 - edge && y > box.y0 + edge && y < box.y1 - edge), 'no line inside the Bay');
  for (const key of ['Morrowind', 'Skyrim', 'Elsweyr']) {
    const name = provinceByKey(key).name;
    const label = ink.provinces.find((province) => province.name === name);
    assert.ok(label, `${name} is named`);
    assert.equal(placeWords(...pictureToWorld(...label.at)), name, `${name} under its name`);
  }
  assert.ok(ink.cities.length >= 40, `the cities past the Bay (${ink.cities.length})`);
});
