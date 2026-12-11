// The game server as the authority on movement (game-server/src/shadow.js under `enforce`): a body the
// server says cannot stand where its client says is put back, honest bodies never are, and the fix is
// one-way and numbered.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { PlayerMotor, FIXED_DT } from '../../src/player/motor.js';
import { ActionSystem } from '../../src/world/actionSystem.js';
import { encodeFrame, readInputBatch, readFix, readStats, JUMP_BOOST_MAX } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { MovementShadow, AHEAD_FLAG_M, AHEAD_WINDOW_MS, AIR_GRACE_MS, FIX_MIN_MS, FIX_ACK_MS, FIX_WHY } from '../../game-server/src/shadow.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { boundStats, CLAIM_ALLOWANCE } from '../../game-server/src/character.js';
import { unmodelled } from '../../src/scenes/gsShadowHost.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';
const STATS = { speed: 50, running: 30, swimming: 30 };
const FAST = { speed: 100, running: 30, swimming: 30 };
const EAST = Math.PI / 2;
const IDLE = { forward: 0, strafe: 0 };
const WALK = { forward: 1, strafe: 0 };
/** Batches that outlast the grace after the first anchor, so height is judged. */
const SETTLE = Math.ceil(AIR_GRACE_MS / 50) + 1;

const quad = (x0, z0, x1, z1, y) => [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z0, x1, y, z1, x0, y, z1];
/** A box's top and four sides, faced both ways. */
function box([x0, y0, z0], [x1, y1, z1]) {
  const t = [];
  const f = (a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d, ...a, ...c, ...b, ...a, ...d, ...c);
  f([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]);
  f([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]);
  f([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  f([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  f([x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]);
  return t;
}

/** A floor 120 m square at y 0, a wall across x = 3 from z -20 to 20, and eight 0.25 m steps up +z from z 30 at x -20..-16. */
function room() {
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const wallBack = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  const steps = [];
  for (let i = 1; i <= 8; i++) steps.push(...box([-20, 0, 30 + i * 0.4], [-16, i * 0.25, 40]));
  return colliderOfPlace({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: quad(-60, -60, 60, 60, 0) }, { key: 'wall', tris: [...wall, ...wallBack] }, { key: 'steps', tris: steps }] });
}

/** A seeded run of numbers in [0, 1), so a ragged walk is the same walk every run. */
function seeded(seed) {
  let s = seed >>> 0;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 2 ** 32);
}

/**
 * A client motor and a shadow side by side, the client as the host sends: a batch every 50 ms of
 * the frames inside it, the frames its body jumped on, the last fix it obeyed, and free when the
 * host's own test says so, with its step clock on a batch that is. `phase` is how far the client's
 * step clock stands from the server's fresh one. A cheater (`marks: false`) never calls itself free.
 */
function pair({ level = { collider: room() }, stats = STATS, clientStats = stats, enforce = true, start = [0, 0, 0], hz = 60, jitter = 0, seed = 1, tell = true, marks = true, phase = 0, syncs = true } = {}) {
  const client = new PlayerMotor(level.collider, clientStats, clientStats.jump ? { jumpBoost: () => clientStats.jump } : {});
  client.spawn(...start);
  for (let i = 0; i < 30; i++) client.update(1 / 60, IDLE, 0);
  if (phase) client.update(phase * FIXED_DT, IDLE, 0);
  const clockOf = (placed) => (placed && syncs ? { a: client._acc } : {});
  const s = { client, sent: [], flags: [], now: 0, clock: 0, n: 0, obey: true, peak: 0, b: 0, top: -Infinity };
  s.shadow = new MovementShadow({ level, stats, report: (f) => s.flags.push(f), enforce, send: (f) => s.sent.push({ ...f, sentMs: s.now }) });
  const rand = seeded(seed);
  s.fixes = () => s.sent.filter((f) => f.t === 'fix');
  /** One 50 ms batch: `input(b, i)` gives each frame's input and yaw; `cheat` may move the body after. */
  s.batch = (input, { cheat = null, anchor = false } = {}) => {
    const fix = s.fixes().at(-1);
    if (s.obey && fix && fix.n > s.n) {
      client.spawn(...readFix(fix).p);
      s.n = fix.n;
    }
    const f = [];
    const j = [];
    let free = false;
    for (let i = 0; s.clock < (s.b + 1) * 0.05 - 1e-9 && i < 60; i++) {
      const dt = (1 / hz) * (1 + jitter * (rand() * 2 - 1));
      s.clock += dt;
      const [inp, yaw = 0] = input(s.b, i);
      if (level.waterSurfaceYAt) {
        const surf = level.waterSurfaceYAt(client.pos[0], client.pos[2]);
        client.waterSurfaceY = surf;
        client.isPlayerSwimming = client.swimming = surf != null && client.pos[1] + client.height / 2 + (50 * 0.025 - 0.95) < surf;
      }
      client.update(dt, inp, yaw, 0);
      if (client.jumped) j.push(f.length);
      f.push(encodeFrame(dt, inp, yaw, 0));
      if (marks && unmodelled(client, stats)) free = true;
    }
    if (cheat) cheat(client, s.b);
    s.b++;
    s.top = Math.max(s.top, client.pos[1]);
    s.shadow.push(readInputBatch({ f, p: [...client.pos], free, anchor, ...(tell ? { j } : {}), ...clockOf(free || anchor), ...(s.n ? { n: s.n } : {}) }));
    s.shadow.step((s.now += 50));
    for (const why of ['ahead', 'up']) {
      const sum = (s.shadow.recent.get(why) ?? []).reduce((acc, r) => acc + r[1], 0);
      s.peak = Math.max(s.peak, sum / AHEAD_FLAG_M);
    }
  };
  s.walk = (batches, input, opts) => {
    for (let k = 0; k < batches; k++) s.batch(input, opts);
  };
  s.shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, ...clockOf(true) }));
  s.shadow.step((s.now += 50));
  return s;
}

