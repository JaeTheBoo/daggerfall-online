// What the stations' small games share (stationActs.js): the loop that moves an act on and cancels one whose page went,
// its keys, and a button pressed as the pointer goes down.
import { Node_ } from '../../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { element } from '../../../src/ui/domElement.js';
import { actButton, actKey, isActKey, startActLoop } from '../../../src/ui/professions/stationActs.js';

const page = globalThis.document;

/** Frames a test runs by hand, and a clock it moves. @param {import('node:test').TestContext} t */
function standFrames(t) {
  let now = 0;
  let nextId = 0;
  const waiting = new Map();
  t.mock.method(globalThis.performance, 'now', () => now);
  const before = [globalThis.requestAnimationFrame, globalThis.cancelAnimationFrame];
  globalThis.requestAnimationFrame = (run) => {
    waiting.set(++nextId, run);
    return nextId;
  };
  globalThis.cancelAnimationFrame = (id) => waiting.delete(id);
  t.after(() => {
    [globalThis.requestAnimationFrame, globalThis.cancelAnimationFrame] = before;
  });
  return {
    waiting: () => waiting.size,
    /** @param {number} ms how long after the last one the frame comes */
    frame(ms) {
      now += ms;
      const due = [...waiting.values()];
      waiting.clear();
      for (const run of due) run();
    },
  };
}
/** An act that notes what the loop does to it. */
const standAct = () => {
  const act = {
    ticks: /** @type {number[]} */ ([]),
    cancels: 0,
    tick: (s) => act.ticks.push(s),
    cancel: () => (act.cancels += 1),
  };
  return act;
};
/** A loop over `act` on a surface in the page. */
function standLoop(act, more = {}) {
  const surface = element('div');
  page.body.append(surface);
  const seen = { gone: 0, drawn: /** @type {number[]} */ ([]), running: /** @type {any} */ (act) };
  const loop = startActLoop({
    act: () => seen.running,
    surface: () => surface,
    onGone: () => (seen.gone += 1),
    draw: (seconds) => {
      seen.drawn.push(seconds);
    },
    keys: {},
    ...more,
  });
  return { loop, surface, seen };
}
const press = (code, target = page.body, more = {}) => ({
  code,
  target,
  taken: 0,
  preventDefault() {
    this.taken += 1;
  },
  stopImmediatePropagation() {},
  stopPropagation() {},
  ...more,
});

test('the loop waits a moment for its page, counts each frame, and a page that stalled runs no act on at once', async (t) => {
  const frames = standFrames(t);
  const act = standAct();
  const { loop, surface, seen } = standLoop(act);
  assert.equal(frames.waiting(), 0, 'the page that drew the act goes into the document first');
  await null;
  frames.frame(16);
  frames.frame(20);
  frames.frame(5000);
  assert.deepEqual(
    act.ticks,
    [0, 0.02, 0.1],
    'the first frame starts the clock, and none counts for more than a tenth',
  );
  assert.deepEqual(seen.drawn, act.ticks);
  assert.ok(Math.abs(loop.lead({ timeStamp: 5036 + 8 }) - 0.008) < 1e-9, 'a press 8 ms after the last frame');
  assert.equal(loop.lead({}), 0, 'a press with no time of its own');
  loop.stop();
  assert.equal(frames.waiting(), 0, 'its frame is dropped');
  frames.frame(16);
  assert.equal(act.ticks.length, 3);
  surface.remove();
});

test('an act whose page went is cancelled once, and one that ended or that says no more asks for no frame', async (t) => {
  const frames = standFrames(t);
  const act = standAct();
  const gone = standLoop(act);
  await null;
  frames.frame(16);
  gone.surface.remove();
  frames.frame(16);
  frames.frame(16);
  assert.deepEqual([act.cancels, gone.seen.gone, act.ticks.length, frames.waiting()], [1, 1, 1, 0]);
  gone.loop.stop();

  const ended = standLoop(standAct());
  await null;
  ended.seen.running = null;
  frames.frame(16);
  assert.deepEqual([ended.seen.drawn.length, ended.seen.gone, frames.waiting()], [0, 0, 0]);
  ended.loop.stop();

  const last = standAct();
  const said = standLoop(last, { draw: () => false });
  await null;
  frames.frame(16);
  assert.deepEqual([last.ticks.length, frames.waiting()], [1, 0], 'its last frame');
  said.loop.stop();
});

test('a loop stopped before its first frame never starts, and its keys are let go', async (t) => {
  const frames = standFrames(t);
  const heard = [];
  const added = t.mock.method(page, 'addEventListener');
  const removed = t.mock.method(page, 'removeEventListener');
  const { loop } = standLoop(standAct(), { keys: { keydown: (event) => heard.push(event) }, onAway: () => {} });
  loop.stop();
  await null;
  assert.equal(frames.waiting(), 0);
  const names = (calls) => calls.map(({ arguments: [name] }) => name).sort();
  assert.deepEqual(names(added.mock.calls), ['keydown', 'visibilitychange']);
  assert.deepEqual(names(removed.mock.calls), ['keydown', 'visibilitychange'], 'each listener it took, given back');
});

test("the act's keys are Space and Enter, never one a field or another control wants", () => {
  const own = element('button'),
    other = element('button'),
    field = element('input');
  for (const code of ['Space', 'Enter', 'NumpadEnter']) assert.equal(isActKey(press(code), own), true, code);
  assert.equal(isActKey(press('KeyE'), own), false);
  assert.equal(isActKey(press('Space', own), own), true, "the act's own button");
  assert.equal(isActKey(press('Space', other), own), false, 'another button keeps its key');
  assert.equal(isActKey(press('Enter', field), own), false, 'so does a field');
});

test('a held key presses once and its repeats are kept from the game', () => {
  const own = element('button');
  let presses = 0;
  const first = press('Space'),
    repeat = press('Space', page.body, { repeat: true }),
    letter = press('KeyE');
  for (const event of [first, repeat, letter]) actKey(event, own, () => (presses += 1));
  assert.deepEqual([presses, first.taken, repeat.taken, letter.taken], [1, 1, 1, 0]);
});

test('the button is pressed as the pointer goes down, not again by its click, and once by a click no pointer made', () => {
  let presses = 0;
  const button = actButton(element, 'Strike', () => (presses += 1));
  assert.ok(button instanceof Node_ && button.textContent === 'Strike');
  button.onpointerdown({ preventDefault() {} });
  assert.equal(presses, 1);
  button.onclick({});
  assert.equal(presses, 1, 'the same press');
  button.onclick({});
  assert.equal(presses, 2, "a screen reader's");
});
