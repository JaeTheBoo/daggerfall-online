// The seat's relay id: the hello names it, and an `id` frame on the same socket renews it when the player's relay id
// changes, so the server's foes go on naming the id this client answers to. With the relay's key (GS_PASS_KEY) an id
// stands only on the relay's pass for it, and a token opens one seat.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { encodeFrame, placeFileName, GS_FOES_MS } from '../../src/net/gsWire.js';
import { importGsPassKey, sealGsPass, GS_PASS_FIELD, GS_PASS_ASK_MS, GS_PASS_RENEW_S, GS_PASS_TTL_S } from '../../src/net/gsPass.js';
import { gsPassAgain } from '../../server/src/gsDungeons.js';
import { BETA_GS } from '../../infra/realm/realmConfigs.mjs';
import { createGsPassAsk, PASS_ASK_MAX_MS, PASS_ASK_SLACK_MS } from '../../src/scenes/gsPassAsk.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { Collider } from '../../src/player/collider.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, KILLED_BY_MS } from '../../game-server/src/foes.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatFrame, renewRid } from '../../game-server/src/seats.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { landBlow } from './landBlow.mjs';
import { createGameServer, CLOSE_BAD_HELLO, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import { createGsShadowHost, GS_TOKEN_ROOM, RETRY_MS } from '../../src/scenes/gsShadowHost.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
/** A dungeon room with walls of no game file: a floor that never ends. */
const DUNGEON = 'dungeon:m123';
const walled = () => ({ collider: new Collider(() => -Infinity) });
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const PASS_KEY = 'c3'.repeat(32);

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const tokenFor = (privateKey, s) => mintToken({ s, n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });

/** A token minted a second further back than the last: a token is its claims' bytes, so two minted alike in one second
 *  are one token, which a server holding the relay's key opens one seat with. */
let minted = 0;
const freshToken = (privateKey, s, more = {}) => mintToken({ s, n: s, k: 'linked', ad: 'gs', ...more }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) - (minted++ % 200) });

/** The relay's pass for account `s` as relay id `id` in `room`, as the relay seals it (server/src/gsDungeons.js). */
const passFor = async (s, id, room = DUNGEON, ci = null, secret = PASS_KEY) => sealGsPass(await importGsPassKey(secret), { s, ci, room, id, e: Math.floor(Date.now() / 1000) + 600 });

