// A built pixel hands the cover index a record for every solid flat: a proxy (a tree two), and a body for the ones
// that stop a walker. The index keeps a proxy as columns and a body by itself, and the build lets its own list of the
// flat groups' records go once they are filed - they stayed alive with the pixel, tens of megabytes for a wood. These
// hold that the index needs none of the proxies it was handed, that the list's tail is what a season's re-skin files
// again, and that the build lets go where it does.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createCoverIndex, coverProxies, coverProxy } from '../../src/ai/cover.js';

const TREE = { w: 3, h: 5 }, ROCK = { w: 2, h: 1.5 };
const unit = (v) => { const l = Math.hypot(...v); return v.map((x) => x / l); };
/** The rays a test asks: from a walker's eye at the origin, out over the ground at every 15 degrees, 60 m. */
const sweep = (cover) => Array.from({ length: 24 }, (_, i) => { const a = (i * Math.PI) / 12; return cover.hit([0, 1.6, 0], unit([Math.sin(a), 0, Math.cos(a)]), 60); });
/** A wood: trees on a ring at 8 to 40 m, a tree two proxies; then rocks, one each; and a body for every third tree. */
function wood() {
  const trees = Array.from({ length: 60 }, (_, i) => { const a = i * 0.71, r = 8 + (i % 9) * 4; return [Math.sin(a) * r, 0, Math.cos(a) * r]; });
  const rocks = Array.from({ length: 20 }, (_, i) => { const a = i * 1.3 + 0.2, r = 6 + (i % 5) * 7; return [Math.sin(a) * r, 0, Math.cos(a) * r]; });
  const group = [];
  for (const c of trees) group.push(...coverProxies(c, TREE, { tree: true }));
  trees.forEach((c, i) => { if (i % 3 === 0) group.push({ c, r: 0.3, h: 4, body: true }); });
  const tail = rocks.map((c) => coverProxy(c, ROCK));
  return { group, tail };
}

test('the index needs none of the proxies it was handed: its answers stand with every record emptied; a body it keeps by itself', () => {
  const { group, tail } = wood();
  const items = [...group, ...tail];
  const cover = createCoverIndex({ enabled: () => true });
  cover.add('k', items.slice(0, 50));
  cover.add('k', items.slice(50));
  const before = sweep(cover);
  assert.ok(before.some((d) => d < 60) && before.some((d) => d === Infinity), 'some rays stop at cover and some pass');
  const bodies = items.filter((it) => it.body);
  // every proxy record emptied, the list itself emptied: the index holds columns
  for (const it of items) if (!it.body) { it.r = 0; it.h = 0; it.lift = 99; it.c = null; }
  items.fill(null);
  assert.deepEqual(sweep(cover), before, 'the same answers, to the last digit');
  assert.equal(cover.size(), group.length + tail.length - bodies.length);
  // a body is the very record handed in
  const met = [];
  cover.near([bodies[0].c[0] + 0.2, 0, bodies[0].c[2]], 0.35, (it) => met.push(it));
  assert.equal(met[0], bodies[0], 'the body the build made');
  assert.equal(cover.bodies(), bodies.length);
});

test('the build\'s list after it lets go: the flat groups\' records gone, the tail whole, and a re-skin\'s set answers as the first', () => {
  const { group, tail } = wood();
  const coverItems = [...group];
  const groupCover = coverItems.length;   // taken where the flat groups have stood
  coverItems.push(...tail);
  const cover = createCoverIndex({ enabled: () => true });
  for (let i = 0; i < coverItems.length; i += 32) cover.add('k', coverItems.slice(i, i + 32));
  const first = sweep(cover);
  coverItems.fill(null, 0, groupCover);
  assert.ok(coverItems.slice(0, groupCover).every((x) => x === null), 'none of the groups\' records is held');
  const kept = coverItems.slice(groupCover);
  assert.deepEqual(kept, tail, 'the records after them are the very ones');
  assert.equal(coverItems.length, group.length + tail.length, 'the list keeps its length, so the tail is found where it was');
  // a season's re-skin: the flat groups stood anew, the kept tail behind them, a set staged and placed
  const again = createCoverIndex({ enabled: () => true });
  const staged = again.staged();
  again.fill(staged, [...wood().group, ...kept]);
  again.place('k', staged);
  assert.deepEqual(sweep(again), first, 'the re-skinned pixel\'s cover is the first build\'s');
});

test('the pixel build lets the flat groups\' records go once its cover is filed, and keeps the tail for the re-skin', () => {
  const pb = readFileSync(new URL('../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  const at = (s, from = 0) => { const i = pb.indexOf(s, from); assert.ok(i >= 0, `in the build: ${s}`); return i; };
  const mark = at('groupCover = coverItems.length;');
  const filed = at('collider.cover.add(key, coverItems.slice(i, i + COVER_SLICE), coverT);');
  const letGo = at('    coverItems.fill(null, 0, groupCover);\n');
  const skin = at('cover: coverItems.slice(groupCover),');
  assert.ok(mark < filed && filed < letGo && letGo < skin, 'marked after the groups, filed, let go, the tail kept for the skin');
  assert.equal(pb.split('coverItems.fill(').length, 2, 'let go once');
  // nothing between the letting go and the skin reads the list but the tail's slice
  const between = pb.slice(letGo + '    coverItems.fill(null, 0, groupCover);\n'.length, skin);
  assert.ok(!between.includes('coverItems'), 'no reader of the emptied head');
  // the groups' own records are all pushed before the mark; what is pushed after it is the tail
  assert.ok(at('coverItems.push(...flatBodies(t, archive, record, plain, centers,') < mark);
  assert.ok(at('if (grahtStood) coverItems.push(...grahtStood.bodies);') > mark);
  // and the frame the cover keeps closes over this build, which is why its list must be emptied by hand
  assert.match(pb, /const coverT = \(\(o\) => \(\) => host\.state\.pixelTranslation\(px, py, o\)\)\(\[0, 0, 0\]\);/);
});
