// A season's turn on the player's own ground goes before the stream's next build (world/seasonReskin.js urgent): the
// pump runs before the season's tick each frame and starts a build whenever none is running, so a re-skin waited
// behind the whole stream - a town stood in the wrong season while the world loaded about it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createSeasonReskin } from '../../src/world/seasonReskin.js';
import { hostText } from '../hostText.mjs';

const W = hostText('src/scenes/world.js');

test('SEASON-FIRST the collector: urgent for a flip or a refresh not yet taken, and for a skin on the player\'s pixel or one beside it; never for a far skin, a key gone, or a skin with no re-skin to run it (mutants: the flip unread; the reach unread; the re-skin unasked)', () => {
  const built = new Map([['10,10', { px: 10, py: 10 }], ['11,9', { px: 11, py: 9 }], ['14,10', { px: 14, py: 10 }]]);
  const at = { x: 10, y: 10 };
  const r = createSeasonReskin();
  assert.equal(r.urgent(built, at), false, 'nothing pending');
  r.skin('10,10');
  assert.equal(r.urgent(built, at), false, 'no re-skin handed in: the stream never waits on it');
  r.skinWith(async () => true);
  assert.equal(r.urgent(built, at), true, 'the player\'s own pixel');
  r.nextSkin(built, at);
  r.skin('11,9');
  assert.equal(r.urgent(built, at), true, 'the pixel beside it');
  r.nextSkin(built, at);
  r.skin('14,10');
  assert.equal(r.urgent(built, at), false, 'a far pixel waits for the stream');
  r.nextSkin(built, at);
  r.mark('99,99');
  assert.equal(r.urgent(built, at), false, 'a marked key no longer built');
  r.mark('14,10');
  assert.equal(r.urgent(built, at), true, 'a refresh waiting to be taken');
  r.take(built);
  r.markAll();
  assert.equal(r.urgent(built, at), true, 'the classic flip');
  r.take(built);
  assert.equal(r.urgent(built, at), false, 'taken');
});

test('SEASON-FIRST the frame: with the stream busy, a skin due on the player\'s pixel runs before the next build, not after the queue (the host\'s own pump, lifted; the tick as world.js runs it) (mutants: the pump never yields)', async () => {
  const pump = /\n {2}async function pump\(\) \{\n[\s\S]*?\n {2}\}\n/.exec(W);
  assert.ok(pump, 'world.js holds the pump');
  const tick = W.slice(W.indexOf('  function tickSeason() {'), W.indexOf('\n  }\n', W.indexOf('  function tickSeason() {')));
  assert.match(tick, /if \(!_reskin\.pending \|\| building\) return;\n\s+const keys = _reskin\.take\(built\);/, 'the tick waits on a build');
  const settle = () => new Promise((r) => setImmediate(r));
  const log = [];
  const _reskin = createSeasonReskin();
  _reskin.skinWith(async (key) => { log.push(`skin ${key}`); await settle(); return true; });
  const built = new Map([['10,10', { px: 10, py: 10 }]]);
  const queue = [];
  for (let k = 0; k < 6; k++) queue.push({ px: 20 + k, py: 10 });
  const state = { owes: (q) => q.length > 0, loaded: { has: () => true }, stood() {}, fail() {}, current: { x: 10, y: 10 } };
  const buildPixel = async (px, py) => { log.push(`build ${px},${py}`); for (let f = 0; f < 3; f++) await settle(); built.set(`${px},${py}`, { px, py }); };
  const s = { state, built, queue, buildPixel, _reskin, destroyPixel() {}, _wodArrival: { keys: new Set() }, console, performance: { now: () => 0 }, capitalPrebuild: { firstReady: () => true } };
  const frame = new Function('s', `let { state, built, queue, buildPixel, _reskin, destroyPixel, _wodArrival, console, performance, capitalPrebuild } = s;
    let building = false, _streamSince = null;
    ${pump[0]}
    function tick() {
      if (!_reskin.pending || building) return;
      const keys = _reskin.take(built);
      const skin = keys.length ? null : _reskin.runSkin(built, state.current);
      if (skin) { building = true; skin.finally(() => { building = false; }); }
    }
    return () => { pump(); tick(); };`)(s);
  frame();
  await settle();
  _reskin.skin('10,10');   // the snow turns on the player's ground while the stream is building
  for (let f = 0; f < 60; f++) { frame(); await settle(); }
  const at = log.indexOf('skin 10,10');
  assert.ok(at > 0, `re-skinned: ${log.join(' | ')}`);
  assert.ok(log.slice(at + 1).filter((l) => l.startsWith('build')).length >= 4, `before the stream's next builds: ${log.join(' | ')}`);
});

test('SEASON-FIRST the wiring: the pump asks the collector before it starts a build (mutants: the pump never yields)', () => {
  assert.match(W, /  async function pump\(\) \{\n    if \(building \|\| _reskin\.urgent\(built, state\.current\) \|\| !state\.owes\(queue\)/);
});