/** A jump key down `tap` frames in every `every`. */
const tapping = (tap, every, more = {}, yaw = () => 0) => {
  let frame = 0;
  return (b) => [{ ...IDLE, run: true, ...more, jump: ++frame % every < tap }, yaw(b)];
};
const turning = (b) => Math.floor(b / 40) * 2;

test('authority: a client faster than its stats is put back on its own path, where its window of gains began', () => {
  const s = pair({ clientStats: FAST, marks: false });
  s.walk(30, () => [WALK, 0]);
  const [fix] = s.fixes();
  assert.equal(fix?.why, 'ahead');
  assert.equal(fix.n, 1);
  assert.ok(Math.hypot(...fix.p) < 1e-6, `ahead from its first step, so back to it: ${fix.p}`);
  // An honest walk that turns to a speed hack goes back to about where the hack began.
  const late = pair({ marks: false });
  let began = null;
  late.walk(40, () => [WALK, 0], { cheat: (c, b) => { if (b >= 20) { began ??= c.pos[2]; c.pos[2] += 0.15; } } });
  const flag = late.flags.find((f) => f.why === 'ahead');
  const back = late.fixes()[0].p;
  assert.ok(back[2] > began - 0.5 && back[2] < flag.at[2] - AHEAD_FLAG_M, `${back} between ${began} and ${flag.at}`);
  assert.match(late.shadow.summary(), /\d+ fixes, \d+ batches from before one/);
});

test('authority: a body through a wall goes back to its side of it, from rest', () => {
  const s = pair();
  s.walk(4, () => [IDLE, 0]);
  s.batch(() => [WALK, EAST], { cheat: (c) => { c.pos[0] = 3.6; } });
  const [fix] = s.fixes();
  assert.equal(fix.why, 'wall');
  assert.ok(fix.p[0] < 3, `west of the wall: ${fix.p}`);
  assert.deepEqual(Array.from(s.shadow.motor.pos), fix.p, "the server's body stands at the fix");
  assert.equal(s.shadow.motor.velY, 0);
});

