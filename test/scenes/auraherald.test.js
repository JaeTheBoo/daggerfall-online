// The auras' looks are 21 programs and most of the game's shader text. Started at every launch they filled a browser's
// small store of compiled programs and pushed out programs every launch needs, so none is started at the boot's idle
// any more (render/playPrograms.js): the aura host starts a look's program when it first sees that look worn - mine,
// or a player's in sight however far - in the draw's own turn (scenes/auraHost.js). These hold which looks are
// started and when, that nothing waits on one, and that a look nobody wears is never compiled.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createAuraHost } from '../../src/scenes/auraHost.js';
import { AURA_PROGRAMS, AURA_KINDS, AURA_LOOK, AURA_RANGE_M, auraPrograms } from '../../src/render/auraRing.js';
import { playPrograms, startPlayPrograms } from '../../src/render/playPrograms.js';
import { ARMORY_PROGRAMS } from '../../src/render/armoryPass.js';
import { SESSION_KEY } from '../../src/net/accountClient.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const keyOf = ([vs, fs]) => `${vs}\0${fs}`;
const I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

/** A context whose driver finishes its compiles when the test says (`finish`): every program made with its two
 *  sources, `count(name)` the calls - `link?` the LINK_STATUS read (the one that waits), `done?` the asking. */
function fakeGl() {
  let next = 0;
  const log = [], progs = [], done = new Set(), sources = new Map(), attached = new Map();
  const ext = { COMPLETION_STATUS_KHR: 0x91B1 };
  const base = { VERTEX_SHADER: 0x8B31, FRAGMENT_SHADER: 0x8B30, COMPILE_STATUS: 0x8B81, LINK_STATUS: 0x8B82 };
  const gl = new Proxy(base, {
    get(t, k) {
      if (typeof k !== 'string') return undefined;
      if (k in t) return t[k];
      if (/^[A-Z0-9_]+$/.test(k)) return k;
      switch (k) {
        case 'getExtension': return (n) => (n === 'KHR_parallel_shader_compile' ? ext : null);
        case 'isContextLost': return () => false;
        case 'createProgram': return () => { const p = { id: next++ }; progs.push(p); attached.set(p, []); log.push(['createProgram']); return p; };
        case 'shaderSource': return (s, src) => { sources.set(s, src); };
        case 'attachShader': return (p, s) => { attached.get(p).push(s); };
        case 'getProgramParameter': return (p, pn) => {
          if (pn === base.LINK_STATUS) { log.push(['link?']); return true; }
          if (pn === ext.COMPLETION_STATUS_KHR) { log.push(['done?']); return done.has(p); }
          return null;
        };
        case 'getShaderParameter': return () => true;
        case 'getUniformLocation': return (p, n) => n;
        default: return (...a) => { log.push([k, ...a]); return { id: next++ }; };
      }
    },
  });
  /** The looks' kinds whose programs have been started on this context. */
  const startedKinds = () => { const keys = new Set(progs.map((p) => attached.get(p).map((s) => sources.get(s)).join('\0'))); return AURA_KINDS.filter((k) => keys.has(keyOf(auraPrograms(k)[0]))); };
  return { gl, finish: () => { for (const p of progs) done.add(p); }, count: (name) => log.filter((x) => x[0] === name).length, startedKinds };
}

/** The host over a fake context: `auras` each peer's aura by id, `mine` my own (the stored session's word). */
function world({ mine = null } = {}) {
  const f = fakeGl();
  const marks = { n: 0 };
  const eye = [0, 1.7, 0];
  const renderer = { gl: f.gl, _camPos: eye, _view: I, _proj: I, _fogMode: 0, _fogDensity: 0, _fogRange: [0, 0], _focus: null, _haze: null, markForeignPass: () => { marks.n++; } };
  const auras = new Map();
  const online = { rehello: () => true, auraOf: (/** @type {string} */ id) => auras.get(id) ?? null, armoryOf: () => null, lookOf: () => ({ items: [] }) };
  const store = new Map();
  if (mine) store.set(SESSION_KEY, JSON.stringify({ secret: 'a-test-session', aura: mine }));
  const storage = { getItem: (/** @type {string} */ k) => store.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {string} */ v) => store.set(k, String(v)), removeItem: (/** @type {string} */ k) => store.delete(k) };
  const host = createAuraHost({
    renderer, online: () => online, travelActive: () => false, quiet: () => false, camYaw: () => 0,
    player: () => ({ feetAt: () => [0, 0, 0], bodyFeetAt: () => [0, 0, 0], bodyYawFor: () => 0, height: 1.8, riding: false }),
    spawned: () => true, beast: () => false, veiled: () => false, toScene: (/** @type {any} */ s) => [s.x, s.y, s.z],
    sprites: () => [], bodies: () => null,
  });
  const peer = (/** @type {string} */ id, /** @type {number} */ x) => ({ id, name: id, shown: { x, y: 0, z: 0, yaw: 0, pitch: 0, mv: 0 } });
  return { f, host, auras, peer, marks, storage };
}
/** `fn` with the game's storage the test's own, so my own aura is what the test stored. */
function withStorage(storage, fn) {
  const was = globalThis.localStorage;
  globalThis.localStorage = /** @type {any} */ (storage);
  try { return fn(); } finally { if (was === undefined) delete /** @type {any} */ (globalThis).localStorage; else globalThis.localStorage = was; }
}

