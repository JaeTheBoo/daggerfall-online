// @ts-check
// Where a 3D tree's bark is (src/world/treeBark.js): the first face met from the trunk's own middle, wherever the trunk
// stands on its root, the leaves left out where the tree has solid wood. Read on a made square trunk, and on every tree
// the game ships.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { barkAt, turnedAsTree } from '../../src/world/treeBark.js';
import { readLowPolyTrees } from '../../src/world/lowPolyTrees.js';
import { TREE_RECORDS } from '../../src/world/terrain/terrainNature.js';

/** An upright square post, two triangles a side, from the ground to `top`. @param {number[]} middle @param {number} half @param {number} top */
function post([x, z], half, top) {
  const corners = [
    [x - half, z - half],
    [x + half, z - half],
    [x + half, z + half],
    [x - half, z + half],
  ];
  return corners.flatMap(([ax, az], side) => {
    const [bx, bz] = corners[(side + 1) % 4];
    return [
      [ax, 0, az],
      [bx, 0, bz],
      [bx, top, bz],
      [ax, 0, az],
      [bx, top, bz],
      [ax, top, az],
    ];
  });
}

/** A set of one tree, as readLowPolyTrees answers one: each part its own faces. @param {{ points: number[][], opaque: boolean }[]} parts @param {number[]} [scale] */
function treeSet(parts, scale = [1, 1, 1]) {
  const points = parts.flatMap((part) => part.points);
  const vertices = new Float32Array(points.flatMap((point) => [...point, 0, 1, 0, 0, 0]));
  const indices = new Uint16Array(points.map((_, index) => index));
  const treesBin = new Uint8Array(vertices.byteLength + indices.byteLength);
  treesBin.set(new Uint8Array(vertices.buffer), 0);
  treesBin.set(new Uint8Array(indices.buffer), vertices.byteLength);
  let first = 0;
  const subs = parts.map((part) => {
    const range = [first, part.points.length];
    first += part.points.length;
    return range;
  });
  const tree = { mesh: 0, scale, subs: parts.map(({ opaque }) => ({ opaque })) };
  return {
    trees: { treesBin, json: { vertexBytes: vertices.byteLength }, meshes: [{ vertex: 0, index: 0, subs }] },
    tree,
  };
}
const near = (
  /** @type {readonly number[] | null} */ place,
  /** @type {number[]} */ wanted,
  /** @type {string} */ what,
) => {
  assert.ok(place, `${what}: no bark`);
  place.forEach((value, axis) =>
    assert.ok(Math.abs(value - wanted[axis]) < 1e-5, `${what}: ${place}, wanted ${wanted}`),
  );
};
const EAST = 0;
const NORTH = Math.PI / 2;

test("a trunk's bark is met from its own middle, off its root and before its leaves", () => {
  const trunk = { points: post([1, -2], 0.3, 4), opaque: true };
  const leaves = { points: post([1, -2], 0.15, 4), opaque: false };
  const { trees, tree } = treeSet([trunk, leaves]);
  const [east, north, over] = barkAt(trees, tree, [
    { height: 1, angle: EAST },
    { height: 3, angle: NORTH },
    { height: 5, angle: EAST },
  ]);
  near(east, [1.3, -2], 'its east face');
  near(north, [1, -1.7], 'its north face');
  assert.equal(over, null, 'nothing over its top');
});

test("a tree with no solid part is read by its cards, and the faces at a trunk's very middle are passed by", () => {
  const cards = { points: [...post([0, 0], 0.05, 4), ...post([0, 0], 0.5, 4)], opaque: false };
  const { trees, tree } = treeSet([cards]);
  near(barkAt(trees, tree, [{ height: 2, angle: EAST }])[0], [0.5, 0], 'the outer card');
});

test("the bark is in the tree's own scale, and a place turns about the root as the tree does", () => {
  const { trees, tree } = treeSet([{ points: post([0, 0], 0.3, 1), opaque: true }], [2, 4, 3]);
  const [east, north] = barkAt(trees, tree, [
    { height: 3.5, angle: EAST },
    { height: 3.5, angle: NORTH },
  ]);
  near(east, [0.6, 0], 'twice as wide');
  near(north, [0, 0.9], 'three times as deep');
  near(turnedAsTree([1, 0], Math.PI / 2), [0, -1], 'a quarter turn');
  near(turnedAsTree([0.3, 0.4], 0), [0.3, 0.4], 'no turn');
});

test('every tree the game ships in 3D has bark all round, within a reach a drop of amber can hang on', () => {
  const folder = new URL('../../vendor/low-poly-trees/Trees/', import.meta.url);
  const own = (/** @type {string} */ file) => new Uint8Array(readFileSync(new URL(file, folder)));
  const set = readLowPolyTrees(
    JSON.parse(readFileSync(new URL('trees.json', folder), 'utf8')),
    own('trees.bin'),
    own('atlases.bin'),
  );
  const ways = Array.from({ length: 8 }, (_, way) => (way * Math.PI) / 4);
  let read = 0;
  for (const [archive, records] of Object.entries(TREE_RECORDS)) {
    for (const record of records) {
      const tree = set.protos.get(`${archive}_${record}`);
      if (!tree) continue;
      const found = barkAt(
        set,
        tree,
        ways.map((angle) => ({ height: 1.4, angle })),
      ).filter((place) => place !== null);
      const isSolid = tree.subs.some((/** @type {any} */ part) => part.opaque);
      if (isSolid) assert.equal(found.length, ways.length, `${archive}_${record}: bark every way`);
      for (const place of found) assert.ok(Math.hypot(...place) < 3, `${archive}_${record}: ${place}`);
      read++;
    }
  }
  assert.ok(read > 20, `${read} trees read`);
});