test('authority: batches sent before the client heard the fix count for nothing; the first after it starts from the fix', () => {
  const s = pair();
  s.walk(4, () => [IDLE, 0]);
  s.batch(() => [WALK, EAST], { cheat: (c) => { c.pos[0] = 3.6; } });
  const [fix] = s.fixes();
  const flagged = s.flags.length;
  s.obey = false;
  for (let k = 0; k < 3; k++) s.batch(() => [WALK, EAST], { cheat: (c) => { c.pos[0] = 4 + k; } });
  assert.equal(s.shadow.stale, 3, 'in flight under the old number');
  assert.equal(s.flags.length, flagged, 'and none of them flags');
  assert.deepEqual(Array.from(s.shadow.motor.pos), fix.p, 'nor moves the server');
  s.obey = true;
  const judged = s.shadow.judged;
  s.walk(20, () => [WALK, 0]);
  assert.equal(s.shadow.judged, judged + 20, 'the obeying batches are judged');
  assert.equal(s.fixes().length, 1, 'an honest walk on from the fix is never put back');
  assert.equal(s.flags.length, flagged);
});

test('authority: a client stamped with the new number that stands elsewhere is judged from the fix', () => {
  const s = pair();
  s.walk(4, () => [IDLE, 0]);
  s.batch(() => [WALK, EAST], { cheat: (c) => { c.pos[0] = 3.6; } });
  s.obey = false;
  s.n = s.fixes()[0].n;
  s.now += FIX_MIN_MS;
  s.batch(() => [IDLE, 0]);
  assert.deepEqual(s.fixes().map((f) => f.why), ['wall', 'wall'], 'still through the wall from where the server put it');
});

test('authority: a seat is put back at most once each FIX_MIN_MS, however it cheats', () => {
  const s = pair();
  s.walk(4, () => [IDLE, 0]);
  s.walk(80, () => [WALK, EAST], { cheat: (c) => { c.pos[0] = 3.6; } });
  const fixes = s.fixes();
  assert.ok(fixes.length >= 3, 'a seat that cheats on is put back again');
  assert.deepEqual(fixes.map((f) => f.n), fixes.map((_, i) => i + 1), 'numbered one after another');
  for (let i = 1; i < fixes.length; i++) assert.ok(fixes[i].sentMs - fixes[i - 1].sentMs >= FIX_MIN_MS, `fix ${i + 1}`);
  assert.ok(s.shadow.stale > 0, 'what came while a fix waited counted for nothing');
});

test('authority: a seat that never answers a fix is flagged for it each FIX_ACK_MS, and its body stays put', () => {
  const s = pair();
  s.walk(4, () => [IDLE, 0]);
  s.batch(() => [WALK, EAST], { cheat: (c) => { c.pos[0] = 3.6; } });
  s.obey = false;
  const [fix] = s.fixes();
  s.walk(Math.ceil((2 * FIX_ACK_MS + 200) / 50), () => [WALK, 0]);
  assert.equal(s.flags.filter((f) => f.why === 'unfixed').length, 2);
  assert.equal(s.fixes().length, 1);
  assert.deepEqual(Array.from(s.shadow.motor.pos), fix.p);
});

test('authority: a body placed far outside the room before any is believed goes to the way in, or is only flagged without one', () => {
  for (const [level, fixed] of [[{ collider: room(), dungeon: { startMarker: { x: 1, y: 0, z: 2 } } }, true], [{ collider: room() }, false]]) {
    const sent = [];
    const flags = [];
    const shadow = new MovementShadow({ level, stats: STATS, report: (f) => flags.push(f), enforce: true, send: (f) => sent.push(f) });
    shadow.push(readInputBatch({ f: [], p: [500, 0, 500], anchor: true }));
    shadow.step(50);
    assert.deepEqual(flags.map((f) => f.why), ['outside']);
    assert.deepEqual(sent.filter((f) => f.t === 'fix').map((f) => f.p), fixed ? [[1, 0, 2]] : []);
  }
});

test('authority: a home is only reported, since its owner stands on pieces the server lacks', () => {
  const s = pair({ level: { collider: room(), looseFloor: true }, clientStats: FAST, marks: false });
  s.walk(40, () => [WALK, 0]);
  assert.ok(s.flags.some((f) => f.why === 'ahead'));
  assert.deepEqual(s.fixes(), []);
});

