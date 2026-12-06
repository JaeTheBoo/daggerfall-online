// The carriage stops at the city gates (src/world/carriageStops.js): the stop's records in each gate's frame, the layer
// that lays them on every gate file the door serves and on Daggerfall's own gate blocks behind a closed door, and, with
// the game's files, a stop clear of every model and flat in all 60 gate files a walled city can stand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import zlib from 'node:zlib';

import {
  stopRecords, carriageRecordsOf, hasCarriageGate, layGateRecords, installCarriageStops, GATE_FRAMES, STOP_LAYOUT,
  STOP_SPRITES, RIGHT_SIDE_GATE_FILES, COMPACT_GATE_FILES, CARRIAGE_GATE_FILE,
} from '../../src/world/carriageStops.js';
import { CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVER_FLAT } from '../../src/systems/travel/carriageDriver.js';
import { WAGON_MODEL_ID, HITCHED_HORSE_LOCAL_Z } from '../../src/systems/horse/horseCartLaw.js';
import {
  registerWorldDataAsset, installWorldDataReplacement, bindWorldDataBlocks, _resetWorldDataReplacement,
  getDFBlockReplacementData, blockFromJson, latchWorldDataDoor,
} from '../../src/formats/worldData/worldDataReplacement.js';
import { blockToDfuJson } from '../../src/formats/worldData/worldDataJson.js';
import { setValue, resetToDefaults } from '../../src/systems/settings/settings.js';
import { layoutRmbBlock } from '../../src/world/rmbLayout.js';
import { trs, transformPoint } from '../../src/world/mat4.js';
import { GLOBAL_SCALE } from '../../src/world/meshReader.js';
import { ROTATION_DIVISOR, RMB_DIMENSION } from '../../src/formats/blocksFile.js';
import { recordToBlockMetres, planeToFrame } from '../../src/world/rmbRecordSpace.js';
import { segmentDistance } from '../../src/world/segment.js';
import { egFragInPoly as pointInPolygon } from '../../src/net/eliteGates/egFragLaw.js';
import { tinyRmb, fakeBlocks } from '../wd3Fakes.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_ARENA2 = !!ARENA2 && existsSync(join(ARENA2, 'BLOCKS.BSA')) && existsSync(join(ARENA2, 'ARCH3D.BSA'));
const GATES = Object.keys(GATE_FRAMES);

/** A record's place in its gate's frame: [along (right of a traveller walking out), out (away from town)] metres. */
const inFrame = (gate, record) => planeToFrame(GATE_FRAMES[gate], ...recordToBlockMetres(record));
/** Asserts each number of `actual` lies within 5 cm of the same place in `expected`. */
const assertClose = (actual, expected, label) =>
  actual.forEach((value, index) => assert.ok(Math.abs(value - expected[index]) < 0.05, `${label}: ${actual} against ${expected}`));

test('carriage stop: at each gate a carriage facing out of town, its horse between the shafts, and a driver of the carriage drivers beside it, on the road\'s left', () => {
  for (const gate of GATES) {
    const records = stopRecords(gate);
    const [carriage] = records.Misc3dObjectRecords;
    const [horse, driver] = records.MiscFlatObjectRecords;
    assert.equal(carriage.ModelIdNum, WAGON_MODEL_ID);
    assert.equal(carriage.ModelId, String(WAGON_MODEL_ID));
    assertClose(inFrame(gate, carriage), STOP_LAYOUT.carriage, `${gate} carriage`);
    assertClose(inFrame(gate, horse), STOP_LAYOUT.horse, `${gate} horse`);
    assertClose(inFrame(gate, driver), STOP_LAYOUT.driver, `${gate} driver`);
    // DFU turns a record by -YRotation (2048 a turn), and the wagon's front is its own +z: it faces the gate's outward normal
    const headingRadians = (-carriage.YRotation * Math.PI) / 1024;
    assertClose([Math.sin(headingRadians), Math.cos(headingRadians)], GATE_FRAMES[gate].out, `${gate} facing`);
    assert.ok(Math.abs(STOP_LAYOUT.horse[1] - STOP_LAYOUT.carriage[1] - HITCHED_HORSE_LOCAL_Z) < 1e-9, 'the horse stands at the wagon\'s own hitch');
    assert.deepEqual([horse.TextureArchive, horse.TextureRecord, horse.FactionID], [STOP_SPRITES.brownHorse.archive, STOP_SPRITES.brownHorse.record, 0]);
    assert.deepEqual([driver.TextureArchive, driver.TextureRecord, driver.FactionID], [CARRIAGE_DRIVER_FLAT.archive, CARRIAGE_DRIVER_FLAT.record, CARRIAGE_DRIVERS_FACTION_ID]);
    assert.ok(inFrame(gate, carriage)[0] < 0 && inFrame(gate, driver)[0] < 0, `${gate}: on the road's left`);
    // the stand's dressing: the road sign, the lantern, the hay, the second horse and the pump, each a sprite on the left
    const dressing = records.MiscFlatObjectRecords.slice(2);
    assert.deepEqual(dressing.map((flat) => `${flat.TextureArchive}.${flat.TextureRecord}`), ['roadSign', 'lanternPost', 'hay', 'greyHorse', 'waterPump'].map((name) => `${STOP_SPRITES[name].archive}.${STOP_SPRITES[name].record}`));
    for (const flat of dressing) assert.ok(inFrame(gate, flat)[0] < 0 && flat.FactionID === 0, `${gate}: dressing on the road's left, nobody to talk to`);
  }
  assert.equal(stopRecords('WALLAA08.RMB').Misc3dObjectRecords[0].XPos, stopRecords('wallaa08').Misc3dObjectRecords[0].XPos, 'a block\'s name or the gate\'s, any case');
  assert.equal(stopRecords('FARMAA00'), null, 'no gate, no stop');
});

