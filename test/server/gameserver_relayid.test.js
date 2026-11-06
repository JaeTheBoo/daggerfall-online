// The seat's relay id: the hello names it, and an `id` frame on the same socket renews it when the player's relay id
// changes, so the server's foes go on naming the id this client answers to.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame, GS_FOES_MS } from '../../src/net/gsWire.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, KILLED_BY_MS } from '../../game-server/src/foes.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatFrame, renewRid } from '../../game-server/src/seats.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { landBlow } from './landBlow.mjs';
import { createGameServer, CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenFor = (privateKey, s) => mintToken({ s, n: 'Tester', k: 'linked' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/** A socket that says `first` (a hello, or anything else), then each of `then`: its frames, its welcome and its close. */
function opened(port, first, then = []) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const frames = [];
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcome = new Promise((resolve) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then(() => resolve(null));
  });
  ws.on('open', () => {
    for (const f of [first, ...then]) ws.send(JSON.stringify(f));
  });
  return { ws, frames, closed, welcome };
}

/** A seat of `account` whose hello names `id`, welcomed into the cemetery. */
async function seated(port, privateKey, account, id) {
  const s = opened(port, { t: 'hello', tok: await tokenFor(privateKey, account), room: CEMETERY, id });
  assert.equal((await s.welcome)?.t, 'welcome');
  return s;
}

/** A body placed where the server will believe it, so the room's foes hunt it. */
const stand = (ws) => ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));

/** Whether a foes frame has come whose records name `id` as a foe's target. */
const hunted = (frames, id) => frames.some((m) => m.t === 'foes' && m.data.f.some((r) => r.g === id));

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};

test('seat: an id frame renews the id the seat answers to; a malformed one closes, one another seat holds is refused', () => {
  const rooms = new RoomTable();
  const closes = [];
  const seatOf = (account, rid) => ({ account, rid, roomKey: CEMETERY, left: false, close: (code, why) => closes.push([code, why]) });
  const mine = seatOf('acct-one', 'relay0001');
  const theirs = seatOf('acct-two', 'relay0009');
  rooms.join(CEMETERY, mine);
  rooms.join(CEMETERY, theirs);
  seatFrame(rooms, mine, JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.equal(mine.rid, 'relay0002');
  seatFrame(rooms, theirs, JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.deepEqual([theirs.rid, mine.rid], ['relay0009', 'relay0002'], 'no seat takes the id another answers to');
  assert.equal(renewRid(rooms.get(CEMETERY), mine, 'relay0002'), true, 'a seat may say its own id again');
  assert.deepEqual(closes, []);
  for (const id of ['abc', 'relay 0003', 'x'.repeat(41), 7, null, undefined]) seatFrame(rooms, mine, JSON.stringify({ t: 'id', id }));
  assert.equal(mine.rid, 'relay0002', 'a malformed id renames nothing');
  assert.deepEqual(closes, Array(6).fill([CLOSE_BAD_FRAME, 'bad id']));
  mine.left = true;
  seatFrame(rooms, mine, JSON.stringify({ t: 'id', id: 'relay0004' }));
  assert.equal(mine.rid, 'relay0002', 'a seat that left takes nothing');
});

test('foes: after a renewal the foes hunt the same seat and name its new id in g, and a kill its killer\'s in v', { skip }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: () => 0.5 });
  await foes.stand(5);
  const f = foes.foes[0];
  const seat = { account: 'acct-one', rid: 'relay0001', sheet: null, shadow: { anchored: true, motor: { pos: [f.ai.feet[0] + 1, f.ai.feet[1], f.ai.feet[2]] } } };
  const room = { players: new Map([[seat.account, seat]]) };
  const g = (data) => data.f.find((r) => r.i === 0)?.g;
  foes.step(0, room.players);
  assert.equal(g(foes.due(0)), 'relay0001');
  assert.equal(renewRid(room, seat, 'relay0002'), true);
  foes.step(GS_FOES_MS, room.players);
  assert.equal(f.target, seat, 'the same seat is hunted');
  assert.equal(g(foes.due(GS_FOES_MS)), 'relay0002', 'the next delta names the new id');
  f.entity.health = 3;
  assert.equal(landBlow(foes, seat, 0, 10, 1000), 10);
  renewRid(room, seat, 'relay0003');
  const rec = foes.frame(1000 + KILLED_BY_MS - 1, true).f.find((r) => r.i === 0);
  assert.deepEqual([rec.d, rec.g, rec.v], [1, '', 'relay0003'], 'the killer is named by the id it answers to now');
});