test('authority: a told jump is taken only from the ground, so a client that jumps on air is put back', () => {
  const s = pair({ stats: { ...STATS, jump: 1.25 } });
  s.walk(SETTLE, () => [IDLE, 0]);
  s.walk(10, () => [{ ...IDLE, jump: true }, 0], { cheat: (c) => { c.pos[1] += 0.3; c.velY = 0; } });
  const [fix] = s.fixes();
  assert.equal(fix?.why, 'up');
  assert.ok(fix.p[1] < 1, `back to where it was believed: ${fix.p}`);
});

/** Honest bodies, each with a fresh input: none is ever put back. */
const HONEST = [
  ['a walk that turns', {}, () => (b) => [WALK, turning(b)]],
  ['a run at full stats', { stats: { speed: 100, running: 100, swimming: 100 } }, () => (b) => [{ ...WALK, run: true }, turning(b)]],
  ['a zigzag run at 144 Hz with ragged frames, out of phase', { hz: 144, jitter: 0.5, phase: 0.5 }, () => (b) => [{ forward: 1, strafe: b % 20 < 10 ? 1 : -1, run: true }, turning(b)]],
  ['stop and go at 40 to 120 Hz, out of phase', { jitter: 0.5, seed: 7, phase: 0.3 }, () => (b) => [{ forward: b % 30 < 15 ? 1 : 0, strafe: 0, run: true }, 0]],
  ['up and down a flight of steps', { start: [-18, 0, 28] }, () => (b) => [{ forward: b % 80 < 40 ? 1 : -1, strafe: 0 }, 0]],
  ['jumps held at boost 1', {}, () => (b) => [{ ...WALK, run: true, jump: true }, turning(b)]],
  ['jumps tapped at boost 1.7, one frame in three, at 144 Hz out of phase', { stats: { ...STATS, jump: 1.7 }, hz: 144, phase: 0.7 }, () => tapping(1, 3)],
  ['jumps tapped at boost 2.2, six frames in thirty, ragged frames', { stats: { ...STATS, jump: 2.2 }, jitter: 0.5, phase: 0.4 }, () => tapping(6, 30, WALK, turning)],
];

test('authority: honest bodies are never put back, and no window gets halfway to its limit', () => {
  for (const [name, opts, input] of HONEST) {
    const s = pair(opts);
    s.walk(300, input());
    assert.deepEqual(s.flags, [], name);
    assert.deepEqual(s.fixes(), [], name);
    assert.ok(s.peak < 0.5, `${name}: ${(s.peak * 100).toFixed(0)}% of the limit`);
    if (name.includes('steps')) assert.ok(s.top >= 1.5, `it climbed: ${s.top}`);
  }
});

test('authority: a swimmer, and a dash the host marks free, are never put back', () => {
  const swim = pair({ level: { collider: room(), waterSurfaceYAt: () => 1.5 } });
  swim.walk(200, (b) => [{ ...WALK, run: true }, turning(b)]);
  assert.ok(swim.shadow.motor.swimming, 'it swam');
  assert.deepEqual([swim.flags, swim.fixes()], [[], []]);
  const dash = pair();
  dash.walk(200, (b) => [b % 40 > 25 ? WALK : IDLE, 0], { cheat: (c, b) => { if (b % 40 === 10) c.techniqueLaunch([0, 0, 1], 12, 1); } });
  assert.deepEqual([dash.flags, dash.fixes()], [[], []]);
  assert.ok(dash.shadow.free > 0, 'the flights went as free');
});

test('authority: told jumps keep a high jumper in step where its own gate would not', () => {
  const boosted = { stats: { ...STATS, jump: 2.2 } };
  const told = pair(boosted);
  told.walk(300, tapping(6, 30));
  assert.deepEqual(told.fixes(), []);
  const untold = pair({ ...boosted, tell: false });
  untold.walk(300, tapping(6, 30));
  assert.ok(untold.flags.some((f) => f.why === 'up'), 'a client that does not say lands out of step and rises past the server');
});