/** A socket that says `first` (a hello, or anything else), then each of `then`: its frames, its welcome and its close. */
function opened(port, first, then = []) {
  const ws = new WebSocket(`ws://localhost:${port}/play`);
  const frames = [];
  const said = { why: null };
  const closed = new Promise((resolve) =>
    ws.on('close', (code, why) => {
      said.why = String(why);
      resolve(code);
    }),
  );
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
  return { ws, frames, closed, welcome, said };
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
  const seatOf = (account, rid) => {
    const seat = { account, rid, roomKey: CEMETERY, left: false, close: (code, why) => closes.push([code, why]), sent: [] };
    seat.send = (f) => seat.sent.push(f);
    return seat;
  };
  const mine = seatOf('acct-one', 'relay0001');
  const theirs = seatOf('acct-two', 'relay0009');
  rooms.join(CEMETERY, mine);
  rooms.join(CEMETERY, theirs);
  seatFrame(rooms, mine, JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.equal(mine.rid, 'relay0002');
  seatFrame(rooms, theirs, JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.deepEqual([theirs.rid, mine.rid], ['relay0009', 'relay0002'], 'no seat takes the id another answers to');
  assert.deepEqual([mine.sent, theirs.sent], [[{ t: 'id', id: 'relay0002', ok: 1 }], [{ t: 'id', id: 'relay0009', ok: 0 }]], 'each is answered with the id it answers to now');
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

/** A game server on floors that never end, holding the relay's key, with every line it logs. */
async function keyed(t, opts = {}) {
  const { privateKey, publicKey } = await keys();
  const logs = [];
  const gs = await createGameServer({ port: 0, publicKey, placeOf: walled, log: (l) => logs.push(l), passKey: PASS_KEY, ...opts });
  t.after(() => gs.close());
  return { gs, logs, privateKey, publicKey };
}

/** A hello from `account` naming `id`, with `pass` when there is one; settled once welcomed or closed. */
async function hailed(port, privateKey, account, id, pass = null, more = {}) {
  const s = opened(port, { t: 'hello', tok: await freshToken(privateKey, account, more), room: DUNGEON, id, ...(pass ? { pass } : {}) });
  await s.welcome;
  return s;
}

const answers = (s) => s.frames.filter((f) => f.t === 'id');

test('game server with the relay\'s key: a hello\'s id stands only on the relay\'s pass for that account, character, room and id', async (t) => {
  const { gs, logs, privateKey } = await keyed(t);
  const players = () => gs.rooms.get(DUNGEON).players;
  const one = await hailed(gs.port, privateKey, 'acct-one', 'relay0001', await passFor('acct-one', 'relay0001'));
  assert.equal((await one.welcome).id, 'relay0001', 'the welcome names the id the pass vouches for');
  assert.equal(players().get('acct-one').rid, 'relay0001');
  const bare = await hailed(gs.port, privateKey, 'acct-two', 'relay0002');
  assert.equal((await bare.welcome).id, null, 'no pass: the seat is welcomed, named nobody');
  assert.equal(players().get('acct-two').rid, null);
  assert.equal(players().get('acct-two').unserved, true, 'and stands out of the fight and its loot until a pass opens');
  assert.equal(players().get('acct-one').unserved, undefined, 'a seat whose hello showed its pass is in the fight');
  assert.ok(logs.some((l) => l.startsWith('pass: acct-two in ') && l.includes('out of the fight')), 'the seat held out is logged');
  const refused = [
    await hailed(gs.port, privateKey, 'acct-three', 'relay0001', await passFor('acct-one', 'relay0001')),
    await hailed(gs.port, privateKey, 'acct-four', 'relay0004', await passFor('acct-four', 'relay0004', 'dungeon:m124')),
    await hailed(gs.port, privateKey, 'acct-five', 'relay0005', await passFor('acct-five', 'relay0005', DUNGEON, null, 'd4'.repeat(32))),
    await hailed(gs.port, privateKey, 'acct-six', 'relay0006', await passFor('acct-six', 'relay0006', DUNGEON, 'r0123456789abcdef0008'), { rc: 1, ci: 'r0123456789abcdef0007' }),
  ];
  // another account's pass, another room's, another key's, another character's
  assert.deepEqual(await Promise.all(refused.map(async (s) => (await s.welcome).id)), [null, null, null, null]);
  assert.equal(logs.filter((l) => l.startsWith('pass: ') && l.includes('the relay did not seal for it')).length, 4, 'each pass refused is logged');
  assert.deepEqual(['acct-three', 'acct-four', 'acct-five', 'acct-six'].map((s) => players().get(s).unserved), [true, true, true, true], 'and none of those seats is in the fight');
  const realm = await hailed(gs.port, privateKey, 'acct-seven', 'relay0007', await passFor('acct-seven', 'relay0007', DUNGEON, 'r0123456789abcdef0007'), { rc: 1, ci: 'r0123456789abcdef0007' });
  assert.equal((await realm.welcome).id, 'relay0007', 'a realm character\'s own pass');
  // Not even a pass the relay sealed names a seat by an id another seat answers to.
  const twice = await hailed(gs.port, privateKey, 'acct-eight', 'relay0001', await passFor('acct-eight', 'relay0001'));
  assert.equal((await twice.welcome).id, null);
  assert.equal(players().get('acct-one').rid, 'relay0001', 'the first keeps it');
  assert.ok(logs.some((l) => l.includes('which another seat answers to')));
  assert.equal(players().get('acct-eight').unserved, undefined, 'a pass that opened lets its seat into the fight, named or not');
  for (const s of [one, bare, ...refused, realm, twice]) s.ws.close();
});

test('game server with the relay\'s key: an id frame stands only on a pass for that id, and is answered', async (t) => {
  const { gs, privateKey } = await keyed(t);
  const one = await hailed(gs.port, privateKey, 'acct-one', 'relay0001', await passFor('acct-one', 'relay0001'));
  const seat = gs.rooms.get(DUNGEON).players.get('acct-one');
  const asked = async (s, frame, n) => {
    s.ws.send(JSON.stringify(frame));
    assert.ok(await until(() => answers(s).length === n), `answer ${n}`);
    return answers(s)[n - 1];
  };
  assert.deepEqual(await asked(one, { t: 'id', id: 'relay0009' }, 1), { t: 'id', id: 'relay0001', ok: 0 }, 'no pass: the seat keeps its id');
  assert.deepEqual(await asked(one, { t: 'id', id: 'relay0010', pass: await passFor('acct-one', 'relay0011') }, 2), { t: 'id', id: 'relay0001', ok: 0 }, 'a pass for another id');
  assert.deepEqual(await asked(one, { t: 'id', id: 'relay0009', pass: await passFor('acct-one', 'relay0009') }, 3), { t: 'id', id: 'relay0009', ok: 1 });
  assert.equal(seat.rid, 'relay0009');
  // A hello that beat the relay's welcome is named once the pass comes up after it.
  const early = await hailed(gs.port, privateKey, 'acct-two', 'relay0002');
  assert.equal((await early.welcome).id, null);
  const held = gs.rooms.get(DUNGEON).players.get('acct-two');
  assert.equal(held.unserved, true, 'out of the fight until its pass comes up');
  assert.deepEqual(await asked(early, { t: 'id', id: 'relay0002', pass: await passFor('acct-two', 'relay0002', 'dungeon:m124') }, 1), { t: 'id', id: null, ok: 0 }, 'another room\'s pass');
  assert.equal(held.unserved, true, 'lets it into no fight here');
  assert.deepEqual(await asked(early, { t: 'id', id: 'relay0002', pass: await passFor('acct-two', 'relay0002') }, 2), { t: 'id', id: 'relay0002', ok: 1 });
  assert.equal(held.unserved, false, 'its own room\'s pass lets it in');
  assert.deepEqual(await asked(early, { t: 'id', id: 'relay0009', pass: await passFor('acct-two', 'relay0009') }, 3), { t: 'id', id: 'relay0002', ok: 0 }, 'nor an id another seat answers to');
  one.ws.close();
  early.ws.close();
});

test('game server with the relay\'s key: a seat its run-out pass left unnamed is named by the pass the relay seals again, and a run-out or forged one is still refused', async (t) => {
  const { gs, privateKey } = await keyed(t);
  const nowS = Math.floor(Date.now() / 1000);
  const sealed = async (e, secret = PASS_KEY) => sealGsPass(await importGsPassKey(secret), { s: 'acct-one', ci: null, room: DUNGEON, id: 'relay0001', e });
  const ranOut = await sealed(nowS - 1);
  const one = await hailed(gs.port, privateKey, 'acct-one', 'relay0001', ranOut);
  assert.equal((await one.welcome).id, null, 'a pass run out names nobody');
  const seat = gs.rooms.get(DUNGEON).players.get('acct-one');
  const asked = async (frame, n) => {
    one.ws.send(JSON.stringify(frame));
    assert.ok(await until(() => answers(one).length === n), `answer ${n}`);
    return answers(one)[n - 1];
  };
  const refused = { t: 'id', id: null, ok: 0 };
  assert.deepEqual(await asked({ t: 'id', id: 'relay0001', pass: ranOut }, 1), refused, 'nor in an id frame');
  assert.deepEqual(await asked({ t: 'id', id: 'relay0001', pass: await sealed(nowS + 600, 'd4'.repeat(32)) }, 2), refused, 'another key\'s');
  const [body, sig] = (await sealed(nowS + 600)).split('.');
  const stretched = `${Buffer.from(JSON.stringify(['acct-one', null, DUNGEON, 'relay0001', nowS + 86_400 * 30])).toString('base64url')}.${sig}`;
  assert.notEqual(stretched.split('.')[0], body);
  assert.deepEqual(await asked({ t: 'id', id: 'relay0001', pass: stretched }, 3), refused, 'a sealed pass given a later end');
  assert.equal(seat.unserved, true, 'none of those lets the seat into the fight');
  // The relay's answer to the page's ask, sealed from the socket's attachment as its welcome was.
  const env = { GAME_SERVER_FOES: BETA_GS, GS_PASS_KEY: PASS_KEY };
  const asks = new WeakMap();
  const socket = {};
  const reply = await gsPassAgain(env, { sub: 'acct-one', ci: null, key: DUNGEON, id: 'relay0001' }, asks, socket);
  const again = JSON.parse(/** @type {string} */ (reply.frame));
  assert.deepEqual([reply.early, again.t], [false, 'gp']);
  assert.deepEqual(await asked({ t: 'id', id: 'relay0001', pass: again[GS_PASS_FIELD] }, 4), { t: 'id', id: 'relay0001', ok: 1 });
  assert.equal(seat.rid, 'relay0001', 'the seat answers to its id, and its kills are its own');
  assert.equal(seat.unserved, false, 'and it is in the fight');
  assert.deepEqual(await gsPassAgain(env, { sub: 'acct-one', ci: null, key: DUNGEON, id: 'relay0001' }, asks, socket), { early: true, frame: null }, 'an ask inside the wait is early, and sealed nothing');
  // A realm character's seat: the pass is sealed for its character, as the welcome's was.
  const REALM = 'r0123456789abcdef0007';
  const two = await hailed(gs.port, privateKey, 'acct-two', 'relay0002', null, { rc: 1, ci: REALM });
  assert.equal((await two.welcome).id, null);
  const realm = JSON.parse(/** @type {string} */ ((await gsPassAgain(env, { sub: 'acct-two', ci: REALM, key: DUNGEON, id: 'relay0002' }, asks, two.ws)).frame));
  two.ws.send(JSON.stringify({ t: 'id', id: 'relay0002', pass: realm[GS_PASS_FIELD] }));
  assert.ok(await until(() => answers(two).length === 1));
  assert.deepEqual(answers(two)[0], { t: 'id', id: 'relay0002', ok: 1 }, 'its own character\'s pass names it');
  one.ws.close();
  two.ws.close();
});

test('game server: a token opens one seat with the relay\'s key, and any number without it', async (t) => {
  const { gs, privateKey, publicKey } = await keyed(t);
  const tok = await freshToken(privateKey, 'acct-one');
  const first = opened(gs.port, { t: 'hello', tok, room: DUNGEON });
  assert.equal((await first.welcome)?.t, 'welcome');
  const again = opened(gs.port, { t: 'hello', tok, room: 'dungeon:m124' });
  assert.deepEqual([await again.closed, again.said.why], [CLOSE_BAD_HELLO, 'token spent'], 'shown again, in any room');
  const fresh = opened(gs.port, { t: 'hello', tok: await freshToken(privateKey, 'acct-one'), room: 'dungeon:m124' });
  assert.equal((await fresh.welcome)?.t, 'welcome', 'a fresh token');
  const plain = await createGameServer({ port: 0, publicKey, placeOf: walled, log: () => {} });
  t.after(() => plain.close());
  const a = opened(plain.port, { t: 'hello', tok, room: DUNGEON });
  assert.equal((await a.welcome)?.t, 'welcome');
  const b = opened(plain.port, { t: 'hello', tok, room: 'dungeon:m124' });
  assert.equal((await b.welcome)?.t, 'welcome', 'no key: as before the pass');
  for (const s of [first, fresh, a, b]) s.ws.close();
});

test('game server with the relay\'s key: a room worker names a seat by its pass and reads a renewal\'s', async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'gs-pass-'));
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  writeFileSync(join(dir, placeFileName(DUNGEON)), JSON.stringify({ v: 1, room: DUNGEON, buckets: [{ key: 'floor', tris: floor }] }));
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, workers: 1, setup: { places: dir }, passKey: PASS_KEY });
  t.after(async () => {
    await gs.close();
    rmSync(dir, { recursive: true, force: true });
  });
  const one = await hailed(gs.port, privateKey, 'acct-one', 'relay0001', await passFor('acct-one', 'relay0001'));
  assert.equal((await one.welcome)?.id, 'relay0001');
  one.ws.send(JSON.stringify({ t: 'id', id: 'relay0002' }));
  assert.ok(await until(() => answers(one).length === 1, 5000));
  one.ws.send(JSON.stringify({ t: 'id', id: 'relay0003', pass: await passFor('acct-one', 'relay0003') }));
  assert.ok(await until(() => answers(one).length === 2, 5000));
  assert.deepEqual(answers(one), [{ t: 'id', id: 'relay0001', ok: 0 }, { t: 'id', id: 'relay0003', ok: 1 }]);
  const bare = await hailed(gs.port, privateKey, 'acct-two', 'relay0004');
  assert.equal((await bare.welcome)?.id, null, 'the main thread put no id on a hello with no pass');
  one.ws.close();
  bare.ws.close();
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

