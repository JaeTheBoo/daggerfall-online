// @ts-check
// The gem veins and the Amber Trees as a page stands them (src/scenes/gemHost.js, src/scenes/amberTrees.js): the law's
// own nodes on ground nature could stand on, clear of the ore and of each other, in the Bay and past it; a rock in 3D
// that goes as its vein is worked, on a square and in a dungeon; amber on the bark of the tree the player sees; and what
// a harvest says it gave.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  GEM_ROCK_SCALE,
  gemVeinKind,
  gemRockMatrix,
  gemVeinPlan,
  standDungeonGemVein,
  standGemVeins,
} from '../../src/scenes/gemHost.js';
import { AMBER_DROPS, amberDrops, standAmberTrees } from '../../src/scenes/amberTrees.js';
import { NODE_SPACING_M, standMineNodes } from '../../src/scenes/mineHost.js';
import { standTrees, treeClaims, treePlan } from '../../src/scenes/treeHost.js';
import { createGatherHost, storesLine } from '../../src/scenes/gatherHost.js';
import { harvestHauls, haulWords } from '../../src/ui/haulCards.js';
import { AMBER_TREE, DEEP_GEM_VEIN, GEM_VEIN, amberTrees, dungeonGemVein, gemVeins } from '../../src/net/gemNodes.js';
import { GEM_QUALITIES, UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { GEM_PROSPECTOR, ORE_PROSPECTOR } from '../../src/net/miningPerks.js';
import { unknownGemName } from '../../src/net/unknownGemLaw.js';
import { nodeKey, parseNodeKey, trees, utcDayOfMs } from '../../src/net/nodeLaw.js';
import { CLIMATES, REGION_NAMES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { JUNGLE_MEASURES } from '../../src/world/jungle/jungleModels.js';
import { LPT_SCALE_MAX, lptVariety } from '../../src/world/lowPolyTrees.js';
import { turnedAsTree } from '../../src/world/treeBark.js';
import { gemRockModel } from '../../src/world/gemNodeArt.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { WORLD_MAP_TILE_DIM } from '../../src/world/terrain/terrainTiles.js';

const NOON_MS = (20800 * 86_400 + 43_200) * 1000;
const DAY = utcDayOfMs(NOON_MS);
const DRAGONTAIL = REGION_NAMES.indexOf('Dragontail Mountains');
const [HIGH_ROCK, SKYRIM] = [1, 3].map(regionOfTheatre);
const tick = () => new Promise((resolve) => setImmediate(resolve));

/** The first square from a corner whose law stands `least` nodes. @param {{ left: number, top: number, climate: number, region: number }} place
 *  @param {(ground: any) => any[]} law @param {number} least */
function squareOf({ left, top, climate, region }, law, least) {
  for (let index = 0; index < 4000; index++) {
    const ground = { px: left + (index % 80), py: top + Math.floor(index / 80), climate, region };
    if (law({ x: ground.px, y: ground.py, day: DAY, climate, region, confirmed: true }).length >= least) return ground;
  }
  throw new Error('no such square');
}
const VEIN_SQUARES = /** @type {const} */ ([
  ['in the Bay', squareOf({ left: 200, top: 100, climate: CLIMATES.Mountain, region: DRAGONTAIL }, gemVeins, 1)],
  ['past the Bay', squareOf({ left: -160, top: 620, climate: CLIMATES.Mountain, region: SKYRIM }, gemVeins, 2)],
]);
const AMBER_SQUARES = /** @type {const} */ ([
  ['in the Bay', squareOf({ left: 200, top: 100, climate: CLIMATES.Woodlands, region: DRAGONTAIL }, amberTrees, 1)],
  ['past the Bay', squareOf({ left: -160, top: 620, climate: CLIMATES.Woodlands, region: HIGH_ROCK }, amberTrees, 2)],
]);

/** Flat ground of one tile, 3 for stone and 0 for water. @param {number} tile */
const groundOf = (tile) => ({
  samples: new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5),
  tilemap: new Uint8Array(WORLD_MAP_TILE_DIM * WORLD_MAP_TILE_DIM).fill(tile),
});
const STONE = 3;
const WATER = 0;
const apartBy = (/** @type {any} */ a, /** @type {any} */ b) =>
  Math.hypot(a.local[0] - b.local[0], a.local[2] - b.local[2]);
const quality = (/** @type {string} */ id) => {
  const row = GEM_QUALITIES.find((each) => each.id === id);
  assert.ok(row);
  return row;
};

for (const [where, square] of VEIN_SQUARES) {
  test(`${where}, each gem vein of the law stands near its own point, clear of the ore and of the others`, () => {
    const place = { ...square, day: DAY, confirmed: true };
    const ore = standMineNodes({ ...place, ...groundOf(STONE) });
    assert.ok(ore.length > 0, 'ore stands there too');
    const law = gemVeins({ x: square.px, y: square.py, ...place });
    const stood = standGemVeins(place, { ...groundOf(STONE), stood: ore });
    assert.equal(stood.length, law.length);
    stood.forEach((node, index) => {
      const vein = law[index];
      assert.deepEqual(
        [node.what, node.gem, node.quality, node.tier],
        [GEM_VEIN, vein.gem, vein.quality, vein.quality.actTier],
      );
      const { kind, x, y, day, slot } = /** @type {any} */ (parseNodeKey(node.key));
      assert.deepEqual([kind, x, y, day, slot], [GEM_VEIN, square.px, square.py, DAY, vein.slot]);
      const off = Math.hypot(node.local[0] - vein.u * TERRAIN_SIZE, node.local[2] - vein.v * TERRAIN_SIZE);
      assert.ok(off < 40, `${off} m from its point`);
      for (const other of [...ore, ...stood.slice(0, index)])
        assert.ok(apartBy(node, other) >= NODE_SPACING_M, `${node.key} by ${other.key}`);
    });
    assert.deepEqual(standGemVeins(place, { ...groundOf(WATER) }), [], 'none on the water');
    assert.deepEqual(standGemVeins({ ...place, confirmed: false }, groundOf(STONE)), [], 'none on ground not read');
  });

  test(`${where}, a gem vein whose place a node holds already stands clear of it`, () => {
    const place = { ...square, day: DAY, confirmed: true };
    const [alone] = standGemVeins(place, groundOf(STONE));
    const [moved] = standGemVeins(place, { ...groundOf(STONE), stood: [alone] });
    assert.equal(moved.key, alone.key);
    assert.ok(apartBy(moved, alone) >= NODE_SPACING_M, `${apartBy(moved, alone)} m apart`);
  });

  test(`${where}, a gem vein stands at the foot of a rock piece that no other node holds`, () => {
    const place = { ...square, day: DAY, confirmed: true };
    const [vein] = gemVeins({ x: square.px, y: square.py, ...place });
    const [x, z] = [vein.u * TERRAIN_SIZE, vein.v * TERRAIN_SIZE];
    const piece = [x - 2, 0, z + 4, x + 2, 6, z + 8];
    const [node] = standGemVeins(place, { ...groundOf(STONE), rocks: [piece] });
    assert.ok(node.local[2] < piece[2] + 1 && node.local[2] > z, `at its near side: ${node.local}`);
  });
}

test('a richer vein is a larger rock, sunk a little in its ground, and its aim rises with it', () => {
  const [, square] = VEIN_SQUARES[0];
  const [found] = standGemVeins({ ...square, day: DAY, confirmed: true }, groundOf(STONE));
  const heightOf = (/** @type {string} */ id) => {
    const matrix = gemRockMatrix({ ...found, quality: quality(id) });
    assert.ok(matrix[13] < found.local[1], 'its foot under the ground');
    return Math.hypot(matrix[4], matrix[5], matrix[6]);
  };
  const heights = GEM_QUALITIES.map(({ id }) => heightOf(id));
  heights.forEach((height, index) =>
    assert.ok(Math.abs(height - Object.values(GEM_ROCK_SCALE)[index]) < 1e-6, `${GEM_QUALITIES[index].id}: ${height}`),
  );
  assert.ok(heights[0] < heights[1] && heights[1] < heights[2]);
});

test('the rocks of one square face different ways, and each keeps its own', () => {
  const facing = (/** @type {number} */ slot) => {
    const key = nodeKey({ kind: GEM_VEIN, x: 204, y: 118, day: DAY, slot });
    const matrix = gemRockMatrix(/** @type {any} */ ({ key, quality: quality('plentiful'), local: [0, 0, 0] }));
    return (Math.atan2(matrix[8], matrix[0]) * 180) / Math.PI;
  };
  const facings = [0, 1, 2, 3, 4].map(facing);
  assert.deepEqual([0, 1, 2, 3, 4].map(facing), facings);
  const apart = facings.flatMap((one, index) =>
    facings.slice(index + 1).map((other) => Math.abs(((one - other + 540) % 360) - 180)),
  );
  assert.ok(Math.max(...apart) > 90, `${facings}`);
});

/** A vein's plan, `over` what is not as it should be. @param {any} [over] */
const planOf = (over = {}) =>
  gemVeinPlan({
    node: /** @type {any} */ ({ what: GEM_VEIN, gem: 'ruby', quality: quality('bountiful'), tier: 5 }),
    taken: false,
    counting: false,
    rank: 55,
    pick: true,
    full: null,
    ...over,
  });

test('a gem vein that cannot be mined says why', () => {
  assert.deepEqual([planOf().ready, planOf().verb, planOf().harvest], [true, 'Mine the Bountiful Ruby Vein', 'ore']);
  const refusals = [{ taken: true }, { counting: true }, { pick: false }, { full: 'Bag full' }].map((over) =>
    planOf(over),
  );
  assert.deepEqual(
    refusals.map((plan) => plan.ready),
    [false, false, false, false],
  );
  assert.deepEqual(
    refusals.map((plan) => plan.rest),
    ['worked today', 'being counted', 'needs a Pick-Axe', 'Bag full'],
  );
});

/** A book whose gem veins are open, `gone` the keys worked and `spec` the choice made at rank 50.
 *  @param {{ open?: boolean, gone?: Set<string>, spec?: string | null }} [o] */
const bookOf = ({ open = true, gone = new Set(), spec = null } = {}) => ({
  state: { open: true, today: {}, caps: { stores: 5000 } },
  regional: { gemVeinsOpen: () => open, tablesAt: () => undefined, onChanged: () => () => {} },
  stale: () => false,
  refresh: async () => ({ ok: true }),
  pixel: () => ({ state: 'none' }),
  askPixels: async () => [],
  pump: () => {},
  dungeon: () => ({ state: 'confirmed', climate: CLIMATES.Mountain, region: SKYRIM }),
  askDungeon: async () => false,
  held: () => 0,
  taken: (/** @type {string} */ key) => gone.has(key),
  counting: () => false,
  track: () => ({ rank: 0, specs: { 50: spec, 100: null } }),
  harvest: () => new Promise(() => {}),
});
/** The gathering host with the gem veins, after the kinds `before`, over one built square.
 *  @param {any} book @param {any} entry @param {any} square @param {any[]} [before] */
function hostOf(book, entry, square, before = /** @type {any[]} */ ([])) {
  /** @type {number[]} */
  const asked = [];
  const kind = gemVeinKind({ book, rockMesh: async (model) => (asked.push(model), { model }) });
  const host = createGatherHost(
    /** @type {any} */ ({
      book,
      kinds: [...before, kind],
      hud: { setPrompt() {}, setMeter() {}, toast() {}, banner() {}, setChip() {}, frame() {}, dispose() {} },
      renderer: { createBillboardBatch: () => ({}), destroyBatch() {} },
      getTexture: async () => ({ recordCount: 999 }),
      uploadRecord() {},
      billboardSize: () => ({ w: 0.3, h: 0.3 }),
      flatBatchAabb: () => [0, 0, 0, 0, 0, 0],
      built: () => new Map([[`${square.px},${square.py}`, entry]]),
      pixelTranslation: (/** @type {number} */ _x, /** @type {number} */ _y, /** @type {number[]} */ out) =>
        out.fill(0),
      pixelInfo: () => ({ climate: square.climate, region: square.region }),
      nowMs: () => NOON_MS,
      eye: () => ({ pos: [0, 0, 0], dir: [0, 0, 1] }),
      view: () => ({ yaw: 0, pitch: 0 }),
      feet: () => [0, 0, 0],
      entity: () => ({ stats: {}, items: [], wagonItems: [] }),
      keyLabel: () => 'E',
      input: () => ({ held: false, attack: false, choice: false }),
      active: () => true,
      activeDungeon: () => true,
    }),
  );
  return { host, asked };
}

for (const [where, square] of VEIN_SQUARES) {
  test(`${where}, a square's rocks stand among its models, and one mined goes`, async () => {
    const gone = new Set();
    const book = bookOf({ gone });
    const own = { gpu: 'a house' };
    const entry = {
      ...groundOf(STONE),
      px: square.px,
      py: square.py,
      locationRect: null,
      batches: [],
      rocks: [],
      models: [own],
    };
    const { host, asked } = hostOf(book, entry, square);
    host.onBuilt(entry);
    await tick();
    const nodes = host.nodesOf(square.px, square.py);
    assert.ok(nodes.length >= 1);
    assert.deepEqual(
      asked,
      nodes.map((/** @type {any} */ node) => gemRockModel(node.gem)),
    );
    assert.equal(entry.models.length, nodes.length + 1);
    assert.equal(entry.models[0], own, 'the square keeps its own');
    const rock = /** @type {any} */ (entry.models[1]);
    assert.deepEqual([rock.local[12], rock.local[14]], [nodes[0].local[0], nodes[0].local[2]].map(Math.fround));
    assert.equal(rock._box.length, 6, 'a box to be drawn by');
    gone.add(nodes[0].key);
    host.onBuilt(entry);
    await tick();
    assert.equal(entry.models.length, nodes.length, 'the mined one gone, the others once each');
    host.dispose();
  });
}

test("the host's gem veins keep clear of the nodes of the kinds before them", async () => {
  const [, square] = VEIN_SQUARES[0];
  const entry = {
    ...groundOf(STONE),
    px: square.px,
    py: square.py,
    locationRect: null,
    batches: [],
    rocks: [],
    models: [],
  };
  const [alone] = standGemVeins({ ...square, day: DAY, confirmed: true }, groundOf(STONE));
  const ore = {
    id: 'ore',
    nodesOf: () => [{ key: 'ore', what: 'ore', local: alone.local }],
    gone: () => false,
    flatsOf: () => [],
  };
  const { host } = hostOf(bookOf(), entry, square, [ore]);
  host.onBuilt(entry);
  await tick();
  const vein = host.nodesOf(square.px, square.py).find((/** @type {any} */ node) => node.key === alone.key);
  assert.ok(vein && apartBy(vein, alone) >= NODE_SPACING_M);
  host.dispose();
});

test('a page told of no gem veins stands none', async () => {
  const [, square] = VEIN_SQUARES[0];
  const entry = {
    ...groundOf(STONE),
    px: square.px,
    py: square.py,
    locationRect: null,
    batches: [],
    rocks: [],
    models: [],
  };
  const { host } = hostOf(bookOf({ open: false }), entry, square);
  host.onBuilt(entry);
  await tick();
  assert.deepEqual([host.nodesOf(square.px, square.py), entry.models], [[], []]);
  host.dispose();
});

test("a Gem Prospector's page stands the veins a Gem Prospector alone finds, on a square and in a dungeon", async () => {
  const [, square] = VEIN_SQUARES[1];
  const entry = {
    ...groundOf(STONE),
    px: square.px,
    py: square.py,
    locationRect: null,
    batches: [],
    rocks: [],
    models: [],
  };
  const law = { x: square.px, y: square.py, ...square, day: DAY, confirmed: true };
  const wanted = gemVeins({ ...law, prospector: true }).length;
  assert.ok(wanted > gemVeins(law).length);
  const { host } = hostOf(bookOf({ spec: GEM_PROSPECTOR }), entry, square);
  host.onBuilt(entry);
  await tick();
  assert.equal(host.nodesOf(square.px, square.py).length, wanted);
  host.dispose();

  const deep = { day: DAY, confirmed: true, tables: undefined, wall: () => [3, 1, 4] };
  const own = Array.from({ length: 4000 }, (_, id) => id + 1).find(
    (dungeon) => !dungeonGemVein({ dungeon, ...deep }) && dungeonGemVein({ dungeon, ...deep, prospector: true }),
  );
  assert.ok(own);
  const veinsFor = (/** @type {string | null} */ spec) =>
    gemVeinKind({ book: bookOf() }).dungeonNodesOf?.(
      /** @type {any} */ ({ dungeon: own, ...deep, specs: () => ({ 50: spec, 100: null }) }),
    );
  assert.deepEqual([null, ORE_PROSPECTOR, GEM_PROSPECTOR].map((spec) => veinsFor(spec)?.length), [0, 0, 1]);
});

/** A dungeon with a Diamond vein today. */
const VEIN_DUNGEON = Array.from({ length: 4000 }, (_, id) => id + 1).find((dungeon) =>
  dungeonGemVein({ dungeon, day: DAY, confirmed: true }),
);
const WALL = [3, 1, 4];

test("a dungeon's Diamond vein stands on its wall among the dungeon's own models, and goes as the player leaves", async () => {
  assert.ok(VEIN_DUNGEON);
  const place = { dungeon: VEIN_DUNGEON, day: DAY, confirmed: true, tables: undefined };
  const [node] = standDungeonGemVein({ ...place, wall: () => WALL });
  assert.deepEqual([node.what, node.gem, node.local], [DEEP_GEM_VEIN, 'diamond', WALL]);
  assert.deepEqual(standDungeonGemVein({ ...place, wall: () => null }), [], 'no wall, no vein');
  assert.deepEqual(standDungeonGemVein({ ...place, confirmed: false, wall: () => WALL }), []);
  const [, square] = VEIN_SQUARES[1];
  const door = { gpu: 'a door' };
  const draws = [door];
  const { host } = hostOf(bookOf(), null, square);
  host.enterDungeon({
    id: VEIN_DUNGEON,
    climate: CLIMATES.Mountain,
    region: SKYRIM,
    wall: () => WALL,
    stand: async () => null,
    drop() {},
    draws,
  });
  await tick();
  assert.equal(draws.length, 2);
  assert.deepEqual(/** @type {any} */ (draws[1]).gpu, { model: gemRockModel('diamond') });
  host.leaveDungeon();
  await tick();
  assert.deepEqual(draws, [door], "the dungeon's own alone");
  host.dispose();
});

test('a forest with fewer trees than nodes gives each tree to one node, and then none', () => {
  const claim = treeClaims({
    forest: {
      trees: [
        { id: 1, x: 10, z: 10 },
        { id: 2, x: 90, z: 90 },
      ],
    },
  });
  assert.deepEqual([claim(12, 12)?.id, claim(12, 12)?.id, claim(12, 12)], [1, 2, null]);
});

/** A forest of plain tree pictures, one on each of the square's Amber Trees and its other trees. @param {any} square */
function forestOf(square) {
  const law = { x: square.px, y: square.py, day: DAY, climate: square.climate, region: square.region, confirmed: true };
  const points = [...trees(law), ...amberTrees(law)];
  return {
    trees: points.map(({ u, v }, id) => ({
      id,
      group: 'plain',
      i: id,
      x: u * TERRAIN_SIZE,
      y: 5,
      z: v * TERRAIN_SIZE,
    })),
    groups: new Map([['plain', { batch: {} }]]),
  };
}
const centersOf = (/** @type {any[]} */ drops) => drops.flatMap((/** @type {any} */ row) => row.centers);

for (const [where, square] of AMBER_SQUARES) {
  test(`${where}, an Amber Tree is a tree of the forest that no other node holds, with its amber on its trunk`, () => {
    const forest = forestOf(square);
    const claim = treeClaims({ forest });
    const place = { ...square, day: DAY, confirmed: true, claim };
    const felled = standTrees(place);
    const amber = standAmberTrees({ ...place, forest, lift: 1.2 });
    assert.equal(amber.length, amberTrees({ x: square.px, y: square.py, ...place }).length);
    const flats = [...felled, ...amber].map((node) => node.flat.id);
    assert.equal(new Set(flats).size, flats.length, 'one node a tree');
    for (const node of amber) {
      assert.deepEqual([node.what, node.gem, parseNodeKey(node.key)?.kind], [AMBER_TREE, 'amber', AMBER_TREE]);
      const centers = centersOf(node.drops);
      assert.equal(centers.length, AMBER_DROPS[/** @type {keyof typeof AMBER_DROPS} */ (node.quality.id)]);
      for (const [x, y, z] of centers) {
        assert.ok(Math.abs(Math.hypot(x - node.flat.x, z - node.flat.z) - 0.23) < 1e-6, 'on the bark');
        assert.ok(y > node.flat.y + 0.29 && y < node.flat.y + 1.36, `${y - node.flat.y} m up`);
      }
    }
    assert.deepEqual(standAmberTrees({ ...place, claim: () => null, forest, lift: 1.2 }), [], 'no tree left, no Amber');
  });
}

test("a 3D tree's amber sits on that tree's own bark, as large and as turned as the tree stands", () => {
  let asked = 0;
  const bark = (/** @type {any[]} */ spots) => {
    asked++;
    return spots.map((_, spot) => (spot % 5 === 4 ? null : [0.5, 0.1]));
  };
  const flat = { id: 0, group: 'model', i: 1, x: 100, y: 2, z: 200 };
  const forest = { groups: new Map([['model', { batch: { lptProto: { bark } }, scales: [1, 0.9] }]]) };
  const tree = { forest, flat, quality: quality('plentiful'), px: 5, py: 6 };
  const centers = centersOf(amberDrops(tree));
  amberDrops(tree);
  assert.equal(asked, 1, "a tree's bark is found once");
  const scale = 0.9 * LPT_SCALE_MAX;
  const turned = turnedAsTree([0.5, 0.1], lptVariety(5, 6, 100, 200, false).yaw);
  const reach = Math.hypot(0.5, 0.1) * scale + 0.03;
  const onBark = centers.filter(([x, , z]) => {
    const [across, along] = [x - 100, z - 200];
    assert.ok(Math.abs(Math.hypot(across, along) - reach) < 1e-6, 'a spot with no bark hangs as far out as the rest');
    return Math.abs(across * turned[1] - along * turned[0]) < 1e-6 && across * turned[0] + along * turned[1] > 0;
  });
  assert.ok(onBark.length >= 11, `${onBark.length} of 14 on the bark the tree told`);
});

test("a jungle tree's amber hangs round its own trunk", () => {
  const flat = { id: 0, group: null, jungle: 0, js: 1.5, x: 10, y: 0, z: 10 };
  const centers = centersOf(amberDrops({ forest: null, flat, quality: quality('bountiful'), px: 1, py: 1 }));
  assert.equal(centers.length, AMBER_DROPS.bountiful);
  const reach = JUNGLE_MEASURES[0].trunk * 1.5 + 0.03;
  for (const [x, , z] of centers) assert.ok(Math.abs(Math.hypot(x - 10, z - 10) - reach) < 1e-6);
});

/** The rank each quality asks. */
const QUALITY_RANKS = Object.freeze([
  ['sparse', 0],
  ['plentiful', 25],
  ['bountiful', 55],
]);

test('a richer gem vein asks a higher Mining rank, and says which', () => {
  for (const [id, rank] of /** @type {[string, number][]} */ (QUALITY_RANKS)) {
    const node = { what: GEM_VEIN, gem: 'ruby', quality: quality(id), tier: quality(id).actTier };
    assert.equal(planOf({ node, rank }).ready, true, `${id} at ${rank}`);
    if (rank === 0) continue;
    const short = planOf({ node, rank: rank - 1 });
    assert.deepEqual([short.ready, short.rest, short.needsRank], [false, `needs Mining ${rank}`, rank]);
  }
});

test('an Amber Tree is called by its Amber, and a richer one asks a higher Logging rank', () => {
  for (const [id, rank] of /** @type {[string, number][]} */ (QUALITY_RANKS)) {
    const node = { what: AMBER_TREE, gem: 'amber', quality: quality(id), tier: quality(id).actTier, material: 'wood:pine' };
    const planAt = (/** @type {number} */ held) =>
      treePlan({ node, taken: false, counting: false, rank: held, axe: true, storesFull: () => false });
    assert.deepEqual(
      [planAt(rank).ready, planAt(rank).verb.toLowerCase()],
      [true, `fell the ${id} amber tree`],
      `${id} at ${rank}`,
    );
    if (rank === 0) continue;
    const short = planAt(rank - 1);
    assert.deepEqual([short.ready, short.rest, short.needsRank], [false, `needs Logging ${rank}`, rank]);
  }
});

test('a harvest says the gems it gave and the Unknown Gem it found', () => {
  const answer = {
    qty: 1,
    material: 'gem:flawed-ruby',
    extra: 'gem:flawed-ruby',
    extraQty: 2,
    unknownGem: { type: 'accessory', id: '0123456789abcdef' },
    carry: true,
    extraCarried: { own: 2 },
  };
  assert.equal(
    storesLine(answer),
    '+3 Flawed Rubies to your bag, and an Unknown Accessory Gem to your pack',
    'gems of one grade in one count',
  );
  assert.equal(
    storesLine({ ...answer, extra: 'gem:chipped-ruby', unknownGem: null }),
    '+1 Flawed Ruby and 2 Chipped Rubies to your bag',
  );
  const cards = harvestHauls(answer);
  const found = haulWords(cards.at(-1));
  assert.deepEqual([found.plus, found.name, found.tag], ['+1', 'Unknown Accessory Gem', 'Carried']);
  assert.ok(cards.at(-1).image, 'in its own picture');
  for (const type of UNKNOWN_GEM_TYPES) assert.match(unknownGemName(type), /^Unknown \w+ Gem$/);
  assert.equal(harvestHauls({ ...answer, unknownGem: null }).length, cards.length - 1);
});