test("authority: a placed batch stands the server's step clock where the client's is", () => {
  const run = (b) => [{ ...WALK, run: true }, turning(b)];
  const told = pair({ hz: 144, phase: 0.5 });
  told.walk(200, run);
  assert.deepEqual(told.flags, []);
  assert.ok(Math.abs(told.shadow.motor._acc - told.client._acc) < 1e-9, 'one clock');
  const untold = pair({ hz: 144, phase: 0.5, syncs: false });
  untold.walk(200, run);
  assert.ok(untold.flags.some((f) => f.why === 'ahead'), 'a step apart, a full run is a step ahead in every other batch');
  const free = new MovementShadow({ level: { collider: room() }, stats: STATS, report: () => {} });
  free.push(readInputBatch({ f: [], p: [0, 0, 0], anchor: true }));
  free.push(readInputBatch({ f: [encodeFrame(0.01, IDLE, 0, 0), encodeFrame(0.01, IDLE, 0, 0)], p: [0, 0, 0], free: true }));
  free.step(50);
  assert.ok(Math.abs(free.motor._acc - (0.02 % FIXED_DT)) < 1e-9, 'without its word, the clock runs on by the frames');
});

test("authority: a door opened from afar is refused, and the seat gets the room's own state of it back", () => {
  for (const enforce of [true, false]) {
    const actions = new ActionSystem({ addMesh() {}, removeBucket() {} });
    const cpu = { positions: new Float32Array([0, 0, 0, 1, 0, 0, 1, 2, 0, 0, 2, 0]), indices: new Uint16Array([0, 1, 2, 0, 2, 3]) };
    const m = new Float32Array(16);
    m[0] = m[5] = m[10] = m[15] = 1;
    m[12] = 40;
    const door = actions.addDoor(cpu, m, { positionKey: 7 });
    const sent = [];
    const shadow = new MovementShadow({ level: { collider: room(), actions }, stats: STATS, report: () => {}, enforce, send: (f) => sent.push(f) });
    shadow.push(readInputBatch({ f: [], p: [0, 0, 0], anchor: true }));
    shadow.step(50);
    shadow.act([{ key: door.key, state: 'forward', t: 0.1 }], true);
    assert.equal(door.state, 'start', 'the room keeps it shut');
    const back = [{ t: 'state', a: [{ key: 'act:0:7', state: 'start', t: 0, lock: 0, moveState: 'start', moveT: 0 }] }];
    assert.deepEqual(sent, enforce ? back : [], `enforce ${enforce}`);
  }
});

test('authority: off by default - a cheater is flagged, never moved, and its stamp is not read', () => {
  const s = pair({ enforce: false, clientStats: FAST, marks: false });
  s.n = 9;
  s.walk(40, () => [WALK, 0]);
  assert.ok(s.flags.some((f) => f.why === 'ahead'));
  assert.deepEqual(s.sent, []);
  assert.equal(s.shadow.stale, 0, 'a stamp from nowhere is no way out of judgement');
  assert.deepEqual(Array.from(s.shadow.motor.pos), Array.from(s.client.pos), 'the server follows the client');
  assert.doesNotMatch(s.shadow.summary(), /fixes/);
});

test('authority: the flags that put a body back, and the clocks of a fix', () => {
  assert.deepEqual([...FIX_WHY], ['ahead', 'up', 'wall', 'free', 'jump', 'outside', 'placed']);
  assert.ok(FIX_MIN_MS >= AHEAD_WINDOW_MS, 'a window refills before the next fix');
  assert.ok(FIX_ACK_MS > 4 * FIX_MIN_MS, 'far past a round trip');
});

