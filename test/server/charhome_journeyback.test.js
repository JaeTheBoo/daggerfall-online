// A journey's fare given back at the character's home (server/src/journeyBack.js): the home keeps the last journey it
// took a fare for, and a journey that never arrived asks it back. It gives back the coin and paper that journey took,
// once, only while the character still sits where it asked from and only for JOURNEY_BACK_MS, and takes the trip's
// minutes off the held clock. Over the real vault and account service, the judge and the home's sockets faked. In the
// Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { actFrameOk } from '../../server/src/homeActs.js';
import { journeyBackAnswer, JOURNEY_BACK_MS } from '../../server/src/journeyBack.js';
import { CHAR_HOME_PREFIX, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { ACT_KINDS, SEAT_OF, JUDGE_KEY_HEADER, actFrameMax, homeKind } from '../../src/net/realm/actKinds.js';
import { heldOf, heldJourneyKept, heldJourneyBack, heldJourneyed, newHeld } from '../../src/net/realm/heldClock.js';
import { REALM_LETTER_TEMPLATE, realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { journeyTries } from '../../tools/gsCheatBots.mjs';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-journey-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

const I1 = '0000000000000011';
const I2 = '0000000000000022';
const I3 = '0000000000000033';
const I4 = '0000000000000044';
const MINUTES = 6240;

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
    all: (t) => ws.frames.filter((f) => f.t === t),
    did: () => ws.frames.filter((f) => f.t === 'did').at(-1),
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault, the relay's env and a judge that answers a journey from the seat's pixel `fare`; one home a character. */
async function stood(save = {}, fare = { c: -13 }) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const judged = [];
  const JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (req.headers.get(JUDGE_KEY_HEADER) !== 'jk') return new Response('{}', { status: 404 });
      const body = await req.json();
      judged.push(body.k);
      // the boot finds the judge away, so the record stands as the vault holds it
      if (body.k !== 'journey') return Response.json({ ok: false, why: 'judge' });
      // the journey asked from the seat's own pixel; any other origin is the judge's refusal
      const lawful = body.k === 'journey' && body.a?.o?.[0] === 50;
      return Response.json(lawful ? { ok: true, set: {}, own: fare, hm: MINUTES } : { ok: false, why: 'You must be there to do that.' });
    },
  };
  const env = { CHAR_HOME: 'on', VAULT_KEY: KEY, IDENTITY_PUBLIC_KEY: pub, GS_JUDGE_KEY: 'jk', JUDGE, ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) } };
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
  const held = () => heldOf(home.held.heldClock);
  const journey = (n, i) => act(n, 'journey', { to: [420, 160], o: [50, 70], sp: 0, inn: 0, ship: 0, w: 0, i });
  return { a, home, ws, act, seat, kept, held, journey, judged };
}

const letters = (save) => (save.items ?? []).filter((it) => it?.templateIndex === REALM_LETTER_TEMPLATE).map((it) => it.value);

test("journey back: the home's own act, a money act by id, asked from any seat", () => {
  assert.equal(homeKind('journeyBack'), true);
  assert.equal(ACT_KINDS.journeyBack.gold, true);
  assert.deepEqual(ACT_KINDS.journeyBack.keys, []);
  assert.equal(SEAT_OF.journeyBack, 'any');
  const m = { t: 'do', n: 2 ** 31 - 1, k: 'journeyBack', a: { i: I1 }, m: I4 };
  assert.ok(JSON.stringify(m).length <= actFrameMax('journeyBack'));
  assert.equal(actFrameOk(JSON.stringify(m), m), true);
  assert.equal(ACT_KINDS.journeyBack.ok({ i: 'x' }), false);
});

for (const [where, cell] of [['in the Bay', 'world:3,4'], ['past the Bay', 'world:-3,4']]) {
  test(`journey back ${where}: a journey that never arrived gets its fare and its minutes back, once (mutants: journey back twice; the minutes kept)`, async () => {
    const t = await stood({ goldPieces: 100 });
    await t.seat(cell);
    const before = t.held();
    await t.journey(2, I1);
    assert.deepEqual([t.ws.did().ok, t.ws.did().own.c], [true, -13], JSON.stringify(t.ws.did()));
    assert.equal(t.kept().goldPieces, 87);
    const went = t.held();
    assert.equal(went.minutes, before.minutes + MINUTES);
    assert.deepEqual({ ...went.jv, t: 0 }, { i: I1, c: 13, m: MINUTES, s: cell, t: 0 });
    await t.act(3, 'journeyBack', { i: I2 });
    assert.deepEqual([t.ws.did().ok, t.ws.did().own.c], [true, 13], JSON.stringify(t.ws.did()));
    assert.equal(t.kept().goldPieces, 100);
    const back = t.held();
    assert.equal(back.minutes, went.minutes - MINUTES, 'the trip\'s minutes come off the held clock');
    assert.deepEqual([back.raise, back.train], [before.raise, before.train]);
    assert.equal(back.jv.r, 1);
    // asked again by its id: the kept answer, nothing moved twice; under a new id, refused
    await t.act(4, 'journeyBack', { i: I2 });
    assert.deepEqual([t.ws.did().ok, t.ws.did().own.c], [true, 13]);
    await t.act(5, 'journeyBack', { i: I3 });
    assert.deepEqual([t.ws.did().ok, t.ws.did().why], [false, 'back']);
    assert.equal(t.kept().goldPieces, 100);
    assert.equal(t.held().minutes, back.minutes);
    assert.deepEqual(t.judged, ['boot', 'journey'], 'the judge is never asked for the fare back');
  });
}

