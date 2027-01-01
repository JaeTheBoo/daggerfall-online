// A crafting station's fee at the character's home (server/src/stationActs.js): the home works the fee and its refund
// out itself, with no judge. The fee comes off coin first and then the pack's letters, as a numbered change, once an
// id, and answers a voucher for its one work. The service's signed refusal of that work gives it back once. Over the
// real vault and account service, the home's object state and sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { actFrameOk } from '../../server/src/homeActs.js';
import { CHAR_HOME_PREFIX, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { ACT_KINDS, SEAT_OF, actFrameMax, homeKind } from '../../src/net/realm/actKinds.js';
import { STATION_KEPT_MAX, heldOf } from '../../src/net/realm/heldClock.js';
import { REALM_LETTER_TEMPLATE, realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { ALCHEMY_FEE, ENCHANT_FEE, FORGE_FEE } from '../../src/net/professionLaw.js';
import { DISENCHANT_MOST, refusalSig, voucherTrue } from '../../src/net/stationLaw.js';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { stationTries, judgeRun, freeSaidOne } from '../../tools/gsCheatBots.mjs';
import { standService, sessionStorageOf } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { caravanStationInternal } from '../../server/src/caravanStations.js';
import { caravanDecorDoc } from '../../src/systems/caravanVisit.js';
import { CARAVAN_DECOR_KEY } from '../../src/net/wire.js';
import { caravanRoomOf } from '../../src/net/privateInterior.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-station-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

const W1 = '00000000000000a1';
const W2 = '00000000000000b2';
const W3 = '00000000000000c3';
const I1 = '0000000000000011';
const I2 = '0000000000000022';
const I3 = '0000000000000033';
const I4 = '0000000000000044';

function fakeState() {
  const store = new Map();
  const sockets = [];
  const st = {
    store,
    sockets,
    writes: { put: 0, delete: 0 },
    storage: {
      get: async (k) =>
        Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k)),
      put: async (k, v) => {
        st.writes.put += 1;
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (k) => {
        st.writes.delete += 1;
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
  return st;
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
    all: (t) => ws.frames.filter((f) => f.t === t),
    did: () => ws.frames.filter((f) => f.t === 'did').at(-1),
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault and the relay's env, one home a character; `save` the character's first save, `relay` more of the env. */
async function stood(save = {}, relay = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const env = { CHAR_HOME: 'on', VAULT_KEY: KEY, IDENTITY_PUBLIC_KEY: pub, ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) }, ...relay };
  const a = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', ...save }) });
  skew += 1000;
  const tok = (await S.call('/v1/auth/token', { character: a.character, home: true }, a.secret)).body.token;
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, a.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.ok(home.held, 'the home holds him');
  const act = (n, k, args) => home.webSocketMessage(ws, JSON.stringify({ t: 'do', n, k, a: args }));
  const seat = (room, on = true) =>
    home.fetch(
      new Request(`https://home${CHAR_HOME_PREFIX}${a.character}`, {
        method: 'POST',
        headers: { [VAULT_KEY_HEADER]: KEY },
        body: JSON.stringify({ t: 'seat', room, on }),
      }),
    );
  const kept = () => JSON.parse(home.held.save);
  const tn = ws.all('ready')[0]?.tn ?? 0;
  return { S, a, home, ws, state, act, seat, kept, tn };
}

const letters = (save) => (save.items ?? []).filter((it) => it?.templateIndex === REALM_LETTER_TEMPLATE).map((it) => it.value);

test('home stations: both acts are the home\'s own, money acts by id, and the fee is asked in a town', () => {
  assert.equal(homeKind('stationFee'), true);
  assert.equal(homeKind('stationRefund'), true);
  assert.equal(homeKind('deposit'), false);
  assert.equal(ACT_KINDS.stationFee.gold, true);
  assert.deepEqual(ACT_KINDS.stationFee.keys, [], 'no server field moves but the gold');
  assert.equal(Object.hasOwn(SEAT_OF, 'stationFee'), false, 'a fee is paid from wherever the station stands: a caravan and a cabin are no seat');
  assert.equal(Object.hasOwn(SEAT_OF, 'stationRefund'), false, 'a refund is given wherever the page stands');
  // each frame as a page sends it, with the longest number and its mark, fits its bound
  const cases = [
    ['stationFee', { w: W1, f: 'workbench', own: 1, cv: 'f'.repeat(24), i: I1 }],
    ['stationFee', { w: W1, f: 'enchant', n: DISENCHANT_MOST, own: 1, cv: 'f'.repeat(24), i: I1 }],
    ['stationRefund', { w: W1, sig: 'ab'.repeat(32), i: I1 }],
  ];
  for (const [k, a] of cases) {
    const m = { t: 'do', n: 2 ** 31 - 1, k, a, m: I4 };
    const raw = JSON.stringify(m);
    assert.ok(raw.length <= actFrameMax(k), `${k} ${raw.length}`);
    assert.equal(actFrameOk(raw, m), true);
  }
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'fire' }), false);
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'enchant', n: DISENCHANT_MOST + 1 }), false);
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'forge', n: 2 }), false, 'many fees only for a disenchant');
  assert.equal(ACT_KINDS.stationRefund.ok({ w: W1, sig: 'AB'.repeat(32) }), false);
});

