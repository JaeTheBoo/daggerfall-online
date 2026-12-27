// @ts-check
// What a large open floor costs the nav bake: its walk mask must pack in a browser's worker, its polygons must merge
// in a fraction of a second, and a failed worker must not hand it to the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { Collider } from '../../../src/player/collider.js';
import { bakeSoup, navInputFromCollider, SOUP_AGENT } from '../../../src/ai/nav/navBake.js';
import { bakeHere, isTooLargeForPage, NavClient, PAGE_BAKE_MAX_CELLS } from '../../../src/ai/nav/navClient.js';
import { bakeNavData, buildPolyMesh, hydrateBakedNav } from '../../../src/ai/nav/navmesh.js';
import { trianglesToColliders } from '../../../src/ai/triRaster.js';
import { courtFloorTris, planOfDay } from '../../../src/world/gate/gateArena.js';

const IDENTITY = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
const ANCHOR = [2, 0, 2];
/** A night whose court has five floors: 248 triangles, the largest the gate lays. */
const FIVE_FLOOR_DAY = 1;

/** A square floor of two triangles, `side` metres a side, with a block 2 m high standing at each [x, z] of `blocks`. */
function floorSoup(side, blocks = []) {
  const positions = [],
    indices = [];
  const quad = (...corners) => {
    const start = positions.length / 3;
    for (const corner of corners) positions.push(...corner);
    indices.push(start, start + 1, start + 2, start, start + 2, start + 3);
  };
  quad([0, 0, 0], [side, 0, 0], [side, 0, side], [0, 0, side]);
  for (const [x, z] of blocks) {
    const right = x + 1.5,
      back = z + 2.5;
    quad([x, 0, z], [right, 0, z], [right, 2, z], [x, 2, z]);
    quad([right, 0, z], [right, 0, back], [right, 2, back], [right, 2, z]);
    quad([right, 0, back], [x, 0, back], [x, 2, back], [right, 2, back]);
    quad([x, 0, back], [x, 0, z], [x, 2, z], [x, 2, back]);
  }
  return { positions: new Float32Array(positions), indices: new Uint32Array(indices) };
}

function floorCollider(side) {
  const { positions, indices } = floorSoup(side);
  const collider = new Collider(() => -Infinity);
  collider.addMesh('floor', positions, indices, IDENTITY);
  return collider;
}

/** A worker that dies under its first job. */
class DyingWorker {
  constructor() {
    this.onmessage = null;
    /** @type {((event: { message: string }) => void) | null} */
    this.onerror = null;
  }
  postMessage() {
    setTimeout(() => this.onerror?.({ message: 'out of memory' }), 0);
  }
  terminate() {}
}

/** Runs `action` with the console's warnings kept: its answer and what was said. */
async function withWarnings(action) {
  const said = [],
    warn = console.warn;
  console.warn = (...words) => said.push(words.join(' '));
  try {
    return { value: await action(), said };
  } finally {
    console.warn = warn;
  }
}

test('a large level’s walk mask packs where there is no Buffer, as in a browser’s worker, and comes back whole', () => {
  const nx = 2000,
    nz = 1500; // 375,000 bytes of mask, past the page's argument limit as well as the worker's
  const none = [],
    walkable = [{ walkable: true, reg: 1 }];
  const spans = Array.from({ length: nx * nz }, (_, i) => (i % 7 === 0 ? walkable : none));
  const level = { mesh: { verts: [], polys: [], nvp: 6 }, spans, cs: 0.25, xmin: 0, zmin: 0, nx, nz };
  const packedInNode = bakeNavData(level).walk;
  const nodeBuffer = globalThis.Buffer;
  let packed;
  try {
    // @ts-expect-error - a browser has no Buffer
    globalThis.Buffer = undefined;
    packed = bakeNavData(level);
  } finally {
    globalThis.Buffer = nodeBuffer;
  }
  assert.equal(packed.walk, packedInNode, 'the same text by either road');
  const mask = hydrateBakedNav(packed, []).walkmask;
  assert.equal(mask.length, (nx * nz) / 8);
  for (const i of [0, 1, 6, 7, 14, nx * nz - 1])
    assert.equal((mask[i >> 3] >> (i & 7)) & 1, i % 7 === 0 ? 1 : 0, `cell ${i}`);
});

test('a region’s polygons merge longest shared edge first, the earliest pair on a tie', () => {
  const { positions, indices } = floorSoup(44, [
    [9, 9],
    [21, 14],
    [30, 31],
    [12, 33],
  ]);
  const { chf } = bakeSoup(positions, indices, { floor: -10, anchor: ANCHOR });
  const digest = createHash('sha256')
    .update(JSON.stringify([chf.mesh.verts, chf.mesh.polys]))
    .digest('hex');
  // recorded from the merge that tried every two polygons again after each one
  assert.equal(digest, '86e887cdc6443c5c651e7e44470306722fbea079784ebd75911fb7ad46429458');
});

test('the largest court’s polygons take no longer than a few times its voxels - merging every pair again took 20 times', () => {
  const positions = courtFloorTris(planOfDay(FIVE_FLOOR_DAY).pt);
  const indices = Uint32Array.from({ length: positions.length / 3 }, (_, i) => i);
  assert.equal(indices.length / 3, 248);
  const { chf } = bakeSoup(positions, indices, { floor: -10, anchor: [positions[0], 0, positions[2]] });
  const voxelsFrom = performance.now();
  trianglesToColliders(positions, indices, { cs: SOUP_AGENT.cs, maxSlope: SOUP_AGENT.maxSlope });
  const polygonsFrom = performance.now();
  buildPolyMesh(chf);
  const polygonsMs = performance.now() - polygonsFrom,
    voxelsMs = polygonsFrom - voxelsFrom;
  assert.ok(polygonsMs < voxelsMs * 8, `polygons ${Math.round(polygonsMs)} ms, voxels ${Math.round(voxelsMs)} ms`);
});

test('a soup is too large for the page by the ground it covers, however few its triangles', () => {
  const inputOf = (side) => navInputFromCollider(floorCollider(side));
  assert.equal(inputOf(100).tris, 2);
  assert.equal(isTooLargeForPage(inputOf(100), SOUP_AGENT.cs), true);
  assert.equal(isTooLargeForPage(inputOf(20), SOUP_AGENT.cs), false);
  assert.equal(isTooLargeForPage(inputOf(100), 1), false, 'the same floor at a coarse cell is few cells');
  assert.ok(100 * 100 < PAGE_BAKE_MAX_CELLS);
});

test('a wide floor whose worker died leaves the classic motor standing, on a bake and on a cache hit; a small one bakes here', async () => {
  const wide = floorCollider(100);
  const bake = (collider, store = null) =>
    withWarnings(() =>
      new NavClient({ store, WorkerCtor: DyingWorker }).bake({ collider, anchor: ANCHOR, key: 'floor' }),
    );
  const fresh = await bake(wide);
  assert.ok(fresh.value === null, 'no bake on the page');
  assert.deepEqual(fresh.said, [
    '[enhanced-ai] the nav worker failed on 2 triangles - not baking on the main thread; the classic motor stands (the worker: out of memory)',
  ]);
  const { baked, cs, stats } = bakeHere(navInputFromCollider(wide), ANCHOR);
  const cached = await bake(wide, { get: async () => ({ baked, cs, stats }), set: async () => {} });
  assert.ok(cached.value === null, 'nor a re-cut of the cached one');
  assert.match(cached.said[0], /not re-cutting a cached bake on the main thread/);
  const small = await bake(floorCollider(20));
  assert.ok(small.value && small.value.stats.polys > 0);
});
