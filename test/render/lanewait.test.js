// On a cold shader cache the world's mount held the page's thread for the whole compile of its lighting lane: the
// install read each program's link at once (11 s of one task on a real card). laneWhenBuilt (render/bootPrograms.js)
// asks the driver each turn whether the lane's programs are done and installs the lane then. These hold the wait, over
// a stub context that records every link, every link read and what the driver says: nothing read while it compiles,
// the install's answer once it is done, no wait where there is nothing to wait for, and the host's one call.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { stateGl, E } from '../retroGl.mjs';
import { Renderer, TERRAIN_VS, terrainClipFs } from '../../src/render/renderer.js';
import { startPrograms } from '../../src/render/glProgram.js';
import { EL_LANE } from '../../src/render/enhancedLighting.js';
import { laneWhenBuilt, laneBootPrograms, startBootPrograms, LANE_WAIT_MS } from '../../src/render/bootPrograms.js';
import { airOn } from '../../src/render/airPass.js';
import { bootLine } from '../../src/ui/loadingScreen.js';
import { getPref, setPref } from '../../src/systems/uiPrefs.js';

const COMPLETION_STATUS_KHR = 0x91B1;
const ALL_ON = { skin: 'enhanced', enhancedEnvironments: true, enhancedLighting: true };
/** stateGl's context, every link and every LINK_STATUS read recorded; `ext` false: a browser that cannot say. */
function recordingGl({ complete = () => true, ext = true, lost = () => false } = {}) {
  const { canvas, gl: inner } = stateGl();
  const linked = [], read = [];
  let asks = 0;
  const gl = new Proxy(inner, {
    get(target, key) {
      if (key === 'getExtension') return (name) => (name === 'KHR_parallel_shader_compile' ? (ext ? { COMPLETION_STATUS_KHR } : null) : target.getExtension(name));
      if (key === 'isContextLost') return () => lost();
      if (key === 'linkProgram') return (p) => { linked.push(p); return target.linkProgram(p); };
      if (key === 'getProgramParameter') {
        return (p, name) => {
          if (name === COMPLETION_STATUS_KHR) { asks++; return complete(p); }
          if (name === E.LINK_STATUS) read.push(p);
          return target.getProgramParameter(p, name);
        };
      }
      return target[key];
    },
  });
  canvas.getContext = () => gl;
  return { canvas, gl, linked, read, asks: () => asks };
}
/** The test's prefs for its whole length: the wait reads them before its first turn and the install after its last. */
async function under(prefs, fn) {
  const kept = Object.fromEntries(Object.keys(prefs).map((k) => [k, getPref(k)]));
  for (const [k, v] of Object.entries(prefs)) setPref(k, v);
  try { return await fn(); } finally { for (const [k, v] of Object.entries(kept)) setPref(k, v); }
}
const tick = () => new Promise((res) => setImmediate(res));
const SEARCH = '?sky=enhanced';

test('while the lane\'s programs compile nothing is read and the lane is not installed; once the driver says done it is, and the answer is the install\'s', async () => {
  await under(ALL_ON, async () => {
    let done = false;
    const rec = recordingGl({ complete: () => done });
    const r = new Renderer(rec.canvas);
    startBootPrograms(r, SEARCH, async () => {}, async () => {});   // the page's own start, as main.js makes it
    const wanted = laneBootPrograms(r, EL_LANE, { air: false, clip: false }).length;
    assert.ok(wanted >= 5, 'the lane\'s world set and its shadow programs wait to be built');
    const linked = rec.linked.length, read = rec.read.length;
    const turns = [], told = [];
    let answer = null;
    const going = laneWhenBuilt(r, (line) => told.push(line), SEARCH, () => new Promise((res) => turns.push(res))).then((a) => { answer = a; });
    for (let i = 0; i < 6; i++) { await tick(); turns.shift()?.(); }
    assert.equal(answer, null, 'still waiting');
    assert.equal(r._laneSet ?? null, null, 'no lane built');
    assert.equal(rec.read.length, read, 'not one link read: the page\'s thread is never held');
    assert.equal(rec.linked.length, linked, 'and nothing started twice - the boot\'s start had every one');
    assert.deepEqual(told, ['preparing the graphics'], 'the player is told once, however many turns pass');
    done = true;
    for (let i = 0; i < 4 && answer === null; i++) { turns.shift()?.(); await tick(); }
    await going;
    assert.equal(answer, true, 'the lane is on: syncLightingLane\'s answer');
    assert.equal(r._laneSet?.key, EL_LANE.key, 'installed');
    assert.ok(rec.read.length > read, 'its links read then, each one made');
    assert.equal(told.length, 1);
  });
});

test('nothing to wait for: programs already done install at once, with no turn taken and nothing told', async () => {
  await under(ALL_ON, async () => {
    const rec = recordingGl({ complete: () => true });
    const r = new Renderer(rec.canvas);
    startBootPrograms(r, SEARCH, async () => {}, async () => {});
    let turns = 0;
    const told = [];
    assert.equal(await laneWhenBuilt(r, (line) => told.push(line), SEARCH, async () => { turns++; }), true);
    assert.equal(turns, 0);
    assert.deepEqual(told, []);
    assert.equal(r._laneSet?.key, EL_LANE.key);
    // the lane switched off: the classic set stands, and the answer says so
    const r2 = new Renderer(recordingGl().canvas);
    setPref('enhancedLighting', false);
    assert.equal(await laneWhenBuilt(r2, null, SEARCH, async () => { turns++; }), false);
    assert.equal(r2._laneSet ?? null, null);
    assert.equal(turns, 0);
    setPref('enhancedLighting', true);
  });
});