test('journey back: the paper a journey took comes back as a letter', async () => {
  const t = await stood({ goldPieces: 30, items: [realmLetterOfCredit(100)] }, { c: -30, p: -20 });
  await t.seat('town:Daggerfall');
  await t.journey(2, I1);
  assert.deepEqual([t.kept().goldPieces, letters(t.kept())], [0, [80]]);
  await t.act(3, 'journeyBack', { i: I2 });
  assert.deepEqual([t.ws.did().ok, t.ws.did().own], [true, { n: t.ws.did().own.n, c: 30, p: 20 }]);
  assert.equal(t.kept().goldPieces, 30);
  assert.deepEqual(letters(t.kept()).sort((x, y) => x - y), [20, 80]);
});

test('journey back: a seat that moved is refused while it stays away, and the fare is never given back past the time (mutants: the seat unread; no time limit)', async () => {
  const t = await stood({ goldPieces: 100 });
  await t.seat('world:3,4');
  await t.journey(2, I1);
  // arrived: the socket of the cell it left is gone, and another cell's tells where it stands
  await t.seat('world:3,4', false);
  await t.seat('world:26,10');
  await t.act(3, 'journeyBack', { i: I2 });
  assert.deepEqual([t.ws.did().ok, t.ws.did().why], [false, 'again'], 'arrived elsewhere: no refund');
  assert.equal(t.kept().goldPieces, 87);
  // back where it asked from, past the time: refused for good
  await t.seat('world:3,4');
  skew += JOURNEY_BACK_MS + 1;
  await t.act(4, 'journeyBack', { i: I3 });
  assert.deepEqual([t.ws.did().ok, t.ws.did().why], [false, 'back']);
  assert.equal(t.kept().goldPieces, 87);
  // with no journey kept there is nothing to give back
  const u = await stood({ goldPieces: 100 });
  await u.seat('world:3,4');
  await u.act(2, 'journeyBack', { i: I1 });
  assert.deepEqual([u.ws.did().ok, u.ws.did().why], [false, 'back']);
});

test("journey back: the cheat bots' try, a fare asked back from a seat the journey did not leave from, is refused", async () => {
  const t = await stood({ goldPieces: 100 });
  await t.seat('world:3,4');
  await t.journey(2, I1);
  await t.seat('world:3,4', false);
  await t.seat('world:26,10');
  const pending = [];
  const h = { link: { send: (f) => pending.push(t.home.webSocketMessage(t.ws, JSON.stringify(f))) } };
  const answerTo = async (n) => {
    await Promise.all(pending);
    return t.ws.frames.find((f) => f.t === 'did' && f.n === n) ?? null;
  };
  const tries = await journeyTries({ h, name: 'b', answerTo });
  const back = tries.find((x) => x.try === 'a fare asked back from another seat');
  assert.deepEqual([back?.answer, back?.pass], ['again', true], JSON.stringify(tries));
  assert.equal(t.kept().goldPieces, 87);
});

test('journey back: the law on the held clock: kept, given back once within the time and seat, its minutes off every mark', () => {
  const now = 5_000_000;
  const clock = heldJourneyKept(heldJourneyed({ ...newHeld(), minutes: 1000, raise: 900, train: 800, ma: [{ i: I3 }, { i: I1 }] }, 60), I1, { c: -5, p: -7 }, 60, 'world:-3,4', now);
  assert.deepEqual(clock.jv, { i: I1, c: 5, p: 7, m: 60, s: 'world:-3,4', t: now });
  assert.deepEqual(heldOf(clock)?.jv, clock.jv, 'it rides the save');
  const here = ['town:Daggerfall', 'world:-3,4', 'world:-2,4'];
  assert.deepEqual(journeyBackAnswer(clock, here, now + JOURNEY_BACK_MS), { ok: true, set: {}, own: { c: 5, p: 7 } }, 'its seat is one the home still holds');
  assert.deepEqual(journeyBackAnswer(clock, here, now + JOURNEY_BACK_MS + 1), { ok: false, why: 'back' });
  assert.deepEqual(journeyBackAnswer(clock, ['world:-2,4'], now), { ok: false, why: 'again' });
  assert.deepEqual(journeyBackAnswer(clock, [], now), { ok: false, why: 'again' });
  // a money act kept since read the clock with the trip's minutes on it: no fare comes back past it
  assert.deepEqual(journeyBackAnswer({ ...clock, ma: [{ i: I1 }, { i: I2 }] }, here, now), { ok: false, why: 'back' });
  assert.deepEqual(journeyBackAnswer({ ...clock, ma: [] }, here, now), { ok: false, why: 'back' });
  const back = heldJourneyBack(clock);
  assert.deepEqual([back.minutes, back.raise, back.train, back.jv?.r], [1000, 900, 800, 1]);
  assert.deepEqual(journeyBackAnswer(back, here, now), { ok: false, why: 'back' });
  const free = heldJourneyKept({ ...newHeld(), ma: [{ i: I2 }] }, I2, null, 60, 'world:3,4', now);
  assert.deepEqual(journeyBackAnswer(free, ['world:3,4'], now), { ok: false, why: 'back' }, 'a free journey gives nothing back');
  assert.equal(heldOf({ ...clock, jv: { ...clock.jv, s: '' } })?.jv, undefined, 'a kept journey the home cannot read is dropped');
});
