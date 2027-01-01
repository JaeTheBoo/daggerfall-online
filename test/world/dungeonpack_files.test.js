// A dungeon pack's files (src/world/dungeonPacks/): what the reader takes and refuses, the numbers its blocks, models
// and pictures go under, a model out of its bundle, and what a cell's layout holds of the features Daggerfall's blocks
// have no word for. The pack is made up (dungeonPackFixture.mjs), so no game file is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readDungeonPack, decodePackModel } from '../../src/world/dungeonPacks/packFormat.js';
import { openPack, packBundleRead } from '../../src/world/dungeonPacks/packBlocks.js';
import { openedPacks, packOfNumber, _resetPacks } from '../../src/world/dungeonPacks/openPacks.js';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import {
  isPackModelId, packBlockIndex, packBlockPosition, packModelId, packPictureArchive, PACK_ITEMS_MAX, PACK_NUMBER_MAX, PACK_PICTURE_ARCHIVE_LAST,
} from '../../src/world/dungeonPacks/packNumbers.js';
import { pseudoArchiveOwner } from '../../src/world/eliteGates/pseudoArchives.js';
import { CURATED_BLOCK_INDEX, CURATED_BLOCKS_MAX } from '../../src/world/dungeon/curatedBlocks.js';
import { townWallBlockIndex } from '../../src/world/townWalls.js';
import { getDFBlockReplacementData } from '../../src/formats/worldData/worldDataReplacement.js';
import { customModelBuilt, customModelFor, isClimateFreeModel, _resetCustomModels } from '../../src/world/customModels.js';
import { layoutRdbBlock } from '../../src/world/rdbLayout.js';
import { layoutRmbBlock } from '../../src/world/rmbLayout.js';
import { movePackModels, packMover } from '../../src/scenes/dungeonPackMovers.js';
import { ActionSystem } from '../../src/world/actionSystem.js';
import { BUNDLE, LIFT, MODEL, SWITCH, WHEEL, packBlocks, packEntry, packJson } from './dungeonPackFixture.mjs';

test.afterEach(() => {
  _resetPacks();
  _resetCustomModels();
});

/** A cell of the pack changed. @param {any} more */
const withCell = (more) => packJson({ cells: [{ ...packJson().cells[0], ...more }] });

test('a pack is read whole: its share a part of one, its objects by their place, its song as MIDI.BSA files it', () => {
  const pack = readDungeonPack(packJson());
  assert.equal(pack.share, 0.1, 'the file says it in percent');
  assert.deepEqual(pack.provinces, ['Skyrim', 'Morrowind']);
  assert.equal(pack.cells[0].objects.get(SWITCH).toggles, WHEEL);
  assert.equal(pack.cells[0].objects.get(WHEEL).animation.active, false);
  assert.deepEqual(pack.cells[1].objects.size, 0);
  assert.deepEqual(pack.dungeons[0], {
    id: 8, name: 'The Whole One', dungeonType: 9, song: 'DUNGEON5.HMI', music: 'music/0.ogg', sky: 'sky/0.png',
    blocks: [{ x: 0, z: 0, block: 'NTST1002.RDB', start: true }, { x: 0, z: -1, block: 'BTST1001.RDB', start: false }],
    exterior: { width: 1, height: 1, blocks: ['DTST1002.RMB'] },
  });
  assert.deepEqual(pack.pictures.map(({ file, from }) => file ?? from), ['pictures/0.png', 'pictures/1.png', [372, 2]], 'one of Daggerfall\'s is named, not held');
  assert.ok(Object.isFrozen(pack) && Object.isFrozen(pack.cells[0]), 'nothing changes it once read');
});

