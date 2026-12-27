// The game server's read of a seat's record from the character's home (server/src/characterHome.js gsRecDoor): the
// game server's seal names the character, the home answers the save it holds by its revision, and the game server's seat
// source (game-server/src/character.js createSeatSource) reads it before the account service's. Over the real vault
// and account service, with the homes' object state and sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { _resetGsSeatKey } from '../../server-account/src/gsSeat.js';
import { Character, gsRecDoor, _resetHomeKey } from '../../server/src/characterHome.js';
import { framesOf, GS_REC_PATH, GS_REC_MAX_BYTES, GS_REC_REV_RE, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH } from '../../src/net/realm/vaultWire.js';
import { GS_SEAT_PATH } from '../../server-account/src/gsSeat.js';
import { createSeatSource } from '../../game-server/src/character.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { rereadSeat } from '../../game-server/src/seatReread.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { standSheet } from '../../game-server/src/sheet.js';
import { FIRM_RESPEC_GOLD } from '../../src/net/firmament/firmamentLaw.js';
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
/** A seat's nonce, as the game server mints one for each seat (game-server/src/seats.js). */
const SEAT = '0123456789abcdef';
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
  /** A realm character whose record is `save`, and a fresh token of its player's each call. `earned` as S.seated takes it. */
  const player = async (handle, save, earned = {}) => {
    const who = await S.seated(handle, earned);
    layRecord(S.env, who.character, save);
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    };
    const gsTok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character }, who.secret)).body.gsToken;
    };
    return { ...who, tok, gsTok };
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
  /** The game server's read of `p`'s record, sealed as it seals one (game-server/src/character.js), and its answer. */
  const sealedRead = async (p, extra = {}, { at = Date.now(), seat = SEAT, key = PASS_KEY, env_ = env } = {}) => {
    const fields = { ci: p.character, s: p.id, seat, at };
    const sig = await sealGsRec(await importGsPassKey(key), fields);
    return read({ ...extra, ...fields }, { env_, headers: { [GS_REC_SIG_HEADER]: sig } });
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
  return { S, env, player, seat, ck, read, sealedRead, source, house };
}

test("home record: the door answers the save a home holds for the game server's sealed read, by its revision", async () => {
  const { player, seat, ck, sealedRead } = await stood();
  const a = await player('Aldric', realSave({ running: 41 }));
  const { home, ws } = await seat(a);
  const first = await sealedRead(a);
  assert.equal(first.status, 200);
  assert.equal(first.body.held, true);
  assert.match(first.body.rev, GS_REC_REV_RE);
  assert.equal(first.body.seq, home.held.seq);
  assert.equal(first.body.save, home.held.save, 'the save checked out, as the home holds it');
  const same = await sealedRead(a, { rev: first.body.rev });
  assert.deepEqual(same.body, { held: true, seq: first.body.seq, rev: first.body.rev, seat: SEAT }, 'a revision the game server holds is not sent again');
  await ck(home, ws, 1, realSave({ running: 45 }));
  const after = await sealedRead(a, { rev: first.body.rev });
  assert.notEqual(after.body.rev, first.body.rev, 'a checkpoint is a new revision');
  assert.equal(after.body.save, home.held.save);
  assert.equal(JSON.parse(after.body.save).skills[SKILLS.Running], 41, "Running is the server's: the page's word does not raise it");
  raiseHeld(home, 45);
  assert.equal(JSON.parse((await sealedRead(a, { rev: after.body.rev })).body.save).skills[SKILLS.Running], 45);
});

