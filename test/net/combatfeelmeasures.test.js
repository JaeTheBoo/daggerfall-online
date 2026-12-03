// The combat feel's measures (src/net/combatFeel.js): the window they are read over, and where each one starts and
// stops on the page's clock.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  createCombatFeel,
  SampleWindow,
  percentileOf,
  spreadOf,
  ANSWER_WAIT_MS,
  TAKE_WAIT_MS,
  FIGHT_HOLD_MS,
  FRAME_GAP_MAX_MS,
  SNAP_FAR_M,
  ROUND_TRIP_EVERY_MS,
  FEEL_MEASURES,
} from '../../src/net/combatFeel.js';
import { WIRE_LANDED } from '../../src/ai/puppetBlows.js';

const ME = 'pme0001';

/** A feel on a clock the test moves. */
function felt({ served = true, rid = ME, pos = [0, 0, 0] } = {}) {
  const clock = { at: 1000 };
  const feel = createCombatFeel({ now: () => clock.at, rid: () => rid, pos: () => pos });
  if (served) feel.heard({ t: 'welcome', foes: true, rt: 1 });
  const wait = (ms) => {
    clock.at += ms;
  };
  const foes = (records, extra = {}) =>
    feel.heard({ t: 'foes', data: { n: 1, k: 'dungeon:m1', f: records, ...extra } });
  return { feel, clock, wait, foes, measure: (name) => feel.snapshot().measures[name] };
}

test('combat feel: the window keeps the newest samples inside its time and its size, and reads them by nearest rank', () => {
  const window = new SampleWindow(1000, 4);
  for (const [value, at] of [
    [1, 0],
    [2, 100],
    [3, 200],
    [4, 300],
    [5, 400],
  ])
    window.add(value, at);
  assert.deepEqual(window.live(400), [2, 3, 4, 5], 'the oldest goes once the ring is full');
  assert.deepEqual(window.live(1200), [3, 4, 5], 'a sample older than the window is not read');
  window.add(Number.NaN, 400);
  assert.equal(window.live(400).length, 4, 'no number is no sample');
  window.clear();
  assert.deepEqual(window.live(400), []);
  const sorted = Float64Array.from({ length: 100 }, (_, k) => k + 1);
  assert.deepEqual([percentileOf(sorted, 0.5), percentileOf(sorted, 0.95), percentileOf(sorted, 0.99)], [50, 95, 99]);
  assert.equal(percentileOf([], 0.5), null);
  assert.deepEqual(spreadOf([3, 1, 2]), { n: 3, p50: 2, p95: 3, p99: 3 });
  assert.deepEqual(spreadOf([]), { n: 0, p50: null, p95: null, p99: null });
});

test('combat feel: a drop answers the newest blow on its foe sent most of a round trip before; the older ones missed', () => {
  const { feel, wait, foes, measure } = felt();
  feel.roundTrip(100);
  foes([{ i: 4, h: 30, f: [0, 0, 0] }]);
  feel.said({ t: 'hit', i: 4, kind: 'melee' });
  wait(1000);
  feel.said({ t: 'hit', i: 4, kind: 'melee' });
  wait(130);
  feel.said({ t: 'hit', i: 9, kind: 'melee' });
  feel.said({ t: 'hit', i: 4, kind: 'melee' });
  wait(10);
  foes([{ i: 4, h: 22, f: [0, 0, 0] }]);
  assert.deepEqual(measure('blow'), { unit: 'ms', n: 1, p50: 140, p95: 140, p99: 140 }, 'not the one sent 10 ms ago');
  assert.equal(feel.counts.unanswered, 1, 'the first blow on that foe missed');
  wait(200);
  foes([{ i: 4, h: 15, f: [0, 0, 0] }]);
  assert.equal(measure('blow').p99, 210, 'the newest is answered by the next drop');
  assert.equal(feel.counts.unanswered, 1, "another foe's blow still waits");
});

test('combat feel: a blow runs from its hit frame to the frame that shows its foe lower; one never shown is unanswered', () => {
  const { feel, wait, foes, measure } = felt();
  foes([{ i: 4, h: 30, f: [0, 0, 0] }]);
  feel.said({ t: 'hit', i: 4, kind: 'melee' });
  wait(60);
  foes([{ i: 4, h: 30, f: [0, 0, 0], a: 1 }]);
  wait(70);
  foes([{ i: 4, h: 22, f: [0, 0, 0] }]);
  assert.deepEqual(measure('blow'), { unit: 'ms', n: 1, p50: 130, p95: 130, p99: 130 });
  feel.said({ t: 'hit', i: 4, kind: 'melee' });
  wait(ANSWER_WAIT_MS + 1);
  foes([{ i: 4, h: 22, f: [0, 0, 0] }]);
  assert.equal(feel.counts.unanswered, 1);
  assert.equal(feel.counts.blows, 2);
  feel.said({ t: 'hit', i: 2, kind: 'melee', xs: 1 });
  wait(40);
  foes([], { x: [{ i: 2, h: 0, d: 1 }] });
  assert.equal(measure('blow').n, 1, "a rest encounter's first record only sets its health");
  foes([], { x: [{ i: 2, h: 5 }] });
  feel.said({ t: 'hit', i: 2, kind: 'melee', xs: 1 });
  wait(40);
  foes([], { x: [{ i: 2, h: 0, d: 1 }] });
  assert.equal(measure('blow').n, 2, 'an encounter is keyed apart from the layout foe of its number');
});

