// @ts-check
// The coastal towns' rects and the Eltheric isles' rects are kept across launches (world/terrain/locationRectsKept.js):
// a kept answer is the one worked out, a launch after the first works none of them out again, and a changed town, a
// pinned one, a capital or a set block variant is worked out afresh.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { locationRectReader, locationRectText, setLocationTiles, WORLD_MAP_TILE_DIM } from '../../../src/world/terrain/terrainTiles.js';
import { etherPlaceRects } from '../../../src/world/etherWatersBake.js';
import { etherTemplates, ETHER_REGION } from '../../../src/world/etherPlaces.js';
import { setWorldDataDoor } from '../../../src/formats/worldData/worldDataDoor.js';
import { setBlockVariant, NO_VARIANT } from '../../../src/systems/worldDataVariants.js';
import {
  prefetchLocationRects,
  keptEtherPlaceRects,
  packRect,
  unpackRect,
  locationRectsKey,
  _flushLocationRects,
  _resetLocationRects,
  LOCATION_RECTS_SCOPE,
} from '../../../src/world/terrain/locationRectsKept.js';
import { townBlocksFile, townMapsFile, isleTemplate, ISLE_TEMPLATES } from '../../townBlockFakes.mjs';
import { storeOf, keysOf } from '../../derivedStoreFake.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skipReal = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set or missing - real-data validation skipped' : false;

/** BLOCKS.BSA's bytes as the key stamps them: long enough for the stamp's head and tail samples. */
const BLOCKS_BYTES = new Uint8Array(70000).fill(7);

/** The fake blocks file, counting every block it is asked for: a read of zero blocks worked nothing out. */
function countingBlocks() {
  const counted = { ...townBlocksFile, reads: 0 };
  counted.getBlock = (/** @type {number} */ index) => {
    counted.reads++;
    return townBlocksFile.getBlock(index);
  };
  return counted;
}

/** A town at (region, location) made of the fake blocks. @param {number} regionIndex @param {number} locationIndex
 *  @param {string[]} blockNames */
function townAt(regionIndex, locationIndex, blockNames, extra = {}) {
  return { ...isleTemplate(5000 + locationIndex, blockNames, blockNames.length, 1), regionIndex, locationIndex, ...extra };
}

/** A rect as comparable data: its bounds and its outline's codes. @param {any} rect */
const plain = (rect) => ({ ...rect, ...(rect.shape ? { shape: [...rect.shape] } : {}) });

/** A launch: the record fetched from `store` and a new reader over `blocks`. @param {any} store @param {any} blocks */
async function launch(store, blocks) {
  _resetLocationRects();
  await prefetchLocationRects({ blocksBytes: BLOCKS_BYTES, serving: 'open', store });
  return locationRectReader(townMapsFile, blocks);
}

test('kept rects: a rect and its outline come back as setLocationTiles answered them', () => {
  const tilemap = () => new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM);
  for (const template of [...ISLE_TEMPLATES.towns, ...ISLE_TEMPLATES.havens, ...ISLE_TEMPLATES.ruins]) {
    const rect = setLocationTiles(template, townMapsFile, townBlocksFile, tilemap());
    assert.ok(rect.shape?.some(Boolean), `${template.name} draws an outline`);
    assert.deepEqual(plain(unpackRect(packRect(rect))), plain(rect), template.name);
    assert.ok(packRect(rect).outline.codes.length < rect.shape.length, 'only the outline\'s box is kept');
  }
  const bare = { xMin: 3, xMax: 9, yMin: -2, yMax: Infinity };
  assert.deepEqual(unpackRect(packRect(bare)), bare, 'a rect with no outline');
  const empty = { xMin: 1, xMax: 2, yMin: 3, yMax: 4, shape: new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM) };
  assert.deepEqual(plain(unpackRect(packRect(empty))), plain(empty), 'an outline that marks no tile');
});

test('kept rects: a town worked out once is kept, and the next launch reads it from the record with no block read', async () => {
  const store = storeOf();
  // a town of the Bay's and one past it (region 61): the record keys a town by what it reads, wherever it stands
  const towns = [townAt(17, 4, ['A.RMB', 'B.RMB']), townAt(17, 9, ['B.RMB']), townAt(61, 3, ['A.RMB'])];
  const first = countingBlocks();
  const reader = await launch(store, first);
  const worked = towns.map((town) => plain(reader(town)));
  assert.ok(first.reads > 0, 'the first launch works the towns out');
  await _flushLocationRects();
  assert.deepEqual(keysOf(store, LOCATION_RECTS_SCOPE), [locationRectsKey(BLOCKS_BYTES, 'open')]);
  const next = countingBlocks();
  const kept = await launch(store, next);
  assert.deepEqual(towns.map((town) => plain(kept(town))), worked);
  assert.equal(next.reads, 0, 'the next launch reads no block');
  _resetLocationRects();
});

