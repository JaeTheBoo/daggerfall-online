// The game server's read of a seat's record from the character's home (server/src/characterHome.js gsRecDoor): the
// player's token names the character, the home answers the save it holds by its revision, and the game server's seat
// source (game-server/src/character.js createSeatSource) reads it before the account service's. Over the real vault
// and account service, with the homes' object state and sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { _resetGsSeatKey } from '../../server-account/src/gsSeat.js';
import { Character, gsRecDoor, _resetHomeKey } from '../../server/src/characterHome.js';
import { framesOf, GS_REC_PATH, GS_REC_MAX_BYTES, GS_REC_REV_RE, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { createSeatSource } from '../../game-server/src/character.js';
import { sealGsRec, GS_REC_SIG_HEADER, GS_REC_STALE_MS } from '../../src/net/gsRecLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS } from '../../src/systems/skills.js';
import { standService } from '../accountDb.mjs';
import { layRecord } from '../realmSeat.mjs';
import { skyWith } from '../../tools/lib/playSky.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-record-pins';
const RELAY = 'https://relay.invalid';
const ACCOUNTS = 'https://accounts.invalid';
const HOUSE = { mapId: 7, buildingKey: 300 };
/** GS_PASS_KEY, which only the relay and the game server hold. */
const PASS_KEY = 'ab'.repeat(32);
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

/** A save the client writes, of a character whose Speed and Running are its own. */
function realSave({ speed = 62, running = 41 } = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.stats.speed = speed;
  entity.skills = new Array(Math.max(...Object.values(SKILLS)) + 1).fill(30);
  entity.skills[SKILLS.Running] = running;
  return snapshotPlayer(entity);
}

/** The home's save with Running raised as the server raises it, by an act or a fold, not yet committed. */
function raiseHeld(home, running) {
  const save = JSON.parse(home.held.save);
  save.skills[SKILLS.Running] = running;
  home.held.save = JSON.stringify(save);
  home.held.dirty = true;
}

function fakeState() {
  const store = new Map();
  const sockets = [];
  return {
    store,
    sockets,
    storage: {
      get: async (k) =>
        Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k)),
      put: async (k, v) => {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (k) => {
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
}
function fakeSocket(state, id) {
  let att = { id, hello: false };
  const ws = {
    frames: [],
    closed: null,
    send: (s) => ws.frames.push(JSON.parse(s)),
    close: (code, why) => {
      ws.closed = { code, why };
    },
    serializeAttachment: (a) => {
      att = structuredClone(a);
    },
    deserializeAttachment: () => att,
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault and account service, and the relay's env with its homes by realm id. */
async function stood() {
  _resetVaultKey();
  _resetHomeKey();
  _resetGsSeatKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const homes = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_PASS_KEY: PASS_KEY,
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, new Character(fakeState(), env));
        const home = homes.get(n);
        return { fetch: (req, init) => home.fetch(new Request(req, init)) };
      },
    },
  };
  /** A realm character whose record is `save`, and a fresh token of its player's each call. */
  const player = async (handle, save) => {
    const who = await S.seated(handle);
    layRecord(S.env, who.character, save);
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  /** The player's page says hello to the character's home, which checks the record out. */
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    homes.set(p.character, home);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await p.tok() }));
    assert.ok(home.held, 'the home holds the character');
    return { home, ws, state };
  };
  const ck = (home, ws, n, save) =>
    Promise.all(framesOf({ t: 'ck', n, summary: null }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  /** A post to the relay's door, and what it answered. */
  const read = async (body, { env_ = env, method = 'POST', headers = {} } = {}) => {
    const init = method === 'POST' ? { method, headers, body: typeof body === 'string' ? body : JSON.stringify(body) } : { method };
    const res = await gsRecDoor(new Request(`${RELAY}${GS_REC_PATH}`, init), env_);
    return { status: res.status, body: await res.json() };
  };
  /** The game server's seat source over this relay and service, and what it asked of each. */
  const source = ({ relayDown = false, env_ = env, passKey = PASS_KEY } = {}) => {
    const asked = { home: 0, saves: 0, service: 0 };
    const logs = [];
    const fetch = async (url, init) => {
      if (String(url).startsWith(RELAY)) {
        asked.home++;
        if (relayDown) throw new Error('connection refused');
        const res = await gsRecDoor(new Request(url, init), env_);
        if ((await res.clone().json()).save) asked.saves++;
        return res;
      }
      asked.service++;
      return worker.fetch(new Request(url, init), S.env);
    };
    return { seatOf: createSeatSource({ url: ACCOUNTS, homeUrl: RELAY, fetch, log: (l) => logs.push(l), passKey }), asked, logs };
  };
  /** The player's house, with a piece taken out of it. */
  const house = (p) => {
    S.env.DB._raw
      .prepare(
        "INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at) VALUES (?, ?, ?, ?, 'Aldric', 17, 'private', 40000, 1)",
      )
      .run(HOUSE.mapId, HOUSE.buildingKey, p.id, p.character);
    S.env.DB._raw.prepare('INSERT INTO home_hidden (map_id, building_key, keys) VALUES (?, ?, ?)').run(HOUSE.mapId, HOUSE.buildingKey, JSON.stringify(['m0:41000']));
  };
  return { S, env, player, seat, ck, read, source, house };
}

test('home record: the door answers the save a home holds for the token, by its revision, and spends no token', async () => {
  const { player, seat, ck, read } = await stood();
  const a = await player('Aldric', realSave({ running: 41 }));
  const { home, ws, state } = await seat(a);
  const tok = await a.tok();
  const first = await read({ tok });
  assert.equal(first.status, 200);
  assert.equal(first.body.held, true);
  assert.match(first.body.rev, GS_REC_REV_RE);
  assert.equal(first.body.seq, home.held.seq);
  assert.equal(first.body.save, home.held.save, 'the save checked out, as the home holds it');
  const same = await read({ tok, rev: first.body.rev });
  assert.deepEqual(same.body, { held: true, seq: first.body.seq, rev: first.body.rev }, 'a revision the game server holds is not sent again');
  await ck(home, ws, 1, realSave({ running: 45 }));
  const after = await read({ tok, rev: first.body.rev });
  assert.notEqual(after.body.rev, first.body.rev, 'a checkpoint is a new revision');
  assert.equal(after.body.save, home.held.save);
  assert.equal(JSON.parse(after.body.save).skills[SKILLS.Running], 41, "Running is the server's: the page's word does not raise it");
  raiseHeld(home, 45);
  assert.equal(JSON.parse((await read({ tok, rev: after.body.rev })).body.save).skills[SKILLS.Running], 45);
  const next = fakeSocket(state, a.character);
  await home.webSocketMessage(next, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.equal(next.closed, null, 'the reads spent no token: a hello still takes it');
});

test('home record: the door refuses what is no read, and answers none for a character its home does not hold', async () => {
  const { player, seat, read, env } = await stood();
  const a = await player('Aldric', realSave());
  const b = await player('Brenna', realSave());
  const { home } = await seat(a);
  assert.deepEqual(await read({ tok: 'not a token' }), { status: 401, body: { error: 'token' } });
  assert.deepEqual(await read('{'), { status: 400, body: { error: 'body' } });
  assert.deepEqual(await read({ tok: 'x'.repeat(GS_REC_MAX_BYTES) }), { status: 413, body: { error: 'body' } });
  assert.equal((await read(null, { method: 'GET' })).status, 405);
  assert.deepEqual(await read({ tok: await b.tok() }), { status: 200, body: { held: false } }, 'a character no home holds');
  const tok = await a.tok();
  assert.equal((await read({ tok }, { env_: { ...env, CHAR_HOME: 'off' } })).status, 404, 'no homes, no door');
  home.held.lent = { until: Date.now() + 60_000 };
  assert.deepEqual((await read({ tok })).body, { held: false }, "an act lent: the vault's record is the newer");
  home.held.lent = null;
  home.held.going = true;
  assert.deepEqual((await read({ tok })).body, { held: false }, 'a character that goes');
  home.held.going = false;
  assert.deepEqual(await home._record('another player', null), { held: false }, "another player's read");
  assert.equal((await read({ tok })).body.held, true);
});

test("seat record: the game server reads the home's newer save first, and the account service's when no home holds it", async () => {
  const { player, seat, ck, source, house } = await stood();
  const a = await player('Aldric', realSave({ speed: 62, running: 41 }));
  const b = await player('Brenna', realSave({ speed: 55, running: 30 }));
  house(a);
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, realSave({ speed: 62, running: 45 }));
  raiseHeld(home, 45);
  const { seatOf, asked, logs } = source();
  const tok = await a.tok();
  const first = await seatOf(tok, a.character, null);
  assert.deepEqual([first.record.speed, first.record.running, first.hidden], [62, 45, null], "the home's save, newer than the vault's");
  assert.deepEqual(asked, { home: 1, saves: 1, service: 0 });
  const again = await seatOf(tok, a.character, null);
  assert.equal(again.record, first.record, 'the same revision: restored once');
  assert.deepEqual(asked, { home: 2, saves: 1, service: 0 }, 'and not sent again');
  const inHouse = await seatOf(tok, a.character, HOUSE);
  assert.deepEqual([inHouse.record.running, inHouse.hidden], [45, ['m0:41000']], 'in its house: the record from its home, the pieces from the service');
  assert.equal(asked.service, 1);
  const other = await seatOf(await b.tok(), b.character, null);
  assert.deepEqual([other.record.speed, other.record.running], [55, 30], "no home holds it: the vault's");
  assert.equal(asked.service, 2);
  assert.deepEqual(logs, []);
});

test("seat record: a relay down or without homes reads the vault's, and the vault's answer at the same number keeps the home's newer save", async () => {
  const { player, seat, ck, source, env } = await stood();
  const a = await player('Aldric', realSave({ running: 41 }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, realSave({ running: 45 }));
  raiseHeld(home, 45);
  const tok = await a.tok();
  const down = source({ relayDown: true });
  assert.equal((await down.seatOf(tok, a.character, null)).record.running, 41, "the relay down: the vault's");
  assert.ok(down.logs.some((l) => l.startsWith('seat: the home is not reached')), down.logs.join('\n'));
  const off = source({ env_: { ...env, CHAR_HOME: 'off' } });
  assert.equal((await off.seatOf(tok, a.character, null)).record.running, 41, "a relay without homes: the vault's");
  assert.deepEqual(off.logs, [], 'a relay without homes is no fault');
  const { seatOf, asked } = source();
  assert.equal((await seatOf(tok, a.character, null)).record.running, 45);
  home.held.lent = { until: Date.now() + 60_000 };
  const lent = await seatOf(tok, a.character, null);
  assert.equal(asked.service, 1, 'an act lent: the service is asked');
  assert.equal(lent.record.running, 45, "its record stands at the number the home's save stands on, so the home's newer save stays");
});

test("seat record: the seat's sealed read names it, and the home keeps that seat as the one whose uses fold", async () => {
  const { player, seat, source } = await stood();
  const a = await player('Aldric', realSave());
  const { home } = await seat(a);
  const { seatOf } = source();
  const account = home.held.player;
  const before = Date.now();
  await seatOf(await a.tok(), a.character, null, '0123456789abcdef', account);
  const o = home.held.owned;
  assert.equal(o.seat.n, '0123456789abcdef');
  assert.ok(o.seat.at >= before && o.seat.at <= Date.now(), "stamped with the game server's wall clock");
  await seatOf(await a.tok(), a.character, null);
  assert.equal(o.seat.n, '0123456789abcdef', 'a read with no seat names none');
  await source({ passKey: null }).seatOf(await a.tok(), a.character, null, 'fedcba9876543210', account);
  assert.equal(o.seat.n, '0123456789abcdef', 'nor does a read the game server could not seal');
});

test("seat record: a page that knows a seat's nonce cannot name it; a sealed read needs no token, and its time is the relay's", async () => {
  const { player, seat, read } = await stood();
  const a = await player('Aldric', realSave());
  const { home } = await seat(a);
  const o = home.held.owned;
  const account = home.held.player;
  const tok = await a.tok();
  const forged = await read({ tok, ci: a.character, s: account, seat: '0123456789abcdef', at: Number.MAX_SAFE_INTEGER });
  assert.deepEqual([forged.status, forged.body.held, forged.body.seat], [200, true, undefined], 'the token reads its record and names no seat');
  assert.equal(o.seat?.n, undefined);
  const key = await importGsPassKey(PASS_KEY);
  const other = await importGsPassKey('cd'.repeat(32));
  const fields = (at = Date.now(), n = '0123456789abcdef') => ({ ci: a.character, s: account, seat: n, at });
  const sealed = async (f, k = key) => ({ [GS_REC_SIG_HEADER]: await sealGsRec(k, f) });
  const f1 = fields();
  const stranger = await read({ tok, ...f1 }, { headers: await sealed(f1, other) });
  assert.deepEqual([stranger.body.held, stranger.body.seat], [true, undefined], 'a seal under another key is no seal');
  const f2 = fields();
  const moved = await read({ tok, ...f2, seat: 'fedcba9876543210' }, { headers: await sealed(f2) });
  assert.equal(moved.body.seat, undefined, 'nor is a seal over other fields');
  const f3 = fields(Date.now() - GS_REC_STALE_MS - 1000);
  assert.equal((await read({ ...f3 }, { headers: await sealed(f3) })).status, 401, 'a stale sealed read stands on no token');
  assert.equal(o.seat?.n, undefined, 'none of these named a seat');
  const ahead = Date.now() + GS_REC_STALE_MS / 2;
  const f4 = fields(ahead);
  const named = await read({ ...f4 }, { headers: await sealed(f4) });
  assert.deepEqual([named.status, named.body.held, named.body.seat], [200, true, '0123456789abcdef'], 'a sealed read needs no token');
  assert.ok(o.seat.at < ahead && o.seat.at <= Date.now(), "a time ahead of the relay's is held to it");
});

test("seat record: a seat its home asks to read again reads with no token; the same save keeps its record, and a moved skill gives a new one and is read", async () => {
  const { player, seat, ck, source } = await stood();
  const save = realSave({ running: 41 });
  const a = await player('Aldric', save);
  const { home, ws } = await seat(a);
  const { seatOf, asked } = source();
  const account = home.held.player;
  const N = '0123456789abcdef';
  const first = await seatOf(await a.tok(), a.character, null, N, account);
  const saves = asked.saves;
  assert.equal(await seatOf.reread(a.character, N, account), first.record, 'the same save: the record kept, and no save sent');
  assert.equal(asked.saves, saves);
  // Running is a server slot: only an act or a fold raises it (charhome_changes.test.js)
  raiseHeld(home, 42);
  await home._events('0011223344556677', []);
  assert.equal(home.held.owned.read.rr, true, 'the raise moved Running, and a read is asked');
  const again = await seatOf.reread(a.character, N, account);
  assert.notEqual(again, first.record);
  assert.equal(again.sheet.skills[SKILLS.Running], 42, "the record the home holds now, with the server's raise");
  assert.equal(home.held.owned.read.rr, false, 'the seat read it: none is asked');
  assert.equal(home.held.owned.read.ch[SKILLS.Running].was[0], 41);
  assert.equal(await source({ passKey: null }).seatOf.reread(a.character, N, account), null, 'with no pass key a seat cannot read again');
});

test("seat record: the character's sky reaches the seat's record from its home and from the account service", async () => {
  const { S, player, seat, source } = await stood();
  S.env.FIRMAMENT_OPEN = 'on';
  const firm = skyWith([['speed', 1], ['speed', 1]]);
  const a = await player('Aldric', realSave({ speed: 50, running: 41 }));
  const b = await player('Brenna', realSave({ speed: 50, running: 30 }));
  for (const p of [a, b]) S.env.DB._raw.prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)').run(p.id, p.character, firm);
  const { home } = await seat(a);
  assert.equal(home.held.firm, firm, 'the vault handed the home the sky with the checkout');
  const { seatOf, asked } = source();
  const fromHome = await seatOf(await a.tok(), a.character, null);
  assert.deepEqual([fromHome.record.sheet.skyFirm, asked.service], [firm, 0], "the home's sky, with its save");
  const fromService = await seatOf(await b.tok(), b.character, null);
  assert.deepEqual([fromService.record.sheet.skyFirm, asked.service], [firm, 1], "no home holds it: the service's sky");
});
