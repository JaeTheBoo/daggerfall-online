// Every herb node is one harvest, its herbs. Foraging's four foods grow at nodes of their own, in their lore's
// homes. A herb that grows on trees stands at one of the forest's trees, never one Logging stands that day. A
// node's plaque boxes its ingredient's effects, "?" for one Alchemy cannot read yet.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { HERB_LANDS, TREE_HERBS, EVERYWHERE, ALL_YEAR } from '../../src/net/herbLands.js';
import { herbPatches, herbTableAt, trees, utcDayOfMs } from '../../src/net/nodeLaw.js';
import { FOOD_HERBS } from '../../src/net/professionLaw.js';
import { mixIngredientOf, mixEffectById, mixShownEffects } from '../../src/net/mixLaw.js';
import { CLIMATES } from '../../src/formats/mapsFile.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { herbKind, standPatches, patchEffects } from '../../src/scenes/herbHost.js';
import { treeKind, jungleTreeMark, TREE_MARK, TRUNK_LIFT } from '../../src/scenes/treeHost.js';
import { setMixRank, mixEffectName } from '../../src/systems/mixShown.js';
import { resolveHover, frameSignature } from '../../src/systems/worldHover.js';
import { showWorldPlaque, destroyWorldPlaque } from '../../src/ui/worldPlaque.js';
import { ENHANCED_CSS } from '../../src/ui/enhanced/enhancedStyle.js';
import { _setDrawWatchdogForTests } from '../../src/ui/drawWatchdog.js';
import { setForagingHost } from '../../src/systems/foraging/foragingInstall.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { rig, PX } from '../gatherRig.mjs';

const WOODS = CLIMATES.Woodlands;
const GLENUMBRA = 59;
const DAY = utcDayOfMs((20500 * 86_400 + 43_200) * 1000);
const CYRODIIL = regionOfTheatre(9);
const [APPLE, ORANGE, MUSHROOM, EGG] = [1608, 1609, 1610, 1611];
const flatGround = () => ({
  samples: new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5),
  tilemap: new Uint8Array(128 * 128).fill(2),
});
/** A Woodlands pixel whose day grows two tree herbs or more and a herb on the ground. */
const PIXEL = (() => {
  for (let x = 400; x < 500; x++) {
    const law = herbPatches({ x, y: 150, day: DAY, climate: WOODS });
    const onTrees = law.filter((p) => TREE_HERBS.has(p.herb));
    if (onTrees.length >= 2 && onTrees.length < law.length) return { x, y: 150, law };
  }
  throw new Error('no pixel with two tree herbs');
})();
/** A forest flat `id` at a local point. */
const flatAt = (id, x, z) => ({ id, group: '504_12', i: id, x, y: 0, z });

test('HERB-NODES the foods: Foraging\'s four grow at nodes of their own, Common and all year; the Apple, the Mushroom and the Egg everywhere on their climates, the Orange in Cyrodiil alone - never on the Bay\'s ground, read or not (mutants: the Orange everywhere; a food out of season)', () => {
  const lands = new Map(HERB_LANDS.map((land) => [land.herb, land]));
  for (const food of FOOD_HERBS.keys()) {
    const land = lands.get(food);
    assert.ok(land, `${food} grows`);
    assert.deepEqual([land.rarity, land.season, land.dfu], [1, ALL_YEAR, false], `${food}: Common, all year`);
  }
  for (const food of [APPLE, MUSHROOM, EGG]) assert.deepEqual(lands.get(food).homes, [EVERYWHERE]);
  const herbsOf = (climate, region, read) => (herbTableAt(climate, region, read) ?? []).map((e) => e.herb);
  assert.ok(herbsOf(WOODS, CYRODIIL, true).includes(ORANGE), 'Cyrodiil\'s woods, read');
  assert.ok(herbsOf(CLIMATES.Subtropical, CYRODIIL, true).includes(ORANGE), 'and its warm south');
  assert.equal(herbsOf(WOODS, 17, true).includes(ORANGE), false, 'a Bay region\'s woods: none');
  assert.equal(herbsOf(WOODS, null, false).includes(ORANGE), false, 'unread ground: none');
  for (const food of [APPLE, MUSHROOM]) assert.ok(herbsOf(WOODS, 17, true).includes(food) && herbsOf(WOODS, CYRODIIL, true).includes(food));
  assert.ok(herbsOf(CLIMATES.Mountain, null, false).includes(EGG), 'a nest among the rocks');
});

test('HERB-NODES the trees\' herbs: the plants UESP says grow on trees, the Apple and the Orange among them - never the Mushroom or the Egg (mutants: a ground herb on a tree)', () => {
  const grown = new Set(HERB_LANDS.map((land) => land.herb));
  for (const herb of TREE_HERBS) assert.ok(grown.has(herb), `${herb} grows`);
  assert.deepEqual([APPLE, ORANGE, MUSHROOM, EGG].map((t) => TREE_HERBS.has(t)), [true, true, false, false]);
  assert.ok([8, 9, 14, 653, 786].every((t) => TREE_HERBS.has(t)), 'Twigs, Green Leaves, Pine Branch, Resin, Hist Sap');
});

