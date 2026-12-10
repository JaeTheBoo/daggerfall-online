import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, placeFileName, CLOSE_NO_WALLS } from '../../src/net/gsWire.js';
import { createGameServer, workersFromEnv, CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { workerOf, defaultWorkers, CLOSE_WORKER_LOST, LOG_LINES_PER_S } from '../../game-server/src/pool.js';
import { CLOSE_REPLACED } from '../../game-server/src/rooms.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { deferBuilds, startTicking } from '../../game-server/src/tick.js';

const { subtle } = globalThis.crypto;
const STATS = { speed: 50, running: 30, swimming: 30 };
const WALK = { forward: 1, strafe: 0 };
/** The yaw that walks +x, into the wall. */
const EAST = Math.PI / 2;
const WORKERS = 2;

/** A floor 40 m square at y 0, and a wall across x = 3 from z -20 to 20, 4 m high. */
const PLACE = {
  v: 1,
  buckets: [
    { key: 'floor', tris: [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20] },
    { key: 'wall', tris: [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20, 3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20] },
  ],
};

/** The first dungeon keys that land on each of the workers, in order. */
function roomsByWorker(count) {
  const keys = new Array(count).fill(null);
  for (let id = 1; keys.includes(null); id++) {
    const key = `dungeon:m${id}`;
    keys[workerOf(key, count)] ??= key;
  }
  return keys;
}

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenFor = (privateKey, s) => mintToken({ s, n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/** A pool of WORKERS workers over a place folder holding `rooms`' walls. */
async function pool(t, rooms, opts = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gs-pool-'));
  for (const room of rooms) writeFileSync(join(dir, placeFileName(room)), JSON.stringify({ ...PLACE, room }));
  const { privateKey, publicKey } = await keys();
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, workers: WORKERS, setup: { places: dir }, log: (l) => logs.push(l), ...opts });
  t.after(async () => {
    await gs.close();
    rmSync(dir, { recursive: true, force: true });
  });
  return { gs, logs, tok: (account) => tokenFor(privateKey, account) };
}

/** A socket that has sent its hello, with every frame it gets and how it closed. */
function seat(port, frame) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const frames = [];
  const got = [];
  const closed = new Promise((resolve) => ws.on('close', (code, why) => resolve({ code, why: String(why) })));
  ws.on('open', () => ws.send(JSON.stringify(frame)));
  ws.on('message', (data) => {
    frames.push(JSON.parse(String(data)));
    got.splice(0).forEach((resolve) => resolve());
  });
  /** Resolves with the first frame of type `t`, or null if the socket closes first. */
  const frameOf = async (t) => {
    for (;;) {
      const found = frames.find((f) => f.t === t);
      if (found) return found;
      const more = new Promise((resolve) => got.push(resolve));
      if ((await Promise.race([more.then(() => 'more'), closed])) !== 'more') return frames.find((f) => f.t === t) ?? null;
    }
  };
  return { ws, frames, closed, frameOf, send: (f) => ws.send(typeof f === 'string' ? f : JSON.stringify(f)) };
}

/** Sends `batches` honest batches of 3 frames of a walk into the wall, from the client's own motor. */
async function walk(s, batches) {
  const client = new PlayerMotor(colliderOfPlace(PLACE), STATS);
  client.spawn(0, 0, 0);
  for (let b = 0; b < batches; b++) {
    const f = [];
    for (let i = 0; i < 3; i++) {
      client.update(1 / 60, WALK, EAST);
      f.push(encodeFrame(1 / 60, WALK, EAST, 0));
    }
    s.send({ t: 'in', f, p: [...client.pos], w: null, anchor: b === 0 });
    await new Promise((r) => setTimeout(r, 50));
  }
  return client;
}

test('pool: a room key meets the same worker every time, and keys spread over the workers', () => {
  assert.equal(workerOf('dungeon:m131233', 8), workerOf('dungeon:m131233', 8));
  const counts = new Array(8).fill(0);
  for (let i = 0; i < 4000; i++) counts[workerOf(`interior:m${56939654 + i}.${i * 7}`, 8)]++;
  assert.ok(Math.min(...counts) > 350 && Math.max(...counts) < 650, `spread: ${counts.join(' ')}`);
  assert.equal(workerOf('dungeon:m1', 1), 0);
});

test('pool: GS_WORKERS is a count, unset is half the threads, and anything else stops the start', () => {
  assert.equal(defaultWorkers(64), 32);
  assert.equal(defaultWorkers(1), 1);
  assert.equal(workersFromEnv(undefined), defaultWorkers());
  assert.equal(workersFromEnv(''), defaultWorkers());
  assert.equal(workersFromEnv('0'), 0, 'every room on the main thread');
  assert.equal(workersFromEnv('6'), 6);
  for (const bad of ['-1', '1.5', 'many']) assert.throws(() => workersFromEnv(bad), /GS_WORKERS/);
});