test("home record: the door refuses what is no sealed read - the player's own token among them - and answers none for a character its home does not hold", async () => {
  const { player, seat, read, sealedRead, env } = await stood();
  const a = await player('Aldric', realSave());
  const b = await player('Brenna', realSave());
  const { home } = await seat(a);
  assert.deepEqual(await read({ tok: await a.tok() }), { status: 401, body: { error: 'seal' } }, "the player's token reads no save");
  assert.deepEqual(await read({ tok: 'not a token' }), { status: 401, body: { error: 'seal' } });
  assert.deepEqual(await read('{'), { status: 400, body: { error: 'body' } });
  assert.deepEqual(await read({ tok: 'x'.repeat(GS_REC_MAX_BYTES) }), { status: 413, body: { error: 'body' } });
  assert.equal((await read(null, { method: 'GET' })).status, 405);
  assert.deepEqual(await sealedRead(b), { status: 200, body: { held: false } }, 'a character no home holds');
  assert.equal((await sealedRead(a, {}, { env_: { ...env, CHAR_HOME: 'off' } })).status, 404, 'no homes, no door');
  assert.equal((await sealedRead(a, {}, { env_: { ...env, GS_PASS_KEY: undefined } })).status, 404, 'no key to open a seal, no door');
  home.held.lent = { until: Date.now() + 60_000 };
  assert.deepEqual((await sealedRead(a)).body, { held: false }, "an act lent: the vault's record is the newer");
  home.held.lent = null;
  home.held.going = true;
  assert.deepEqual((await sealedRead(a)).body, { held: false }, 'a character that goes');
  home.held.going = false;
  assert.deepEqual(await home._record('another player', null), { held: false }, "another player's read");
  assert.deepEqual((await sealedRead({ ...a, id: b.id })).body, { held: false }, "a seal naming another account reads none");
  assert.equal((await sealedRead(a)).body.held, true);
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
  const tok = await a.gsTok();
  const first = await seatOf(tok, a.character, null, SEAT, a.id);
  assert.deepEqual([first.record.speed, first.record.running, first.hidden], [62, 45, null], "the home's save, newer than the vault's");
  assert.deepEqual(asked, { home: 1, saves: 1, service: 0 });
  const again = await seatOf(tok, a.character, null, SEAT, a.id);
  assert.equal(again.record, first.record, 'the same revision: restored once');
  assert.deepEqual(asked, { home: 2, saves: 1, service: 0 }, 'and not sent again');
  const inHouse = await seatOf(tok, a.character, HOUSE, SEAT, a.id);
  assert.deepEqual([inHouse.record.running, inHouse.hidden], [45, ['m0:41000']], 'in its house: the record from its home, the pieces from the service');
  assert.equal(asked.service, 1);
  const other = await seatOf(await b.gsTok(), b.character, null, SEAT, b.id);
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
  const tok = await a.gsTok();
  const down = source({ relayDown: true });
  assert.equal((await down.seatOf(tok, a.character, null, SEAT, a.id)).record.running, 41, "the relay down: the vault's");
  assert.ok(down.logs.some((l) => l.startsWith('seat: the home is not reached')), down.logs.join('\n'));
  const off = source({ env_: { ...env, CHAR_HOME: 'off' } });
  assert.equal((await off.seatOf(tok, a.character, null, SEAT, a.id)).record.running, 41, "a relay without homes: the vault's");
  assert.deepEqual(off.logs, [], 'a relay without homes is no fault');
  const unsealed = source({ passKey: null });
  assert.equal((await unsealed.seatOf(tok, a.character, null, SEAT, a.id)).record.running, 41, "a game server that cannot seal: the vault's");
  assert.deepEqual([unsealed.asked.home, unsealed.logs], [0, []], 'and the home is not asked: it answers only a sealed read');
  const { seatOf, asked } = source();
  assert.equal((await seatOf(tok, a.character, null, SEAT, a.id)).record.running, 45);
  home.held.lent = { until: Date.now() + 60_000 };
  const lent = await seatOf(tok, a.character, null, SEAT, a.id);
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
  await seatOf(await a.gsTok(), a.character, null, '0123456789abcdef', account);
  const o = home.held.owned;
  assert.equal(o.seat.n, '0123456789abcdef');
  assert.ok(o.seat.at >= before && o.seat.at <= Date.now(), "stamped with the game server's wall clock");
  await seatOf(await a.gsTok(), a.character, null);
  assert.equal(o.seat.n, '0123456789abcdef', 'a read with no seat names none');
  await source({ passKey: null }).seatOf(await a.gsTok(), a.character, null, 'fedcba9876543210', account);
  assert.equal(o.seat.n, '0123456789abcdef', 'nor does a read the game server could not seal');
});