test('HERB-NODES a tree\'s herb stands at the forest\'s nearest free tree - its trunk the node, one herb a tree, never a tree Logging stands today, never inside a rock; with no tree free it stands nowhere; a ground herb on the ground (mutants: two herbs on a tree; Logging\'s tree taken; the nearest not taken)', () => {
  const { x, y, law } = PIXEL;
  const onTrees = law.filter((p) => TREE_HERBS.has(p.herb));
  const near = onTrees.map((p, i) => flatAt(i, p.u * TERRAIN_SIZE + 0.5, p.v * TERRAIN_SIZE));
  const far = onTrees.map((p, i) => flatAt(100 + i, p.u * TERRAIN_SIZE + 6, p.v * TERRAIN_SIZE));
  const stand = (o = {}) => standPatches({ px: x, py: y, day: DAY, climate: WOODS, ...flatGround(), forest: { trees: [...near, ...far] }, ...o });
  const stood = stand();
  const trees = stood.filter((n) => n.tree);
  assert.equal(trees.length, onTrees.length, 'every tree herb at a tree');
  assert.equal(stood.length - trees.length, law.length - onTrees.length, 'every ground herb on the ground');
  for (const n of trees) {
    assert.deepEqual([n.local, n.lift], [[n.tree.x, n.tree.y, n.tree.z], TRUNK_LIFT], 'on its trunk');
    assert.ok(n.tree.id < 100, 'the nearest');
  }
  assert.equal(new Set(trees.map((n) => n.tree.id)).size, trees.length, 'one herb a tree');
  assert.equal(stand({ forest: { trees: [near[0]] } }).filter((n) => n.tree).length, 1, 'one tree: one herb, the rest nowhere');
  const logged = stand({ loggedTrees: () => new Set(near.map((f) => f.id)) }).filter((n) => n.tree);
  assert.equal(logged.length, onTrees.length);
  assert.ok(logged.every((n) => n.tree.id >= 100), 'Logging\'s trees left to it: the next ones');
  const rock = near.map((f) => [f.x - 1, 0, f.z - 1, f.x + 1, 6, f.z + 1]);
  assert.ok(stand({ rocks: rock }).filter((n) => n.tree).every((n) => n.tree.id >= 100), 'never inside a rock');
  assert.deepEqual(stand({ loggedTrees: () => new Set([...near, ...far].map((f) => f.id)) }).filter((n) => n.tree), [], 'no tree free: none');
  assert.deepEqual(stand({ forest: null }).filter((n) => TREE_HERBS.has(n.herb)), [], 'no forest: none');
});

test('HERB-NODES the host: the patches never share a tree with the trees Logging stands that day - its own law over the same forest (mutants: Logging\'s trees unasked)', () => {
  const { x, y } = PIXEL;
  const book = { taken: () => false, counting: () => false, state: {}, track: () => ({ specs: {} }) };
  // a flat where each of Logging's day trees stands, and spares in a corner: a herb's nearest is Logging's own
  const own = trees({ x, y, day: DAY, climate: WOODS }).map((tr, i) => flatAt(i, tr.u * TERRAIN_SIZE, tr.v * TERRAIN_SIZE));
  const spares = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => flatAt(100 + i, 1 + i * 0.5, 1));
  const entry = { px: x, py: y, ...flatGround(), locationRect: null, rocks: [], forest: { trees: [...own, ...spares] } };
  const ctx = { px: x, py: y, day: DAY, info: { climate: WOODS, region: GLENUMBRA }, confirmed: false, specs: () => ({}), entry, near: null };
  const logging = new Set(treeKind({ book }).nodesOf(ctx).map((n) => n.flat.id));
  assert.ok(logging.size > 0, 'Logging stands its trees');
  const herbs = herbKind({ book }).nodesOf(ctx).filter((n) => n.tree);
  assert.ok(herbs.length >= 2, 'the herbs stand on trees');
  assert.deepEqual(herbs.filter((n) => logging.has(n.tree.id)).map((n) => n.tree.id), [], 'none on a tree Logging stands');
  assert.ok(herbs.every((n) => n.tree.id >= 100), 'each on a spare');
  assert.equal(herbKind({ book }).mark(herbs[0], {}), TREE_MARK, 'marked up the trunk');
  const jungle = { ...herbs[0], tree: { ...herbs[0].tree, jungle: 2 } };
  assert.deepEqual(herbKind({ book }).mark(jungle, {}), jungleTreeMark(jungle.tree), 'a jungle tree\'s own');
});