test('carriage stop: on the right it is the left\'s mirror, and a city past the Bay or a capital takes the left\'s records to move', () => {
  for (const gate of GATES) {
    const left = stopRecords(gate), right = stopRecords(gate, { rightSide: true });
    const leftAt = inFrame(gate, left.Misc3dObjectRecords[0]), rightAt = inFrame(gate, right.Misc3dObjectRecords[0]);
    assertClose(rightAt, [-leftAt[0], leftAt[1]], `${gate} mirrored`);
    assert.equal(right.Misc3dObjectRecords[0].YRotation, left.Misc3dObjectRecords[0].YRotation, 'still facing out');
    assert.deepEqual(carriageRecordsOf(`${gate}.RMB`), left);
  }
  assert.equal(carriageRecordsOf('TEMPAA00.RMB'), null);
  for (const name of RIGHT_SIDE_GATE_FILES) assert.match(name, CARRIAGE_GATE_FILE);
  for (const name of COMPACT_GATE_FILES) assert.match(name, CARRIAGE_GATE_FILE);
  const compact = stopRecords('WALLAA10', { compact: true }).MiscFlatObjectRecords, full = stopRecords('WALLAA10').MiscFlatObjectRecords;
  assert.deepEqual(compact, full.slice(0, compact.length), 'a compact stand is the full one without its back dressing');
  assert.equal(full.length - compact.length, 3, 'the hay, the second horse and the pump');
});

test('carriage stop: a town stands one where a block of its grid is a gate block, Beautiful Cities\' composites included', () => {
  const town = (...blockNames) => ({ exterior: { exteriorData: { blockNames } } });
  assert.ok(hasCarriageGate(town('TVRNAS00.RMB', 'WALLAA10.RMB')));
  assert.ok(hasCarriageGate(town('WALLAA08.FARMAA00.RMB')));
  assert.ok(!hasCarriageGate(town('TVRNAS00.RMB', 'FARMAA00.RMB')));
  assert.ok(!hasCarriageGate(null));
});

test('carriage stop: laid onto a served file as a new document - the served one untouched, the block\'s own records first', () => {
  const served = { RmbBlock: { Misc3dObjectRecords: [{ ModelIdNum: 446 }], MiscFlatObjectRecords: [] } };
  const laid = layGateRecords(served, stopRecords('WALLAA09'));
  assert.equal(served.RmbBlock.Misc3dObjectRecords.length, 1);
  assert.deepEqual(laid.RmbBlock.Misc3dObjectRecords.map((record) => record.ModelIdNum), [446, WAGON_MODEL_ID]);
  assert.equal(laid.RmbBlock.MiscFlatObjectRecords.length, stopRecords('WALLAA09').MiscFlatObjectRecords.length);
  assert.equal(layGateRecords(served, null), served);
  assert.equal(layGateRecords({ Name: 'x' }, stopRecords('WALLAA09')).Name, 'x');
});

/** The door over one classic gate block at index 5 and an ordinary block at index 6, with the stop's layer on it. */
function doorWithGate({ open }) {
  resetToDefaults();
  setValue('Enhancements', 'AssetInjection', open ? 'True' : 'False');
  _resetWorldDataReplacement();
  bindWorldDataBlocks(fakeBlocks(tinyRmb(5, 'WALLAA08.RMB'), tinyRmb(6, 'FARMAA00.RMB')));
  installWorldDataReplacement();
  latchWorldDataDoor();
  assert.ok(installCarriageStops());
}

