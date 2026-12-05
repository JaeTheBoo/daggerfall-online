// The held map's lines are made a step at a time in its idle job (ui/tamrielInk.js tracedSteps, startTracedJob): the
// continent's walk, the linking and the thinning, up to TRACED_SLICE_STEPS steps a slice. A slice of the job stops where
// its idle period is spent, and on a page the period's own deadline reaches the slice.
import '../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import * as ink from '../../src/ui/tamrielInk.js';
import { setTamrielTrace, tamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';

afterEach(() => {
  ink.setTracedScheduler(null);
  setTamrielTrace(null);
  setTamrielFit(null);
});

/** A 40 x 30 picture (test/world/smoothland.test.js's): the sea round a block of land, Skyrim (3) west of x 20, Cyrodiil
 *  (9) east of it and Elsweyr (7) under y 18, a bay of the sea in Cyrodiil's north-east, and two lone pixels of Cyrodiil
 *  in the south-west. */
function picture() {
  const w = 40, h = 30, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  const put = (x, y, p) => { land[y * w + x] = p ? 1 : 0; province[y * w + x] = p; };
  for (let y = 6; y < 25; y++) for (let x = 6; x < 35; x++) if (x + y >= 22) put(x, y, x < 20 ? 3 : y >= 18 ? 7 : 9);
  for (let y = 6; y < 12; y++) for (let x = 30; x < 35; x++) put(x, y, 0);
  put(2, 2, 3); put(2, 26, 9); put(3, 27, 9); put(37, 2, 3); put(36, 3, 3);
  return { w, h, land, province };
}
/** The picture past the Bay's east, 32 map pixels a picture pixel. */
const FIT = { ox: -2000, oy: 0, ppu: 32 };
const install = (t = picture(), fit = FIT) => { setTamrielFit(fit); setTamrielTrace(t); return t; };

test('A SPENT IDLE PERIOD ENDS A SLICE: the held map\'s idle job takes one step where the period is spent, as many as it has time for up to TRACED_SLICE_STEPS, and the next period takes the rest; the chains are the whole walk\'s', () => {
  const t = install();   // no scheduler yet: the landing starts no job
  const queue = [];
  ink.setTracedScheduler((run) => queue.push(run));
  const job = ink.startTracedJob(tamrielTrace());
  assert.equal(queue.length, 1);
  queue.shift()({ timeRemaining: () => 0 });
  assert.deepEqual([job.slices, job.steps, queue.length], [1, 1, 1], 'a spent period: one step, the rest the next one\'s');
  let left = 3;
  queue.shift()({ timeRemaining: () => --left });
  assert.deepEqual([job.slices, job.steps], [2, 4], 'a period spent after three steps: three');
  queue.shift()({ timeRemaining: () => 50 });
  assert.deepEqual([job.slices, job.steps], [3, 4 + ink.TRACED_SLICE_STEPS], 'a period with time in it: the slice\'s steps');
  queue.shift()();
  assert.deepEqual([job.slices, job.steps], [4, 4 + 2 * ink.TRACED_SLICE_STEPS], 'no deadline handed: the slice\'s steps');
  let most = 0;
  while (queue.length) {
    const steps = job.steps;
    queue.shift()({ timeRemaining: () => 0 });
    most = Math.max(most, job.steps - steps);
  }
  assert.equal(most, 1, 'each spent period one step');
  assert.ok(job.done && job.slices > 100, `${job.slices} slices`);
  const made = ink.tracedChains(tamrielTrace());
  assert.equal(JSON.stringify(made), JSON.stringify(ink.tracedChains({ w: t.w, h: t.h, land: t.land, province: t.province })), 'the whole walk\'s chains');
});

test('ON A PAGE THE IDLE PERIOD\'S DEADLINE REACHES THE SLICE: the idle job\'s own scheduler hands requestIdleCallback\'s deadline on, so a spent period takes one step and one with time in it the slice\'s steps', async () => {
  install();   // landed before the page's module is loaded: no job of its own yet
  const idle = [];
  globalThis.requestIdleCallback = (run) => idle.push(run);
  const page = await import('../../src/ui/tamrielInk.js?tracedidle');
  try {
    const job = page.startTracedJob(tamrielTrace());
    assert.equal(idle.length, 1);
    idle.shift()({ didTimeout: false, timeRemaining: () => 0 });
    assert.deepEqual([job.slices, job.steps, idle.length], [1, 1, 1]);
    idle.shift()({ didTimeout: false, timeRemaining: () => 50 });
    assert.deepEqual([job.slices, job.steps], [2, 1 + page.TRACED_SLICE_STEPS]);
  } finally {
    page.setTracedScheduler(null);
    delete globalThis.requestIdleCallback;
  }
});
