// The dungeon plan: its hash, its print, the seed lanes, and the parity census that holds every dungeon the world lays.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { sha256Hex } from '../../../src/world/dungeon/plan/sha256.js';
import {
  PLAN_VERSION,
  planJson,
  dungeonPlanOf,
  planCore,
  planHash,
  layoutDigest,
  dungeonPrint,
  printAgrees,
  planKind,
} from '../../../src/world/dungeon/plan/dungeonPlan.js';
import { withDfSeed, dungeonLaneSeed, laneId, laneRandom } from '../../../src/world/dungeon/plan/seedLanes.js';
import { getSeed, setSeed, srand, rand } from '../../../src/formats/dfRandom.js';

const ARENA2 = process.env.ARENA2_PATH;
const noArena2 = !ARENA2 || !existsSync(ARENA2);
const needsData = noArena2 ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('SHA-256 answers the standard vectors', () => {
  assert.equal(sha256Hex(''), 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855');
  assert.equal(sha256Hex('abc'), 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad');
  assert.equal(
    sha256Hex('abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq'),
    '248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1',
  );
  assert.equal(
    sha256Hex('The quick brown fox jumps over the lazy dog'),
    'd7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592',
  );
  // a message that fills a block exactly, and one that spills the length into a second block
  assert.equal(sha256Hex('a'.repeat(64)), 'ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb');
  assert.equal(sha256Hex('a'.repeat(56)), 'b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a');
  const bytes = Uint8Array.from({ length: 301 }, (_, i) => (i * 131 + 7) & 0xff);
  for (let n = 0; n <= 300; n++) {
    assert.equal(sha256Hex(bytes.subarray(0, n)), createHash('sha256').update(bytes.subarray(0, n)).digest('hex'), `${n} bytes`);
  }
});

test('planJson writes one text for one value: keys sorted, undefined left out, non-finite refused', () => {
  assert.equal(planJson({ b: 1, a: [2, { d: null, c: 'x' }], u: undefined }), '{"a":[2,{"c":"x","d":null}],"b":1}');
  assert.equal(planJson({ a: 1, b: 2 }), planJson({ b: 2, a: 1 }));
  assert.throws(() => planJson({ a: Number.NaN }), RangeError);
  assert.throws(() => planJson([Infinity]), RangeError);
});

/** A location with the fields MapsFile's reader gives a dungeon. */
const location = (blocks, extra = {}) => ({
  name: 'Test Barrow',
  regionIndex: 17,
  hasDungeon: true,
  mapTableData: { mapId: 1234567, dungeonType: 0, locationType: 4 },
  dungeon: {
    recordElement: { header: { locationId: 4321 } },
    blocks: blocks.map(([name, x, z, start = false]) => ({ blockName: name, x, z, isStartingBlock: start })),
  },
  ...extra,
});
const THREE = [['N0000071.RDB', 0, 0, true], ['B0000001.RDB', 1, 0], ['B0000002.RDB', -1, 0]];

test('a plan names the blocks laid and the laws that chose them', () => {
  const plan = dungeonPlanOf(location(THREE));
  assert.deepEqual(plan, {
    v: PLAN_VERSION,
    id: { mapId: 1234567, locationId: 4321, region: 17, name: 'Test Barrow', kind: 'classic', made: null, mainStory: false },
    type: 0,
    tier: 'regular',
    size: 'full',
    stamp: 1,
    curated: 0,
    kit: 0,
    blocks: [
      { name: 'N0000071.RDB', x: 0, z: 0, start: true },
      { name: 'B0000001.RDB', x: 1, z: 0, start: false },
      { name: 'B0000002.RDB', x: -1, z: 0, start: false },
    ],
  });
  assert.equal(planKind(location(THREE, { superTier: true })), 'hollow');
  assert.equal(planKind(location(THREE, { country: { px: 1 } })), 'lair');
  assert.equal(planKind(location(THREE, { spawned: true })), 'spawned');
  assert.equal(dungeonPlanOf(location(THREE, { elite: true })).tier, 'elite');
  assert.equal(dungeonPlanOf(location(THREE, { curated: 2 })).curated, 2);
});

test('the plan hash moves with what is laid and only with that', () => {
  const base = planHash(dungeonPlanOf(location(THREE)));
  assert.match(base, /^[0-9a-f]{64}$/);
  assert.equal(planHash(dungeonPlanOf(location(THREE))), base, 'the same plan, the same name');
  assert.equal(planHash(dungeonPlanOf(location(THREE, { name: 'Other Name', regionIndex: 3 }))), base, 'a name and a region are not a layout');
  const moved = [THREE[0], ['B0000001.RDB', 0, 1], THREE[2]];
  assert.notEqual(planHash(dungeonPlanOf(location(moved))), base, 'a block moved');
  const swapped = [THREE[0], ['B0000003.RDB', 1, 0], THREE[2]];
  assert.notEqual(planHash(dungeonPlanOf(location(swapped))), base, 'another block');
  const reordered = [THREE[0], THREE[2], THREE[1]];
  assert.notEqual(planHash(dungeonPlanOf(location(reordered))), base, 'the build order is the index law');
  const restarted = [['N0000071.RDB', 0, 0, false], ['B0000001.RDB', 1, 0, true], THREE[2]];
  assert.notEqual(planHash(dungeonPlanOf(location(restarted))), base, 'another start block');
  assert.notEqual(planHash(dungeonPlanOf(location(THREE, { elite: true }))), base, 'an elite build stands three foes a marker');
  assert.notEqual(planHash(dungeonPlanOf(location(THREE, { curated: 1 }))), base, 'a curated block');
  assert.notEqual(planHash(dungeonPlanOf(location(THREE, { kit: 1 }))), base, 'a kit block');
  const other = location(THREE);
  other.mapTableData = { ...other.mapTableData, mapId: 7654321 };
  assert.notEqual(planHash(dungeonPlanOf(other)), base, 'another room');
  const seeded = location(THREE);
  seeded.dungeon.recordElement.header.locationId = 9999;
  assert.notEqual(planHash(dungeonPlanOf(seeded)), base, 'another seed for every classic law');
  assert.deepEqual(Object.keys(planCore(dungeonPlanOf(location(THREE)))).sort(), ['blocks', 'curated', 'kit', 'locationId', 'mapId', 'size', 'stamp', 'tier', 'type', 'v']);
});

/** A laid block with one of each record the layout mints. */
const laid = (over = {}) => [{
  name: 'N0000071.RDB',
  originX: 0,
  originZ: 0,
  layout: {
    waterLevel: 10000,
    castleBlock: false,
    placements: [{ modelIdNum: 60001, position: 100, matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 2, 0, 3, 1], action: null }],
    actionDoors: [{ modelIdNum: 55000, position: 200, disabled: false, startingLockValue: 0, matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] }],
    flats: [{ archive: 210, record: 1, position: 300, x: 1, y: 2, z: 3 }],
    markers: [{ record: 15, position: 400, x: 4, y: 5, z: 6, flags: 0, factionOrMobileId: 0 }],
    ...over,
  },
}];