/**
 * A client host over `session` on a floor, its log lines in `logs`, `more` laid over its options; `step` moves its
 * clock and its motor, `step.wait(ms)` its clock alone, and `step.now()` reads it.
 */
function hosted(session, logs, more = {}) {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const motor = new PlayerMotor(colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }] }), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  let clock = 0;
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [] } } };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log: (l) => logs.push(l), ...more });
  const step = () => {
    clock += 100;
    motor.update(1 / 60, STILL, 0);
  };
  return Object.assign(step, { wait: (ms) => { clock += ms; }, now: () => clock });
}

test('pass asks: an unnamed seat asks at once, then past the relay\'s GS_PASS_ASK_MS, doubling to PASS_ASK_MAX_MS; a named one only as its pass nears its end', async () => {
  let t = 0;
  const nowS = 1_000_000;
  const asked = [];
  let goes = true;
  const asks = createGsPassAsk({ ask: () => goes && asked.push(t) > 0, now: () => t, nowS: () => nowS });
  const run = (ms, pass = 'no.pass') => {
    for (const end = t + ms; t < end; t += 1000) asks.pump(pass);
  };
  run(60_000);
  assert.deepEqual(asked, [], 'a seat the server has not said is unnamed, with a pass that names no end, asks nothing');
  asks.heard(false);
  goes = false;
  run(5000);
  assert.deepEqual(asked, [], 'an ask that could not go is no ask');
  goes = true;
  const from = t;
  run(30 * 60_000);
  const gaps = asked.map((at, i) => at - (i ? asked[i - 1] : from));
  const first = GS_PASS_ASK_MS + PASS_ASK_SLACK_MS;
  assert.deepEqual(gaps, [0, first, 2 * first, 4 * first, 8 * first, 16 * first, PASS_ASK_MAX_MS], 'asked at once, then waiting twice as long each time');
  assert.ok(gaps.slice(1).every((gap) => gap > GS_PASS_ASK_MS), 'never inside the relay\'s wait');
  asks.heard(true);
  asked.length = 0;
  run(60 * 60_000);
  assert.deepEqual(asked, [], 'a named seat asks no more');
  const key = await importGsPassKey(PASS_KEY);
  const ending = await sealGsPass(key, { s: 'acct-one', ci: null, room: DUNGEON, id: 'relay0001', e: nowS + GS_PASS_RENEW_S });
  const lasting = await sealGsPass(key, { s: 'acct-one', ci: null, room: DUNGEON, id: 'relay0001', e: nowS + GS_PASS_RENEW_S + 1 });
  run(5000, lasting);
  assert.deepEqual(asked, [], 'a pass with longer than GS_PASS_RENEW_S to run is not asked for again');
  run(GS_PASS_ASK_MS, ending);
  assert.equal(asked.length, 1, 'one ending within it is asked for, once in the wait, though the seat is named');
});

