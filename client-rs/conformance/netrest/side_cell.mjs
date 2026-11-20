// The cell tree, held to the JS: client-rs/crates/dfo-netrest/tests/side_cell.rs reads fixtures/netrest/side_cell.json.
// Cells past the Iliac Bay (negative, and past the Bay's 63 x 32 cells) are covered: the tree is Tamriel's.
// Run: node client-rs/conformance/netrest/side_cell.mjs
import { netCases } from './cases.mjs';
import * as CT from '../../../src/net/cellTree.js';

const { add, write } = netCases();
let s0 = 0xce11;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));
const pick = (a) => a[ri(0, a.length - 1)];

add('cell.consts', [], [CT.CELL_LEVEL_MAX, CT.TREE_NODES_MAX, CT.L0_TREE, [0, 1, 2, 3, 4].map(CT.nodeSize)]);
const keys = ['world:0,0', 'world:5,-3', 'world:-0,7', 'world:999,-999', 'world:1000,1', 'world:120,64', 'cell:1:0,0', 'cell:4:-8,3', 'cell:5:0,0', 'cell:0:1,1', 'cell:2:-0,1',
  'cell:3:15,-16', 'cell:4:62,31', 'x', '', 'world:1,2,3', 'cell:1:1', 'world: 1,2'];
for (const k of keys) {
  add('cell.node', [k], [CT.parseNode(k), CT.nodeLevelOf(k), CT.nodeBounds(k), CT.cellsOfNode(k), CT.parentNode(k), CT.childNodes(k), CT.isNodeRoom(k)]);
  for (const c of ['world:0,0', 'world:3,1', 'world:-1,-1', 'world:15,15', 'world:16,0', 'world:-16,-17', 'world:500,250']) add('cell.holdsCell', [k, c], CT.nodeHoldsCell(k, c));
  for (const [px, py] of [[0, 0], [15.9, 3], [16, 0], [-0.1, -0.1], [255.5, 100], [NaN, 0], [-130, 50], [9000, 4000]]) add('cell.holds', [k, px, py], CT.nodeHolds(k, px, py));
}
for (let i = 0; i < 60; i++) {
  const L = ri(0, 4), cx = ri(-300, 300), cy = ri(-300, 300);
  add('cell.at', [L, cx, cy], [CT.nodeAt(L, cx, cy), CT.cellNodeKey(L, cx, cy)]);
}
const raws = [CT.L0_TREE, { v: 1, base: 2, split: ['cell:2:0,0', 'cell:1:1,1'], joined: ['cell:3:0,0'] }, { v: 1, base: 2, split: ['cell:3:0,0'] }, { v: 1, base: 2, joined: ['cell:1:0,0'] },
  { v: 1, base: 5 }, { v: 2, base: 0 }, { v: 1, base: 1.5 }, { v: 1, base: 0, split: ['cell:1:0,0', 'cell:1:0,0'] }, { v: 1, base: 0, split: 'x' }, { v: 1, base: 0, split: null, joined: null },
  { v: 1, base: 4, split: ['cell:4:0,0', 'cell:3:1,1', 'world:0,0'] }, null, [], 'x', { v: 1, base: 0, split: [5] }];
for (const r of raws) add('cell.read', [r], CT.readTree(r));
for (const v of [null, '', 'off', '1', '4', '5', 3, 0, 'on', ' 2', undefined]) add('cell.seed', [v ?? null], CT.cellSeedOf(v));
for (const l of [0, 1, 4, 5, -1, 1.5]) add('cell.seedTree', [l], CT.seedTree(l));

// trees grown by splits and merges, with leaves and moves read off each
for (let run = 0; run < 16; run++) {
  const seed = ri(0, 4);
  let tree = CT.seedTree(seed);
  const steps = [];
  const base = [ri(-20, 20) * 16, ri(-20, 20) * 16];
  for (let k = 0; k < 14; k++) {
    const fine = `world:${base[0] + ri(0, 31)},${base[1] + ri(0, 31)}`;
    const leaf = CT.leafOf(tree, fine);
    let move;
    if (rnd() < 0.6) {
      const key = rnd() < 0.8 ? leaf : CT.parentNode(leaf) ?? leaf;
      move = { kind: 'split', from: [key], to: CT.childNodes(key) };
    } else {
      const p = CT.parentNode(leaf);
      move = { kind: 'merge', from: p ? CT.childNodes(p) : [], to: [p ?? leaf] };
    }
    const next = CT.treeAfter(tree, move);
    steps.push([[fine, move], [leaf, CT.isLeaf(tree, leaf), CT.isReached(tree, leaf), CT.isSplit(tree, leaf), CT.isL0Tree(tree), next]]);
    if (next) tree = next;
  }
  add('cell.grow', [seed, steps.map((s) => s[0])], steps.map((s) => s[1]));
  // a move due over the grown tree
  const leaves = [];
  for (let i = 0; i < 20; i++) leaves.push(CT.leafOf(tree, `world:${base[0] + ri(0, 31)},${base[1] + ri(0, 31)}`));
  const counts = new Map(), cool = {}, dwell = { over: {}, under: {} };
  for (const l of leaves) counts.set(l, pick([0, 1, 5, 40, 80]));
  for (const l of leaves) if (rnd() < 0.2) cool[l] = pick([500, 2000]);
  for (const l of leaves) if (rnd() < 0.3) dwell.over[l] = pick([0, 900]);
  for (const l of leaves) { const p = CT.parentNode(l); if (p && rnd() < 0.3) dwell.under[p] = pick([0, 900]); }
  const law = { splitAt: 30, splitDwellMs: 500, mergeAt: 10, mergeDwellMs: 800 };
  add('cell.due', [CT.readTree(tree) && tree, [...counts], dwell, cool, 1000, law], CT.cellMoveDue(tree, counts, dwell, cool, 1000, law));
}
// rows parted by node
{
  const targets = ['cell:1:0,0', 'world:5,5', 'cell:2:-1,0', 'cell:1:0,0'];
  const rows = Array.from({ length: 30 }, () => (rnd() < 0.1 ? null : [rr(-70, 70), rr(-10, 100)]));
  const { by, rest } = CT.partitionRows(rows.map((p, i) => ({ i, p })), (r) => r.p, targets);
  add('cell.part', [rows, targets], [[...by].map(([t, l]) => [t, l.map((r) => r.i)]), rest.map((r) => r.i)]);
}

console.log('side_cell:', write('side_cell.json'));