test('pool: a build waits for the gap after a tick, one a gap, and a throw is the room\'s alone', async () => {
  const built = [];
  const builds = deferBuilds((key) => {
    if (key === 'bad') throw new Error('no such room');
    built.push(key);
    return { key };
  });
  const a = builds.placeOf('a');
  const bad = builds.placeOf('bad');
  const b = builds.placeOf('b');
  assert.deepEqual(built, [], 'nothing built as the seat joined');
  builds.after();
  assert.deepEqual(built, ['a']);
  assert.deepEqual(await a, { key: 'a' });
  builds.after();
  await assert.rejects(bad, /no such room/);
  builds.after();
  assert.deepEqual(await b, { key: 'b' });
  assert.equal(builds.waiting, 0);
  const order = [];
  const rooms = { step: () => order.push('tick') };
  const stop = startTicking(rooms, () => {}, undefined, { after: () => order.push('build') });
  await new Promise((r) => setTimeout(r, 120));
  stop();
  assert.deepEqual(order.slice(0, 4), ['tick', 'build', 'tick', 'build']);
});

test('pool: seats in rooms on both workers are welcomed, their walks replayed, and what the shadow says reaches the client', async (t) => {
  const rooms = roomsByWorker(WORKERS);
  const { gs, tok } = await pool(t, rooms);
  assert.equal(gs.rooms, null, 'the rooms live on the workers');
  const seats = await Promise.all(rooms.map(async (room, i) => seat(gs.port, { t: 'hello', tok: await tok(`acct-${i}`), room, stats: STATS })));
  for (const [i, s] of seats.entries()) {
    const welcome = await s.frameOf('welcome');
    assert.deepEqual([welcome?.room, welcome?.hz, welcome?.stats], [rooms[i], 20, STATS]);
  }
  const clients = await Promise.all(seats.map((s) => walk(s, 20)));
  for (const c of clients) assert.ok(c.pos[0] > 2.6 && c.pos[0] < 3, 'each client walked up to the wall');
  await new Promise((r) => setTimeout(r, 120));
  assert.deepEqual(seats.flatMap((s) => s.frames.filter((f) => f.t === 'flag')), [], 'an honest walk is never flagged');
  const [first] = seats;
  first.send({ t: 'in', f: [encodeFrame(1 / 60, WALK, EAST, 0)], p: [3.5, 0, 0], w: null });
  const flag = await first.frameOf('flag');
  assert.equal(flag?.why, 'wall', 'a step through the wall comes back as a flag');
  for (const s of seats) s.ws.close();
});

test('pool: a server that enforces says so in a worker\'s welcome, and a step through the wall comes back as a fix', async (t) => {
  const [room] = roomsByWorker(WORKERS);
  const { gs, tok } = await pool(t, [room], { enforce: true });
  const s = seat(gs.port, { t: 'hello', tok: await tok('acct-enforce'), room, stats: STATS });
  assert.equal((await s.frameOf('welcome'))?.enforce, true, 'the worker\'s seat knows the server corrects');
  await walk(s, 10);
  s.send({ t: 'in', f: [encodeFrame(1 / 60, WALK, EAST, 0)], p: [3.5, 0, 0], w: null });
  const fix = await s.frameOf('fix');
  assert.ok(fix && fix.n === 1 && fix.p[0] < 3, 'the fix puts the body back on the near side of the wall');
  s.ws.close();
});

test('pool: one seat a realm character across the workers - its seat in a room on the other worker closes the first', async (t) => {
  const [a, b] = roomsByWorker(WORKERS);
  const dir = mkdtempSync(join(tmpdir(), 'gs-pool-'));
  for (const room of [a, b]) writeFileSync(join(dir, placeFileName(room)), JSON.stringify({ ...PLACE, room }));
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, workers: WORKERS, setup: { places: dir }, log: () => {} });
  t.after(async () => {
    await gs.close();
    rmSync(dir, { recursive: true, force: true });
  });
  const tok = () => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', rc: 1, ci: 'r0123456789abcdef0001' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const first = seat(gs.port, { t: 'hello', tok: await tok(), room: a });
  assert.ok(await first.frameOf('welcome'));
  const second = seat(gs.port, { t: 'hello', tok: await tok(), room: b });
  assert.ok(await second.frameOf('welcome'));
  assert.deepEqual(await first.closed, { code: CLOSE_REPLACED, why: 'seated elsewhere' });
  second.ws.close();
});