test('game server: an id frame renames the seat in the foes stream; a forged or malformed change is refused', { skip }, async (t) => {
  const { privateKey, publicKey } = await keys();
  const other = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes: true });
  t.after(() => gs.close());
  const one = await seated(gs.port, privateKey, 'acct-one', 'relay0001');
  stand(one.ws);
  const seat = gs.rooms.get(CEMETERY).players.get('acct-one');
  assert.ok(await until(() => hunted(one.frames, 'relay0001')), 'the foes hunt the hello\'s id');
  one.ws.send(JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.ok(await until(() => hunted(one.frames, 'relay0002')), 'and then the renewed one');
  assert.equal(seat.rid, 'relay0002');

  // Another player's socket cannot take the id, and a malformed one closes it.
  const two = await seated(gs.port, privateKey, 'acct-two', 'relay0003');
  const twoSeat = gs.rooms.get(CEMETERY).players.get('acct-two');
  two.ws.send(JSON.stringify({ t: 'id', id: 'relay0002' }));
  two.ws.send(JSON.stringify({ t: 'id', id: 'no' }));
  assert.equal(await two.closed, CLOSE_BAD_FRAME);
  assert.deepEqual([twoSeat.rid, seat.rid], ['relay0003', 'relay0002']);

  // An id frame proves nothing alone: not in place of a hello, nor after one whose token is forged.
  const bare = opened(gs.port, { t: 'id', id: 'relay0005' });
  assert.equal(await bare.closed, CLOSE_BAD_HELLO);
  const forged = opened(gs.port, { t: 'hello', tok: await tokenFor(other.privateKey, 'acct-one'), room: CEMETERY, id: 'relay0006' }, [{ t: 'id', id: 'relay0007' }]);
  assert.equal(await forged.closed, CLOSE_BAD_HELLO);
  assert.equal(gs.rooms.get(CEMETERY).players.get('acct-one'), seat, 'the forged hello took no seat');
  assert.equal(seat.rid, 'relay0002');
  one.ws.close();
});

test('game server: a room worker names the hello\'s id in its stream and takes a renewal', { skip }, async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, foes: true, workers: 1, setup: { arena2: ARENA2 } });
  t.after(() => gs.close());
  const one = await seated(gs.port, privateKey, 'acct-one', 'relay0001');
  stand(one.ws);
  assert.ok(await until(() => hunted(one.frames, 'relay0001'), 15_000), 'the worker\'s seat has the hello\'s id');
  one.ws.send(JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.ok(await until(() => hunted(one.frames, 'relay0002')), 'and the renewed one');
  one.ws.close();
});

class FakeSocket {
  static last = null;
  constructor(url) {
    this.url = url;
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

test('client host: a new relay id goes up once, as an id frame on the welcomed socket, with no new hello', async () => {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const motor = new PlayerMotor(colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }] }), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  let clock = 0;
  const session = { room: CEMETERY, id: 'relay0001', mintToken: async () => 'tok' };
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [] } } };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: () => {} });
  const step = () => {
    clock += 100;
    motor.update(1 / 60, STILL, 0);
  };
  step();
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  assert.equal(sock.sent[0].id, 'relay0001', 'the hello names the id');
  const ids = () => sock.sent.filter((f) => f.t === 'id');
  session.id = 'relay0002';
  step();
  assert.deepEqual(ids(), [], 'nothing before the welcome');
  sock.onmessage({ data: JSON.stringify({ t: 'welcome' }) });
  step();
  assert.deepEqual(ids(), [{ t: 'id', id: 'relay0002' }]);
  step();
  assert.equal(ids().length, 1, 'said once');
  session.id = 'no';
  step();
  assert.equal(ids().length, 1, 'a malformed id is not sent');
  assert.equal(FakeSocket.last, sock, 'no new socket');
  assert.equal(sock.sent.filter((f) => f.t === 'hello').length, 1, 'no new hello');
});