test("home record: only the home's own token opens a home or checks it out at the vault, and only the game server's reads a seat at the service", async () => {
  const { S, env, player } = await stood();
  const a = await player('Aldric', realSave());
  const mint = async (body) => {
    skew += 1000;
    const r = await S.call('/v1/auth/token', { character: a.character, ...body }, a.secret);
    assert.equal(r.status, 200, JSON.stringify(r.body));
    return r.body;
  };
  const vaultAsks = [];
  const watched = { ...env, ACCOUNTS: { fetch: (...a) => { vaultAsks.push(a); return env.ACCOUNTS.fetch(...a); } } };
  const hello = async (tok) => {
    const state = fakeState();
    const home = new Character(state, watched);
    const ws = fakeSocket(state, a.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
    return { home, ws };
  };
  const checkout = async (tok) => {
    const init = { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify({ tok, id: a.character }) };
    return (await worker.fetch(new Request(`${ACCOUNTS}${VAULT_CHECKOUT_PATH}`, init), S.env)).json();
  };
  const seatRead = async (tok) => (await S.call(GS_SEAT_PATH, { tok })).status;
  const rooms = await mint({ aud: 'room' });
  for (const [tok, door] of [[rooms.token, "the relay's rooms"], [rooms.gsToken, 'the game server']]) {
    const { home, ws } = await hello(tok);
    assert.deepEqual([ws.closed?.why, home.held ?? null, vaultAsks.length], ['token', null, 0], `a token for ${door} opens no home, refused before the vault is asked`);
    assert.equal((await checkout(tok)).error, 'token', `nor checks it out at the vault`);
  }
  assert.equal(await seatRead(rooms.token), 401, "the rooms' token reads no seat at the service");
  const own = await mint({ home: true });
  assert.equal(await seatRead(own.token), 401, "nor does the home's");
  assert.equal(await seatRead(rooms.gsToken), 200, "the game server's does");
  assert.ok((await hello(own.token)).home.held, "the home's own token opens it");
});

test("seat record: a page that knows a seat's nonce cannot name it; a sealed read needs no token, and its time is the relay's", async () => {
  const { player, seat, read } = await stood();
  const a = await player('Aldric', realSave());
  const { home } = await seat(a);
  const o = home.held.owned;
  const account = home.held.player;
  const tok = await a.tok();
  const forged = await read({ tok, ci: a.character, s: account, seat: '0123456789abcdef', at: Number.MAX_SAFE_INTEGER });
  assert.deepEqual(forged, { status: 401, body: { error: 'seal' } }, 'a page with its token reads nothing and names no seat');
  assert.equal(o.seat?.n, undefined);
  const key = await importGsPassKey(PASS_KEY);
  const other = await importGsPassKey('cd'.repeat(32));
  const fields = (at = Date.now(), n = '0123456789abcdef') => ({ ci: a.character, s: account, seat: n, at });
  const sealed = async (f, k = key) => ({ [GS_REC_SIG_HEADER]: await sealGsRec(k, f) });
  const f1 = fields();
  const stranger = await read({ tok, ...f1 }, { headers: await sealed(f1, other) });
  assert.equal(stranger.status, 401, 'a seal under another key is no seal');
  const f2 = fields();
  const moved = await read({ tok, ...f2, seat: 'fedcba9876543210' }, { headers: await sealed(f2) });
  assert.equal(moved.status, 401, 'nor is a seal over other fields');
  const f3 = fields(Date.now() - GS_REC_STALE_MS - 1000);
  assert.equal((await read({ ...f3 }, { headers: await sealed(f3) })).status, 401, 'nor a stale one');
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
  const first = await seatOf(await a.gsTok(), a.character, null, N, account);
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
  const fromHome = await seatOf(await a.gsTok(), a.character, null, SEAT, a.id);
  assert.deepEqual([fromHome.record.sheet.skyFirm, asked.service], [firm, 0], "the home's sky, with its save");
  const fromService = await seatOf(await b.gsTok(), b.character, null, SEAT, b.id);
  assert.deepEqual([fromService.record.sheet.skyFirm, asked.service], [firm, 1], "no home holds it: the service's sky");
});

/** Waits for `holds` to answer true, a second at most: the home reads its character's sky behind its answers. */
async function settled(holds) {
  for (let tries = 0; tries < 200 && !holds(); tries++) await new Promise((resolve) => setTimeout(resolve, 5));
  assert.ok(holds(), 'what the home asked for came');
}

test("seat record: a star taken and a respec reach a seat already in its room, under the same save, with no room judging its steps", async () => {
  const { S, player, seat: sit, source } = await stood();
  S.env.FIRMAMENT_OPEN = 'on';
  const renown = 9;
  const a = await player('Aldric', { ...realSave(), goldPieces: FIRM_RESPEC_GOLD + 500 }, { renown });
  const { home, ws } = await sit(a);
  const { seatOf, asked } = source();
  const room = { key: 'dungeon:t', nowMs: 0, foes: [], rest: new Map(), bodies: [], log() {} };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const seat = { account: a.id, name: 'Aldric', roomKey: room.key, ci: a.character, nonce: SEAT, log() {}, send() {} };
  const read = await seatOf(await a.gsTok(), a.character, null, SEAT, a.id);
  standSheet(seat, { who: { s: a.id, n: 'Aldric', rc: 1, ci: a.character, lv: renown }, hello: {}, read, log() {} });
  openSeatEvents(seat, () => {});
  vitals.join(seat, { vt: true, signed: seat.sheet.level });
  const events = async () => (await home._events('0011223344556677', [])).rr;
  assert.equal(await events(), undefined, 'the seat stands on the record: no reread is asked');
  const plain = { layer: seat.sheet.renownHp, max: seat.vitals.max };

  const firm = skyWith([['hp', 1], ['blowTaken', -1]]);
  const taken = await S.call('/v1/firmament/set', { character: a.character, tree: firm, rid: 'firm-000001' }, a.secret);
  assert.equal(taken.status, 200, JSON.stringify(taken.body));
  skew += 61_000;
  await events();
  await settled(() => home.held.firm === firm);
  assert.equal(home.pace.at, -Infinity, 'no room asks the pace, so no judge is asked for it');
  const saves = asked.saves;
  assert.equal(await events(), SEAT, 'the star moved the sky alone, and its seat is asked to read again');
  assert.equal(await rereadSeat(seat, SEAT, { seatOf }), true);
  assert.equal(asked.saves, saves, 'the same save: none is sent again');
  assert.equal(seat.sheet.skyFirm, firm);
  assert.ok(seat.sheet.renownHp > plain.layer && seat.vitals.max > plain.max, 'the star counts in the health of the room');
  assert.equal(vitals._book(seat.vitals, seat).sky.blow, 1, 'and in what the guard keeps off a blow');
  assert.equal(await events(), undefined, 'read: none is asked');

  await home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n: 1 }));
  const lent = ws.frames.findLast((frame) => frame.t === 'lent');
  const realm = { id: a.character, lease: lent.lease, seq: lent.seq };
  const respec = await S.call('/v1/firmament/respec', { character: a.character, rid: 'firm-000002', realm }, a.secret);
  assert.equal(respec.status, 200, JSON.stringify(respec.body));
  await home.webSocketMessage(ws, JSON.stringify({ t: 'acted', n: 1, seq: respec.body.realm.seq }));
  await settled(() => home.held.lent === null);
  assert.equal(home.held.firm, null, 'the lease taken back brings the sky of the respec');
  assert.equal(await events(), SEAT, 'and its seat is asked to read again');
  assert.equal(await rereadSeat(seat, SEAT, { seatOf }), true);
  assert.equal(seat.sheet.skyFirm ?? null, null);
  assert.deepEqual({ layer: seat.sheet.renownHp, max: seat.vitals.max }, plain, 'the stars given back count no more');
});
