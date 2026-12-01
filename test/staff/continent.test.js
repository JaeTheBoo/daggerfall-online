// The staff's map draws Tamriel as the player's game does: the trace the game kept in this browser, read without
// making anything, the held map's own lines cut at the Bay, names where the game hangs them, and the Bay's own
// water and regions under the game's rules.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { readKeptTrace, continentInk, toPicture } from '../../staff/app/continent.js';
import { bayRect, placeWords, pictureToWorld } from '../../staff/app/worldFrame.js';
import { landOfWoods, bayRegions, GAME_DB } from '../../staff/app/bayLand.js';
import { BOOT_DB, BOOT_STORE, BOOT_CACHE_VERSION, traceSum } from '../../src/world/tamriel/tamrielBootRecord.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { PakFile, PAK_WIDTH, PAK_HEIGHT } from '../../src/formats/pakFile.js';
import { REGION_NAMES } from '../../src/formats/mapsTables.js';
import { regionOfPolitic } from '../../src/formats/politicRegion.js';
import { MapsFile } from '../../src/formats/mapsFile.js';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_ARENA2 = !!ARENA2 && ['TMAP00I0.IMG', 'TAMRIEL2.IMG', 'MAP.PAL', 'WOODS.WLD', 'CLIMATE.PAK', 'POLITIC.PAK', 'MAPS.BSA'].every((name) => existsSync(join(ARENA2, name)));
const realSkip = HAVE_ARENA2 ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const readArena = (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
/** The walk's slices one turn of the event loop apart, so a long walk never deepens the stack. */
const turnScheduler = (run) => setImmediate(() => run(null));

afterEach(() => setTamrielTrace(null));

/** A kept record as the boot writes it (tamrielBootCache.js keepTrace). */
function keptRecord(key, trace, { breakSum = false } = {}) {
  const record = { key, w: trace.w, h: trace.h, land: trace.land, province: trace.province, relief: null };
  return { ...record, sum: traceSum(record) + (breakSum ? 1 : 0) };
}

/** An IndexedDB stand-in: `databases` maps a name to its stores' records; a database not there asks for an upgrade. */
function fakeIndexedDb(databases) {
  const opened = { upgradesAborted: 0, closed: 0 };
  const later = (fn) => queueMicrotask(fn);
  const reply = (result) => {
    const request = { result: undefined, onsuccess: null, onerror: null };
    later(() => {
      request.result = result;
      request.onsuccess?.();
    });
    return request;
  };
  const idb = {
    open(name) {
      const request = { result: undefined, transaction: null, onsuccess: null, onerror: null, onblocked: null, onupgradeneeded: null };
      later(() => {
        const stores = databases[name];
        if (!stores) {
          request.transaction = { abort: () => (opened.upgradesAborted += 1) };
          request.onupgradeneeded?.();
          request.onerror?.();
          return;
        }
        request.result = {
          close: () => (opened.closed += 1),
          transaction: (storeName) => ({
            objectStore: () => ({
              getAllKeys: () => reply(Object.keys(stores[storeName] ?? {})),
              get: (key) => reply(stores[storeName]?.[key]),
            }),
          }),
        };
        request.onsuccess?.();
      });
      return request;
    },
  };
  return { idb, opened };
}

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

test('the kept trace is read newest whole record first, the fits beside it are no trace, and a broken record is passed over', async () => {
  const trace = twoProvinceTrace();
  const newest = `tamriel-boot:v${BOOT_CACHE_VERSION + 1}:a:b:c:none`;
  const current = `tamriel-boot:v${BOOT_CACHE_VERSION}:a:b:c:none`;
  const older = `tamriel-boot:v${BOOT_CACHE_VERSION - 1}:a:b:c:none`;
  const smaller = { ...trace, land: trace.land.slice(), province: trace.province.slice() };
  smaller.land[0] = 1;
  const { idb, opened } = fakeIndexedDb({
    [BOOT_DB]: {
      [BOOT_STORE]: {
        [newest]: keptRecord(newest, trace, { breakSum: true }),
        [`${current}:fits`]: { key: current, fits: [] },
        [current]: keptRecord(current, trace),
        [older]: keptRecord(older, smaller),
      },
    },
  });
  const read = await readKeptTrace(idb);
  assert.ok(read, 'a whole record is found');
  assert.equal(read.land[0], 0, 'the current version, not the older one, and not the newer one whose checksum fails');
  assert.deepEqual([read.w, read.h], [320, 200]);
  assert.equal(opened.closed, 1, 'the store is let go');
});

test('with no kept continent the page makes nothing and draws the sketch', async () => {
  const { idb, opened } = fakeIndexedDb({});
  assert.equal(await readKeptTrace(idb), null);
  assert.equal(opened.upgradesAborted, 1, 'the database the page found missing is never made');
  assert.equal(await readKeptTrace(null), null);
  const { idb: empty } = fakeIndexedDb({ [BOOT_DB]: { [BOOT_STORE]: {} } });
  assert.equal(await readKeptTrace(empty), null);
});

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

test('on the player\'s own pictures the page draws the game\'s own lines and hangs the names where the game does', { skip: realSkip }, async () => {
  const { ImgFile } = await import('../../src/formats/imgFile.js');
  const { DFPalette } = await import('../../src/formats/dfPalette.js');
  const { traceTamrielPicture, paletteReader } = await import('../../src/ui/tamrielTrace.js');
  const { tracedChains } = await import('../../src/ui/tamrielInk.js');
  const picture = new ImgFile();
  picture.load(readArena('TMAP00I0.IMG'), 'TMAP00I0.IMG');
  const palette = new DFPalette();
  palette.load(readArena('MAP.PAL'), 'MAP.PAL');
  const picker = new ImgFile();
  picker.load(readArena('TAMRIEL2.IMG'), 'TAMRIEL2.IMG');
  const trace = traceTamrielPicture(picker.getDFBitmap(), picture.getDFBitmap(), paletteReader(palette));
  const ink = await continentInk(trace, { schedule: turnScheduler });
  const game = tracedChains(trace);
  assert.equal(ink.provinces.length, 9);
  assert.deepEqual(ink.provinces.map((province) => province.at), game.labels.map((label) => [label.px, label.py]), 'the names hang where the held map hangs them');
  assert.ok(ink.land.length >= 5 && ink.land.every((ring) => ring[0].join() === ring[ring.length - 1].join()), 'the coast closes into rings');
  const gameBorderPoints = new Set(game.borders.flat().map((point) => toPicture([point]).flat().join()));
  const pageBorderPoints = ink.borders.flat().map((point) => point.join());
  const shared = pageBorderPoints.filter((point) => gameBorderPoints.has(point)).length;
  assert.ok(shared / pageBorderPoints.length > 0.8, `the borders are the held map's own (${shared} of ${pageBorderPoints.length})`);
  const [worldX, worldY] = pictureToWorld(...ink.provinces.find((province) => province.name === provinceByKey('Morrowind').name).at);
  assert.equal(placeWords(worldX, worldY), provinceByKey('Morrowind').name);
});

test("the page's region rule is MapsFile's, for every value POLITIC.PAK can hold", () => {
  const regionOfMapsFile = (politicIndex) => MapsFile.prototype.getRegionIndexAt.call({ getPoliticIndex: () => politicIndex }, 0, 0);
  for (let politicIndex = 0; politicIndex < 256; politicIndex++) {
    assert.equal(regionOfPolitic(politicIndex), regionOfMapsFile(politicIndex), `politic value ${politicIndex}`);
  }
  assert.deepEqual([regionOfPolitic(64), regionOfPolitic(233), regionOfPolitic(3)], [31, 16, 0], 'the sea coast, the bad value, out of range');
});

test("the staff site traces Tamriel from the chosen folder as the game does: the same land and the same provinces", { skip: realSkip }, async () => {
  const { traceOfPictures, continentTrace } = await import('../../staff/app/continent.js');
  const { preloadTamrielTrace } = await import('../../src/ui/tamrielTrace.js');
  const { DFPalette } = await import('../../src/formats/dfPalette.js');
  const { keepMapFiles, CONTINENT_FILES } = await import('../../staff/app/arena2Pick.js');
  const { memoryIdb } = await import('../memoryIdb.mjs');
  const files = new Map(CONTINENT_FILES.map((name) => [name, readArena(name)]));
  const mine = traceOfPictures(files);
  const artPalette = new DFPalette();
  artPalette.load(readArena('ART_PAL.COL'), 'ART_PAL.COL');
  const games = await preloadTamrielTrace({ fetchBytes: async (name) => readArena(name), palette: artPalette, relief: false, indexedDBRef: null });
  assert.deepEqual([mine.w, mine.h], [games.w, games.h]);
  assert.ok(mine.land.some(Boolean), 'there is land');
  assert.deepEqual(mine.land, games.land, "the game's own land");
  assert.deepEqual(mine.province, games.province, "the game's own provinces");
  assert.equal(traceOfPictures(new Map([...files, ['MAP.PAL', null]])), null, 'a missing file is no trace');

  // kept by the picker in the site's own store, the map finds them where the game's own trace is not readable: on the
  // staff site the game's own stores are another site's, so opening them fails
  const staffSite = (inner) => ({
    open: (name) => {
      if (name !== BOOT_DB && name !== GAME_DB) return inner.open(name);
      const request = {};
      setTimeout(() => request.onerror?.(), 0);
      return request;
    },
  });
  const idb = memoryIdb();
  await keepMapFiles(idb, new Map([...files].map(([name, bytes]) => [name, bytes.slice().buffer])));
  const found = await continentTrace({ idb: staffSite(idb), location: { hostname: 'staff.beta.daggerfalljs.dev' } });
  assert.deepEqual(found?.land, games.land);
  const nothingChosen = memoryIdb();
  await keepMapFiles(nothingChosen, new Map());
  assert.equal(await continentTrace({ idb: staffSite(nothingChosen), location: { hostname: 'staff.beta.daggerfalljs.dev' } }), null, 'nothing chosen: the sketch');
});
