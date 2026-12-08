import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { createGameServer, CLOSE_BAD_HELLO, CLOSE_BAD_ROOM } from '../../game-server/src/gameServer.js';
import { RoomTable, EMPTY_KEEP_MS, CLOSE_REPLACED } from '../../game-server/src/rooms.js';
import { percentile } from '../../game-server/src/tick.js';
import { Collider } from '../../src/player/collider.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';
const walled = () => ({ collider: new Collider(() => -Infinity) });

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenFor = (privateKey, s, n = 'Tester') =>
  mintToken({ s, n, k: 'linked' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/** Opens a socket, sends a hello, and resolves with the first frame or the close. A `deaf` client never answers a close. */
function hello(port, frame, { deaf = false } = {}) {
  return new Promise((resolve) => {
    const ws = new WebSocket(`ws://localhost:${port}/play`);
    if (deaf) ws.close = () => {};
    ws.on('open', () => ws.send(JSON.stringify(frame)));
    ws.on('message', (data) => resolve({ ws, frame: JSON.parse(String(data)) }));
    ws.on('close', (code, why) => resolve({ ws, code, why: String(why) }));
  });
}

const closed = (ws) => new Promise((resolve) => ws.on('close', (code) => resolve(code)));
/** `p`, or a failure once `ms` pass: a close that never comes fails the test rather than holding it. */
const within = (p, ms = 5000) => Promise.race([p, new Promise((_, no) => setTimeout(() => no(new Error('nothing came in time')), ms).unref())]);

test('game server: a signed hello joins a dungeon room and is welcomed with the tick rate', async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const { ws, frame } = await hello(gs.port, { t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON });
  assert.deepEqual([frame.t, frame.room, frame.hz], ['welcome', DUNGEON, 20]);
  assert.equal(gs.rooms.get(DUNGEON).players.size, 1);
  ws.close();
});

test('game server: a forged token, a missing hello or a room it does not serve is closed', async (t) => {
  const { privateKey, publicKey } = await keys();
  const other = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const forged = await hello(gs.port, { t: 'hello', tok: await tokenFor(other.privateKey, 'acct-one'), room: DUNGEON });
  assert.equal(forged.code, CLOSE_BAD_HELLO);
  const noHello = await hello(gs.port, { t: 'pose' });
  assert.equal(noHello.code, CLOSE_BAD_HELLO);
  const town = await hello(gs.port, { t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: 'town:m9' });
  assert.equal(town.code, CLOSE_BAD_ROOM);
  assert.equal(gs.rooms.size, 0);
});

test("game server: a token minted for a relay room or a home seats nobody; the game server's own and one for no door are welcomed", async (t) => {
  const { privateKey, publicKey } = await keys();
  const nowS = Math.floor(Date.now() / 1000);
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const mint = (s, ad) => mintToken({ s, n: 'Tester', k: 'linked', ...(ad ? { ad } : {}) }, privateKey, { subtle, nowS });
  for (const ad of ['room', 'home']) {
    const refused = await hello(gs.port, { t: 'hello', tok: await mint('acct-one', ad), room: DUNGEON });
    assert.deepEqual([refused.code, refused.why], [CLOSE_BAD_HELLO, 'token audience'], `a token for the ${ad}`);
  }
  assert.equal(gs.rooms.size, 0, 'neither took a seat');
  const own = await hello(gs.port, { t: 'hello', tok: await mint('acct-one', 'gs'), room: DUNGEON });
  assert.equal(own.frame?.t, 'welcome', "the game server's own");
  const none = await hello(gs.port, { t: 'hello', tok: await mint('acct-two'), room: DUNGEON });
  assert.equal(none.frame?.t, 'welcome', 'a token for no door');
  own.ws.close();
  none.ws.close();
});

test('game server: a token for a character the realm does not hold, or one past its time, is closed', async (t) => {
  const { privateKey, publicKey } = await keys();
  const nowS = Math.floor(Date.now() / 1000);
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const mint = (claims, at = nowS) => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ...claims }, privateKey, { subtle, nowS: at });
  const unrealm = await hello(gs.port, { t: 'hello', tok: await mint({ rc: 0 }), room: DUNGEON });
  assert.deepEqual([unrealm.code, unrealm.why], [CLOSE_BAD_HELLO, 'not a realm character'], 'refused as the relay refuses it');
  const old = await hello(gs.port, { t: 'hello', tok: await mint({}, nowS - 400), room: DUNGEON });
  assert.deepEqual([old.code, old.why], [CLOSE_BAD_HELLO, 'token expired']);
  assert.equal(gs.rooms.size, 0, 'neither took a seat');
  const realm = await hello(gs.port, { t: 'hello', tok: await mint({ rc: 1, ci: 'r0123456789abcdef0001' }), room: DUNGEON });
  assert.equal(realm.frame?.t, 'welcome', 'a realm character');
  const before = await hello(gs.port, { t: 'hello', tok: await mint({ s: 'acct-two' }), room: DUNGEON });
  assert.equal(before.frame?.t, 'welcome', 'and a token from a service that says nothing of the realm');
  realm.ws.close();
  before.ws.close();
});

test('game server: one seat an account in a room - joining again closes the older socket', async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const first = await hello(gs.port, { t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON });
  const firstClosed = closed(first.ws);
  const second = await hello(gs.port, { t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON });
  assert.equal(second.frame.t, 'welcome');
  assert.equal(await firstClosed, CLOSE_REPLACED);
  assert.equal(gs.rooms.get(DUNGEON).players.size, 1);
  second.ws.close();
});

