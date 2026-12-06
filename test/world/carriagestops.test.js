// The carriage stands at the city gates (src/world/carriageStops.js): the stand's records in each gate's frame - the
// game's own Caravan facing out of town, its team of two before it facing the way it pulls, a Teacher of Dibella's
// figure as its driver by gate - the layer that lays them on every gate file the door serves and on Daggerfall's own gate
// blocks behind a closed door, and, with the game's files, a stand clear of every model and flat in all 60 gate files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import zlib from 'node:zlib';

import {
  stopRecords, carriageRecordsOf, hasCarriageGate, layGateRecords, installCarriageStops, clearanceProbesOf, GATE_FRAMES,
  STOP_LAYOUT, STOP_SPRITES, STAND_CARAVAN, RIGHT_SIDE_GATE_FILES, COMPACT_GATE_FILES, CARRIAGE_GATE_FILE,
} from '../../src/world/carriageStops.js';
import { CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVER_FLATS, carriageDriverFlatOf } from '../../src/systems/travel/carriageDriver.js';
import { WAGON_KINDS } from '../../src/systems/wagon/wagonKinds.js';
import { MEASURED, TEAM } from '../../src/world/wagonMeasures.js';
import {
  registerWorldDataAsset, installWorldDataReplacement, bindWorldDataBlocks, _resetWorldDataReplacement,
  getDFBlockReplacementData, blockFromJson, latchWorldDataDoor,
} from '../../src/formats/worldData/worldDataReplacement.js';
import { blockToDfuJson } from '../../src/formats/worldData/worldDataJson.js';
import { setValue, resetToDefaults } from '../../src/systems/settings/settings.js';
import { layoutRmbBlock, miscModelMatrix } from '../../src/world/rmbLayout.js';
import { trs, transformPoint } from '../../src/world/mat4.js';
import { GLOBAL_SCALE } from '../../src/world/meshReader.js';
import { ROTATION_DIVISOR, RMB_DIMENSION } from '../../src/formats/blocksFile.js';
import { recordToBlockMetres, planeToFrame, placedHeadingYaw } from '../../src/world/rmbRecordSpace.js';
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
/** The facing a record's YRotation gives (DFU turns a record by -YRotation, 2048 a turn), as [x, z]. */
const facingOf = (rotationUnits) => [Math.sin((-rotationUnits * Math.PI) / 1024), Math.cos((-rotationUnits * Math.PI) / 1024)];

test('carriage stand: at each gate the Caravan facing out of town, its two horses before it at its hitch facing the way it pulls, and a driver beside its front, on the road\'s left', () => {
  for (const gate of GATES) {
    const records = stopRecords(gate);
    const [caravan] = records.Misc3dObjectRecords;
    const [leftHorse, rightHorse, driver] = records.MiscFlatObjectRecords;
    assert.deepEqual([caravan.ModelIdNum, caravan.ModelId, caravan.YPos], [WAGON_KINDS.caravan.icon, String(WAGON_KINDS.caravan.icon), -4], `${gate}: the game's own Caravan, standing on its origin`);
    assertClose(inFrame(gate, caravan), STOP_LAYOUT.caravan, `${gate} caravan`);
    assertClose(facingOf(caravan.YRotation), GATE_FRAMES[gate].out, `${gate} caravan facing out`);
    // the team: either side of the pole (TEAM.side), at the caravan's hitch, each carrying the caravan's heading
    for (const [horse, side] of [[leftHorse, -1], [rightHorse, 1]]) {
      const [along, out] = inFrame(gate, horse);
      assertClose([along - STOP_LAYOUT.caravan[0], out - STOP_LAYOUT.caravan[1]], [side * TEAM.side, STAND_CARAVAN.hitch], `${gate} team horse ${side}`);
      assert.deepEqual([horse.TextureArchive, horse.TextureRecord, horse.FactionID], [STOP_SPRITES.teamHorse.archive, STOP_SPRITES.teamHorse.record, 0]);
      const yaw = placedHeadingYaw(horse.Position);
      assertClose([Math.sin(yaw), Math.cos(yaw)], GATE_FRAMES[gate].out, `${gate} team horse ${side} faces the way it pulls`);
    }
    // the driver: a Teacher of Dibella's figure, outside the caravan's side, beside its front
    const [driverAlong, driverOut] = inFrame(gate, driver);
    assert.deepEqual([driver.TextureArchive, driver.TextureRecord, driver.FactionID], [carriageDriverFlatOf(gate).archive, carriageDriverFlatOf(gate).record, CARRIAGE_DRIVERS_FACTION_ID]);
    assert.ok(driverAlong - STOP_LAYOUT.caravan[0] > MEASURED.caravan.sideX, `${gate}: the driver stands outside the caravan's side`);
    const driverAhead = driverOut - STOP_LAYOUT.caravan[1];
    assert.ok(driverAhead > MEASURED.caravan.bench.z - 1 && driverAhead < MEASURED.caravan.frontZ, `${gate}: beside its front, by the bench`);
    assert.ok(inFrame(gate, caravan)[0] < 0 && driverAlong < 0, `${gate}: on the road's left`);
    // the stand's dressing: the road sign, the lantern, the hay and the pump, each a sprite on the left, nobody to talk to
    const dressing = records.MiscFlatObjectRecords.slice(3);
    assert.deepEqual(dressing.map((flat) => `${flat.TextureArchive}.${flat.TextureRecord}`), ['roadSign', 'lanternPost', 'hay', 'waterPump'].map((name) => `${STOP_SPRITES[name].archive}.${STOP_SPRITES[name].record}`));
    for (const flat of dressing) assert.ok(inFrame(gate, flat)[0] < 0 && flat.FactionID === 0 && placedHeadingYaw(flat.Position) === null, `${gate}: dressing`);
  }
  assert.equal(stopRecords('WALLAA08.RMB').Misc3dObjectRecords[0].XPos, stopRecords('wallaa08').Misc3dObjectRecords[0].XPos, 'a block\'s name or the gate\'s, any case');
  assert.equal(stopRecords('FARMAA00'), null, 'no gate, no stand');
});