test('kept rects: a changed town is worked out again; a pinned town, a capital and a set block variant are never kept', async () => {
  const store = storeOf();
  const town = townAt(17, 4, ['A.RMB', 'B.RMB']);
  await launch(store, countingBlocks()).then((reader) => reader(town));
  await _flushLocationRects();
  const blocks = countingBlocks();
  await launch(store, blocks);
  // a reader holds the blocks it read, so each read here is a new reader's: its block reads are its own
  const readsOf = (/** @type {any} */ location) => {
    blocks.reads = 0;
    const rect = locationRectReader(townMapsFile, blocks)(location);
    return { rect, reads: blocks.reads };
  };
  for (const changed of [
    townAt(17, 4, ['B.RMB', 'A.RMB']),
    { ...town, mapTableData: { ...town.mapTableData, mapId: 77 } },
    { ...town, mapTableData: { ...town.mapTableData, locationType: 0 } },
    { ...town, outline: { walled: true } },
  ]) {
    const { rect, reads } = readsOf(changed);
    assert.deepEqual(plain(rect), plain(setLocationTiles(changed, townMapsFile, townBlocksFile, new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM))));
    assert.ok(reads > 0, 'a town that reads otherwise is worked out');
  }
  // a 1 x 1 town on a CUST block stands at its own tiles in the pixel, whatever name the maps file reads it as
  const namedA = { getRmbBlockName: () => 'A.RMB' };
  assert.notEqual(locationRectText(townAt(17, 4, ['CUSTA.RMB']), namedA), locationRectText(townAt(17, 4, ['A.RMB']), namedA));
  const isWorkedOutEachTime =(/** @type {any} */ location) => readsOf(location).reads > 0 && readsOf(location).reads > 0;
  assert.ok(isWorkedOutEachTime({ ...town, capital: { rim: null } }), 'a capital');
  setBlockVariant('A.RMB', '_v');
  try {
    assert.ok(isWorkedOutEachTime(town), 'a set block variant');
  } finally {
    setBlockVariant('A.RMB', NO_VARIANT);
  }
  setWorldDataDoor({ locationPinned: (/** @type {number} */ region, /** @type {number} */ location) => region === 17 && location === 4, noteReadingLocation() {} });
  try {
    assert.ok(isWorkedOutEachTime(town), 'a pinned town is read through the door');
  } finally {
    setWorldDataDoor(null);
  }
  assert.equal(readsOf(town).reads, 0, 'the town as it was is still kept');
  _resetLocationRects();
});

test('kept isles: the isles\' answer comes back while every template reads as it did, and is worked out when one changes or a pin reads past it', async () => {
  const store = storeOf();
  const isleReader = (/** @type {any} */ blocks) => locationRectReader(townMapsFile, blocks, { regionIndex: ETHER_REGION, locationIndex: -1000 });
  await launch(store, countingBlocks());
  const worked = keptEtherPlaceRects(ISLE_TEMPLATES, isleReader(countingBlocks()));
  assert.deepEqual(worked, etherPlaceRects(ISLE_TEMPLATES, isleReader(townBlocksFile)));
  await _flushLocationRects();
  const blocks = countingBlocks();
  await launch(store, blocks);
  assert.deepEqual(keptEtherPlaceRects(ISLE_TEMPLATES, isleReader(blocks)), worked);
  assert.equal(blocks.reads, 0, 'no template is read');
  const changed = { ...ISLE_TEMPLATES, ruins: [isleTemplate(904, ['A.RMB'], 1, 1)] };
  assert.deepEqual(keptEtherPlaceRects(changed, isleReader(blocks)), etherPlaceRects(changed, isleReader(townBlocksFile)));
  assert.ok(blocks.reads > 0, 'a changed template is worked out');
  setWorldDataDoor({ locationPinned: (/** @type {number} */ region) => region === ETHER_REGION, noteReadingLocation() {} });
  try {
    blocks.reads = 0;
    keptEtherPlaceRects(changed, isleReader(blocks));
    keptEtherPlaceRects(changed, isleReader(blocks));
    assert.ok(blocks.reads > 0, 'a pinned walk is read through the door each time');
  } finally {
    setWorldDataDoor(null);
  }
  _resetLocationRects();
});