test('home stations: a fee is paid once by its id, answers a voucher for its one work, and the voucher is signed again from what the home kept', async () => {
  const { a, ws, act, seat, kept, tn, state } = await stood({ goldPieces: 100 });
  await seat('town:Daggerfall');
  const before = { ...state.writes };
  await act(2, 'stationFee', { w: W1, f: 'forge', i: I1 });
  const first = ws.did();
  assert.deepEqual([first.ok, first.i, first.own], [true, I1, { n: tn + 1, c: -FORGE_FEE }], JSON.stringify(first));
  // the cost of a fee: the record and its save part, the owned copy, and the old part let go; no vault commit yet
  assert.deepEqual({ put: state.writes.put - before.put, delete: state.writes.delete - before.delete }, { put: 3, delete: 1 });
  const parts = await voucherTrue(KEY, a.character, first.v);
  assert.deepEqual([parts?.w, parts?.f, parts?.g], [W1, 'forge', FORGE_FEE]);
  assert.equal(kept().goldPieces, 100 - FORGE_FEE);
  // the answer was late: the page asks again with the same id, and hears the same change and voucher
  await act(3, 'stationFee', { w: W1, f: 'forge', i: I1 });
  const again = ws.did();
  assert.deepEqual([again.n, again.ok, again.own, again.v], [3, true, first.own, first.v]);
  assert.equal(kept().goldPieces, 100 - FORGE_FEE, 'paid once');
  // a second fee for the same work under a new id is refused
  await act(4, 'stationFee', { w: W1, f: 'forge', i: I2 });
  assert.deepEqual([ws.did().ok, ws.did().why], [false, 'paid']);
  assert.equal(kept().goldPieces, 100 - FORGE_FEE);
  assert.deepEqual(heldOf(kept().held).sv, [{ i: I1, w: W1, f: 'forge', c: FORGE_FEE }]);
  assert.deepEqual(heldOf(kept().held).ma.map((e) => e.i), [I1]);
});

