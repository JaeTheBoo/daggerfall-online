// The relay's pass in a cell of the open world. The game server names a seat by the relay's pass alone, so a seat in a
// cell with no pass is named nobody: its foes name no owner and no killer, and no page binds a puppet of them. The
// relay seals a pass for a cell as for a dungeon, the page keeps each cell's pass with that cell's socket, and the
// game server names the seat. tools/mutants/raidfixes.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { importGsPassKey, openGsPass, gsPassExpiry, GS_PASS_TTL_S } from '../../src/net/gsPass.js';
import { gsPassFor, gsPassRoom } from '../../server/src/gsDungeons.js';
import { BETA_GS } from '../../infra/realm/realmConfigs.mjs';
import { PIXEL_UNITS, WORLD_CELL, worldRoom, RELAY_VERSION } from '../../src/net/wire.js';
import { Collider } from '../../src/player/collider.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { fakeRoom } from '../fakeRoom.mjs';
import { fakeSocketClass } from '../fakeSocket.mjs';
import { OnlineSession } from '../../src/net/online.js';

const { subtle } = globalThis.crypto;
const KEY = 'e5'.repeat(32);
const CELL = 'world:12,34', NEXT = 'world:13,34';
const DUNGEON = 'dungeon:m123', BUILDING = 'interior:m123.45';
const ENV = { GAME_SERVER_FOES: BETA_GS, GS_PASS_KEY: KEY };
/** A pose in the middle of cell (12, 34). */
const POSE = { x: (12 * WORLD_CELL + 8) * PIXEL_UNITS, y: 0, z: (499 - (34 * WORLD_CELL + 8)) * PIXEL_UNITS, yaw: 0, pitch: 0, mv: 0 };

test('the pass’s rooms: a dungeon, a building and a cell of the open world; no town, gate or channel', () => {
  for (const key of [DUNGEON, 'dungeon:m123.s', BUILDING, CELL, 'world:0,0', 'world:-1,7']) assert.equal(gsPassRoom(key), true, key);
  for (const key of ['town:m9', 'gate:200', 'chat:world', 'world:12', 'world:12,34#1', '', null, undefined]) assert.equal(gsPassRoom(key), false, String(key));
});

test('the relay seals a pass for a cell of the open world: its own account, cell and relay id, for a day, and for no other cell', async () => {
  const key = await importGsPassKey(KEY);
  const who = { subject: 'acct-one', ci: null }, nowS = Math.floor(Date.now() / 1000);
  const pass = await gsPassFor(ENV, who, CELL, 'relay0001', nowS);
  assert.equal(typeof pass, 'string', 'a cell is given a pass');
  assert.equal(await openGsPass(key, pass, { s: 'acct-one', room: CELL, nowS }), 'relay0001');
  assert.equal(await openGsPass(key, pass, { s: 'acct-one', room: NEXT, nowS }), null, 'not the next cell’s');
  assert.equal(await openGsPass(key, pass, { s: 'acct-two', room: CELL, nowS }), null, 'no other account’s');
  assert.ok(gsPassExpiry(pass) >= nowS + GS_PASS_TTL_S);
  assert.equal(await gsPassFor(ENV, who, 'town:m9', 'relay0001'), null, 'a room the game server does not take');
  assert.equal(await gsPassFor({ GS_PASS_KEY: KEY }, who, CELL, 'relay0001'), null, 'no game server, no pass');
});

test('a cell’s welcome carries the relay’s pass for the seat’s own id, and a pass asked again in a cell is sealed for that cell', async () => {
  const key = await importGsPassKey(KEY);
  const cell = worldRoom(12 * WORLD_CELL + 8, 34 * WORLD_CELL + 8);
  assert.equal(cell, CELL);
  const r = fakeRoom(CELL, { vars: ENV });
  const a = r.connect();
  await r.hello(a, 'aaaa-0001', POSE);
  const welcome = a.sent.find((m) => m.t === 'welcome');
  const nowS = Math.floor(Date.now() / 1000);
  assert.equal(welcome.gs, BETA_GS);
  assert.equal(await openGsPass(key, welcome.gp, { s: 'acct-aaaa-0001', room: CELL, nowS }), 'aaaa-0001', 'the welcome’s pass names this seat in its cell');
  await r.raw(a, '{"t":"gp"}');
  const again = a.sent.filter((m) => m.t === 'gp');
  assert.equal(again.length, 1, 'an ask in a cell is answered');
  assert.equal(await openGsPass(key, again[0].gp, { s: 'acct-aaaa-0001', room: CELL, nowS }), 'aaaa-0001');
});