test('client host: a seat the server names nobody asks the relay for its pass again, sends the new one up as an id frame, and stops once named', async () => {
  let asks = 0;
  const session = { room: CEMETERY, id: 'relay0001', gsPass: { room: CEMETERY, pass: 'old.pass' }, mintToken: async () => 'tok', askGsPass: () => ++asks > 0 };
  const step = hosted(session, []);
  step();
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  step();
  assert.equal(asks, 0, 'nothing asked before the server says');
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', id: null }) });
  step();
  assert.equal(asks, 1, 'the welcome named nobody: asked at once');
  for (let i = 0; i < 20; i++) step();
  assert.equal(asks, 1, 'and not again within the wait');
  session.gsPass = { room: CEMETERY, pass: 'new.pass' };
  step();
  const ids = () => sock.sent.filter((f) => f.t === 'id');
  assert.deepEqual(ids(), [{ t: 'id', id: 'relay0001', pass: 'new.pass' }], 'the relay\'s answer goes up as an id frame');
  sock.onmessage({ data: JSON.stringify({ t: 'id', id: 'relay0001', ok: 1 }) });
  step.wait(10 * GS_PASS_ASK_MS);
  step();
  assert.equal(asks, 1, 'the seat is named: no more asks');
  sock.onmessage({ data: JSON.stringify({ t: 'id', id: null, ok: 0 }) });
  step();
  assert.equal(asks, 2, 'an id answer that names nobody asks again');
  // A pass near its end is asked for again while the seat is named.
  const nowS = Math.floor(Date.now() / 1000);
  const key = await importGsPassKey(PASS_KEY);
  const ending = await sealGsPass(key, { s: 'acct-one', ci: null, room: CEMETERY, id: 'relay0002', e: nowS + 600 });
  const near = { ...session, id: 'relay0002', gsPass: { room: CEMETERY, pass: ending } };
  let nearAsks = 0;
  near.askGsPass = () => ++nearAsks > 0;
  const nearStep = hosted(near, []);
  nearStep();
  await new Promise((r) => setImmediate(r));
  const nearSock = FakeSocket.last;
  nearSock.onopen();
  nearSock.onmessage({ data: JSON.stringify({ t: 'welcome', id: 'relay0002' }) });
  nearStep();
  assert.equal(nearAsks, 1, 'named, with ten minutes left on its pass: asked');
  near.gsPass = { room: CEMETERY, pass: await sealGsPass(key, { s: 'acct-one', ci: null, room: CEMETERY, id: 'relay0002', e: nowS + GS_PASS_TTL_S }) };
  nearStep();
  assert.equal(nearSock.sent.filter((f) => f.t === 'id').length, 1, 'the day\'s pass goes up');
  nearStep.wait(10 * GS_PASS_ASK_MS);
  nearStep();
  assert.equal(nearAsks, 1, 'and is not asked for again');
});