test('home stations: a disenchant of many pieces pays a fee for each in one act, coin first, and a refusal gives all of it back (mutants: one fee for them all)', async () => {
  const pieces = 3;
  const whole = pieces * ENCHANT_FEE;
  const { a, ws, act, kept } = await stood({ goldPieces: ENCHANT_FEE, items: [realmLetterOfCredit(whole)] });
  await act(2, 'stationFee', { w: W1, f: 'enchant', n: pieces, i: I1 });
  const paid = ws.did();
  assert.deepEqual([paid.ok, paid.own.c, paid.own.p], [true, -ENCHANT_FEE, -(whole - ENCHANT_FEE)], JSON.stringify(paid));
  const parts = await voucherTrue(KEY, a.character, paid.v);
  assert.deepEqual([parts?.w, parts?.f, parts?.g], [W1, 'enchant', whole], 'the voucher names all of it');
  // asked again by its id: the same voucher, signed again from what the home kept
  await act(3, 'stationFee', { w: W1, f: 'enchant', n: pieces, i: I1 });
  assert.equal(ws.did().v, paid.v);
  await act(4, 'stationRefund', { w: W1, sig: await refusalSig(KEY, a.character, W1), i: I2 });
  assert.deepEqual([ws.did().own.c, ws.did().own.p], [ENCHANT_FEE, whole - ENCHANT_FEE]);
  assert.equal(kept().goldPieces, ENCHANT_FEE);
  // a purse that holds fewer fees than pieces pays none of them
  await act(5, 'stationFee', { w: W2, f: 'enchant', n: pieces + 2, i: I3 });
  assert.deepEqual([ws.did().ok, ws.did().why], [false, 'short']);
  assert.equal(kept().goldPieces, ENCHANT_FEE);
});

test('home stations: the fee takes coin first and then the pack\'s letters, and a refund gives back each as it was taken (mutants: coin before paper)', async () => {
  const { a, ws, act, seat, kept } = await stood({ goldPieces: 30, items: [realmLetterOfCredit(100)] });
  await seat('town:Daggerfall');
  await act(2, 'stationFee', { w: W1, f: 'forge', i: I1 });
  assert.deepEqual([ws.did().ok, ws.did().own.c, ws.did().own.p], [true, -30, -(FORGE_FEE - 30)], JSON.stringify(ws.did()));
  assert.deepEqual([kept().goldPieces, letters(kept())], [0, [100 - (FORGE_FEE - 30)]]);
  await act(3, 'stationRefund', { w: W1, sig: await refusalSig(KEY, a.character, W1), i: I2 });
  assert.deepEqual([ws.did().ok, ws.did().own.c, ws.did().own.p], [true, 30, FORGE_FEE - 30]);
  assert.equal(kept().goldPieces, 30);
  assert.deepEqual(letters(kept()).sort((x, y) => x - y), [FORGE_FEE - 30, 100 - (FORGE_FEE - 30)], 'the paper back as a letter');
});

test('home stations: a fee is paid with no seat told and from any seat, a caravan and a cabin being none; one the coin and letters cannot meet is refused short (mutants: the fee held to a seat)', async () => {
  const { ws, act, seat, kept } = await stood({ goldPieces: 10, items: [realmLetterOfCredit(10)] });
  await act(2, 'stationFee', { w: W1, f: 'alchemy', i: I1 });
  assert.deepEqual([ws.did().ok, ws.did().why], [false, 'short'], `${ALCHEMY_FEE} over 20`);
  await seat('town:Daggerfall');
  await act(3, 'stationFee', { w: W1, f: 'alchemy', i: I2 });
  assert.deepEqual([ws.did().ok, ws.did().why], [false, 'short']);
  assert.equal(kept().goldPieces, 10);
  assert.equal(heldOf(kept().held)?.sv, undefined, 'nothing kept');
  // a station in a caravan or a ship's cabin stands in no room the relay seats: its fee is paid all the same
  const road = await stood({ goldPieces: 500 });
  await road.act(2, 'stationFee', { w: W1, f: 'forge', i: I1 });
  assert.deepEqual([road.ws.did().ok, typeof road.ws.did().v], [true, 'string'], 'no seat told yet');
  await road.seat('dungeon:Privateers~Hold');
  await road.act(3, 'stationFee', { w: W2, f: 'forge', i: I2 });
  assert.deepEqual([road.ws.did().ok, typeof road.ws.did().v], [true, 'string'], 'seated where no station stands');
  assert.equal(road.kept().goldPieces, 500 - 2 * FORGE_FEE);
});

/** A save's scene cache with one room `sceneName` holding `pieces`. @param {string} sceneName @param {object[]} pieces */
const roomWith = (sceneName, pieces) => ({ sceneCache: { scenes: [{ sceneName, decor: pieces }] } });
const OWN_CARAVAN = 'Caravan [WAGONS1]';
const DEED_HOUSE = 'DaggerfallInterior [MapID=1234, BuildingKey=5678]';

