// A thread's own work that throws ends with the seat it was for (game-server/src/threadFaults.js): a seat whose record
// read rejects is closed and its room empties, a tick whose step throws goes on, and the lines are said once a while.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { Collider } from '../../src/player/collider.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { faultLines, CLOSE_FAULT, FAULT_LINE_MS } from '../../game-server/src/threadFaults.js';
import { startTicking, FAULT_SAY_MS } from '../../game-server/src/tick.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';
const walled = () => ({ collider: new Collider(() => -Infinity) });

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 10));
  }
  return ok();
};

async function hello(port, privateKey, account) {
  const ws = new WebSocket(`ws://127.0.0.1:${port}/play`);
  const s = { ws, frames: [], code: null };
  ws.on('message', (d) => s.frames.push(JSON.parse(String(d))));
  ws.on('close', (code) => (s.code = code));
  ws.on('error', () => {});
  await new Promise((resolve) => ws.once('open', resolve));
  ws.send(JSON.stringify({ t: 'hello', tok: await mintToken({ s: account, n: account, k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) }), room: DUNGEON }));
  return s;
}

test('game server: a seat whose record read rejects is closed with the fault code, its room lets it go, and another seat is served', async (t) => {
  const { privateKey, publicKey } = await keys();
  const logs = [];
  const unheard = [];
  const onUnheard = (e) => unheard.push(e);
  process.on('unhandledRejection', onUnheard);
  t.after(() => process.off('unhandledRejection', onUnheard));
  const seatOf = async (_tok, _ci, _home, _nonce, s) => {
    if (s === 'acct-broken') throw new Error('the record store threw');
    return null;
  };
  const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, placeOf: walled, seatOf, log: (l) => logs.push(l) });
  t.after(() => gs.close());

  const broken = await hello(gs.port, privateKey, 'acct-broken');
  assert.ok(await until(() => broken.code !== null), 'the seat whose read threw is closed');
  assert.equal(broken.code, CLOSE_FAULT);
  assert.ok(!broken.frames.some((f) => f.t === 'welcome'), 'and never welcomed');
  assert.ok(await until(() => !gs.rooms.get(DUNGEON)?.players.has('acct-broken')), 'its room let it go');
  assert.ok(logs.some((l) => /^seat: the welcome of .* threw: Error: the record store threw/.test(l)), 'the line names it');

  const fine = await hello(gs.port, privateKey, 'acct-fine');
  assert.ok(await until(() => fine.frames.some((f) => f.t === 'welcome')), 'a seat that joins afterwards is welcomed');
  assert.equal(fine.code, null);
  await new Promise((r) => setTimeout(r, 50));
  assert.deepEqual(unheard, [], 'nothing was left for the process to die of');
  fine.ws.close();
});

test('tick: a step that throws is said once a while, and the loop steps on', async () => {
  const lines = [];
  const stepsAt = [];
  const rooms = {
    log: (l) => lines.push(l),
    step(t0) {
      stepsAt.push(t0);
      throw new Error('a room threw');
    },
  };
  let now = 0;
  const stop = startTicking(rooms, () => {}, () => (now += 1000), { every: 1e9 });
  assert.ok(await until(() => stepsAt.length >= 12), 'the loop stepped again after the first throw');
  stop();
  let last = -Infinity;
  let owed = 0;
  for (const t of stepsAt) if (t - last >= FAULT_SAY_MS) [owed, last] = [owed + 1, t];
  assert.ok(owed >= 2 && owed < stepsAt.length, 'the clock ran past the wait, and some steps went unsaid');
  assert.equal(lines.length, owed, 'once each FAULT_SAY_MS of the clock');
  assert.match(lines[0], /^tick: the step threw: Error: a room threw/);
});

test('fault lines: each kind is said at most once a while, with its count since it last said', () => {
  const lines = [];
  let now = 5_000_000;
  const fault = faultLines((l) => lines.push(l), () => now);
  fault('join', 'seat 1', new Error('one'));
  fault('join', 'seat 2', new Error('two'));
  fault('leave', 'seat 3', new Error('three'));
  assert.equal(lines.length, 2, 'a second kind has its own wait');
  now += FAULT_LINE_MS;
  fault('join', 'seat 4', new Error('four'));
  assert.equal(lines.length, 3);
  assert.match(lines[2], /^join: seat 4 threw \(2 since it last said\): Error: four/);
});