test('client host: a mint that gives no token is tried again after RETRY_MS or the minter\'s hold, the longer, and up to half again', async () => {
  const mints = [];
  let hold = 0;
  let answer = null;
  const mintToken = Object.assign(async () => answer, { coolMs: () => hold, lastWhy: 'server' });
  const logs = [];
  const step = hosted({ room: CEMETERY, id: 'relay0001', mintToken }, logs, { mint: (room) => (mints.push(step.now()), mintToken(room)), rand: () => 1 });
  const settle = () => new Promise((r) => setImmediate(r));
  /** The motor's next update with the host's clock at `ms`. */
  const at = async (ms) => {
    step.wait(ms - step.now() - 100);
    step();
    await settle();
  };
  await at(100);
  await at(100 + RETRY_MS * 1.5 - 100);
  assert.deepEqual(mints, [100], 'not again before RETRY_MS and half again');
  hold = 20_000;
  await at(100 + RETRY_MS * 1.5);
  assert.deepEqual(mints, [100, 4600], 'then again');
  await at(4600 + 30_000 - 100);
  assert.equal(mints.length, 2, 'a minter that holds its next mint off longer is waited out, and half again');
  answer = 'tok';
  const before = FakeSocket.last;
  await at(4600 + 30_000);
  assert.deepEqual(mints, [100, 4600, 34_600], 'then again');
  assert.notEqual(FakeSocket.last, before, 'and its token opens a socket');
  assert.equal(logs.filter((l) => l.includes('no identity token (server)')).length, 1, 'the failures are said once');
  let throws = 0;
  const thrown = [];
  const failing = hosted({ room: CEMETERY, id: 'relay0001' }, thrown, { mint: async () => { throws++; throw new Error('offline'); }, rand: () => 0 });
  failing();
  await settle();
  failing.wait(RETRY_MS - 200);
  failing();
  await settle();
  assert.equal(throws, 1, 'a mint that threw waits RETRY_MS');
  failing();
  await settle();
  assert.equal(throws, 2, 'and is tried again');
  assert.deepEqual(thrown.filter((l) => l.includes('mint failed')), ['[gs] the token mint failed: offline'], 'said once');
});

