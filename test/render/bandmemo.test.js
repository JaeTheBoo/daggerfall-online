// The far trees' band asked, every frame, which of its wanted pixels it had not kept and which arts the kept ones'
// trees were: a key a pixel, twice. Both answers are the wanted set's and the kept pixels', so they are asked again
// only when either moved. These hold that the band does the same with the memo and without it, step for step - still,
// an answer landing, the traveller moving, the ground moving, a kept pixel let go by hand - and that a still frame
// asks the kept pixels nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FarTreesBand, BAND_TUNING } from '../../src/render/farTrees.js';

function fakeGl() {
  let ids = 0;
  return new Proxy({}, {
    get(_, k) {
      if (typeof k !== 'string') return undefined;
      if (k === 'getProgramParameter' || k === 'getShaderParameter') return () => true;
      if (k === 'getUniformLocation') return (_p, n) => n;
      if (k === 'getAttribLocation') return () => 0;
      if (k === 'getExtension') return () => null;
      if (k === 'getParameter') return () => new Float32Array(4);
      if (k.startsWith('create')) return () => ({ id: ++ids });
      if (k.toUpperCase() === k) return 1;
      return () => {};
    },
  });
}
const tick = () => new Promise((r) => setTimeout(r, 0));
/** A band on a worker that answers when told: `answer()` hands the last ask its trees (two a pixel, of two arts). */
function stage() {
  const asks = [];
  const source = { groundEpoch: 0, floraBand: (job) => new Promise((r) => asks.push({ job, r })) };
  const read = () => ({ picture: async () => ({ width: 2, height: 4, data: new Uint8Array(32).fill(255) }), size: async () => ({ w: 1, h: 2 }) });
  const band = new FarTreesBand(fakeGl(), { source, read });
  const work = [];
  const answer = () => { const a = asks.at(-1); a.r(Array.from({ length: a.job.pixels.length / 4 }, (_, k) => new Float32Array([1, 2, 3, k % 3, 4, 5, 6, (k + 1) % 3]))); };
  return { band, source, asks, work, answer };
}
const see = (s) => ({
  missing: s.band._lack.map(([x, y]) => `${x},${y}`), wanted: [...s.band._wanted].sort(), kept: [...s.band.kept.keys()].sort(), asks: s.asks.length,
  asking: s.band._asking, failed: !!s.band._failed, laid: s.band._laidKey, arts: [...s.band.arts].sort(), lays: s.work.length, set: s.band._setKey,
});
const frame = (s, memo, curX, curY, radius, built = null) => {
  const was = BAND_TUNING.memo;
  BAND_TUNING.memo = memo;
  try { s.band.frame({ curX, curY, radius, built, climateOf: (x) => (x < 100 ? 231 : 224), forests: true, landform: false, work: s.work }); } finally { BAND_TUNING.memo = was; }
};

test('the band does the same with the memo and without it, step for step', async () => {
  const on = stage(), off = stage();
  const both = async (label, fn) => {
    for (const s of [on, off]) await fn(s, s === on);
    await tick();
    assert.deepEqual(see(on), see(off), label);
    return see(on);
  };
  const still = (x, y, r, built) => async (s, memo) => frame(s, memo, x, y, r, built);
  let v = await both('the first frame', still(100, 100, 1));
  assert.ok(v.missing.length > 0 && v.asks === 1 && v.asking, 'the band asks for the pixels it lacks');
  for (let n = 0; n < 3; n++) await both(`waiting ${n}`, still(100, 100, 1));
  await both('the answer lands', async (s) => s.answer());
  v = await both('the frame after the answer', still(100, 100, 1));
  assert.deepEqual([v.missing.length, v.kept.length > 0, v.wanted.length > 0], [0, true, true], 'every pixel kept, their arts wanted');
  for (let n = 0; n < 4; n++) await both(`standing ${n}`, still(100, 100, 1));
  v = await both('the traveller moves a pixel', still(101, 100, 1));
  assert.ok(v.missing.length > 0 && v.missing.length < v.kept.length + v.missing.length, 'a row of new pixels is lacked, the rest kept');
  await both('its answer lands', async (s) => s.answer());
  for (let n = 0; n < 3; n++) await both(`standing there ${n}`, still(101, 100, 1));
  // the stream builds a pixel under the band, the grid's radius grows, then the ground's inputs move
  await both('a pixel built', still(101, 100, 1, new Map([['102,100', {}]])));
  await both('the radius grows', still(101, 100, 2));
  await both('its answer lands', async (s) => s.answer());
  await both('standing at the new radius', still(101, 100, 2));
  v = await both('the ground moves', async (s, memo) => { s.source.groundEpoch++; frame(s, memo, 101, 100, 2); });
  assert.ok(v.kept.length === 0 && v.missing.length > 0 && v.wanted.length === 0, 'every kept pixel let go and lacked again, no art wanted');
  await both('the answer on the new ground', async (s) => s.answer());
  await both('standing on the new ground', still(101, 100, 2));
  // a kept pixel let go by hand: the map says so itself
  v = await both('a kept pixel deleted', async (s, memo) => { s.band.kept.delete('101,103'); s.band.kept.delete('100,98'); frame(s, memo, 101, 100, 2); });
  assert.ok(v.missing.length > 0, 'the band lacks it again');
});

test('a still frame asks the kept pixels nothing; a change in them, by any of the map\'s own doors, is seen the next frame', async () => {
  const s = stage();
  frame(s, true, 100, 100, 1);
  s.answer();
  await tick();
  frame(s, true, 100, 100, 1);
  let asked = 0;
  const has = s.band.kept.has.bind(s.band.kept), get = s.band.kept.get.bind(s.band.kept);
  s.band.kept.has = (k) => { asked++; return has(k); };
  s.band.kept.get = (k) => { asked++; return get(k); };
  for (let n = 0; n < 5; n++) frame(s, true, 100, 100, 1);
  assert.equal(asked, 0, 'five still frames: no pixel asked of the kept map');
  frame(s, false, 100, 100, 1);
  assert.ok(asked > 0, 'without the memo every frame asks');
  for (const [name, change] of [['set', () => s.band.kept.set('1,1', { px: 1, py: 1, archive: 504, trees: new Float32Array(0), arts: [] })], ['delete', () => s.band.kept.delete('1,1')], ['clear', () => s.band.kept.clear()]]) {
    frame(s, true, 100, 100, 1);
    asked = 0;
    frame(s, true, 100, 100, 1);
    assert.equal(asked, 0, `still before the ${name}`);
    change();
    frame(s, true, 100, 100, 1);
    assert.ok(asked > 0, `the map's ${name} is seen`);
  }
});