test('HERB-NODES the plaque\'s effects: an ingredient\'s four, read as Alchemy reads them - one from 0, all four from 90, "?" for the rest; harmful ones so marked; a food none (mutants: every effect shown; harm unmarked; a food\'s boxes)', () => {
  const herb = HERB_LANDS.find((land) => mixIngredientOf(land.herb)?.effects.some((id) => mixEffectById(id)?.harmful)).herb;
  const effects = mixIngredientOf(herb).effects;
  try {
    for (const rank of [0, 50, 75, 90]) {
      setMixRank(() => rank);
      const shown = mixShownEffects(rank);
      assert.deepEqual(
        patchEffects({ herb }),
        effects.map((id, i) => (i < shown ? { text: mixEffectName(id), harmful: mixEffectById(id).harmful === true } : { text: null, harmful: false })),
        `Alchemy ${rank}`,
      );
    }
    assert.ok(patchEffects({ herb }).some((e) => e.harmful), 'a harmful one marked');
    setMixRank(null);
    assert.equal(patchEffects({ herb }).filter((e) => e.text).length, 1, 'no rank read yet: the first, as at 0');
    for (const food of FOOD_HERBS.keys()) assert.equal(patchEffects({ herb: food }), null, `${food}: no boxes`);
  } finally {
    setMixRank(null);
  }
});

test('HERB-NODES the plaque\'s boxes: the host hands its node\'s effects to the plaque, the frame carries them, a newly read one repaints, and each is a box - good, harmful, or "?" (mutants: the effects dropped; the signature blind to them; every box alike)', async () => {
  const t = await rig();
  try {
    setMixRank(() => 90);
    const p = t.host.nodesOf(PX, 150).find((n) => n.kind === 'herb' && !n.tree && mixIngredientOf(n.herb));
    assert.ok(p, 'a patch of an ingredient');
    t.face(p);
    t.host.tick(0.016);
    const named = t.host.hoverName(`prof:${p.key}`);
    assert.deepEqual(named?.effects, patchEffects(p), 'the host names its effects');
    const hit = { key: `prof:${p.key}`, distance: 1, reach: 3 };
    const frame = resolveHover(hit, { name: () => named });
    assert.deepEqual(frame.fx, named.effects);
    const unread = resolveHover(hit, { name: () => ({ ...named, effects: named.effects.map((e, i) => (i ? { text: null, harmful: false } : e)) }) });
    assert.notEqual(frameSignature(unread), frameSignature(frame), 'an effect read repaints');
    assert.equal(resolveHover(hit, { name: () => ({ ...named, effects: undefined }) }).fx, undefined, 'no effects, no boxes');
    // painted: one box an effect, in its colour
    const fx = [{ text: 'Restore Health', harmful: false }, { text: 'Damage Health', harmful: true }, { text: null, harmful: false }];
    const boxes = paintBoxes(resolveHover(hit, { name: () => ({ ...named, effects: fx }) }));
    assert.deepEqual(boxes, [['wplaque-fxbox good', 'Restore Health'], ['wplaque-fxbox harm', 'Damage Health'], ['wplaque-fxbox hid', '?']]);
    for (const k of ['good', 'harm', 'hid']) assert.match(ENHANCED_CSS, new RegExp(`\\.wplaque-fxbox\\.${k} \\{ color: #[0-9a-f]{6};`));
  } finally {
    setMixRank(null);
    t.host.dispose();
    setForagingHost(null);
  }
});

/** The plaque painted over a stand-in document: each effect box's class and words. @param {any} frame */
function paintBoxes(frame) {
  const made = [];
  const el = (tag) => {
    const classes = new Set();
    const n = {
      tag, children: [], dataset: {}, style: { setProperty() {} }, text: '',
      classList: { add: (...c) => c.forEach((x) => classes.add(x)), remove: (...c) => c.forEach((x) => classes.delete(x)), toggle: (c, on) => (on ? classes.add(c) : classes.delete(c)), contains: (c) => classes.has(c) },
      get className() { return [...classes].join(' '); },
      set className(v) { classes.clear(); String(v).split(/\s+/).filter(Boolean).forEach((x) => classes.add(x)); },
      get textContent() { return n.text + n.children.map((c) => c.textContent ?? '').join(''); },
      set textContent(v) { n.children.length = 0; n.text = v ?? ''; },
      append(...cs) { n.children.push(...cs); },
      setAttribute() {}, remove() {},
    };
    made.push(n);
    return n;
  };
  globalThis.document = { createElement: el, body: { append() {} }, head: { append() {}, appendChild() {}, querySelector: () => null }, querySelector: () => null, getElementById: () => null };
  globalThis.location = { search: '?skin=enhanced&touch=off' };
  globalThis.window = { location: globalThis.location, matchMedia: () => ({ matches: false }) };
  _setDrawWatchdogForTests({ raf: () => null });   // the stand-in's frame runs at once: none asked
  destroyWorldPlaque();
  try {
    showWorldPlaque(frame);
    return made.filter((n) => n.classList.contains('wplaque-fxbox')).map((n) => [n.className, n.textContent]);
  } finally {
    destroyWorldPlaque();
    delete globalThis.document; delete globalThis.window; delete globalThis.location;
  }
}
