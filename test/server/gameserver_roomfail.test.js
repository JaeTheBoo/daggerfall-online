// A room whose step throws tick after tick (game-server/src/rooms.js ROOM_THROWS_MAX), on a real game server in this
// process: after a second of throws its seats are closed with 1012, which their pages retry, the room is let go once
// with one line, and the next join builds it anew. A room that throws now and then steps on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { Collider } from '../../src/player/collider.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { RoomTable, ROOM_THROWS_MAX, CLOSE_ROOM_FAILED } from '../../game-server/src/rooms.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

/** A socket welcomed into `room` as `name`, with its close code once it closes. */
async function seated(port, privateKey, name, room = DUNGEON) {
  const tok = await mintToken({ s: `acct-${name}`, n: name, k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcome = new Promise((resolve) => {
    ws.on('message', (d) => JSON.parse(String(d)).t === 'welcome' && resolve(true));
    closed.then(() => resolve(false));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room })));
  assert.equal(await welcome, true, `${name} welcomed`);
  return { ws, closed };
}

test('room fail: a room whose step throws a second running closes its seats with 1012 and is let go; the next join builds it anew', { timeout: 30_000 }, async (t) => {
  const { privateKey, publicKey } = await keys();
  const lines = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: new Collider(() => -Infinity) }), log: (l) => lines.push(String(l)), reportMs: 60_000 });
  t.after(() => gs.close());
  const one = await seated(gs.port, privateKey, 'Victim');
  const two = await seated(gs.port, privateKey, 'Bystander');
  const other = await seated(gs.port, privateKey, 'Elsewhere', 'dungeon:m124');
  const broken = gs.rooms.get(DUNGEON);
  broken.step = () => {
    throw new Error('the room is broken');
  };
  assert.deepEqual(await Promise.all([one.closed, two.closed]), [CLOSE_ROOM_FAILED, CLOSE_ROOM_FAILED], 'both seats closed for their pages to retry');
  assert.equal(gs.rooms.get(DUNGEON), null, 'the room is let go');
  assert.equal(lines.filter((l) => l.startsWith(`room: ${DUNGEON} threw in its step ${ROOM_THROWS_MAX} ticks running`)).length, 1, 'said once');
  assert.ok(gs.rooms.get('dungeon:m124'), 'the other room stands');
  assert.equal(other.ws.readyState, WebSocket.OPEN, 'and its seat plays on');
  const again = await seated(gs.port, privateKey, 'Victim');
  assert.notEqual(gs.rooms.get(DUNGEON), broken, 'the next join built the room anew');
  assert.equal(gs.rooms.get(DUNGEON).players.size, 1);
  again.ws.close();
  other.ws.close();
});

test('room fail: a room that throws now and then, short of a run, steps on and keeps its seats', () => {
  const lines = [];
  const rooms = new RoomTable({ log: (l) => lines.push(l) });
  const closes = [];
  const seat = { account: 'acct-one', close: (code) => closes.push(code) };
  const room = rooms.join(DUNGEON, seat);
  let n = 0;
  room.step = () => {
    if (++n % 2) throw new Error('now and then');
  };
  for (let k = 0; k < ROOM_THROWS_MAX * 3; k++) rooms.step(k * 50);
  assert.deepEqual([rooms.get(DUNGEON), closes], [room, []], 'every other tick throws: never a run');
  room.step = () => {
    throw new Error('always');
  };
  for (let k = 0; k < ROOM_THROWS_MAX - 1; k++) rooms.step(10_000 + k * 50);
  assert.equal(rooms.get(DUNGEON), room, 'one throw short of a run');
  rooms.step(20_000);
  assert.deepEqual([rooms.get(DUNGEON), closes, seat.left], [null, [CLOSE_ROOM_FAILED], true]);
});
