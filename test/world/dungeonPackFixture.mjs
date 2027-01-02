// A small dungeon pack made up for the tests, in the files' own shape: three cells to arrive in or go on to, two
// borders, two entrances, a dungeon made whole, one model of two triangles in two pictures. No game file is read.
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { lairPools, planOfDayRoll } from '../../src/world/tamrielDungeons.js';

/** One model of a bundle: a triangle in each picture of `pictures`. @param {number[]} pictures @returns {Uint8Array} */
export function modelBytes(pictures) {
  const [vertices, indices, parts] = [pictures.length * 3, pictures.length * 3, pictures.length];
  const bytes = new Uint8Array(20 + parts * 12 + vertices * (12 + 8 + 4) + indices * 4);
  const view = new DataView(bytes.buffer);
  let at = 0;
  const u32 = (/** @type {number} */ v) => { view.setUint32(at, v, true); at += 4; };
  const f32 = (/** @type {number} */ v) => { view.setFloat32(at, v, true); at += 4; };
  bytes.set(new TextEncoder().encode('DDMM'));
  at = 4;
  for (const v of [1, vertices, indices, parts]) u32(v);
  pictures.forEach((picture, i) => [picture, i * 3, 3].forEach(u32));
  for (let i = 0; i < parts; i++) for (const corner of [[0, i, 0], [2, i, 0], [0, i, 2]]) corner.forEach(f32);
  for (let i = 0; i < parts; i++) for (const corner of [[0, 0], [1, 0], [0, 1]]) corner.forEach(f32);
  for (let v = 0; v < vertices; v++) { view.setInt8(at + 1, 127); at += 4; }
  for (let v = 0; v < indices; v++) u32(v);
  return bytes;
}

/** The pack's own model, as its maker numbered it. */
export const MODEL = 8_000_100;
const MODEL_BYTES = modelBytes([0, 1]);
/** The one bundle: some other model's bytes, then the model's, so its place is off the arrays' own bounds. */
export const BUNDLE = new Uint8Array([...modelBytes([0]).subarray(0, 20), 1, ...MODEL_BYTES]);

const action = (/** @type {any} */ more = {}) => ({ Axis: 0, Duration: 0, Flags: 0, Magnitude: 0, NextObjectIndex: -1, NextObjectOffset: -1, Position: 0, PreviousObjectOffset: -1, ...more });
/** @param {number} position @param {number} index the model's in its block's list @param {[number, number, number]} at @param {any} [more] */
export const modelObject = (position, index, [x, y, z], more = {}) => ({
  Index: 0, Position: position, Type: 'Model', XPos: x, YPos: y, ZPos: z,
  Resources: { ModelResource: { ActionResource: action(more.action), ModelIndex: index, SoundIndex: 0, TriggerFlag_StartingLock: more.trigger ?? 0, XRotation: 0, YRotation: more.turn ?? 0, ZRotation: 0 } },
});
/** @param {number} position @param {number} archive @param {number} record @param {[number, number, number]} at */
export const flatObject = (position, archive, record, [x, y, z]) => ({
  Index: 0, Position: position, Type: 'Flat', XPos: x, YPos: y, ZPos: z,
  Resources: { FlatResource: { Action: 0, FactionOrMobileId: 0, Flags: 0, IsCustomData: false, Magnitude: 0, NextObjectOffset: -1, Position: position + 1, SoundIndex: 0, TextureArchive: archive, TextureRecord: record } },
});
/** @param {string} name @param {any[]} objects @returns {any} */
export const cellJson = (name, objects) => ({
  Index: 0, Name: name, Position: 0, Type: 'Rdb',
  RdbBlock: { ModelReferenceList: objects.some((o) => o.Type === 'Model') ? [{ Description: 'COL', ModelId: String(MODEL), ModelIdNum: MODEL }] : [], ObjectRootList: [{ RdbObjects: objects }] },
});

/** A loose model of an entrance. @param {[number, number, number]} at @param {number} [size] */
const propRecord = ([x, y, z], size = 1) => ({ ModelId: String(MODEL), ModelIdNum: MODEL, ObjectType: 3, XPos: x, YPos: y, ZPos: z, XRotation: 0, YRotation: 0, ZRotation: 0, XScale: size, YScale: size, ZScale: size });

/** The switch's place in the first cell, and the wheel's it turns. */
export const SWITCH = 48;
export const WHEEL = 64;
export const LIFT = 80;

/** @returns {Record<string, any>} the pack's blocks.json */
export const packBlocks = () => ({
  'NTST1001.RDB': cellJson('NTST1001.RDB', [
    flatObject(16, 199, 10, [1024, -40, 1024]),
    modelObject(32, 0, [400, 0, 400], { turn: 512 }),
    modelObject(SWITCH, 0, [800, 0, 400], { action: { Flags: 0xf0 }, trigger: 2 }),
    modelObject(WHEEL, 0, [1200, 0, 400]),
    modelObject(LIFT, 0, [1600, 0, 400]),
    flatObject(96, 210, 16, [1024, -40, 1200]),
  ]),
  'NTST1002.RDB': cellJson('NTST1002.RDB', [flatObject(16, 199, 10, [1024, -40, 1024])]),
  'NTST1003.RDB': cellJson('NTST1003.RDB', [modelObject(16, 0, [0, 0, 0])]),
  'BTST1001.RDB': cellJson('BTST1001.RDB', [modelObject(16, 0, [0, 0, 0])]),
  'BTST1002.RDB': cellJson('BTST1002.RDB', []),
  'DTST1001.RMB': { Index: 0, Name: 'DTST1001.RMB', Position: 0, Type: 'Rmb', RmbBlock: { Misc3dObjectRecords: [propRecord([400, 0, -4000]), propRecord([800, -400, -3000], 2), propRecord([1200, 0, -2000])] } },
  'DTST1002.RMB': { Index: 0, Name: 'DTST1002.RMB', Position: 0, Type: 'Rmb' },
});