const keys = async () => {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
};
let minted = 0;
const token = (privateKey, s) => mintToken({ s, n: s, k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) - (minted++ % 200) });
/** A hello into `room` from `account` naming `id`, with `pass` when there is one: its welcome, or null when closed. */
async function hailed(port, privateKey, account, id, room, pass = null) {
  // The token first: a socket that opened while the token was minted would miss its own `open`, send no hello, and be
  // closed at the server's hello deadline
  const tok = await token(privateKey, account);
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const welcome = new Promise((resolve) => {
    ws.on('message', (d) => { const m = JSON.parse(String(d)); if (m.t === 'welcome') resolve(m); });
    ws.on('close', () => resolve(null));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room, id, ...(pass ? { pass } : {}) })));
  return { ws, welcome: await welcome };
}

test('game server with the relay’s key: a seat in a cell is named by the relay id its cell’s pass vouches for; a seat that shows none is welcomed, named nobody and out of the fight; another cell’s pass names nobody', async (t) => {
  const { privateKey, publicKey } = await keys();
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => ({ collider: new Collider(() => -Infinity) }), log: (l) => logs.push(l), passKey: KEY, setup: { reach: 'all' } });
  t.after(() => gs.close());
  const sealed = (account, id, room) => gsPassFor(ENV, { subject: account, ci: null }, room, id);
  const one = await hailed(gs.port, privateKey, 'acct-one', 'relay0001', CELL, await sealed('acct-one', 'relay0001', CELL));
  assert.equal(one.welcome?.id, 'relay0001', 'the welcome names the id the cell’s pass vouches for');
  assert.equal(gs.rooms.get(CELL).players.get('acct-one').rid, 'relay0001', 'and the seat answers to it');
  const bare = await hailed(gs.port, privateKey, 'acct-two', 'relay0002', CELL);
  assert.equal(bare.welcome?.id, null, 'no pass: the seat is welcomed, named nobody');
  assert.equal(gs.rooms.get(CELL).players.get('acct-two').rid, null);
  assert.equal(gs.rooms.get(CELL).players.get('acct-two').unserved, true, 'and stands out of the cell’s fight until a pass opens');
  const other = await hailed(gs.port, privateKey, 'acct-three', 'relay0003', CELL, await sealed('acct-three', 'relay0003', NEXT));
  assert.equal(other.welcome?.id, null, 'the next cell’s pass is not this cell’s');
  assert.equal(gs.rooms.get(CELL).players.get('acct-three').unserved, true);
  assert.equal(logs.filter((l) => l.startsWith('pass: ') && l.includes('the relay did not seal for it')).length, 1, 'the pass refused is logged');
  for (const s of [one, bare, other]) s.ws.close();
});

test('the session: each cell’s pass is kept with that cell’s socket, so a crossing into a neighbour cell brings that cell’s pass and back brings the first; a pass may be asked again in a cell', () => {
  const { FakeWS, sockets } = fakeSocketClass();
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'secret-of-mac-0001', WebSocketImpl: FakeWS, now: () => 1000 });
  const welcome = (gp) => ({ t: 'welcome', id: 'mac-0001', peers: [], host: null, world: null, v: RELAY_VERSION, gs: BETA_GS, gp });
  s.join(CELL, POSE); sockets[0].open(); sockets[0].receive(welcome('pass.of-the-first'));
  assert.deepEqual(s.gsPass, { room: CELL, pass: 'pass.of-the-first' });
  s.setHalo([NEXT]); sockets[1].open(); sockets[1].receive(welcome('pass.of-the-next'));
  assert.deepEqual(s.gsPass, { room: CELL, pass: 'pass.of-the-first' }, 'a neighbour’s welcome leaves my own cell’s pass');
  s.join(NEXT, POSE);
  assert.equal(s._ws, sockets[1], 'the neighbour’s socket is mine now');
  assert.deepEqual(s.gsPass, { room: NEXT, pass: 'pass.of-the-next' }, 'and its pass with it');
  s.join(CELL, POSE);
  assert.equal(s._ws, sockets[0]);
  assert.deepEqual(s.gsPass, { room: CELL, pass: 'pass.of-the-first' }, 'back, the first cell’s pass again');
  assert.equal(s.askGsPass(), true, 'a pass may be asked again in a cell');
  assert.deepEqual(JSON.parse(sockets[0].sent.at(-1)), { t: 'gp' });
  sockets[0].receive({ t: 'gp', gp: 'pass.sealed-again' });
  assert.deepEqual(s.gsPass, { room: CELL, pass: 'pass.sealed-again' });
  // a neighbour whose welcome carried no pass brings none: the last cell's is never shown for it
  s.setHalo([NEXT, 'world:11,34']); sockets[2].open(); sockets[2].receive({ t: 'welcome', id: 'mac-0001', peers: [], host: null, world: null, v: RELAY_VERSION });
  s.join('world:11,34', POSE);
  assert.equal(s.gsPass, null);
});