test('a file that is no whole pack is refused, and the refusal says what is wrong', () => {
  const step = (more) => ({ [WHEEL]: { animation: { active: true, steps: [{ do: 'turn', by: [0, 1, 0], seconds: 1, ...more }] } } });
  for (const [json, why] of [
    [{}, /no dungeon pack/],
    [packJson({ formatVersion: 2 }), /format 2/],
    [packJson({ id: '../up' }), /the id/],
    [withCell({ block: 'TOOLONGNAME.RDB' }), /a cell's block/],
    [withCell({ objects: { here: {} } }), /an object at/],
    [withCell({ objects: { [SWITCH]: { toggles: 5 } } }), /switches an object with no animation/],
    [withCell({ objects: { 32: { scale: [1, 0, 1] } } }), /a scale/],
    [withCell({ objects: step({ do: 'fly' }) }), /does "fly"/],
    [withCell({ objects: step({ seconds: 0 }) }), /0 seconds/],
    [withCell({ objects: { [WHEEL]: { animation: { active: true, steps: [] } } } }), /0 animation steps/],
    [packJson({ entrances: [{ block: 'DTST1001.RMB', land: [[17, 0, 5]] }] }), /corner of land/],
    [packJson({ entrances: [{ block: 'DTST1001.RMB', objects: { 0: { animation: { active: true, steps: [] } } } }] }), /DTST1001\.RMB, object 0: 0 animation steps/],
    [packJson({ dungeons: [{ name: 'None', blocks: [] }] }), /one block the player arrives in/],
    [packJson({ dungeons: [{ ...packJson().dungeons[0], music: '../../secrets.ogg' }] }), /no file of a pack/],
    [packJson({ models: [{ id: 1, file: 'http://elsewhere/a.gz', offset: 0, length: 40 }] }), /a model that is not whole/],
    [packJson({ pictures: [{ width: 4, height: 4 }] }), /a picture that is not whole/],
    [packJson({ pictures: [{ from: [372], width: 4, height: 4 }] }), /a picture that is not whole: \[372\]/],
    [packJson({ pictures: [{ from: [372, 2], file: '../2.png', width: 4, height: 4 }] }), /a picture that is not whole: "\.\.\/2\.png"/],
    [packJson({ cells: [packJson().cells[0], packJson().cells[0]] }), /one name/],
  ])
    assert.throws(() => readDungeonPack(json), why);
});

test('each pack has a stretch of numbers of its own, clear of every other block, model and picture', () => {
  assert.ok(packBlockIndex(1, 0) > CURATED_BLOCK_INDEX + CURATED_BLOCKS_MAX, 'past the curated blocks');
  assert.ok(packBlockIndex(PACK_NUMBER_MAX, PACK_ITEMS_MAX - 1) < townWallBlockIndex(0), 'below the walled towns');
  assert.equal(packBlockIndex(2, 0) - packBlockIndex(1, 0), PACK_ITEMS_MAX);
  assert.ok(Number.isSafeInteger(packBlockPosition(PACK_NUMBER_MAX, PACK_ITEMS_MAX - 1) + 2 ** 28), 'a door\'s saved id counts on from it');
  assert.ok(isPackModelId(packModelId(PACK_NUMBER_MAX, PACK_ITEMS_MAX - 1)) && !isPackModelId(MODEL));
  assert.equal(pseudoArchiveOwner(packPictureArchive(1, 0))?.name, 'PACK_PICTURE_ARCHIVE');
  assert.equal(pseudoArchiveOwner(PACK_PICTURE_ARCHIVE_LAST)?.name, 'PACK_PICTURE_ARCHIVE', 'the last one is registered too');
  for (const [number, item] of [[0, 0], [PACK_NUMBER_MAX + 1, 0], [1, PACK_ITEMS_MAX], [1.5, 0]]) assert.throws(() => packBlockIndex(number, item), RangeError);
  const [numbers, rooms, slugs] = ['number', 'room', 'slug'].map((key) => DUNGEON_PACKS.map((entry) => entry[key]));
  for (const all of [numbers, slugs]) assert.equal(new Set(all).size, all.length, 'no two shipped packs share one');
  assert.ok(rooms.every((room) => Number.isInteger(room) && room >= 1 && room <= 99));
});

test('a model comes out of its bundle whole, from an array and from node\'s Buffer alike', () => {
  const [model] = readDungeonPack(packJson()).models;
  for (const bytes of [BUNDLE, Buffer.from(BUNDLE)]) {
    const built = decodePackModel(bytes, model, (picture) => 500 + picture);
    assert.deepEqual([...built.positions.subarray(0, 9)], [0, 0, 0, 2, 0, 0, 0, 0, 2]);
    assert.deepEqual([...built.normals.subarray(0, 3)], [0, 1, 0]);
    assert.deepEqual([...built.indices], [0, 1, 2, 3, 4, 5]);
    assert.deepEqual(built.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]), [[500, 0, 0, 1], [501, 0, 3, 1]]);
  }
  assert.throws(() => decodePackModel(BUNDLE, { ...model, length: model.length + 1 }, (p) => p), /runs past its file/);
  assert.throws(() => decodePackModel(BUNDLE, { ...model, offset: 0 }, (p) => p), /is not/);
});

