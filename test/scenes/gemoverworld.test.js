// @ts-check
// The marks of the gem nodes (src/scenes/gatherHost.js, src/ui/nodeMarks.js GEM_MARK): a gem vein and an Amber Tree wear
// one colour of their own on the compass, in their light and on the Overworld, where their icon is a cut gem. There they
// are named and counted among the ore and the wood. The real gathering host and its real kinds, over nodes laid out by hand.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { OW_ONE_EACH, createGatherHost, groupLabel } from '../../src/scenes/gatherHost.js';
import { gemVeinKind } from '../../src/scenes/gemHost.js';
import { mineKind } from '../../src/scenes/mineHost.js';
import { treeKind } from '../../src/scenes/treeHost.js';
import { AMBER_TREE, GEM_VEIN } from '../../src/net/gemNodes.js';
import { GEM_QUALITIES } from '../../src/net/gemVeins.js';
import { PARTY_GREEN_CSS } from '../../src/net/social.js';
import { createNodeGlowState, nodeGlows } from '../../src/render/nodeGlow.js';
import { SHIP_MARK_CSS } from '../../src/ui/enhanced/enhancedHud.js';
import { QUEST_MARK_CSS } from '../../src/ui/quest/questMarks.js';
import {
  FIRE_MARK_CSS,
  GEM_MARK,
  GEM_MARK_CSS,
  MOTHERLODE_MARK_CSS,
  NODE_MARK_CSS,
  nodeCompassPoints,
  nodeMarkCss,
  nodeMarkRgb,
} from '../../src/ui/nodeMarks.js';
import { TRAVEL_VIEW_MARK_COLORS, gatherGlyph } from '../../src/ui/travel/travelViewHud.js';
import { splitOverworldMarks } from '../overworldMarks.mjs';

const SQUARE = Object.freeze({ px: 405, py: 150 });
const PLENTIFUL = GEM_QUALITIES.find(({ id }) => id === 'plentiful');
const tick = () => new Promise((resolve) => setImmediate(resolve));

/** `count` nodes in a row off the player, `from` metres away and on, each with what `facts` says of it.
 *  @param {string} name @param {number} count @param {number} from @param {object} facts */
const row = (name, count, from, facts) =>
  Array.from({ length: count }, (_, i) => ({ key: `${name}:${i}`, local: [from + i, 0, 0], tier: 1, ...facts }));
const veins = (/** @type {number} */ count, from = 100) =>
  row('ruby', count, from, { what: GEM_VEIN, gem: 'ruby', quality: PLENTIFUL });
const ambers = (/** @type {number} */ count, from = 200) =>
  row('amber', count, from, { what: AMBER_TREE, gem: 'amber', quality: PLENTIFUL });
const ore = (/** @type {number} */ count, from = 10) =>
  row('iron', count, from, { what: 'vein', material: 'metal:iron' });
const trees = (/** @type {number} */ count, from = 20) =>
  row('oak', count, from, { what: 'tree', material: 'log:oak' });

/** The gathering host over these nodes, each stood by its own kind.
 *  @param {{ gems?: any[], mines?: any[], woods?: any[] }} nodes */
async function hostOver({ gems = [], mines = [], woods = [] }) {
  const book = {
    state: { open: true, today: {}, caps: { stores: 5000 } },
    stale: () => false,
    pixel: () => ({ state: 'none' }),
    askPixels: async () => [],
    pump: () => {},
    taken: () => false,
    counting: () => false,
    track: () => ({ rank: 0, specs: { 50: null, 100: null } }),
  };
  const standing = (/** @type {any} */ kind, /** @type {any[]} */ stood) => ({
    ...kind,
    nodesOf: () => stood,
    flatsOf: () => [],
  });
  const entry = { ...SQUARE, samples: new Float32Array(1), tilemap: new Uint8Array(1), batches: [], rocks: [] };
  const host = createGatherHost(
    /** @type {any} */ ({
      book,
      kinds: [
        standing(mineKind({ book }), mines),
        standing(treeKind({ book }), woods),
        standing(gemVeinKind({ book }), gems),
      ],
      hud: { setPrompt() {}, setMeter() {}, toast() {}, banner() {}, setChip() {}, frame() {}, dispose() {} },
      renderer: { createBillboardBatch: () => ({}), destroyBatch() {} },
      getTexture: async () => ({ recordCount: 999 }),
      uploadRecord() {},
      billboardSize: () => ({ w: 0.3, h: 0.3 }),
      flatBatchAabb: () => [0, 0, 0, 0, 0, 0],
      built: () => new Map([[`${SQUARE.px},${SQUARE.py}`, entry]]),
      pixelTranslation: (/** @type {number} */ _x, /** @type {number} */ _y, /** @type {number[]} */ out) =>
        out.fill(0),
      pixelInfo: () => ({ climate: 231, region: 59 }),
      nowMs: () => 0,
      entity: () => ({ items: [] }),
    }),
  );
  host.onBuilt(entry);
  await tick();
  return host;
}

/** What the Overworld marks of these nodes. @param {Parameters<typeof hostOver>[0]} nodes */
async function marksOf(nodes) {
  const host = await hostOver(nodes);
  const marks = splitOverworldMarks(host.overworldGroups([0, 0, 0]));
  host.dispose();
  return marks;
}