test("gs wire: a fix, and a batch's jumps and stamp, are read whole or not at all", () => {
  assert.deepEqual(readFix({ t: 'fix', n: 2, p: [1, 2, 3], why: 'wall' }), { n: 2, p: [1, 2, 3], why: 'wall' });
  for (const bad of [{ n: 0, p: [0, 0, 0] }, { n: 1.5, p: [0, 0, 0] }, { n: 1, p: [0, 0] }, { n: 1, p: [0, NaN, 0] }, null]) assert.equal(readFix(bad), null);
  const f = encodeFrame(1 / 60, { ...IDLE, jump: true }, 0, 0);
  const batch = readInputBatch({ f: [f, f], p: [0, 0, 0], j: [1], n: 3 });
  assert.deepEqual([batch.jumps, batch.fix], [[1], 3]);
  assert.deepEqual(readInputBatch({ f: [f], p: [0, 0, 0], j: [] }).jumps, [], 'a batch with no jump in it');
  const old = readInputBatch({ f: [f], p: [0, 0, 0] });
  assert.deepEqual([old.jumps, old.fix], [null, 0], 'an older client says nothing of either');
  for (const j of [[1], [-1], [0.5], 'all', [0, 0]]) assert.equal(readInputBatch({ f: [f], p: [0, 0, 0], j }), null, JSON.stringify(j));
  assert.equal(readInputBatch({ f: [f], p: [0, 0, 0], n: -1 }), null);
  assert.equal(readInputBatch({ f: [f], p: [0, 0, 0], a: 0.01 }).phase, 0.01);
  assert.equal(readInputBatch({ f: [f], p: [0, 0, 0] }).phase, null);
  for (const a of [-0.01, 1, 'x']) assert.equal(readInputBatch({ f: [f], p: [0, 0, 0], a }), null, `phase ${a}`);
  assert.equal(readStats({ jump: 99 }).jump, JUMP_BOOST_MAX);
  assert.equal('jump' in readStats({}), false, 'a hello without a boost claims none');
});

test('seat: a jump boost claimed past the record is held there, and a claim without one stands without', () => {
  const record = { speed: 60, running: 40, swimming: 30, jump: 1.25 };
  const greedy = boundStats({ ...STATS, jump: 2.2 }, record);
  assert.equal(greedy.stats.jump, 1.25 + CLAIM_ALLOWANCE.jump);
  assert.match(greedy.over.join(), /jump 2.2 > 1.275/);
  assert.equal(boundStats({ ...STATS, jump: 1.1 }, record).stats.jump, 1.1);
  assert.equal('jump' in boundStats(STATS, record).stats, false);
  assert.equal(boundStats({ ...STATS, jump: 1.5 }, { speed: 60, running: 40, swimming: 30 }).stats.jump, 1.5, 'a record without one holds nothing');
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}
const tokenFor = (privateKey, s) => mintToken({ s, n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/** A seat on a real socket: its welcome, and a way to wait for a frame of a kind. */
async function seatOn(gs, privateKey) {
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const waiters = [];
  ws.on('message', (d) => {
    frames.push(JSON.parse(String(d)));
    for (const wake of waiters.splice(0)) wake();
  });
  const next = async (t) => {
    while (!frames.some((f) => f.t === t)) await new Promise((r) => waiters.push(r));
    return frames.find((f) => f.t === t);
  };
  ws.on('open', async () => ws.send(JSON.stringify({ t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON, stats: STATS })));
  return { ws, next, welcome: await next('welcome') };
}

test('game server: the welcome says it corrects only when started so, and then a body through a wall gets a fix', async (t) => {
  const { privateKey, publicKey } = await keys();
  const plain = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: room() }), log: () => {} });
  t.after(() => plain.close());
  const a = await seatOn(plain, privateKey);
  assert.equal('enforce' in a.welcome, false, 'the default welcome is as it was');
  a.ws.close();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: room() }), enforce: true, log: () => {} });
  t.after(() => gs.close());
  const b = await seatOn(gs, privateKey);
  assert.equal(b.welcome.enforce, true);
  const still = encodeFrame(1 / 60, IDLE, 0, 0);
  b.ws.send(JSON.stringify({ t: 'in', f: [], p: [0, 0, 0], anchor: true, j: [] }));
  await new Promise((r) => setTimeout(r, 80));
  b.ws.send(JSON.stringify({ t: 'in', f: [still, still, still], p: [3.6, 0, 0], j: [] }));
  const fix = await b.next('fix');
  assert.deepEqual([fix.n, fix.why], [1, 'wall']);
  assert.ok(fix.p[0] < 3);
  b.ws.close();
});
