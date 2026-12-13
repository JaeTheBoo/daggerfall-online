// @ts-check
// A node's common draws as shares (src/net/commonDraws.js): each held to what the node law itself draws on read ground
// with no region's rare resources, counted over many pixels, and a few worked by hand.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { tableShares, veinShares, woodShares, herbShares, COMMON_CLIMATES } from '../../src/net/commonDraws.js';
import { vein, tree, herbPatch, VEIN_TABLES, WOOD_TABLES, HERB_TABLES, PINE_WOOD, PINE_SHARE } from '../../src/net/nodeLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';

/** The pixels counted, across and down, and how far a counted share may stand from its law's. */
const ACROSS = 200;
const DOWN = 100;
const SHARE_SLACK = 0.015;

/**
 * How often each key comes up in a node's first slot over the counted pixels, as shares.
 * @param {(x: number, y: number) => ({ material?: string, herb?: number } | null)} nodeAt
 */
function countedShares(nodeAt) {
  /** @type {Map<string, number>} */
  const counts = new Map();
  let nodes = 0;
  for (let y = 0; y < DOWN; y++) {
    for (let x = 0; x < ACROSS; x++) {
      const node = nodeAt(x, y);
      if (!node) continue;
      const key = node.material ?? `herb ${node.herb}`;
      counts.set(key, (counts.get(key) ?? 0) + 1);
      nodes++;
    }
  }
  return new Map([...counts].map(([key, count]) => [key, count / nodes]));
}

/** Each share against the law's counted one, and nothing the law draws left out. */
function assertShares(label, shares, counted) {
  const keys = shares.map((share) => share.material ?? `herb ${share.herb}`);
  assert.deepEqual([...counted.keys()].filter((key) => !keys.includes(key)), [], `${label}: every draw the law makes is listed`);
  for (const [index, share] of shares.entries()) {
    const seen = counted.get(keys[index]) ?? 0;
    assert.ok(Math.abs(seen - share.share) <= SHARE_SLACK, `${label} ${keys[index]}: share ${share.share.toFixed(3)}, the law's ${seen.toFixed(3)}`);
  }
  const sum = shares.reduce((total, share) => total + share.share, 0);
  assert.ok(Math.abs(sum - 1) < 1e-9, `${label}: the shares make the whole`);
}

const lawOf = (/** @type {number} */ climate) => ({ day: 3, slot: 0, climate, region: null, confirmed: true });

test("a vein's common shares are what the law draws on read ground with no rare resource, each climate's", () => {
  for (const climate of Object.keys(VEIN_TABLES).map(Number)) {
    assertShares(`vein ${climate}`, veinShares(climate), countedShares((x, y) => vein({ x, y, ...lawOf(climate) })));
  }
});

test("a tree's common shares are what the law draws, Pine first in a forest with no tier 1 wood", () => {
  for (const climate of Object.keys(WOOD_TABLES).map(Number)) {
    assertShares(`tree ${climate}`, woodShares(climate), countedShares((x, y) => tree({ x, y, ...lawOf(climate), jungle: false })));
  }
});

test("a herb's common shares are the law's first draw, every herb counted as in season", () => {
  for (const climate of Object.keys(HERB_TABLES).map(Number)) {
    assertShares(`herb ${climate}`, herbShares(climate), countedShares((x, y) => herbPatch({ x, y, ...lawOf(climate), seasonalEye: true })));
  }
});

test('the shares worked by hand: Gold at half its tier on the Mountain, Pine before the Woodlands own, herbs by tier', () => {
  const mountain = Object.fromEntries(veinShares(CLIMATES.Mountain).map((share) => [share.material, share.share]));
  // Iron 40, Silver 15, Gold half of 10
  assert.ok(Math.abs(mountain['metal:gold'] - 5 / 60) < 1e-9);
  assert.ok(Math.abs(mountain['metal:iron'] - 40 / 60) < 1e-9);
  assert.deepEqual(
    veinShares(CLIMATES.Mountain).map((share) => share.tier),
    [4, 3, 1],
    'highest tier first',
  );
  const woods = woodShares(CLIMATES.Woodlands);
  assert.equal(woods.find((share) => share.material === PINE_WOOD)?.share, PINE_SHARE);
  // Oak 25 and Cherry 15 share what Pine leaves
  assert.ok(Math.abs((woods.find((share) => share.material === 'log:oak')?.share ?? 0) - (1 - PINE_SHARE) * (25 / 40)) < 1e-9);
  assert.deepEqual(woodShares(CLIMATES.Mountain), [{ material: PINE_WOOD, tier: 1, share: 1 }], 'a forest with its own tier 1 stands no extra Pine');
  const herbs = herbShares(CLIMATES.Mountain);
  assert.ok(Math.abs((herbs.find((share) => share.herb === 13)?.share ?? 0) - 25 / 65) < 1e-9, 'the one tier 2 herb takes its tier whole');
  assert.ok(Math.abs((herbs.find((share) => share.herb === 14)?.share ?? 0) - 40 / 65 / 2) < 1e-9, 'two tier 1 herbs split theirs');
});

test('no common draws where a climate grows none, and every climate some table holds is listed', () => {
  assert.deepEqual(veinShares(CLIMATES.Ocean), []);
  assert.deepEqual(woodShares(CLIMATES.Desert), []);
  assert.deepEqual(herbShares(CLIMATES.Ocean), []);
  assert.deepEqual(tableShares([]), []);
  const held = new Set([...Object.keys(VEIN_TABLES), ...Object.keys(WOOD_TABLES), ...Object.keys(HERB_TABLES)].map(Number));
  assert.deepEqual([...COMMON_CLIMATES], [...held].sort((first, second) => first - second));
  assert.ok(!COMMON_CLIMATES.includes(CLIMATES.Ocean));
});
