// A road's way into a farming town keeps to the lanes between its fields (world/townGates.js townWayBlocks: a field's
// crops at a model's cost), on the player's own files with Beautiful Villages and Cities as the game registers them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync } from 'node:zlib';

const ARENA2 = process.env.ARENA2_PATH;
const ROOT = new URL('../../../', import.meta.url);
const have = !!ARENA2 && existsSync(join(ARENA2, 'BLOCKS.BSA'));

test('WAYS-IN on ARENA2, Beautiful Cities\' Moorwing Court: every tile its fields sow costs a way as a model does, and no road the pixel lays in the town stands on one - the ways in run its lanes (mutants: the fields uncosted)', { skip: !have && 'no ARENA2', timeout: 600000 }, async () => {
  const R = (p) => import(new URL(`src/${p}`, ROOT).href);
  const W = await R('formats/worldData/worldDataReplacement.js');
  const { MapsFile, longitudeLatitudeToMapPixel } = await R('formats/mapsFile.js');
  const { BlocksFile } = await R('formats/blocksFile.js');
  const { WoodsFile } = await R('formats/woodsFile.js');
  const { installTownOutline } = await R('world/townOutline.js');
  const walls = await R('world/townWalls.js');
  const { townGateRoads, townWayBlocks } = await R('world/townGates.js');
  const { GATE_BLOCK } = await R('world/road/gateRoads.js');
  const { setLocationTiles, getLocationTerrainTileOrigin } = await R('world/terrain/terrainTiles.js');
  const { generatePixelTerrain } = await R('world/terrain/terrainGen.js');
  const { townFieldTiles, registerFlatField } = await R('world/townShape.js');
  const { TOWN_CROP_FIELDS } = await R('world/townStandIns.js');
  const { setValue } = await R('systems/settings/settings.js');
  const { openWorldDataPack } = await R('formats/worldData/worldDataPack.js');
  const bytes = (f) => new Uint8Array(readFileSync(join(ARENA2, f)));
  const vendor = (f) => new Uint8Array(readFileSync(new URL(`vendor/roads-hazelnut/${f}`, ROOT)));
  const roadsB = vendor('roadData.bytes'), tracksB = vendor('trackData.bytes');
  walls.setTownWallPaths(walls.townWallPathsReader({ bay: () => ({ roads: roadsB, tracks: tracksB }) }));
  const blocks = new BlocksFile(); blocks.load(bytes('BLOCKS.BSA'));
  W.installWorldDataReplacement(); W.bindWorldDataBlocks(blocks);
  setValue('Enhancements', 'AssetInjection', 'True');
  for (const [v, priority] of [['beautiful-villages', 10], ['beautiful-cities', 20]]) {
    const pack = JSON.parse(gunzipSync(readFileSync(new URL(`vendor/${v}/WorldDataPack/${v}.pack.json.gz`, ROOT))).toString('utf8'));
    W.registerWorldDataPack(openWorldDataPack(pack, { blocks }), () => true, { priority });
  }
  W.latchWorldDataDoor(); W.quietLocationOverrides(true);
  installTownOutline();
  for (const [id, spec] of Object.entries(TOWN_CROP_FIELDS)) registerFlatField(Number(id), spec);   // as the game's stand-ins register them
  const maps = new MapsFile(); maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK')); maps.autoDiscard = false;
  const woods = new WoodsFile(); woods.load(bytes('WOODS.WLD'));
  let loc = null;
  for (let r = 0; r < maps.regionCount && !loc; r++) { const reg = maps.getRegion(r); for (let l = 0; reg && l < reg.locationCount && !loc; l++) { const c = maps.getLocation(r, l); if (c?.name === 'Moorwing Court') loc = c; } }
  assert.ok(loc, 'the manor on the map');
  const p = longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
  const tm = new Uint8Array(128 * 128), rect = setLocationTiles(loc, maps, blocks, tm);
  rect.gateRoads = townGateRoads(loc, maps, blocks);
  rect.wayBlocks = townWayBlocks(loc, maps, blocks);
  // the fields in the pixel's tiles: the location's origin plus each block's tile
  const ed = loc.exterior.exteriorData, fields = townFieldTiles(ed.width, ed.height, (bx, by) => blocks.getBlockByName(ed.blockNames[by * ed.width + bx])?.rmbBlock ?? null);
  assert.ok(fields, 'the farm sows fields');
  const sown = [];
  const side = ed.width * 16;
  const o = getLocationTerrainTileOrigin(loc);
  for (let i = 0; i < fields.length; i++) if (fields[i]) sown.push(o.x + (i % side) + (o.y + Math.floor(i / side)) * 128);
  assert.ok(sown.length > 200, `its fields many tiles (${sown.length})`);
  for (const t of sown) assert.ok(rect.wayBlocks[t] === GATE_BLOCK.soft || rect.wayBlocks[t] === GATE_BLOCK.hard, `a field's tile costs a way (${t % 128}, ${Math.floor(t / 128)})`);
  const job = generatePixelTerrain({ woods, px: p.x, py: p.y, tilemap: tm, locationRect: rect, hasLocation: true, climateType: 0, roads: { roads: roadsB, tracks: tracksB, smooth: true } });
  const onField = sown.filter((t) => job.townGround?.[t] && job.paths?.[t]);
  assert.deepEqual(onField.map((t) => [t % 128, Math.floor(t / 128)]), [], 'no road laid over a field');
});