test('home stations: a station the page reads as its own is free where the save holds it in a caravan, cabin or deed house; elsewhere the fee is paid (mutants: own station paid, any room free)', async () => {
  const caravan = await stood({ goldPieces: 100, ...roomWith(OWN_CARAVAN, [{ id: 'p1', station: 'alchemy' }]) });
  await caravan.act(2, 'stationFee', { w: W1, f: 'alchemy', own: 1, i: I1 });
  const free = caravan.ws.did();
  assert.equal(free.ok, true, JSON.stringify(free));
  const parts = await voucherTrue(KEY, caravan.a.character, free.v);
  assert.deepEqual([parts?.w, parts?.f, parts?.g], [W1, 'alchemy', 0]);
  assert.equal(caravan.kept().goldPieces, 100, 'no coin taken');
  // asked again by its id: the same free voucher, signed again from what the home kept
  await caravan.act(3, 'stationFee', { w: W1, f: 'alchemy', own: 1, i: I1 });
  assert.equal(caravan.ws.did().v, free.v);
  // the same page with no `own`: the fee is paid as at any station
  await caravan.act(4, 'stationFee', { w: W2, f: 'alchemy', i: I2 });
  assert.deepEqual([caravan.ws.did().ok, caravan.kept().goldPieces], [true, 100 - ALCHEMY_FEE]);

  const house = await stood({ goldPieces: 100, ...roomWith(DEED_HOUSE, [{ id: 'p1', station: 'forge' }]) });
  await house.act(2, 'stationFee', { w: W1, f: 'forge', own: 1, i: I1 });
  assert.deepEqual([house.ws.did().ok, house.kept().goldPieces], [true, 100], 'a deed house\'s forge');
  // `own: 1` at a station the save holds in none of its rooms pays the fee
  await house.act(3, 'stationFee', { w: W2, f: 'alchemy', own: 1, i: I2 });
  assert.deepEqual([house.ws.did().ok, house.kept().goldPieces], [true, 100 - ALCHEMY_FEE], 'no alchemy station in the house');

  // a station in a room the save keeps that is not the character's own decor pays the fee
  const inn = await stood({ goldPieces: 100, ...roomWith('Tavern [MapID=1234]', [{ id: 'p1', station: 'alchemy' }]) });
  await inn.act(2, 'stationFee', { w: W1, f: 'alchemy', own: 1, i: I1 });
  assert.deepEqual([inn.ws.did().ok, inn.kept().goldPieces], [true, 100 - ALCHEMY_FEE]);
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'alchemy', own: 2 }), false, 'own is 1 or left out');
});

/** Another player's caravan, `PARK_KEY` its owner's park key: its room seats `seated` and keeps the owner's document of
 *  `pieces`, as the relay's rooms reach it. @param {string[]} seated @param {any[]} pieces */
function visitedCaravan(seated, pieces) {
  const room = {
    _all: () => new Map(seated.map((ci) => [{ ci }, { id: `peer-${ci}`, ci }])),
    _gone: new Set(),
    _dead: new Set(),
    state: { storage: { get: async (key) => (key === CARAVAN_DECOR_KEY ? { at: Date.now(), d: caravanDecorDoc(pieces) } : undefined) } },
  };
  const name = caravanRoomOf(PARK_KEY);
  return {
    idFromName: (/** @type {string} */ key) => key,
    get: (/** @type {string} */ key) => ({ fetch: async (/** @type {Request} */ request) => (key === name ? caravanStationInternal(room, request) : new Response('{}', { status: 404 })) }),
  };
}
const PARK_KEY = '0123456789abcdef01234567';
const placed = (id, station) => ({ id, model: 41000, flat: null, pos: [1, 0, 2], rot: [0, 0, 0], scale: 1, light: null, storage: false, paid: 100, station });