test('combat feel: with a room host, the blow starts where the session sends it, and a served melee blow is the hit frame alone', () => {
  const hosted = felt({ served: false });
  hosted.foes([{ i: 1, h: 10 }]);
  hosted.feel.blowLanded(1, false, 'melee');
  hosted.wait(90);
  hosted.foes([{ i: 1, h: 4 }]);
  assert.equal(hosted.measure('blow').p50, 90);
  const served = felt();
  served.feel.blowLanded(1, false, 'melee');
  assert.equal(served.feel.counts.blows, 0, 'the gs hit frame counts it once');
});

test('combat feel: a shot and a cast run from their loose to the drop of the foe their own flight struck', () => {
  const { feel, wait, foes, measure } = felt();
  foes([
    { i: 7, h: 50 },
    { i: 8, h: 50 },
  ]);
  feel.said({ t: 'shot', n: 1 });
  feel.said({ t: 'cast', n: 3 });
  wait(200);
  feel.blowLanded(7, false, 'arrow');
  feel.blowLanded(8, false, 'spell');
  wait(80);
  foes([
    { i: 7, h: 41 },
    { i: 8, h: 30 },
  ]);
  assert.equal(measure('shot').p50, 280);
  assert.equal(measure('cast').p50, 280);
  assert.deepEqual([feel.counts.shots, feel.counts.casts], [1, 1]);
  feel.said({ t: 'shot', n: 2 });
  wait(ANSWER_WAIT_MS + 1);
  foes([]);
  assert.equal(feel.counts.unanswered, 1, 'a shot that struck nothing is unanswered');
});

test('combat feel: a take runs from its claim to the verdict on its id; a refusal is counted and none is unanswered', () => {
  const { feel, wait, measure } = felt();
  feel.said({
    t: 'claim',
    w: { k: 'corpse:3', g: 1, lv: 1, tm: 0, h: 'a', q: [{ id: 'pme:1:1', p: 0, n: 1, tm: 0 }] },
  });
  feel.said({
    t: 'claim',
    w: { k: 'corpse:4', g: 1, lv: 1, tm: 0, h: 'a', q: [{ id: 'pme:1:2', p: 0, n: 1, tm: 0 }] },
  });
  wait(55);
  feel.heard({
    t: 'loot',
    l: [
      {
        k: 'corpse:3',
        y: [
          ['pme:1:1', 1],
          ['other:1:1', 1],
        ],
      },
      { k: 'corpse:4', y: [['pme:1:2', 0]] },
    ],
  });
  assert.deepEqual(measure('take'), { unit: 'ms', n: 2, p50: 55, p95: 55, p99: 55 });
  assert.equal(feel.counts.takesRefused, 1);
  feel.said({ t: 'claim', w: { k: 'corpse:5', q: [{ id: 'pme:1:3' }] } });
  wait(TAKE_WAIT_MS + 1);
  feel.snapshot();
  assert.equal(feel.counts.takesUnanswered, 1);
});

test("combat feel: a foe's blow runs from its wind-up's landing on this page's clock to its harm; another seat's wind-up is not mine", () => {
  const { feel, wait, foes, measure } = felt();
  foes([{ i: 9, h: 40, g: ME, wk: 1, wl: 600, wn: 5 }]);
  wait(100);
  foes([{ i: 9, h: 40, g: ME, wk: 1, wl: 450, wn: 5 }], { n: 2 });
  foes([{ i: 10, h: 40, g: 'pother1', wk: 1, wl: 600, wn: 1 }]);
  wait(500);
  foes([{ i: 9, h: 40, g: ME, wk: 1 | WIRE_LANDED, wl: 0, wn: 5 }]);
  wait(180);
  feel.heard({ t: 'harm', i: 9, dmg: 4 });
  assert.equal(measure('foeBlow').p50, 180, 'the first landing it was told: 600 ms after the first record');
  feel.heard({ t: 'harm', i: 10, dmg: 4 });
  feel.heard({ t: 'harm', i: 9, dmg: 4 });
  assert.equal(measure('foeBlow').n, 1, 'a harm with no wind-up of its own measures nothing');
  assert.equal(feel.counts.harms, 3);
});