test('carriage stop: Daggerfall\'s own gate block carries it whatever Replace Game Artwork says - and no other block does', (t) => {
  t.after(() => { _resetWorldDataReplacement(); resetToDefaults(); });
  for (const open of [false, true]) {
    doorWithGate({ open });
    const block = getDFBlockReplacementData(5, 'WALLAA08.RMB');
    assert.ok(block, `door ${open ? 'open' : 'closed'}: the gate block is served`);
    const classic = tinyRmb(5, 'WALLAA08.RMB').rmbBlock;
    assert.deepEqual(block.rmbBlock.misc3dObjectRecords.map((record) => record.modelIdNum), [...classic.misc3dObjectRecords.map((record) => record.modelIdNum), WAGON_MODEL_ID]);
    const stand = stopRecords('WALLAA08').MiscFlatObjectRecords;
    assert.deepEqual(block.rmbBlock.miscFlatObjectRecords.slice(-stand.length).map((record) => record.factionID), stand.map((record) => record.FactionID), 'the stand\'s sprites after the block\'s own, its driver among them');
    assert.ok(stand.some((record) => record.FactionID === CARRIAGE_DRIVERS_FACTION_ID));
    assert.equal(block.rmbBlock.subRecords.length, classic.subRecords.length, 'the block\'s own buildings stand as they were');
    assert.equal(getDFBlockReplacementData(5, 'WALLAA08.RMB'), block, 'built once');
    assert.equal(getDFBlockReplacementData(6, 'FARMAA00.RMB'), null, 'a block no layer matches is Daggerfall\'s, unserved');
  }
});

test('carriage stop: a town mod\'s gate file carries it too, once, and on the right where the left is the file\'s own ground', (t) => {
  t.after(() => { _resetWorldDataReplacement(); resetToDefaults(); });
  doorWithGate({ open: true });
  const modGate = blockToDfuJson(tinyRmb(5, 'WALLAA08.RMB'));
  registerWorldDataAsset('WALLAA08.RMB.json', modGate, () => true, { vendor: 'beautiful-cities' });
  const block = getDFBlockReplacementData(5, 'WALLAA08.RMB');
  assert.equal(block.rmbBlock.misc3dObjectRecords.filter((record) => record.modelIdNum === WAGON_MODEL_ID).length, 1);
  assert.equal(modGate.RmbBlock.Misc3dObjectRecords.length, 1, 'the mod\'s file is never edited');
  const leftDriver = stopRecords('WALLAA10').MiscFlatObjectRecords[1], rightDriver = stopRecords('WALLAA10', { rightSide: true }).MiscFlatObjectRecords[1];
  assert.notEqual(leftDriver.XPos, rightDriver.XPos);
  assert.ok(RIGHT_SIDE_GATE_FILES.has('WALLAA10.TVRNAS00.RMB.json'));
});

// ---- with the game's files: every gate file a walled city can stand, the stop clear of its ground ----

/** Half a flat's square footprint on the ground, metres. */
const FLAT_HALF_WIDTH = 0.4;

/**
 * What stands on a block's ground, as polygons in the block's metres (x, z): each model face that reaches below 3 m,
 * and each flat as a 0.8 m square. Each polygon is `{ what, points }`, `what` naming it for a failure message.
 */