/** @param {any} [more] what stands in for the fixture's own @returns {any} the pack's pack.json */
export const packJson = (more = {}) => ({
  format: 'daggerfall-dungeon-pack', formatVersion: 1, id: 'test-pack', title: 'Test Pack', author: '', version: '1', description: '',
  draw: { share: 10, provinces: ['Skyrim', 'Morrowind'] },
  cells: [
    { id: 1, block: 'NTST1001.RDB', name: 'Hall', random: true, start: true, triangles: 1000, monsters: 10, objects: {
      32: { scale: [2, 3, 1], passable: true },
      [SWITCH]: { toggles: WHEEL },
      [WHEEL]: { animation: { active: false, steps: [{ do: 'turn', by: [0, 360, 0], seconds: 4 }] } },
      [LIFT]: { animation: { active: true, steps: [{ do: 'move', by: [0, 4, 0], seconds: 2 }, { do: 'wait', by: [0, 0, 0], seconds: 1 }, { do: 'move', by: [0, -4, 0], seconds: 2 }] } },
      96: { scale: [1, 2, 1] },
    } },
    { id: 2, block: 'NTST1002.RDB', name: 'Heavy Hall', random: true, start: true, triangles: 5000, monsters: 30 },
    { id: 3, block: 'NTST1003.RDB', name: 'Far Hall', random: true, start: false, triangles: 2000, monsters: 10 },
    { id: 4, block: 'BTST1001.RDB', name: 'Edge', random: true, start: false, triangles: 100, monsters: 1 },
    { id: 5, block: 'BTST1002.RDB', name: 'Heavy Edge', random: true, start: false, triangles: 900, monsters: 9 },
  ],
  entrances: [
    { id: 6, block: 'DTST1001.RMB', name: 'Door', random: true, land: [[8, 8, 250], [9, 8, -120]], objects: {
      1: { animation: { active: true, steps: [{ do: 'turn', by: [0, 360, 0], seconds: 8 }] } },
      2: { animation: { active: false, steps: [{ do: 'move', by: [0, 1, 0], seconds: 1 }] } },
    } },
    { id: 7, block: 'DTST1002.RMB', name: 'Other Door', random: false, land: [] },
  ],
  dungeons: [
    { id: 8, name: 'The Whole One', dungeonType: 9, blocks: [{ x: 0, z: 0, block: 'NTST1002.RDB', start: true }, { x: 0, z: -1, block: 'BTST1001.RDB' }],
      exterior: { width: 1, height: 1, blocks: ['DTST1002.RMB'] }, song: 'dungeon5', music: 'music/0.ogg', sky: 'sky/0.png' },
  ],
  models: [{ id: MODEL, name: 'Two pictures', file: 'models/0.bin.gz', offset: 21, length: MODEL_BYTES.length, triangles: 2 }],
  pictures: [{ file: 'pictures/0.png', width: 4, height: 4, seeThrough: false }, { file: 'pictures/1.png', width: 4, height: 4, seeThrough: true }, { from: [372, 2], width: 2, height: 1, seeThrough: false }],
  ...more,
});

/** The pack's place in the list. @returns {import('../../src/world/dungeonPacks/packList.js').PackEntry} */
export const packEntry = (more = {}) => ({ slug: 'test-pack', number: 7, room: 3, fromDay: 20_000, ...more });

/** A lair's location with a dungeon of Daggerfall's, as the world hands it to the day's draw.
 *  @param {any} roll @param {any} [more] */
export const lairOf = (roll, more = {}) => ({
  name: 'The Old Vault', hasDungeon: true, mapTableData: { mapId: 873_077_004, locationType: LOCATION_TYPES.DungeonRuin, dungeonType: 0 },
  exterior: { buildings: [{}], exteriorData: { width: 2, height: 2, blockNames: ['A', 'B', 'C', 'D'], buildingCount: 1 } },
  dungeon: { header: { blockCount: 2 }, recordElement: { header: { locationId: 77 } }, blocks: [{ x: 0, z: 0, blockName: 'N0000000.RDB', isStartingBlock: true }, { x: 1, z: 0, blockName: 'B0000001.RDB', isStartingBlock: false }] },
  country: { dungeon: true, dayRoll: { day: 20_900, roll } },
  ...more,
});

/** The seeds the draws are read over, the same on every run. @param {number} count */
export const seedList = (count) => Array.from({ length: count }, (_, i) => Math.imul(i + 1, 2654435761) >>> 0);

/** A dungeon of Daggerfall's with five inner blocks and three borders, for a day's plan to be laid from. */
const PLAN_BLOCKS = ['N0000001.RDB', 'N0000002.RDB', 'N0000003.RDB', 'W0000004.RDB', 'N0000005.RDB', 'B0000001.RDB', 'B0000002.RDB', 'B0000003.RDB']
  .map((blockName, x) => ({ x, z: 0, blockName, isStartingBlock: x === 0 }));
/** A lair on the plan its day's roll lays, as a pack finds it. @param {any} roll */
export function plannedLair(roll) {
  const lair = lairOf(roll);
  const template = { ...lair, dungeon: { ...lair.dungeon, blocks: PLAN_BLOCKS } };
  return { ...lair, dungeon: { ...lair.dungeon, blocks: planOfDayRoll(template, roll, lairPools(new Map([[0, [template]]]))) } };
}