test('client host: the hello carries the relay\'s pass for its own room, and a pass that comes later goes up once with the id, with no ask beside it', async () => {
  const opens = [];
  const mintToken = Object.assign(async (room) => `tok-for-${room}`, { opened: (room, tok) => opens.push([room, tok]) });
  let asks = 0;
  const session = { room: CEMETERY, id: 'relay0001', gsPass: { room: 'dungeon:m999', pass: 'last.room' }, mintToken, askGsPass: () => ++asks > 0 };
  const logs = [];
  const step = hosted(session, logs);
  step();
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  const hello = sock.sent[0];
  assert.deepEqual([hello.t, hello.tok, hello.id, hello.pass], ['hello', `tok-for-${GS_TOKEN_ROOM}`, 'relay0001', undefined], 'the last room\'s pass is not this room\'s');
  assert.deepEqual(opens, [[GS_TOKEN_ROOM, hello.tok]], 'the minter hands the server this token no more');
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', id: null }) });
  step();
  const ids = () => sock.sent.filter((f) => f.t === 'id');
  assert.deepEqual(ids(), [], 'no pass yet: nothing to say');
  assert.equal(asks, 0, 'nor asked for: the server was given no pass to refuse');
  session.gsPass = { room: CEMETERY, pass: 'this.room' };
  step();
  assert.deepEqual(ids(), [{ t: 'id', id: 'relay0001', pass: 'this.room' }], 'the relay\'s welcome came, and its pass goes up');
  step();
  assert.equal(ids().length, 1, 'once');
  assert.equal(asks, 0, 'and no pass is asked for beside it');
  sock.onmessage({ data: JSON.stringify({ t: 'id', id: null, ok: 0 }) });
  assert.ok(logs.some((l) => l.includes('refused relay id relay0001')), 'a refusal is logged');
  assert.ok(!logs.some((l) => l.includes('did not take')), 'a hello with no pass expects no id');
  step();
  assert.equal(asks, 1, 'the server refused the pass it was given: a new one is asked for');
});

test('client host: a hello with its room\'s pass sends it once, and a welcome that names no id says so', async () => {
  const session = { room: CEMETERY, id: 'relay0001', gsPass: { room: CEMETERY, pass: 'this.room' }, mintToken: async () => 'tok' };
  const logs = [];
  const step = hosted(session, logs);
  step();
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  assert.equal(sock.sent[0].pass, 'this.room');
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', id: null }) });
  assert.ok(logs.some((l) => l.includes('did not take the relay\'s pass for relay0001')));
  step();
  assert.deepEqual(sock.sent.filter((f) => f.t === 'id'), [], 'the pass the hello carried is not sent again');
  // A server from before the pass names no id at all, and is not taken to refuse it.
  const quiet = [];
  const again = hosted({ ...session }, quiet);
  again();
  await new Promise((r) => setImmediate(r));
  FakeSocket.last.onopen();
  FakeSocket.last.onmessage({ data: JSON.stringify({ t: 'welcome' }) });
  assert.ok(!quiet.some((l) => l.includes('did not take')));
});