test('carriage stand: the drivers are the Teachers of Dibella\'s two figures - the man at the north and south gates, the lady at the east and west - so every walled city shows both', () => {
  const driverAt = (gate) => stopRecords(gate).MiscFlatObjectRecords[2];
  assert.deepEqual(GATES.map((gate) => `${driverAt(gate).TextureArchive}.${driverAt(gate).TextureRecord}`), ['182.23', '182.27', '182.23', '182.27']);
  assert.deepEqual([CARRIAGE_DRIVER_FLATS.man.face, CARRIAGE_DRIVER_FLATS.lady.face], [442, 446], 'FLATS.CFG\'s portraits for the two');
  assert.equal(carriageDriverFlatOf('WALLAA09.RMB'), CARRIAGE_DRIVER_FLATS.lady);
  assert.equal(carriageDriverFlatOf('nowhere'), CARRIAGE_DRIVER_FLATS.man, 'no gate: the man');
});

test('carriage stand: on the right it is the left\'s mirror, a compact one has no hay or pump, and a city past the Bay or a capital takes the left\'s records to move - the caravan asked along its whole length', () => {
  for (const gate of GATES) {
    const left = stopRecords(gate), right = stopRecords(gate, { rightSide: true });
    const leftAt = inFrame(gate, left.Misc3dObjectRecords[0]), rightAt = inFrame(gate, right.Misc3dObjectRecords[0]);
    assertClose(rightAt, [-leftAt[0], leftAt[1]], `${gate} mirrored`);
    assert.equal(right.Misc3dObjectRecords[0].YRotation, left.Misc3dObjectRecords[0].YRotation, 'still facing out');
    assert.deepEqual(carriageRecordsOf(`${gate}.RMB`), left);
    // the caravan's clearance points run its length from behind its rear axle to its front, its half width and more round each
    const probes = clearanceProbesOf(left.Misc3dObjectRecords[0]);
    const lengths = probes.map(([dx, dz]) => dx * GATE_FRAMES[gate].out[0] + dz * GATE_FRAMES[gate].out[1]);
    assert.ok(Math.min(...lengths) - probes[0][2] < MEASURED.caravan.rearZ && Math.max(...lengths) + probes[0][2] > MEASURED.caravan.frontZ, `${gate}: the whole caravan`);
    assert.ok(probes.every(([, , reach]) => reach > MEASURED.caravan.sideX));
    assert.deepEqual(clearanceProbesOf(left.MiscFlatObjectRecords[0]), [[0, 0, null]], 'a sprite is asked at its place alone');
  }
  assert.equal(carriageRecordsOf('TEMPAA00.RMB'), null);
  for (const name of RIGHT_SIDE_GATE_FILES) assert.match(name, CARRIAGE_GATE_FILE);
  for (const name of COMPACT_GATE_FILES) assert.match(name, CARRIAGE_GATE_FILE);
  const compact = stopRecords('WALLAA10', { compact: true }).MiscFlatObjectRecords, full = stopRecords('WALLAA10').MiscFlatObjectRecords;
  assert.deepEqual(compact, full.slice(0, compact.length), 'a compact stand is the full one without its far dressing');
  assert.equal(full.length - compact.length, 2, 'the hay and the pump');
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
  assert.deepEqual(laid.RmbBlock.Misc3dObjectRecords.map((record) => record.ModelIdNum), [446, STAND_CARAVAN.icon]);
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
    assert.deepEqual(block.rmbBlock.misc3dObjectRecords.map((record) => record.modelIdNum), [...classic.misc3dObjectRecords.map((record) => record.modelIdNum), STAND_CARAVAN.icon]);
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
  assert.equal(block.rmbBlock.misc3dObjectRecords.filter((record) => record.modelIdNum === STAND_CARAVAN.icon).length, 1);
  assert.equal(modGate.RmbBlock.Misc3dObjectRecords.length, 1, 'the mod\'s file is never edited');
  const leftDriver = stopRecords('WALLAA10').MiscFlatObjectRecords[2], rightDriver = stopRecords('WALLAA10', { rightSide: true }).MiscFlatObjectRecords[2];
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

/** The stand's caravan, built from the game's own model file as the custom-model door builds it. */
async function standCaravanModel() {
  const { buildStandCaravan } = await import('../../src/world/carriageCaravanModel.js');
  const modelFile = new URL('../../src/assets/wagons/caravan.json', import.meta.url);
  return buildStandCaravan(async () => ({ ok: true, json: async () => JSON.parse(readFileSync(modelFile, 'utf8')) }));
}
/** A placed model's faces that reach below 3 m, as ground triangles [[x, z] x3] in its block's metres. */
function modelFootprint(model, record) {
  const matrix = miscModelMatrix({ xPos: record.XPos, yPos: record.YPos, zPos: record.ZPos, xRotation: record.XRotation, yRotation: record.YRotation, zRotation: record.ZRotation });
  const placed = (vertex) => transformPoint(matrix, model.positions[vertex * 3], model.positions[vertex * 3 + 1], model.positions[vertex * 3 + 2]);
  const triangles = [];
  for (let i = 0; i < model.indices.length; i += 3) {
    const corners = [placed(model.indices[i]), placed(model.indices[i + 1]), placed(model.indices[i + 2])];
    if (Math.min(...corners.map((corner) => corner[1])) <= 3) triangles.push(corners.map((corner) => [corner[0], corner[2]]));
  }
  return triangles;
}
/** Whether two ground polygons overlap or come within `reach`: a corner of either inside the other, or an edge near. */
function polygonsMeet(first, second, reach) {
  const near = (point, polygon) => pointInPolygon(polygon, point[0], point[1]) ||
    polygon.some((corner, index) => { const next = polygon[(index + 1) % polygon.length]; return segmentDistance(point[0], point[1], corner[0], corner[1], next[0], next[1]) <= reach; });
  return first.some((point) => near(point, second)) || second.some((point) => near(point, first));
}
/** A team horse's body on the ground: its middle and its length's two ends along the way it faces. */
const HORSE_HALF_LENGTH = 1.3;

test('carriage stand with ARENA2: clear of every model and flat in all 60 gate files - Daggerfall\'s four and Beautiful Cities\' 56 - the caravan by its own faces, the horses by their length', { skip: HAVE_ARENA2 ? false : 'ARENA2_PATH not set' }, async () => {
  const { BlocksFile } = await import('../../src/formats/blocksFile.js');
  const { Arch3dFile } = await import('../../src/formats/arch3dFile.js');
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { openWorldDataPack } = await import('../../src/formats/worldData/worldDataPack.js');
  const bytes = (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const blocks = new BlocksFile(); blocks.load(bytes('BLOCKS.BSA'));
  const arch = new Arch3dFile(); arch.load(bytes('ARCH3D.BSA'));
  const maps = new MapsFile(); maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const caravanModel = await standCaravanModel();
  assert.ok(caravanModel.indices.length > 0, 'the caravan\'s model builds');
  const files = GATES.map((gate) => ({ name: `${gate}.RMB.json`, json: blockToDfuJson(blocks.readClassicBlock(blocks.getBlockIndex(`${gate}.RMB`))) }));
  const packPath = new URL('../../vendor/beautiful-cities/WorldDataPack/beautiful-cities.pack.json.gz', import.meta.url);
  const pack = openWorldDataPack(JSON.parse(zlib.gunzipSync(readFileSync(packPath)).toString('utf8')), { blocks });
  for (const name of pack.names()) if (CARRIAGE_GATE_FILE.test(name)) files.push({ name, json: pack.rebuild(name, maps) });
  assert.equal(files.length, 60);
  // how far each thing keeps from the block's own: the caravan's faces a hand's width, a horse's body and a sprite more
  const clearance = { caravan: 0.15, horse: 0.5, sprite: 0.8 };
  const blocked = [];
  for (const { name, json } of files) {
    const gate = CARRIAGE_GATE_FILE.exec(name)[1];
    const ground = groundOf(blockFromJson(json, 0, name.replace(/\.json$/, '')), arch);
    const records = stopRecords(gate, { rightSide: RIGHT_SIDE_GATE_FILES.has(name), compact: COMPACT_GATE_FILES.has(name) });
    for (const triangle of modelFootprint(caravanModel, records.Misc3dObjectRecords[0])) {
      for (const piece of ground) if (polygonsMeet(triangle, piece.points, clearance.caravan)) blocked.push(`${name} caravan: ${piece.what}`);
    }
    for (const record of records.MiscFlatObjectRecords) {
      const [x, z] = recordToBlockMetres(record);
      const yaw = placedHeadingYaw(record.Position);
      const spots = yaw === null ? [[x, z, clearance.sprite]]
        : [-HORSE_HALF_LENGTH, 0, HORSE_HALF_LENGTH].map((along) => [x + Math.sin(yaw) * along, z + Math.cos(yaw) * along, clearance.horse]);
      for (const [spotX, spotZ, reach] of spots) {
        for (const piece of ground) if (polygonWithin(spotX, spotZ, piece.points, reach)) blocked.push(`${name} sprite ${record.TextureArchive}.${record.TextureRecord}: ${piece.what}`);
      }
    }
  }
  assert.deepEqual([...new Set(blocked)], []);
});