test('combat feel: the foes stream is read by the gap between its frames, and a puppet by how far each record moves its led place', () => {
  const { feel, wait, foes, measure } = felt();
  foes([{ i: 1, f: [0, 0, 0], m: 1 }], { tm: 0 });
  wait(100);
  foes([{ i: 1, f: [0.3, 0, 0], m: 1 }], { tm: 100 });
  wait(100);
  foes([{ i: 1, f: [0.6, 0, 0], m: 1 }], { tm: 200 });
  wait(100);
  foes([{ i: 1, f: [0.6, 0, 4], m: 0 }], { tm: 300 });
  const gap = measure('foeGap');
  assert.deepEqual([gap.n, gap.p50], [3, 100]);
  const snap = feel.samples().snap;
  assert.equal(snap.length, 3);
  assert.ok(Math.abs(snap[0] - 0.3) < 1e-9, 'the first move has no lead: it is the step itself');
  assert.ok(snap[1] < 1e-9, 'a steady walk is led to where its next record says');
  assert.ok(snap[2] > SNAP_FAR_M, 'a jump across the room is a snap');
  assert.equal(feel.counts.snapsFar, 1);
  foes([{ i: 1, f: [9, 0, 9], m: 0 }]);
  assert.equal(feel.samples().snap.length, 3, 'a foe standing still that stays still is no sample');
});

test('combat feel: a fix is counted with how far it moves the body; a cut and a death are counted', () => {
  const { feel, measure } = felt({ pos: [3, 0, 4] });
  feel.heard({ t: 'fix', n: 1, p: [0, 0, 0], why: 'ahead' });
  feel.heard({ t: 'vit', w: 3, c: 12 });
  feel.heard({ t: 'vit', w: 4, d: 1 });
  assert.equal(measure('fix').p50, 5);
  assert.deepEqual([feel.counts.fixes, feel.counts.cuts, feel.counts.cutHealth, feel.counts.deaths], [1, 1, 12, 1]);
  assert.ok(feel.snapshot().counts.fixesPerMinute > 0);
});

test('combat feel: a round trip is asked once a second of a server that answers, and timed to its answer', () => {
  const { feel, wait, measure } = felt();
  const ask = feel.due();
  assert.deepEqual(ask, { t: 'rt', n: 1 });
  assert.equal(feel.due(), null, 'not again inside the second');
  wait(48);
  feel.heard({ t: 'rt', n: 2 });
  assert.equal(measure('roundTrip').n, 0, 'an answer to no ask out is no sample');
  feel.heard({ t: 'rt', n: 1 });
  assert.equal(measure('roundTrip').p50, 48);
  wait(ROUND_TRIP_EVERY_MS);
  assert.deepEqual(feel.due(), { t: 'rt', n: 2 });
  const quiet = felt({ served: false });
  assert.equal(quiet.feel.due(), null, 'a server whose welcome does not say rt is never asked');
  quiet.feel.roundTrip(31);
  assert.equal(quiet.measure('roundTrip').p50, 31, "a socket's own ping is a round trip too");
});

test('combat feel: a frame is kept only while fighting, and a page put away is no frame', () => {
  const { feel, wait, foes, measure } = felt();
  feel.frame(16);
  assert.equal(measure('frame').n, 0, 'no fight yet');
  foes([{ i: 1, h: 10, g: ME }]);
  feel.frame(17);
  feel.frame(FRAME_GAP_MAX_MS + 1);
  assert.equal(measure('frame').n, 1);
  assert.equal(feel.fighting(), true);
  wait(FIGHT_HOLD_MS + 1);
  feel.frame(16);
  assert.equal(measure('frame').n, 1);
  assert.equal(feel.fighting(), false);
});

test('combat feel: the snapshot names every measure with its unit, and a reset or a new welcome starts it over', () => {
  const { feel, wait, foes } = felt();
  const snap = feel.snapshot();
  assert.deepEqual(Object.keys(snap.measures), Object.keys(FEEL_MEASURES));
  for (const [name, unit] of Object.entries(FEEL_MEASURES)) assert.equal(snap.measures[name].unit, unit);
  assert.deepEqual([snap.windowS, snap.served, snap.fighting], [60, true, false]);
  assert.doesNotThrow(() => JSON.stringify(snap));
  foes([{ i: 1, h: 10 }]);
  feel.said({ t: 'hit', i: 1, kind: 'melee' });
  feel.heard({ t: 'welcome', foes: false });
  wait(10);
  foes([{ i: 1, h: 5 }]);
  assert.equal(feel.snapshot().measures.blow.n, 0, 'a new room forgets the last one');
  feel.reset();
  assert.equal(feel.counts.blows, 0);
  assert.equal(feel.counts.foesFrames, 0);
});