test('no aura\'s look is started at the boot\'s idle: the list of programs play meets holds none of them, and the armory\'s still', () => {
  const started = new Set(playPrograms().map(keyOf));
  for (const p of AURA_PROGRAMS) assert.ok(!started.has(keyOf(p)), 'an aura\'s look in the boot\'s list');
  for (const p of ARMORY_PROGRAMS) assert.ok(started.has(keyOf(p)), 'the armory\'s pieces are started early, as before');
  assert.equal(AURA_PROGRAMS.length, AURA_KINDS.length);
  assert.ok(AURA_KINDS.length >= 20, 'the looks are many');
  const f = fakeGl();
  startPlayPrograms(f.gl, async () => { f.finish(); });
  assert.deepEqual(f.startedKinds(), [], 'the queue starts no look');
  assert.ok(!/auraRing/.test(read('src/render/playPrograms.js').replace(/^\s*(\/\/|\*|\/\*\*).*$/gm, '')), 'the list does not read the auras\' module');
});

test('a look is started the draw after its wearer is first seen, however far - once, with no read that waits - and a look nobody wears never', () => {
  const w = world();
  withStorage(w.storage, () => {
    w.host.frame([]);
    w.host.draw();
    assert.equal(w.f.count('createProgram'), 0, 'nobody wears one: nothing compiled, no pass built');
    // a wearer in sight but far past the auras' own range
    w.auras.set('far', 'oblivionward');
    const far = w.peer('far', AURA_RANGE_M * 3);
    w.host.frame([far]);
    assert.equal(w.f.count('createProgram'), 0, 'the gather touches no context');
    w.host.draw();
    assert.deepEqual(w.f.startedKinds(), [AURA_LOOK.oblivionward.kind], 'that look\'s program, and no other');
    assert.equal(w.f.count('createProgram'), 1);
    assert.equal(w.f.count('link?'), 0, 'started, never waited on');
    assert.equal(w.marks.n, 1, 'the renderer is told its bindings moved');
    const asked = w.f.count('done?');
    // the same wearer, frame after frame: nothing more started, and nothing more asked for a wearer out of range
    for (let i = 0; i < 5; i++) { w.host.frame([far]); w.host.draw(); }
    assert.equal(w.f.count('createProgram'), 1, 'once');
    assert.equal(w.f.count('done?'), asked, 'not asked again while its wearer stands out of range');
    assert.equal(w.marks.n, 1);
    // a second wearer of the same look, and one of another
    w.auras.set('b', 'oblivionward'); w.auras.set('c', 'eternal');
    w.host.frame([far, w.peer('b', 200), w.peer('c', 250)]);
    w.host.draw();
    assert.deepEqual(w.f.startedKinds().sort((a, b) => a - b), [AURA_LOOK.oblivionward.kind, AURA_LOOK.eternal.kind].sort((a, b) => a - b), 'the new look started, the old one not again');
    assert.equal(w.f.count('createProgram'), 2);
    assert.equal(w.f.count('link?'), 0);
  });
});

test('the wearer walks into range: its look, compiled by then, is drawn that frame on the program started for it', () => {
  const w = world();
  withStorage(w.storage, () => {
    w.auras.set('p', 'oblivionward');
    w.host.frame([w.peer('p', AURA_RANGE_M * 2)]);
    w.host.draw();
    w.f.finish();   // the driver is done while they are still far
    w.host.frame([w.peer('p', 5)]);
    assert.equal(w.host.counts().auras, 1, 'one wearer gathered');
    w.host.draw();
    assert.equal(w.f.count('createProgram'), 1, 'no second compile');
    assert.equal(w.f.count('link?'), 1, 'its link read once, made');
    // and a wearer met inside the compile stands without it, never a read that waits
    const v = world();
    v.auras.set('q', 'eternal');
    v.host.frame([v.peer('q', 5)]);
    v.host.draw();
    assert.equal(v.f.count('createProgram'), 1, 'started at its first sight');
    assert.equal(v.f.count('link?'), 0, 'compiling: not drawn, not waited on');
    v.f.finish();
    v.host.frame([v.peer('q', 5)]);
    v.host.draw();
    assert.equal(v.f.count('link?'), 1, 'drawn the frame after it is done');
  });
});

test('my own aura is started at my first frame, and the one I change to when I change', () => {
  const w = world({ mine: 'eternal' });
  withStorage(w.storage, () => {
    w.host.frame([]);
    w.host.draw();
    assert.deepEqual(w.f.startedKinds(), [AURA_LOOK.eternal.kind], 'mine, at once');
    w.storage.setItem(SESSION_KEY, JSON.stringify({ secret: 'a-test-session', aura: 'radiance' }));
    w.host.frame([]);
    w.host.draw();
    assert.deepEqual(w.f.startedKinds().sort((a, b) => a - b), [AURA_LOOK.radiance.kind, AURA_LOOK.eternal.kind].sort((a, b) => a - b), 'the aura put on is started when it is put on');
    assert.equal(w.f.count('link?') <= 2, true);
  });
});