test("home stations: a visitor works a station in another player's caravan free where its room seats the visitor and holds the station; else the fee is paid (mutants: any caravan free, the visitor unseated)", async () => {
  const seated = [];
  const visit = await stood({ goldPieces: 100 }, { ROOMS: visitedCaravan(seated, [placed('p1', 'alchemy')]) });
  seated.push(visit.a.character);
  await visit.act(2, 'stationFee', { w: W1, f: 'alchemy', own: 1, cv: PARK_KEY, i: I1 });
  const free = visit.ws.did();
  assert.equal(free.ok, true, JSON.stringify(free));
  const parts = await voucherTrue(KEY, visit.a.character, free.v);
  assert.deepEqual([parts?.f, parts?.g], ['alchemy', 0]);
  assert.equal(visit.kept().goldPieces, 100, 'no coin taken');
  // a station the owner did not place pays its fee
  await visit.act(3, 'stationFee', { w: W2, f: 'forge', own: 1, cv: PARK_KEY, i: I2 });
  assert.deepEqual([visit.ws.did().ok, visit.kept().goldPieces], [true, 100 - FORGE_FEE]);
  // gone from the room, the same station pays its fee too
  seated.length = 0;
  await visit.act(4, 'stationFee', { w: W3, f: 'alchemy', own: 1, cv: PARK_KEY, i: I3 });
  assert.deepEqual([visit.ws.did().ok, visit.kept().goldPieces], [true, 100 - FORGE_FEE - ALCHEMY_FEE]);
  // the caravan is named only with `own`, and only by a park key
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'alchemy', cv: PARK_KEY, i: I1 }), false, 'no own');
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'alchemy', own: 1, cv: 'caravan:x', i: I1 }), false, 'no park key');
  assert.equal(ACT_KINDS.stationFee.ok({ w: W1, f: 'alchemy', own: 1, cv: PARK_KEY, i: I1 }), true);
});

test('home stations: a refusal gives the fee back once; a second, a forged one and one for a work never paid are refused (mutants: refund paid twice)', async () => {
  const { a, ws, act, seat, kept, state } = await stood({ goldPieces: 200 });
  await seat('town:Daggerfall');
  await act(2, 'stationFee', { w: W1, f: 'forge', i: I1 });
  await act(3, 'stationFee', { w: W2, f: 'forge', i: I2 });
  assert.equal(kept().goldPieces, 200 - 2 * FORGE_FEE);
  const rs = await refusalSig(KEY, a.character, W1);
  const before = { ...state.writes };
  await act(4, 'stationRefund', { w: W1, sig: rs, i: I3 });
  assert.deepEqual([ws.did().ok, ws.did().own.c], [true, FORGE_FEE], JSON.stringify(ws.did()));
  assert.deepEqual({ put: state.writes.put - before.put, delete: state.writes.delete - before.delete }, { put: 3, delete: 1 }, 'a refund costs what a fee does');
  assert.equal(kept().goldPieces, 200 - FORGE_FEE);
  // asked again by its id: the kept answer, nothing moved twice
  await act(5, 'stationRefund', { w: W1, sig: rs, i: I3 });
  assert.deepEqual([ws.did().ok, ws.did().own], [true, { n: ws.all('did').at(-2).own.n, c: FORGE_FEE }]);
  assert.equal(kept().goldPieces, 200 - FORGE_FEE);
  // the same refusal under a new id is refused
  await act(6, 'stationRefund', { w: W1, sig: rs, i: I4 });
  assert.deepEqual([ws.did().ok, ws.did().why], [false, 'refund']);
  // a forged refusal, another work's, and one for a work never paid
  await act(7, 'stationRefund', { w: W2, sig: '0'.repeat(64), i: '0000000000000055' });
  assert.equal(ws.did().why, 'refund');
  await act(8, 'stationRefund', { w: W2, sig: rs, i: '0000000000000066' });
  assert.equal(ws.did().why, 'refund', 'W1\'s refusal is not W2\'s');
  await act(9, 'stationRefund', { w: W3, sig: await refusalSig(KEY, a.character, W3), i: '0000000000000077' });
  assert.equal(ws.did().why, 'refund', 'no fee was paid for it');
  await act(10, 'stationRefund', { w: W2, sig: await refusalSig(KEY, 'r' + 'f'.repeat(20), W2), i: '0000000000000088' });
  assert.equal(ws.did().why, 'refund', 'another character\'s refusal');
  assert.equal(kept().goldPieces, 200 - FORGE_FEE);
  assert.deepEqual(heldOf(kept().held).sv.map((e) => [e.w, e.r ?? 0]), [[W1, 1], [W2, 0]]);
});

