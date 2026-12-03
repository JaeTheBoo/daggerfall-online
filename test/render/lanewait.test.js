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
import { laneWhenBuilt, terrainClipSoon, laneBootPrograms, startBootPrograms, LANE_WAIT_MS } from '../../src/render/bootPrograms.js';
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
  assert.ok(world.includes('import { laneWhenBuilt, terrainClipSoon } from \'../render/bootPrograms.js\';'));
  const lane = world.indexOf('const lightingOn = await laneWhenBuilt(renderer, status);'), clip = world.indexOf('\n  if (dwRender) await terrainClipSoon(renderer);');
  assert.ok(lane > 0 && clip > lane, 'the lane first, then the terrain\'s clip - awaited, so the boot takes its breath there');
  assert.ok(clip < world.indexOf('\n  const deepWaters = dwRender ? createDeepWatersHost({'), 'before the sea\'s own work, which the breath parts from what came before');
  assert.ok(!/renderer\.prepareTerrainClip\(\)/.test(world), 'and the host never reads the clip\'s link at once');
  assert.equal(bootLine('preparing the graphics'), 'Preparing the graphics');
});

test('the terrain\'s clip is built the turn the driver says done: the mount is answered after one breath, nothing is read while it compiles', async () => {
  await under(ALL_ON, async () => {
    const clipFs = terrainClipFs(EL_LANE.terrainFs);
    let done = false;
    const rec = recordingGl({ complete: (p) => done || p.shaders[1]?.src !== clipFs });   // the clip alone still compiles
    const r = new Renderer(rec.canvas);
    startBootPrograms(r, SEARCH, async () => {}, async () => {});
    startPrograms(rec.gl, [[TERRAIN_VS, clipFs]]);   // as the boot starts it where Deep Waters stands
    await laneWhenBuilt(r, null, SEARCH, async () => {});
    const linked = rec.linked.length, read = rec.read.length;
    const turns = [];
    let answered = null;
    const going = terrainClipSoon(r, SEARCH, () => new Promise((res) => turns.push(res))).then((a) => { answered = a; });
    await tick();
    assert.equal(answered, null, 'not before a turn of the page');
    assert.equal(turns.length, 2, 'two wait for a turn: the build, and the mount\'s breath');
    turns.shift()();   // the build's turn: the driver still compiles
    turns.shift()();   // the mount's breath
    await going;
    assert.ok(answered?.built instanceof Promise, 'the mount goes on after one breath');
    assert.equal(r._laneSet.terrainClip ?? null, null, 'the clip not built yet');
    assert.equal(rec.read.length, read, 'and not one link read while it compiles');
    assert.equal(rec.linked.length, linked, 'nor started twice');
    for (let i = 0; i < 3; i++) { await tick(); turns.shift()?.(); }
    assert.equal(r._laneSet.terrainClip ?? null, null, 'turn after turn, until the driver is done');
    done = true;
    for (let i = 0; i < 3 && !r._laneSet.terrainClip; i++) { turns.shift()?.(); await tick(); }
    await answered.built;
    assert.ok(r._laneSet.terrainClip, 'built the turn it is done');
    assert.equal(rec.read.length, read + 1, 'one link read, made');
    assert.equal(rec.linked.length, linked, 'the started program taken: none compiled for it');
  });
});

test('the clip\'s other ways: done already it is built before the breath; a frame that draws a coast first builds it; no way to ask builds at once; a stuck driver ends the wait', async () => {
  await under(ALL_ON, async () => {
    // done already: built in the same turn, and still one breath
    const ready = recordingGl();
    const r1 = new Renderer(ready.canvas);
    await laneWhenBuilt(r1, null, SEARCH, async () => {});
    let turns = 0;
    const a1 = terrainClipSoon(r1, SEARCH, async () => { turns++; });
    assert.ok(r1._laneSet.terrainClip, 'built at once');
    await (await a1).built;
    assert.equal(turns, 1, 'one breath');
    // a frame draws a coast while it compiles: that frame builds it, and the door's own build finds it standing
    let done = false;
    const slow = recordingGl({ complete: (p) => done || p.shaders[1]?.src !== terrainClipFs(EL_LANE.terrainFs) });
    const r2 = new Renderer(slow.canvas);
    await laneWhenBuilt(r2, null, SEARCH, async () => {});
    const waits = [];
    const a2 = await (async () => { const p = terrainClipSoon(r2, SEARCH, () => new Promise((res) => waits.push(res))); await tick(); waits.splice(0).forEach((w) => w()); return p; })();
    r2.prepareTerrainClip();
    const stood = r2._laneSet.terrainClip, links = slow.linked.length;
    assert.ok(stood, 'the frame\'s own build');
    done = true;
    for (let i = 0; i < 3; i++) { await tick(); waits.splice(0).forEach((w) => w()); }
    await a2.built;
    assert.equal(r2._laneSet.terrainClip, stood, 'the same program: nothing built twice');
    assert.equal(slow.linked.length, links);
    // no way to ask: built at once, as a mount always did
    const plain = recordingGl({ ext: false });
    const r3 = new Renderer(plain.canvas);
    await laneWhenBuilt(r3, null, SEARCH, async () => {});
    const a3 = terrainClipSoon(r3, SEARCH, async () => {});
    assert.ok(r3._laneSet.terrainClip);
    await (await a3).built;
    // a driver that never says done: the clip is built at LANE_WAIT_MS by the clock
    const stuck = recordingGl({ complete: (p) => p.shaders[1]?.src !== terrainClipFs(EL_LANE.terrainFs) });
    const r4 = new Renderer(stuck.canvas);
    await laneWhenBuilt(r4, null, SEARCH, async () => {});
    let now = 0, asked = 0;
    const a4 = await terrainClipSoon(r4, SEARCH, async () => { asked++; now += LANE_WAIT_MS / 5; }, () => now);
    await a4.built;
    assert.ok(r4._laneSet.terrainClip, 'built all the same');
    assert.ok(asked >= 5 && asked <= 7, `the build's five turns and the mount's breath (${asked})`);
  });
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