test('kept rects: a record under new blocks or another serving is not read and sweeps the last, and no record is held without an archive', async () => {
  const town = townAt(17, 4, ['A.RMB', 'B.RMB']);
  /** A launch under these blocks that reads the town and stores it, answering its block reads. */
  const keepTownUnder = async (/** @type {any} */ store, /** @type {Uint8Array} */ blocksBytes, /** @type {string} */ serving) => {
    _resetLocationRects();
    await prefetchLocationRects({ blocksBytes, serving, store });
    const blocks = countingBlocks();
    locationRectReader(townMapsFile, blocks)(town);
    await _flushLocationRects();
    return blocks.reads;
  };
  for (const [bytes, serving] of /** @type {const} */ ([[new Uint8Array(70000).fill(9), 'open'], [BLOCKS_BYTES, 'closed']])) {
    const store = storeOf();
    await keepTownUnder(store, BLOCKS_BYTES, 'open');
    assert.ok((await keepTownUnder(store, bytes, serving)) > 0, 'the town kept under the last blocks is worked out under these');
    assert.deepEqual(keysOf(store, LOCATION_RECTS_SCOPE), [locationRectsKey(bytes, serving)]);
  }
  const store = storeOf();
  _resetLocationRects();
  assert.equal(await prefetchLocationRects({ blocksBytes: null, serving: 'open', store }), false);
  const blocks = countingBlocks();
  locationRectReader(townMapsFile, blocks)(town);
  locationRectReader(townMapsFile, blocks)(town);
  assert.ok(blocks.reads >= 2, 'with no record every read works the town out');
  _resetLocationRects();
});

test('kept rects: the Bay\'s coastal towns and the isles off MAPS.BSA, the town packs on, come back as worked out', { skip: skipReal }, async () => {
  const R = (/** @type {string} */ path) => import(new URL(`../../../src/${path}`, import.meta.url).href);
  const W = await R('formats/worldData/worldDataReplacement.js');
  const { MapsFile } = await R('formats/mapsFile.js');
  const { BlocksFile } = await R('formats/blocksFile.js');
  const { openWorldDataPack } = await R('formats/worldData/worldDataPack.js');
  const { setValue } = await R('systems/settings/settings.js');
  const { gunzipSync } = await import('node:zlib');
  const bytes = (/** @type {string} */ file) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), file)));
  const blocks = new BlocksFile();
  blocks.load(bytes('BLOCKS.BSA'));
  W.installWorldDataReplacement();
  W.bindWorldDataBlocks(blocks);
  setValue('Enhancements', 'AssetInjection', 'True');
  for (const [vendor, priority] of /** @type {const} */ ([['beautiful-villages', 10], ['beautiful-cities', 20]])) {
    const pack = JSON.parse(gunzipSync(readFileSync(new URL(`../../../vendor/${vendor}/WorldDataPack/${vendor}.pack.json.gz`, import.meta.url))).toString('utf8'));
    W.registerWorldDataPack(openWorldDataPack(pack, { blocks }), () => true, { priority });
  }
  W.latchWorldDataDoor();
  W.quietLocationOverrides(true);
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  // BAY-OWN: towns as MAPS.BSA and the packs serve them, a few of each of the Bay's regions
  const towns = [];
  const classic = [];
  for (let region = 0; region < maps.regionCount; region++) {
    const count = maps.getRegion(region)?.locationCount ?? 0;
    for (let location = 0; location < count && location < 12; location++) {
      const town = maps.getLocation(region, location);
      if (town?.exterior?.exteriorData) towns.push(town);
      if (location < maps.baseLocationCount(region)) classic.push(maps.readClassicLocation(region, location));
    }
  }
  const templates = etherTemplates(classic.filter(Boolean));
  const store = storeOf();
  _resetLocationRects();
  const worked = towns.map((town) => plain(locationRectReader(maps, blocks)(town)));
  const isles = etherPlaceRects(templates, locationRectReader(maps, blocks, { regionIndex: ETHER_REGION, locationIndex: -1000 }));
  for (let pass = 0; pass < 2; pass++) {
    _resetLocationRects();
    await prefetchLocationRects({ blocksBytes: blocks.bytes, serving: W.worldDataBlocksServing(), store });
    const reader = locationRectReader(maps, blocks);
    assert.deepEqual(towns.map((town) => plain(reader(town))), worked, pass ? 'kept' : 'worked out with the keeper on');
    const isleReader = locationRectReader(maps, blocks, { regionIndex: ETHER_REGION, locationIndex: -1000 });
    assert.deepEqual(keptEtherPlaceRects(templates, isleReader), isles, pass ? 'the isles kept' : 'the isles worked out');
    await _flushLocationRects();
  }
  assert.ok(towns.length > 100 && templates.towns.length > 0 && templates.ruins.length > 0, 'towns and isles were read');
  _resetLocationRects();
});