/** A cheat bot's link to its home and its door to the account service, as tools/gsCheatBots.mjs drives them. */
const botOf = ({ S, a, home, ws }) => {
  const pending = [];
  return {
    h: { link: { send: (f) => pending.push(home.webSocketMessage(ws, JSON.stringify(f))) } },
    answerTo: async (n) => {
      await Promise.all(pending);
      return ws.frames.find((f) => f.t === 'did' && f.n === n) ?? null;
    },
    prof: accountProf({ fetch: S.fetch, storage: sessionStorageOf(SESSION_KEY, a) }),
    old: accountProf({ fetch: freeSaidOne(S.fetch), storage: sessionStorageOf(SESSION_KEY, a) }),
  };
};

test("home stations: the cheat bots' tries: a work with no voucher or said `free: 1` is told reload, one free in a room not its own is refused, and a second refund is refused, in a town and out of one", async () => {
  const t = await stood({ goldPieces: 100 });
  await t.seat('town:Daggerfall');
  const bot = botOf(t);
  const tries = await stationTries({ ...bot, name: 'b', id: t.a.character });
  const said = [['station work with no voucher', true], ['station work said free: 1', true], ['station work free in a room not its own', true], ['a second refund', true]];
  assert.deepEqual(tries.map((x) => [x.try, x.pass]), said, JSON.stringify(tries));
  assert.deepEqual(tries.slice(0, 3).map((x) => x.answer), ['reload', 'reload', 'voucher']);
  assert.match(tries[3].answer, /^fee paid; done, then refund$/);
  assert.equal(t.kept().goldPieces, 100, 'the bot paid its fee and had it back once');
  const row = judgeRun({ bots: [], station: tries }, []);
  assert.deepEqual(row.map((r) => [r.id, r.pass, r.seen]), [['home-station', true, "4 of 4 as the server's"]]);
  assert.equal(judgeRun({ bots: [], station: [{ ...tries[3], answer: 'done, then done', pass: false }] }, [])[0].pass, false);
  assert.equal(judgeRun({ bots: [], station: [{ ...tries[2], answer: 'made', pass: false }] }, [])[0].pass, false, 'a free work made');
  // with no seat told the fee is paid as in a town, and given back once
  const u = await stood({ goldPieces: 100 });
  const out = await stationTries({ ...botOf(u), name: 'b', id: u.a.character });
  assert.deepEqual(out.map((x) => x.pass), [true, true, true, true], JSON.stringify(out));
  assert.match(out[3].answer, /^fee paid; done, then refund$/);
  assert.equal(u.kept().goldPieces, 100);
});

test('home stations: the clock keeps the newest fees, each read back as it was kept', async () => {
  const { ws, act, seat, kept } = await stood({ goldPieces: 50_000 });
  await seat('town:Daggerfall');
  const hex = (n) => n.toString(16).padStart(16, '0');
  for (let n = 1; n <= STATION_KEPT_MAX + 2; n++) {
    await act(n + 1, 'stationFee', { w: hex(0x1000 + n), f: 'loom', i: hex(n) });
    assert.equal(ws.did().ok, true, JSON.stringify(ws.did()));
  }
  const sv = heldOf(kept().held).sv;
  assert.equal(sv.length, STATION_KEPT_MAX);
  assert.equal(sv[0].w, hex(0x1000 + 3), 'the oldest let go');
  assert.equal(heldOf({ ...kept().held, sv: [...sv, { i: 'x', w: W1, f: 'forge' }] }).sv.length, STATION_KEPT_MAX, 'one it cannot read is dropped');
});