test('pool: joining a room again closes the older seat, and malformed frames are closed as in one process', async (t) => {
  const [room] = roomsByWorker(WORKERS);
  const { gs, tok } = await pool(t, [room]);
  const first = seat(gs.port, { t: 'hello', tok: await tok('acct-one'), room });
  await first.frameOf('welcome');
  const second = seat(gs.port, { t: 'hello', tok: await tok('acct-one'), room });
  assert.ok(await second.frameOf('welcome'));
  assert.equal((await first.closed).code, CLOSE_REPLACED);
  second.send({ t: 'in', f: [[1, 0, 0, 0, 0, 999]], p: [0, 0, 0] });
  assert.equal((await second.closed).code, CLOSE_BAD_FRAME);
  const third = seat(gs.port, { t: 'hello', tok: await tok('acct-two'), room });
  await third.frameOf('welcome');
  third.send('not json');
  assert.equal((await third.closed).code, CLOSE_BAD_HELLO);
  const nowhere = seat(gs.port, { t: 'hello', tok: await tok('acct-three'), room: 'dungeon:m999999' });
  assert.equal((await nowhere.closed).code, CLOSE_NO_WALLS, 'a room with no walls on its worker');
});

test('pool: a worker that dies closes its seats with a code the client retries, and starts again', async (t) => {
  const rooms = roomsByWorker(WORKERS);
  const { gs, tok, logs } = await pool(t, rooms);
  const [onDead, onLive] = await Promise.all(rooms.map(async (room, i) => seat(gs.port, { t: 'hello', tok: await tok(`acct-${i}`), room })));
  await Promise.all([onDead.frameOf('welcome'), onLive.frameOf('welcome')]);
  await gs.pool.workers[workerOf(rooms[0], WORKERS)].terminate();
  assert.equal((await onDead.closed).code, CLOSE_WORKER_LOST);
  assert.notEqual(CLOSE_WORKER_LOST, CLOSE_NO_WALLS, 'the client asks again after any close but no-walls');
  let again = null;
  for (let i = 0; i < 40 && !again; i++) {
    const s = seat(gs.port, { t: 'hello', tok: await tok('acct-0'), room: rooms[0] });
    again = (await s.frameOf('welcome')) && s;
    if (!again) await new Promise((r) => setTimeout(r, 100));
  }
  assert.ok(again, 'the room is served again once its worker is back');
  assert.ok(logs.some((l) => /^worker \d: exited/.test(l)), logs.join('\n'));
  assert.equal(onLive.ws.readyState, WebSocket.OPEN, 'the other worker\'s seats stand');
  again.ws.close();
  onLive.ws.close();
});

test('pool: a flood of flags reaches its client whole, and the log keeps only a worker\'s budget of them', async (t) => {
  const [room] = roomsByWorker(WORKERS);
  const { gs, tok, logs } = await pool(t, [room], { reportMs: 1500 });
  const s = seat(gs.port, { t: 'hello', tok: await tok('acct-one'), room });
  await s.frameOf('welcome');
  s.send({ t: 'in', f: [], p: [2.5, 0, 0], w: null, anchor: true });
  const t0 = performance.now();
  for (let i = 0; i < 120; i++) {
    s.send({ t: 'in', f: [], p: [i % 2 ? 2.5 : 3.5, 0, 0], w: null });
    await new Promise((r) => setTimeout(r, 10));
  }
  const windows = Math.ceil((performance.now() - t0) / 1000) + 1;
  await new Promise((r) => setTimeout(r, 1800));
  assert.ok(s.frames.filter((f) => f.t === 'flag').length >= 100, 'every pass through the wall is flagged to the client');
  const lines = logs.filter((l) => l.startsWith('shadow: '));
  assert.ok(lines.length >= LOG_LINES_PER_S && lines.length <= LOG_LINES_PER_S * windows, `${lines.length} flag lines logged in ${windows} budgets`);
  assert.ok(logs.some((l) => /^worker \d: .* lines dropped [1-9]\d*$/.test(l)), logs.filter((l) => l.startsWith('worker')).join('\n'));
  s.ws.close();
});

test('pool: every worker logs its rooms, seats, tick and heap, and the main thread its loop', async (t) => {
  const rooms = roomsByWorker(WORKERS);
  const { gs, tok, logs } = await pool(t, rooms, { reportMs: 300 });
  const s = seat(gs.port, { t: 'hello', tok: await tok('acct-one'), room: rooms[0] });
  await s.frameOf('welcome');
  await new Promise((r) => setTimeout(r, 900));
  const line = new RegExp(`^worker ${workerOf(rooms[0], WORKERS)}: rooms 1 seats 1 ticks \\d+ p50 [\\d.]+ ms p99 [\\d.]+ ms late p99 [\\d.]+ ms busy \\d+% heap \\d+ MB`);
  assert.ok(logs.some((l) => line.test(l)), logs.join('\n'));
  assert.ok(logs.some((l) => /^main: seats 1 workers 2\/2 loop p50 [\d.]+ ms p99 [\d.]+ ms max [\d.]+ ms busy \d+% rss \d+ MB$/.test(l)), logs.join('\n'));
  s.ws.close();
});