function groundOf(block, arch) {
  const polygonsByModel = new Map(), ground = [];
  for (const model of layoutRmbBlock(block).models) {
    if (!polygonsByModel.has(model.modelIdNum)) {
      const recordIndex = arch.getRecordIndex(model.modelIdNum);
      const mesh = recordIndex < 0 ? null : arch.getMesh(recordIndex);
      const polygons = [];
      for (const subMesh of mesh?.subMeshes ?? []) {
        for (const plane of subMesh.planes ?? []) {
          polygons.push(plane.points.map((point) => [point.x * GLOBAL_SCALE, -point.y * GLOBAL_SCALE, point.z * GLOBAL_SCALE]));
        }
      }
      polygonsByModel.set(model.modelIdNum, polygons);
    }
    for (const polygon of polygonsByModel.get(model.modelIdNum)) {
      const placed = polygon.map((point) => transformPoint(model.matrix, ...point));
      if (Math.min(...placed.map((point) => point[1])) > 3) continue;
      ground.push({ what: `model ${model.modelIdNum}`, points: placed.map((point) => [point[0], point[2]]) });
    }
  }
  const addFlat = (x, z, flat) => ground.push({
    what: `flat ${flat.textureArchive}.${flat.textureRecord}`,
    points: [[x - FLAT_HALF_WIDTH, z - FLAT_HALF_WIDTH], [x + FLAT_HALF_WIDTH, z - FLAT_HALF_WIDTH], [x + FLAT_HALF_WIDTH, z + FLAT_HALF_WIDTH], [x - FLAT_HALF_WIDTH, z + FLAT_HALF_WIDTH]],
  });
  for (const flat of block.rmbBlock.miscFlatObjectRecords ?? []) {
    addFlat(flat.xPos * GLOBAL_SCALE, (flat.zPos + RMB_DIMENSION) * GLOBAL_SCALE, flat);
  }
  for (const building of block.rmbBlock.subRecords ?? []) {
    // a building's flats stand in its own frame, as world/rmbLayout.js lays its models
    const buildingMatrix = trs(building.xPos * GLOBAL_SCALE, 0, (RMB_DIMENSION - building.zPos) * GLOBAL_SCALE, 0, -building.yRotation / ROTATION_DIVISOR, 0);
    for (const flat of building.exterior?.blockFlatObjectRecords ?? []) {
      const [x, , z] = transformPoint(buildingMatrix, flat.xPos * GLOBAL_SCALE, 0, flat.zPos * GLOBAL_SCALE);
      addFlat(x, z, flat);
    }
  }
  return ground;
}
/** Whether anything of `polygon` (a list of [x, z]) lies within `reach` metres of the point (x, z). */
const polygonWithin = (x, z, polygon, reach) =>
  pointInPolygon(polygon, x, z) ||
  polygon.some((corner, index) => {
    const nextCorner = polygon[(index + 1) % polygon.length];
    return segmentDistance(x, z, corner[0], corner[1], nextCorner[0], nextCorner[1]) <= reach;
  });

test('carriage stop with ARENA2: clear of every model and flat in all 60 gate files - Daggerfall\'s four and Beautiful Cities\' 56', { skip: HAVE_ARENA2 ? false : 'ARENA2_PATH not set' }, async () => {
  const { BlocksFile } = await import('../../src/formats/blocksFile.js');
  const { Arch3dFile } = await import('../../src/formats/arch3dFile.js');
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { openWorldDataPack } = await import('../../src/formats/worldData/worldDataPack.js');
  const bytes = (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const blocks = new BlocksFile(); blocks.load(bytes('BLOCKS.BSA'));
  const arch = new Arch3dFile(); arch.load(bytes('ARCH3D.BSA'));
  const maps = new MapsFile(); maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const files = GATES.map((gate) => ({ name: `${gate}.RMB.json`, json: blockToDfuJson(blocks.readClassicBlock(blocks.getBlockIndex(`${gate}.RMB`))) }));
  const packPath = new URL('../../vendor/beautiful-cities/WorldDataPack/beautiful-cities.pack.json.gz', import.meta.url);
  const pack = openWorldDataPack(JSON.parse(zlib.gunzipSync(readFileSync(packPath)).toString('utf8')), { blocks });
  for (const name of pack.names()) if (CARRIAGE_GATE_FILE.test(name)) files.push({ name, json: pack.rebuild(name, maps) });
  assert.equal(files.length, 60);
  // each thing's clearance: the carriage's as the gates' other things keep (world/townWalls.js GATE_CLEAR), a sprite's less
  const clearance = { model: 2.4, sprite: 0.8 };
  const blocked = [];
  for (const { name, json } of files) {
    const gate = CARRIAGE_GATE_FILE.exec(name)[1];
    const ground = groundOf(blockFromJson(json, 0, name.replace(/\.json$/, '')), arch);
    const records = stopRecords(gate, { rightSide: RIGHT_SIDE_GATE_FILES.has(name), compact: COMPACT_GATE_FILES.has(name) });
    const stopThings = [
      ...records.Misc3dObjectRecords.map((record) => ({ thing: `model ${record.ModelIdNum}`, record, reach: clearance.model })),
      ...records.MiscFlatObjectRecords.map((record) => ({ thing: `sprite ${record.TextureArchive}.${record.TextureRecord}`, record, reach: clearance.sprite })),
    ];
    for (const { thing, record, reach } of stopThings) {
      const [x, z] = recordToBlockMetres(record);
      for (const piece of ground) if (polygonWithin(x, z, piece.points, reach)) blocked.push(`${name} ${thing}: ${piece.what}`);
    }
  }
  assert.deepEqual([...new Set(blocked)], []);
});