test('the layout digest and the print move with any laid thing', () => {
  const plan = dungeonPlanOf(location(THREE));
  const base = dungeonPrint(plan, laid());
  assert.equal(dungeonPrint(plan, laid()), base);
  assert.notEqual(layoutDigest(laid()), layoutDigest(laid({ waterLevel: 400 })), 'the water');
  const changes = [
    { placements: [{ modelIdNum: 60002, position: 100, matrix: laid()[0].layout.placements[0].matrix, action: null }] },
    { placements: [{ modelIdNum: 60001, position: 100, matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 2.5, 0, 3, 1], action: null }] },
    { actionDoors: [{ ...laid()[0].layout.actionDoors[0], startingLockValue: 20 }] },
    { actionDoors: [{ ...laid()[0].layout.actionDoors[0], disabled: true }] },
    { flats: [{ archive: 210, record: 2, position: 300, x: 1, y: 2, z: 3 }] },
    { markers: [{ record: 16, position: 400, x: 4, y: 5, z: 6, flags: 0, factionOrMobileId: 0 }] },
    { markers: [{ record: 15, position: 400, x: 4, y: 5, z: 6, flags: 3, factionOrMobileId: 0 }] },
    { markers: [{ record: 15, archive: 216, position: 400, x: 4, y: 5, z: 6, flags: 0, factionOrMobileId: 0 }] },
    { castleBlock: true },
  ];
  for (const c of changes) assert.notEqual(dungeonPrint(plan, laid(c)), base, JSON.stringify(c));
  assert.notEqual(dungeonPrint(dungeonPlanOf(location(THREE, { elite: true })), laid()), base, 'the plan is in the print');
  assert.equal(printAgrees(undefined, base), true, 'a record from before prints is the stamps\' to judge');
  assert.equal(printAgrees(base, base), true);
  assert.equal(printAgrees('0'.repeat(64), base), false);
});