test('a page whose start never ran: the wait starts the lane\'s programs itself, once, and waits on them', async () => {
  await under(ALL_ON, async () => {
    let done = false;
    const rec = recordingGl({ complete: () => done });
    const r = new Renderer(rec.canvas);
    const wanted = laneBootPrograms(r, EL_LANE, { air: airOn(SEARCH) }).length;   // the install's own list
    assert.ok(wanted >= 5);
    const linked = rec.linked.length;
    const turns = [];
    let answer = null;
    const going = laneWhenBuilt(r, null, SEARCH, () => new Promise((res) => turns.push(res))).then((a) => { answer = a; });
    for (let i = 0; i < 3; i++) { await tick(); turns.shift()?.(); }
    assert.equal(rec.linked.length - linked, wanted, 'each of the lane\'s programs started, once');
    assert.equal(answer, null);
    done = true;
    for (let i = 0; i < 4 && answer === null; i++) { turns.shift()?.(); await tick(); }
    await going;
    assert.equal(rec.linked.length - linked, wanted, 'and the install took those: it compiled none of its own');
    assert.equal(answer, true);
  });
});

test('where the wait cannot end it does not start: no way to ask, a lost context, or the longest wait passed', async () => {
  await under(ALL_ON, async () => {
    // a browser that cannot say: installed at once, as a mount always did
    const plain = recordingGl({ ext: false });
    const r1 = new Renderer(plain.canvas);
    let turns = 0;
    assert.equal(await laneWhenBuilt(r1, null, SEARCH, async () => { turns++; }), true);
    assert.equal(turns, 0);
    assert.equal(plain.asks(), 0, 'never asked');
    // a driver that never says done: the wait ends at LANE_WAIT_MS by the clock, and the lane is installed all the same
    const stuck = recordingGl({ complete: () => false });
    const r2 = new Renderer(stuck.canvas);
    let now = 1000, asked = 0;
    const told = [];
    assert.equal(await laneWhenBuilt(r2, (l) => told.push(l), SEARCH, async () => { asked++; now += LANE_WAIT_MS / 10; }, () => now), true);
    assert.equal(asked, 10, 'ten turns of a tenth of the wait each, and no more');
    assert.equal(r2._laneSet?.key, EL_LANE.key);
    assert.equal(told.length, 1);
    assert.ok(LANE_WAIT_MS >= 60_000 && LANE_WAIT_MS <= 180_000, 'a wait past a cold compile, short of a hang');
    // a context lost while it waits: no turn more
    let gone = false;
    const lost = recordingGl({ complete: () => false, lost: () => gone });
    const r3 = new Renderer(lost.canvas);
    let lostTurns = 0;
    await laneWhenBuilt(r3, null, SEARCH, async () => { lostTurns++; gone = true; }).catch(() => {});
    assert.equal(lostTurns, 1, 'one turn, then the context was gone');
  });
});

test('the world\'s mount waits for the lane through this door, tells the loading screen, and the screen has a line for it', () => {
  const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  assert.ok(world.includes('\n  const lightingOn = await laneWhenBuilt(renderer, status);'), 'the host\'s one call, awaited');
  assert.ok(!/[^.\w]syncLightingLane\(renderer/.test(world), 'and no install that reads a link at once');
  assert.ok(world.includes('import { laneWhenBuilt } from \'../render/bootPrograms.js\';'));
  assert.ok(world.indexOf('const lightingOn = await laneWhenBuilt(renderer, status);') < world.indexOf('if (dwRender) renderer.prepareTerrainClip();'), 'before the terrain\'s clip is asked for');
  assert.equal(bootLine('preparing the graphics'), 'Preparing the graphics');
});

test('the wait leaves the terrain\'s clip to compile beside the boot\'s later work: a clip still compiling holds nothing', async () => {
  await under(ALL_ON, async () => {
    const clipFs = terrainClipFs(EL_LANE.terrainFs);
    const rec = recordingGl({ complete: (p) => p.shaders[1]?.src !== clipFs });   // every program done but the clip
    const r = new Renderer(rec.canvas);
    startBootPrograms(r, SEARCH, async () => {}, async () => {});
    startPrograms(rec.gl, [[TERRAIN_VS, clipFs]]);   // as the boot starts it where Deep Waters stands
    let turns = 0;
    const told = [];
    assert.equal(await laneWhenBuilt(r, (l) => told.push(l), SEARCH, async () => { turns++; }), true);
    assert.equal(turns, 0, 'no turn waited for the clip');
    assert.deepEqual(told, []);
    assert.equal(r._laneSet?.key, EL_LANE.key);
    const withClip = laneBootPrograms(new Renderer(recordingGl().canvas), EL_LANE, { air: false, clip: true }).length;
    const without = laneBootPrograms(new Renderer(recordingGl().canvas), EL_LANE, { air: false, clip: false }).length;
    assert.equal(withClip, without + 1, 'the clip is one program of the boot\'s list, and not of the wait\'s');
    const src = readFileSync(new URL('../../src/render/bootPrograms.js', import.meta.url), 'utf8');
    assert.ok(src.includes('const reads = laneBootPrograms(renderer, lane, { air: airOn(search) });'), 'the lane\'s own list, the clip left out');
  });
});