test('game server: one seat a realm character on the whole server - a seat in a second room closes the first, and another character stands', async (t) => {
  const { privateKey, publicKey } = await keys();
  const nowS = Math.floor(Date.now() / 1000);
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const mint = (s, ci) => mintToken({ s, n: 'Tester', k: 'linked', rc: 1, ci }, privateKey, { subtle, nowS });
  const CI_ONE = 'r0123456789abcdef0001';
  const first = await hello(gs.port, { t: 'hello', tok: await mint('acct-one', CI_ONE), room: DUNGEON });
  assert.equal(first.frame.t, 'welcome');
  const firstClosed = new Promise((resolve) => first.ws.on('close', (code, why) => resolve([code, String(why)])));
  const other = await hello(gs.port, { t: 'hello', tok: await mint('acct-two', 'r0123456789abcdef0002'), room: 'dungeon:m124' });
  assert.equal(other.frame.t, 'welcome', 'another character');
  const second = await hello(gs.port, { t: 'hello', tok: await mint('acct-one', CI_ONE), room: 'dungeon:m124' });
  assert.equal(second.frame.t, 'welcome');
  assert.deepEqual(await within(firstClosed), [CLOSE_REPLACED, 'seated elsewhere']);
  assert.equal(other.ws.readyState, WebSocket.OPEN, 'the other character keeps its seat');
  assert.equal(gs.rooms.get('dungeon:m124').players.size, 2);
  const secondClosed = closed(second.ws);
  const third = await hello(gs.port, { t: 'hello', tok: await mint('acct-one', CI_ONE), room: DUNGEON });
  assert.equal(third.frame.t, 'welcome', 'the character back in the first room');
  assert.equal(await within(secondClosed), CLOSE_REPLACED);
  for (const s of [other, third]) s.ws.close();
});

test('game server: a replaced seat leaves at once though its client never answers the close, and reads no frame after', async (t) => {
  const { privateKey, publicKey } = await keys();
  const nowS = Math.floor(Date.now() / 1000);
  const events = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {}, onEvent: (ev) => events.push(ev) });
  t.after(() => gs.close());
  const mint = () => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', rc: 1, ci: 'r0123456789abcdef0001' }, privateKey, { subtle, nowS });
  const first = await hello(gs.port, { t: 'hello', tok: await mint(), room: DUNGEON }, { deaf: true });
  assert.equal(first.frame.t, 'welcome');
  t.after(() => first.ws.terminate());
  const older = gs.rooms.get(DUNGEON).players.get('acct-one');
  const second = await hello(gs.port, { t: 'hello', tok: await mint(), room: 'dungeon:m124' });
  assert.equal(second.frame.t, 'welcome');
  assert.equal(older.left, true, 'the older seat left with the hello that replaced it');
  assert.equal(gs.rooms.get(DUNGEON).players.has('acct-one'), false, 'and its room holds it no more');
  first.ws.send(JSON.stringify({ t: 'in', f: [], p: [5, 0, 7], anchor: true }));
  await new Promise((resolve) => setTimeout(resolve, 200));
  assert.equal(older.shadow?.anchored ?? false, false, 'a frame its socket sends after the close reaches no seat');
  assert.equal(gs.rooms.get('dungeon:m124').players.size, 1);
  second.ws.close();
});

test('game server: a socket the server closed reads no more frames, though its client never answers the close', async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => gs.close());
  const deaf = await hello(gs.port, { t: 'hello', tok: await tokenFor(privateKey, 'acct-one'), room: DUNGEON }, { deaf: true });
  assert.equal(deaf.frame.t, 'welcome');
  t.after(() => deaf.ws.terminate());
  const seat = gs.rooms.get(DUNGEON).players.get('acct-one');
  deaf.ws.send(JSON.stringify({ t: 'hit' }));
  await new Promise((resolve) => setTimeout(resolve, 100));
  deaf.ws.send(JSON.stringify({ t: 'in', f: [], p: [5, 0, 7], anchor: true }));
  await new Promise((resolve) => setTimeout(resolve, 200));
  assert.equal(seat.left, false, 'the seat stands until its socket is gone');
  assert.equal(seat.shadow?.anchored ?? false, false, 'but a frame after its close is never read');
});

test('rooms: a room steps while held and is dropped once empty past EMPTY_KEEP_MS', () => {
  const rooms = new RoomTable();
  const player = { account: 'acct-one', name: 'Tester', send() {}, close() {} };
  const room = rooms.join(DUNGEON, player);
  rooms.step(0);
  rooms.step(50);
  assert.equal(room.tick, 2);
  rooms.leave(DUNGEON, player, 100);
  rooms.step(100 + EMPTY_KEEP_MS - 1);
  assert.equal(rooms.size, 1, 'kept for a quick rejoin');
  rooms.step(100 + EMPTY_KEEP_MS);
  assert.equal(rooms.size, 0);
});

test('tick: percentile reads the sorted samples', () => {
  assert.equal(percentile([], 0.5), 0);
  assert.equal(percentile([5, 1, 3, 2, 4], 0.5), 3);
  assert.equal(percentile([5, 1, 3, 2, 4], 0.99), 5);
});