test('a gem vein and an Amber Tree wear the gem mark, and ore and wood keep their own', async () => {
  const { singles, groups } = await marksOf({
    gems: veins(1),
    mines: ore(1),
    woods: [...trees(1), ...ambers(1)],
  });
  const worn = Object.fromEntries(singles.map(({ key, kind, color }) => [key.split(':')[2], [kind, color]]));
  assert.deepEqual(worn, {
    ruby: [`gather ${GEM_MARK}`, GEM_MARK_CSS],
    amber: [`gather ${GEM_MARK}`, GEM_MARK_CSS],
    iron: ['gather mining', NODE_MARK_CSS.mining],
    oak: ['gather logging', NODE_MARK_CSS.logging],
  });
  assert.equal(singles.find(({ kind }) => kind === `gather ${GEM_MARK}`)?.label, 'Plentiful Ruby Vein');
  assert.deepEqual(groups, []);
});

test('a gem vein and an Amber Tree are violet on the compass and in their light, and ore and wood keep their own', async () => {
  const host = await hostOver({
    gems: veins(1, 5),
    mines: ore(1, 10),
    woods: [...trees(1, 15), ...ambers(1, 20)],
  });
  const marks = host.marks([0, 0, 0]);
  const colours = [GEM_MARK, 'mining', 'logging', GEM_MARK];
  assert.deepEqual(
    marks.map(({ key }) => key),
    ['ruby:0', 'iron:0', 'oak:0', 'amber:0'],
  );
  assert.deepEqual(
    nodeCompassPoints(marks)?.map(({ mark }) => mark),
    [...colours].reverse(),
    'the nearest drawn last',
  );
  const light = createNodeGlowState();
  const eye = [0, 0, 0];
  nodeGlows(marks, eye, 0, light, []);
  const lit = nodeGlows(marks, eye, 1, light, []);
  assert.deepEqual(
    lit.map(({ rgb }) => rgb),
    colours.map((mark) => nodeMarkRgb(mark)),
  );
  assert.deepEqual(
    marks.map(({ profession }) => profession),
    ['mining', 'mining', 'logging', 'logging'],
    'the profession that works them',
  );
  host.dispose();
});

test('gem nodes are named and counted among the ore and the wood, so the view holds no more of them than the ground', async () => {
  // a vein past Mining's nearest few and an Amber Tree past Logging's, then one of each nearer than all of them
  const far = await marksOf({
    gems: veins(1),
    mines: ore(OW_ONE_EACH),
    woods: [...trees(OW_ONE_EACH), ...ambers(1)],
  });
  const near = await marksOf({
    gems: veins(1, 1),
    mines: ore(OW_ONE_EACH),
    woods: [...trees(OW_ONE_EACH), ...ambers(1, 1)],
  });
  const named = (/** @type {{ singles: any[] }} */ { singles }) =>
    [GEM_MARK, 'mining', 'logging'].map((mark) => singles.filter(({ kind }) => kind === `gather ${mark}`).length);
  assert.deepEqual(named(far), [0, OW_ONE_EACH, OW_ONE_EACH], 'a gem no nearer than the rest is not named');
  assert.deepEqual(named(near), [2, OW_ONE_EACH - 1, OW_ONE_EACH - 1], 'a nearer one takes a place');
  for (const { groups } of [far, near])
    assert.deepEqual(groups.map(({ label }) => label).sort(), [groupLabel('logging', 1), groupLabel('mining', 1)]);
});

/** What one icon draws: its brush's calls, about the point it is drawn at.
 *  @param {string} mark */
function drawingOf(mark) {
  /** @type {any[][]} */
  const calls = [];
  const brush = new Proxy(/** @type {any} */ ({ fillStyle: nodeMarkCss(mark), strokeStyle: '#000', lineWidth: 1 }), {
    get: (held, name) => (name in held ? held[name] : (/** @type {any[]} */ ...args) => calls.push([name, ...args])),
  });
  gatherGlyph(brush, 0, 0, mark, nodeMarkCss(mark));
  return { calls, brush };
}

test('the gem icon is a cut gem of its own: filled, edged, its facets cut, and like no other work’s', () => {
  const { calls, brush } = drawingOf(GEM_MARK);
  const names = calls.map(([name]) => name);
  assert.equal(names.filter((name) => name === 'fill').length, 1);
  assert.equal(names.filter((name) => name === 'stroke').length, 2, 'its edge, then its facets');
  assert.deepEqual([brush.lineWidth, brush.fillStyle], [1, GEM_MARK_CSS], 'the brush as it was handed');
  const outline = calls.slice(0, names.indexOf('closePath')).filter(([, x]) => x !== undefined);
  const tip = outline.reduce((low, corner) => (corner[2] > low[2] ? corner : low));
  assert.equal(outline.length, 5, 'a flat top, two shoulders and a point');
  assert.equal(tip[1], 0, 'its point under its middle');
  for (const other of ['mining', 'logging', 'herbalism', 'hunting', 'fishing', 'a work with none'])
    assert.notDeepEqual(calls, drawingOf(other).calls, other);
});

test('the gem colour is as clear of every other mark, on the Overworld and the compass, as those are of each other', () => {
  const rgb = (/** @type {string} */ hex) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
  const { plate, plateEdge, ...overworld } = TRAVEL_VIEW_MARK_COLORS;
  const others = [...Object.values(NODE_MARK_CSS), ...Object.values(overworld), FIRE_MARK_CSS, MOTHERLODE_MARK_CSS];
  assert.equal(nodeMarkCss(GEM_MARK), GEM_MARK_CSS);
  const compass = [PARTY_GREEN_CSS, QUEST_MARK_CSS, ...Object.values(SHIP_MARK_CSS)];
  assert.equal(`#${nodeMarkRgb(GEM_MARK).map((part) => Math.round(part * 255).toString(16)).join('')}`, GEM_MARK_CSS);
  for (const other of [...others, ...compass]) {
    const apart = Math.hypot(...rgb(GEM_MARK_CSS).map((part, i) => part - rgb(other)[i]));
    assert.ok(apart >= 75, `${apart} from ${other}`);
  }
});