test('withDfSeed puts DFRandom back, also when the law throws', () => {
  setSeed(12345);
  const drawn = withDfSeed(() => {
    srand(99);
    return [rand(), rand()];
  });
  assert.equal(getSeed(), 12345);
  srand(99);
  assert.deepEqual(drawn, [rand(), rand()]);
  setSeed(777);
  assert.throws(() => withDfSeed(() => {
    srand(5);
    throw new Error('law failed');
  }), /law failed/);
  assert.equal(getSeed(), 777);
});

test('a lane is its dungeon and its name: the same on every client, apart from every other lane', () => {
  const ids = { mapId: 1234567, locationId: 4321 };
  assert.equal(dungeonLaneSeed(ids, 'director'), dungeonLaneSeed({ id: ids }, 'director'), 'a plan or its ids');
  assert.notEqual(dungeonLaneSeed(ids, 'director'), dungeonLaneSeed(ids, 'heart'));
  assert.notEqual(dungeonLaneSeed(ids, 'director'), dungeonLaneSeed({ ...ids, mapId: 1234568 }, 'director'));
  assert.notEqual(dungeonLaneSeed(ids, 'director', 1), dungeonLaneSeed(ids, 'director', 2));
  assert.equal(laneId('director'), laneId('director'));
  const a = laneRandom(dungeonLaneSeed(ids, 'patrol')), b = laneRandom(dungeonLaneSeed(ids, 'patrol'));
  const xs = Array.from({ length: 8 }, () => a.next());
  assert.deepEqual(Array.from({ length: 8 }, () => b.next()), xs);
  for (const x of xs) assert.ok(x >= 0 && x < 1);
  const r = laneRandom(1);
  for (let i = 0; i < 200; i++) {
    const n = r.int(2, 5);
    assert.ok(Number.isInteger(n) && n >= 2 && n <= 5);
  }
  assert.equal(laneRandom(3).pick([]), null);
});

test('real dungeons: the plan and print of every size, and a print that moves with the layout (ARENA2)', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { generateMediumDungeon, generateSmallerDungeon } = await import('../../../src/world/smallerDungeons.js');
  const data = loadData(ARENA2);
  const loc = data.maps.getLocationByName('Daggerfall', 'Bedard Laboratory');
  assert.ok(loc?.hasDungeon);
  const full = withDfSeed(() => layoutDungeon(loc, data.blocks, data.getModel));
  const plan = dungeonPlanOf(loc);
  assert.equal(plan.size, 'full');
  assert.equal(plan.blocks.length, loc.dungeon.blocks.length);
  const print = dungeonPrint(plan, full.blocks);
  assert.equal(dungeonPrint(dungeonPlanOf(loc), withDfSeed(() => layoutDungeon(loc, data.blocks, data.getModel)).blocks), print, 'two builds, one print');
  const medium = withDfSeed(() => generateMediumDungeon(loc));
  const small = withDfSeed(() => generateSmallerDungeon(loc));
  const prints = new Set([print]);
  for (const sized of [medium, small]) {
    const p = dungeonPlanOf(sized);
    assert.notEqual(planHash(p), planHash(plan));
    prints.add(dungeonPrint(p, withDfSeed(() => layoutDungeon(sized, data.blocks, data.getModel)).blocks));
  }
  assert.equal(prints.size, 3, 'three sizes, three prints');
  const hold = data.maps.getLocationByName('Daggerfall', "Privateer's Hold");
  assert.equal(dungeonPlanOf(hold).id.kind, 'classic');
});

test('the parity census: the sample of every corpus, in Daggerfall\'s blocks and forged as the world lays it, still lays what it laid, and the quest machine reads the markers the layout laid (ARENA2)', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { hostFlatSize } = await import('../../../tools/dungeonFireProbe.mjs');
  const { parityCensus, parityDiff, readParity, SAMPLE_EVERY } = await import('../../../tools/dungeonParity.mjs');
  const kept = readParity()[SAMPLE_EVERY];
  assert.ok(kept, 'tools/dungeonParity.json keeps the sample census');
  const data = { ...loadData(ARENA2), sizeOf: hostFlatSize(ARENA2) };
  const now = parityCensus(data, { every: SAMPLE_EVERY });
  assert.deepEqual(parityDiff(kept, now), []);
  const corpora = ['full', 'small', 'medium', 'spawned', 'lair'];
  assert.deepEqual(Object.keys(now), [...corpora, ...corpora.map((corpus) => `forged-${corpus}`)]);
  for (const corpus of corpora) assert.equal(now[`forged-${corpus}`].count, now[corpus].count, `${corpus}: every one forged too`);
  for (const [corpus, c] of Object.entries(now)) assert.equal(c.questDisagree, 0, `${corpus}: the quest machine's markers are the layout's`);
});