test('an open pack lays its cells: its models under its own numbers, each object with what its maker gave it', () => {
  const open = openPack(packEntry(), readDungeonPack(packJson()), packBlocks());
  assert.equal(packOfNumber(7), open);
  assert.deepEqual(open.filesOf(['NTST1001.RDB', 'BTST1002.RDB']), ['models/0.bin.gz']);
  assert.deepEqual(open.filesOf(['BTST1002.RDB']), [], 'a cell with no model of the pack\'s waits for nothing');
  packBundleRead(open, 'models/0.bin.gz', BUNDLE);
  const id = packModelId(7, 0);
  assert.ok(isClimateFreeModel(id), 'its pictures are its own in every climate');
  const block = getDFBlockReplacementData(-1, 'NTST1001.RDB');
  assert.deepEqual([block.index, block.position], [packBlockIndex(7, 0), packBlockPosition(7, 0)]);
  const layout = layoutRdbBlock(block, 0, true, (model) => customModelFor(model));
  const at = (position) => layout.placements.find((p) => p.position === position);
  assert.ok(layout.placements.every((p) => p.modelIdNum === id));
  const stretched = at(32);
  assert.equal(stretched.pack.passable, true);
  const size = (column) => Math.hypot(...[0, 1, 2].map((row) => stretched.matrix[column * 4 + row]));
  assert.deepEqual([0, 1, 2].map((c) => Math.round(size(c) * 1000) / 1000), [2, 3, 1], 'its size along its own axes, turned or not');
  assert.equal(at(SWITCH).action.toggles, WHEEL);
  assert.equal(at(LIFT).pack.animation.steps.length, 3);
  assert.deepEqual(layout.flats.find((f) => f.archive === 210).pack.scale, [1, 2, 1]);
  assert.equal(getDFBlockReplacementData(-1, 'NTST1002.RDB').rdbBlock.objectRootList[0].rdbObjects[0].pack, undefined);
});

test('an entrance\'s model turns where it was placed, at its own size, inside the box it is drawn by', () => {
  const open = openPack(packEntry(), readDungeonPack(packJson()), packBlocks());
  packBundleRead(open, 'models/0.bin.gz', BUNDLE);
  const { models } = layoutRmbBlock(getDFBlockReplacementData(-1, 'DTST1001.RMB'));
  assert.deepEqual(models.map((m) => !!m.animation), [false, true, false], 'one that is off has nothing outdoors to start it');
  const [, { matrix, animation, modelIdNum }] = models;
  const { positions } = customModelFor(modelIdNum);
  const drawn = { local: matrix, _box: [] };
  const movers = [packMover(drawn, animation, positions)];
  const round = (/** @type {ArrayLike<number>} */ m) => Array.from(m, (v) => Math.round(v * 1000) / 1000 + 0);
  const corner = (/** @type {number} */ i) => [0, 1, 2].map((r) => [0, 1, 2].reduce((sum, c) => sum + drawn.local[c * 4 + r] * positions[i + c], drawn.local[12 + r]));
  movePackModels(movers, 2);
  assert.deepEqual(round(drawn.local), round([0, 0, -2, 0, 0, 2, 0, 0, 2, 0, 0, 0, ...matrix.slice(12)]), 'a quarter round, twice as large');
  for (let i = 0; i < 40; i++) {
    movePackModels(movers, 0.37);
    for (let v = 0; v < positions.length; v += 3) assert.ok(corner(v).every((at, k) => at >= drawn._box[k] - 1e-4 && at <= drawn._box[k + 3] + 1e-4));
  }
  const still = round(drawn.local);
  movePackModels(movers, NaN);
  assert.deepEqual(round(drawn.local), still, 'a frame with no time in it');
});

test('a model still on its way is waited for, and asked for again when it did not come', async () => {
  let asks = 0;
  const load = async () => {
    if (++asks === 1) throw new Error('offline');
    return BUNDLE;
  };
  openPack(packEntry(), readDungeonPack(packJson()), packBlocks(), { load });
  const id = packModelId(7, 0);
  assert.equal((await customModelBuilt(id)).positions.length, 0, 'nothing stands where it did not come');
  assert.equal((await customModelBuilt(id)).positions.length, 18);
  assert.equal((await customModelBuilt(id)).positions.length, 18);
  assert.equal(asks, 2, 'kept once it is here');
});

test('packs are asked in the order of their numbers, whichever opened first', () => {
  openPack(packEntry({ number: 9 }), readDungeonPack(packJson()), packBlocks());
  openPack(packEntry({ number: 2 }), readDungeonPack(packJson()), packBlocks());
  assert.deepEqual(openedPacks().map(({ entry }) => entry.number), [2, 9]);
});

test('a cell\'s wheel turns when its switch is used, and stops when it is used again', () => {
  const open = openPack(packEntry(), readDungeonPack(packJson()), packBlocks());
  packBundleRead(open, 'models/0.bin.gz', BUNDLE);
  const layout = layoutRdbBlock(getDFBlockReplacementData(-1, 'NTST1001.RDB'), 0, true, (model) => customModelFor(model));
  const stood = new Map();
  const collider = { addMesh: (key, _p, _i, m) => stood.set(key, m), removeMesh: (key) => stood.delete(key), buckets: new Map() };
  const actions = new ActionSystem(collider);
  for (const p of layout.placements)
    if (p.pack?.animation) actions.addAnimated(0, p.position, customModelFor(p.modelIdNum), p.matrix, { animation: p.pack.animation, action: p.action, solid: false });
    else if (p.action) actions.addRelay(0, p.position, p.action, { min: [0, 0, 0], max: [1, 1, 1] }, [0, 0, 0], p.modelIdNum);
  const [wheel, lift, used] = [WHEEL, LIFT, SWITCH].map((position) => actions.objectAt(0, position));
  const height = () => Math.round(lift.matrix[13] * 1000) / 1000;
  const start = height();
  actions.update(1);
  assert.equal(wheel.t, 0, 'it waits for its switch');
  assert.equal(height() - start, 2, 'the lift goes by itself: 4 m in 2 s');
  assert.deepEqual(actions.reachedBy(used).map((o) => o.key), [wheel.key]);
  actions.activate(used.key);
  actions.update(1);
  assert.equal(Math.round(wheel.t * 100), 25, 'a quarter of its turn');
  assert.ok(Math.abs(wheel.matrix[0]) < 1e-6, 'its side now faces where its front did');
  actions.activate(used.key);
  actions.update(1);
  assert.equal(Math.round(wheel.t * 100), 25, 'stopped where it was');
});
