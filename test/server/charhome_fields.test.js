// The server's fields of a realm save at the character's home (server/src/characterHome.js, src/net/realm/saveOwners.js):
// a checkpoint keeps the home's values of them and tells the page, an act runs only through the game server's judge
// (server/src/homeActs.js), and a checkout's record is booted by the judge as this build writes it. The home runs the
// held clock, takes a night by it and tells its waits. Over the real vault and account service, the home's object state
// and sockets faked, and the judge a stub that answers as told.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { ActGate } from '../../server/src/homeActs.js';
import { HOME_FLUSH_SOON_MS, HOME_LINGER_MS, CHAR_HOME_PREFIX, HOME_STAMP_FIELD, framesOf } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { newHeld, heldTicked, heldTrained, HELD_TRAIN_MINUTES, HELD_SESSION_MINUTES } from '../../src/net/realm/heldClock.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { setSharedClock, setOwnMinutes, ownMinutes } from '../../src/systems/worldTick.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { stampNight } from '../../src/systems/rest/restAct.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH, ACTS_PER_MINUTE } from '../../src/net/realm/actKinds.js';
import { standService } from '../accountDb.mjs';
import { freshSave, recordOf } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-field-pins';
const JUDGE_KEY = 'judge-key-for-the-field-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const later = (ms) => {
  skew += ms;
};

function fakeState() {
  const store = new Map();
  const sockets = [];
  const st = {
    store,
    sockets,
    alarm: null,
    storage: {
      async get(k) {
        if (Array.isArray(k)) return new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))]));
        return structuredClone(store.get(k));
      },
      async put(k, v) {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      async delete(k) {
        for (const x of [k].flat()) store.delete(x);
      },
      async deleteAll() {
        store.clear();
      },
      async setAlarm(t) {
        st.alarm = t;
      },
      async deleteAlarm() {
        st.alarm = null;
      },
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
    last: (t) => ws.frames.filter((f) => f.t === t).at(-1),
  };
  state.sockets.push(ws);
  return ws;
}

const ticks = async (n = 20) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};

/**
 * The service, a relay env with a stub judge, and helpers. `judge(body)` answers each ask (`{ ok, set }` or
 * `{ ok: false, why }`), or the stub answers 404 when the key it hears is not the judge's.
 */
async function stood({ judged = true } = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const lines = new Map();
  /** @type {any[]} */
  const asks = [];
  const judge = { answer: (/** @type {any} */ _body) => ({ ok: false, why: 'no answer set' }), hold: null };
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ...(judged
      ? {
          GS_JUDGE_KEY: JUDGE_KEY,
          JUDGE: {
            fetch: async (req) => {
              const body = await req.json();
              asks.push({ url: new URL(req.url).pathname, key: req.headers.get(JUDGE_KEY_HEADER), body });
              if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
              if (judge.hold) await judge.hold;
              return Response.json(judge.answer(body));
            },
          },
        }
      : {}),
    ACCOUNTS: { fetch: async (req) => worker.fetch(req, S.env) },
    VAULT_LINES: {
      idFromName: (n) => n,
      get: (n) => {
        if (!lines.has(n)) lines.set(n, new VaultLine({}, env));
        const line = lines.get(n);
        return { fetch: (url, init) => line.fetch(new Request(url, init)) };
      },
    },
    CHARACTERS: { idFromName: (n) => n, get: () => ({ fetch: async () => Response.json({ ok: true }) }) },
  };
  const ring = async (home) => {
    const p = home.alarm();
    await ticks();
    for (const l of lines.values()) {
      if (l.timer) clearTimeout(l.timer);
      l.timer = null;
      await l.send();
    }
    await p;
  };
  const player = async (handle, save = null) => {
    const who = await S.seated(handle, { save });
    const tok = async (ask = {}) => {
      later(1000);
      return (await S.call('/v1/auth/token', { character: who.character, ...ask }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', tok: await p.tok() }));
    return { home, ws, state };
  };
  const ck = (home, ws, n, save) =>
    Promise.all(framesOf({ t: 'ck', n, summary: null }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  const act = (home, ws, n, k, a) => home.webSocketMessage(ws, JSON.stringify({ t: 'do', n, k, a }));
  return { S, env, judge, asks, ring, player, seat, ck, act };
}

const makeup = (extra = {}) =>
  freshSave({ name: 'Aldric', race: 'breton', reflexes: 2, masteredSkills: [], arcanePath: null, pathPrompted: false, ...extra });
/** A save as a page's checkpoint sends it, stamped with the page's mark and its count (realmHome.js stampedText). */
const paged = (save, n) => ({ ...save, [HOME_STAMP_FIELD]: `${'ab'.repeat(8)}.${n}` });

test('home fields: a checkpoint that edits the makeup keeps the home\'s, says so to the page, and commits the home\'s', async () => {
  const { S, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ race: 'nord', reflexes: 0, masteredSkills: [5, 6], goldPieces: 90, cheat: 1 }));
  const ckd = ws.last('ckd');
  assert.deepEqual(ckd.set, { race: 'breton', reflexes: 2, masteredSkills: [] });
  const held = JSON.parse(home.held.save);
  assert.equal(held.race, 'breton');
  assert.equal(held.goldPieces, 90, 'the page\'s own fields pass');
  assert.equal('cheat' in held, false, 'a field in no list is dropped');
  assert.equal(home.held.keptSaid, 'race, reflexes, masteredSkills, cheat');
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  const rec = recordOf(S.env, a.character);
  assert.deepEqual([rec.race, rec.reflexes, rec.masteredSkills, rec.goldPieces], ['breton', 2, [], 90]);
  // the page took the home's word: its next checkpoint agrees, and the log says so once
  await ck(home, ws, 2, makeup({ goldPieces: 90 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 2 });
  assert.equal(home.held.keptSaid, '');
});

test("home fields: the summary's level, class and race are the kept save's, its face and gender the page's", async () => {
  const { S, judge, player, seat, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ level: 3 }));
  const { home, ws } = await seat(a);
  const summary = { level: 40, className: 'Archmage', race: 'nord', gender: 'female', face: 7 };
  const save = makeup({ level: 40 });
  await Promise.all(framesOf({ t: 'ck', n: 1, summary }, JSON.stringify(save)).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  assert.deepEqual(ws.last('ckd').set, { level: 3 });
  const className = makeup().career?.name ?? null;
  assert.notEqual(className, 'Archmage');
  assert.deepEqual(home.held.summary, { level: 3, className, race: 'breton', gender: 'female', face: 7 });
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).level, 3, "the vault keeps the home's level");
});

test('home fields: a once flag set and a rising marker climbed at a checkpoint stand; cleared or lowered, they do not', async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ loanAmnesty: 0 }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ pathPrompted: true, loanAmnesty: 1 }));
  assert.equal(ws.last('ckd').set, undefined);
  await ck(home, ws, 2, makeup({ pathPrompted: false, loanAmnesty: 0 }));
  assert.deepEqual(ws.last('ckd').set, { pathPrompted: true, loanAmnesty: 1 });
});

test('home acts: an act runs on the save the page last sent; the judge\'s fields are kept, committed soon and told', async () => {
  const { S, judge, asks, player, seat, ck, act, ring } = await stood();
  judge.answer = (b) => (b.k === 'master' ? { ok: true, set: { masteredSkills: [b.a.id] } } : { ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ goldPieces: 140 }));
  await act(home, ws, 7, 'master', { id: 3 });
  const ask = asks.at(-1);
  assert.deepEqual([ask.url, ask.key, ask.body.k, ask.body.a, ask.body.id], [JUDGE_PATH, JUDGE_KEY, 'master', { id: 3 }, a.character]);
  assert.equal(ask.body.save.goldPieces, 140, 'the judge reads the checkpoint sent before the act');
  assert.deepEqual(ws.last('did'), { t: 'did', n: 7, ok: true, set: { masteredSkills: [3] } });
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, [3]);
  const due = home.held.due - Date.now();
  assert.ok(due > 0 && due <= HOME_FLUSH_SOON_MS, `an act's change goes soon (${due} ms)`);
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.deepEqual(recordOf(S.env, a.character).masteredSkills, [3]);
  // the page, told, writes it too: its next checkpoint agrees
  await ck(home, ws, 2, makeup({ goldPieces: 140, masteredSkills: [3] }));
  assert.equal(ws.last('ckd').set, undefined);
});

test('home acts: refused for a bad shape, a boot asked by the page, a refusal of the rule, and a judge that answers past its act', async () => {
  const { judge, player, seat, act } = await stood();
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  const saved = home.held.save;
  await act(home, ws, 1, 'master', { id: 99 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, ok: false, why: 'shape' });
  await act(home, ws, 2, 'boot', {});
  assert.equal(ws.last('did').why, 'shape');
  await home.webSocketMessage(ws, JSON.stringify({ t: 'do', n: 3, k: 'master', a: { id: 3, pad: 'x'.repeat(600) } }));
  assert.equal(ws.last('did').why, 'shape', 'a frame past its bound');
  judge.answer = () => ({ ok: false, why: 'Long Blade must reach 100 first.' });
  await act(home, ws, 4, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 4, ok: false, why: 'Long Blade must reach 100 first.' });
  judge.answer = () => ({ ok: true, set: { masteredSkills: [3], race: 'nord' } });
  await act(home, ws, 5, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 5, ok: false, why: 'judge' });
  judge.answer = () => ({ ok: true, set: { goldPieces: 1e9 } });
  await act(home, ws, 6, 'master', { id: 3 });
  assert.equal(ws.last('did').why, 'judge', 'a judge naming a page field is not believed either');
  assert.equal(home.held.save, saved, 'nothing refused moved the save');
});

test('home acts: with no judge every act is refused, and the checkout\'s record is the vault\'s', async () => {
  const { player, seat, act } = await stood({ judged: false });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  await act(home, ws, 1, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, ok: false, why: 'judge' });
  assert.equal(JSON.parse(home.held.save).race, 'breton');
});

test('home acts: one act at a time a character, and so many a minute', async () => {
  const { judge, player, seat, act } = await stood();
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  judge.answer = () => ({ ok: true, set: { masteredSkills: [3] } });
  const first = act(home, ws, 1, 'master', { id: 3 });
  await ticks();
  // the second is answered at once, waiting on no judge: the judge is let go before the check, so a home that sends
  // it on fails here rather than waits
  const second = act(home, ws, 2, 'master', { id: 4 });
  await Promise.race([second, ticks()]);
  const busy = ws.frames.find((f) => f.t === 'did' && f.n === 2) ?? null;
  release();
  await Promise.all([first, second]);
  assert.deepEqual(busy, { t: 'did', n: 2, ok: false, why: 'busy' });
  assert.equal(ws.frames.filter((f) => f.t === 'did' && f.n === 1).at(-1).ok, true);
  judge.hold = null;
  const gate = new ActGate(3, 60_000);
  assert.deepEqual([gate.take(0), gate.take(1), gate.take(2), gate.take(3)], [true, true, true, false]);
  assert.equal(gate.take(60_001), true, 'a minute on, there is room again');
  for (let i = 0; i < ACTS_PER_MINUTE; i++) await act(home, ws, 10 + i, 'master', { id: 3 });
  assert.equal(ws.last('did').why, 'busy', `the home's own gate holds ${ACTS_PER_MINUTE} a minute`);
});

test('home boot: at a checkout the judge writes the record\'s server fields as this build does; a judge away leaves the vault\'s', async () => {
  const { judge, asks, player, seat } = await stood();
  const boot = { masteredSkills: [], arcanePath: null, pathPrompted: true, binderGift: 1 };
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: boot } : { ok: false, why: 'x' });
  const a = await player('Aldric', freshSave({ name: 'Aldric', race: 'breton' }));
  const { home, ws } = await seat(a);
  assert.equal(asks[0].body.k, 'boot');
  const ready = JSON.parse(ws.last('ready').d);
  assert.deepEqual([ready.masteredSkills, ready.arcanePath], [[], null], 'the page plays the booted record');
  // the page's restore gives a gift and raises its marker together: the marker stays the record's
  assert.deepEqual([ready.binderGift, ready.pathPrompted], [undefined, undefined], 'a boot sets the act fields alone');
  assert.deepEqual(JSON.parse(home.held.save).masteredSkills, []);
  const b = await player('Brenna', freshSave({ name: 'Brenna', race: 'nord' }));
  judge.answer = () => ({ ok: true, set: { goldPieces: 5 } });
  const other = await seat(b);
  const rec = JSON.parse(other.ws.last('ready').d);
  assert.equal(rec.goldPieces, 100, 'a boot that names a page field is not believed');
  assert.equal('masteredSkills' in rec, false);
});

/** The character's own clock a test starts from: the realm's minute at the start of play. */
const OWN = 600_000;

test('home held clock: a checkout that finds none starts it; it runs while a socket holds the character, and the wait after a drop only', async () => {
  const { S, env, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws, state } = await seat(a);
  assert.deepEqual(home.held.heldClock, newHeld(), 'a checkout that finds none starts it');
  later(60_000);
  await ck(home, ws, 1, makeup());
  assert.deepEqual(JSON.parse(home.held.save).held, { ...newHeld(), seconds: 60, minutes: 12 }, 'twelve held minutes a live minute');
  // ten minutes with no socket count only the wait for a reconnect
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  later(10 * 60_000);
  const back = fakeSocket(state, a.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  await ck(home, back, 2, makeup());
  const kept = { ...newHeld(), seconds: 60 + HOME_LINGER_MS / 1000, minutes: 18 };
  assert.deepEqual(JSON.parse(home.held.save).held, kept);
  assert.equal(back.last('ckd').set, undefined, 'the page sends none, and is told none');
  // it rides the save: the commit carries it, and the next checkout keeps it
  await home.webSocketMessage(back, JSON.stringify({ t: 'bye' }));
  await ring(home);
  assert.deepEqual(recordOf(S.env, a.character).held, kept);
  const at = fakeState();
  const two = new Character(at, env);
  await two.webSocketMessage(fakeSocket(at, a.character), JSON.stringify({ t: 'hello', tok: await a.tok({ home: true }) }));
  assert.deepEqual(two.held.heldClock, kept);
});

test('home held clock: a forged clock in a checkpoint is never taken; a restart holds none of the time it cannot know', async () => {
  const { env, judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws, state } = await seat(a);
  later(30_000);
  const forged = { minutes: 99_999, seconds: 99_999, raise: null, train: null, night: null };
  await ck(home, ws, 1, makeup({ held: forged }));
  const held = { ...newHeld(), seconds: 30, minutes: 6 };
  assert.deepEqual(ws.last('ckd').set, { held });
  assert.deepEqual(JSON.parse(home.held.save).held, held);
  // the restart takes the socket, and no close reaches the home
  ws.closed = { code: 1006 };
  later(60_000);
  const woke = new Character(state, env);
  const back = fakeSocket(state, a.character);
  await woke.webSocketMessage(back, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  await ck(woke, back, 2, makeup());
  assert.equal(JSON.parse(woke.held.save).held.seconds, 30, 'none of the minute it was away');
});

test("home night: the first night is taken, the next only ten live minutes after it; one sooner is kept and told with the wait", async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ classicMinutes: OWN + 480, restNightAt: OWN + 480 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 1, w: { night: 600 } });
  assert.equal(JSON.parse(home.held.save).held.minutes, 480, "a night's sleep");
  later(5 * 60_000);
  await ck(home, ws, 2, makeup({ classicMinutes: OWN + 1000, restNightAt: OWN + 1000 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 2, set: { restNightAt: OWN + 480 }, w: { night: 300 } });
  assert.equal(JSON.parse(home.held.save).classicMinutes, OWN + 1000, 'the clock is taken, the night is not');
  later(5 * 60_000);
  await ck(home, ws, 3, makeup({ classicMinutes: OWN + 1000, restNightAt: OWN + 1000 }));
  assert.deepEqual(ws.last('ckd'), { t: 'ckd', n: 3, w: { night: 600 } });
  assert.deepEqual(JSON.parse(home.held.save).restNightAt, OWN + 1000);
  assert.equal(JSON.parse(home.held.save).held.minutes, 480 + 120 + 480);
});

test('home waits: each answer to an act tells them too', async () => {
  const { judge, player, seat, ck, act } = await stood();
  judge.answer = (b) => (b.k === 'master' ? { ok: true, set: { masteredSkills: [b.a.id] } } : { ok: true, set: {} });
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  await act(home, ws, 1, 'master', { id: 3 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 1, ok: true, set: { masteredSkills: [3] } }, 'none running, none told');
  await ck(home, ws, 2, makeup({ classicMinutes: OWN + 480, restNightAt: OWN + 480, masteredSkills: [3] }));
  later(90_000);
  await act(home, ws, 3, 'master', { id: 4 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 3, ok: true, set: { masteredSkills: [4] }, w: { night: 510 } });
  await act(home, ws, 4, 'master', { id: 99 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 4, ok: false, why: 'shape', w: { night: 510 } });
});

test("home waits: training's mark comes before its three hours, so a night and five live minutes open the next session", async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const trained = heldTrained(heldTicked(newHeld(), 100));
  const a = await player('Aldric', makeup({ classicMinutes: OWN, held: trained }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ classicMinutes: OWN }));
  assert.deepEqual(ws.last('ckd').w, { train: (HELD_TRAIN_MINUTES - HELD_SESSION_MINUTES) * 5 });
  later(300_000);
  await ck(home, ws, 2, makeup({ classicMinutes: OWN + 540, restNightAt: OWN + 540 }));
  assert.deepEqual(ws.last('ckd').w, { night: 600 }, 'with the mark after the three hours, twenty minutes');
});

test("home clocks: an honest day in the world, a house and a dungeon is never kept against the page", async () => {
  // each host saves the character's own clock floored: the world host for the open world and a house, the dungeon its own
  const read = (/** @type {string} */ f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');
  assert.match(read('src/scenes/worldQuickSave.js'), /classicMinutes: Math\.floor\(playerTicker\.ownMinutes\),/);
  assert.match(read('src/scenes/dungeonContext.js'), /position: lastPlayerFeet, classicMinutes: Math\.floor\(classicMinutesRef\.value\),/);
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  setSharedClock(() => sharedClassicMinutes(Date.now()));
  try {
    const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
    setOwnMinutes(OWN);
    const save = () => snapshotPlayer(entity, { classicMinutes: Math.floor(ownMinutes()) });
    const a = await player('Aldric', save());
    const { home, ws } = await seat(a);
    let n = 0;
    /** `ms` of play in a host, the character's clock run in fractions as the frames run it, then its checkpoint. */
    const play = async (/** @type {string} */ where, /** @type {number} */ ms, /** @type {number} */ own, raw = false) => {
      later(ms);
      setOwnMinutes(ownMinutes() + own);
      const snap = save();
      if (raw) snap.classicMinutes = ownMinutes();
      await ck(home, ws, ++n, snap);
      const ckd = ws.last('ckd');
      assert.equal(ckd.n, n, where);
      assert.equal(ckd.set, undefined, `${where}: ${JSON.stringify(ckd.set)}`);
    };
    const night = async (/** @type {string} */ where) => {
      setOwnMinutes(ownMinutes() + 480);
      stampNight(entity, ownMinutes());
      await play(`${where}, a night`, 0, 0);
    };
    await play('the world', 450_000, 90.37);
    await play('a house', 120_000, 24.81);
    await play('a dungeon', 300_000, 60.12);
    await play("a dungeon, an older build's fraction", 2_000, 0.4, true);
    await night('a dungeon');
    await play('a dungeon', 600_000, 120.4);
    await night('a dungeon');
    await play('the world', 60_000, 12.05);
    assert.equal(JSON.parse(home.held.save).held.minutes, Math.floor(1_532_000 / 5_000) + 960);
  } finally {
    setSharedClock(null);
  }
});

test('home held clock: a bye counts the play since the last checkpoint, and a quick hello after it none of the gap', async () => {
  const { S, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws, state } = await seat(a);
  later(60_000);
  await ck(home, ws, 1, paged(makeup(), 1));
  later(240_000);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  later(2_000);
  const back = fakeSocket(state, a.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  await ck(home, back, 2, paged(makeup(), 2));
  assert.equal(JSON.parse(home.held.save).held.seconds, 300, 'four live minutes on the minute the checkpoint held');
  // a bye that no hello follows: the let-go commits the play since the checkpoint
  later(120_000);
  await home.webSocketMessage(back, JSON.stringify({ t: 'bye' }));
  await ring(home);
  assert.equal(home.held, null);
  assert.equal(recordOf(S.env, a.character).held.seconds, 420);
});

test('home held clock: a drop and its let-go commit the play since the last checkpoint and the wait for a reconnect', async () => {
  const { S, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  later(60_000);
  await ck(home, ws, 1, paged(makeup(), 1));
  later(240_000);
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  later(HOME_LINGER_MS);
  await ring(home);
  assert.equal(home.held, null);
  assert.equal(recordOf(S.env, a.character).held.seconds, 300 + HOME_LINGER_MS / 1000);
});

test("home held clock: a let-go for another of the player's characters commits the play since the last checkpoint", async () => {
  const { S, judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  later(60_000);
  await ck(home, ws, 1, paged(makeup(), 1));
  later(120_000);
  const init = { method: 'POST', headers: { [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify({ t: 'letgo', player: a.id }) };
  const res = await home.fetch(new Request(`https://home${CHAR_HOME_PREFIX}${a.character}`, init));
  assert.deepEqual(await res.json(), { ok: true });
  assert.equal(home.held, null);
  assert.equal(recordOf(S.env, a.character).held.seconds, 180);
});

test('home waits: the ready tells them, and a socket that never said hello hears none', async () => {
  const { judge, player, seat, ck, act } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws, state } = await seat(a);
  assert.equal(ws.last('ready').w, undefined, 'none running, none told');
  await ck(home, ws, 1, makeup({ classicMinutes: OWN + 480, restNightAt: OWN + 480 }));
  later(60_000);
  const stranger = fakeSocket(state, a.character);
  await act(home, stranger, 1, 'master', { id: 3 });
  assert.deepEqual(stranger.last('did'), { t: 'did', n: 1, ok: false, why: 'hello' });
  const tab = fakeSocket(state, a.character);
  await home.webSocketMessage(tab, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  assert.deepEqual(tab.last('ready').w, { night: 539 }, 'the night wait as the home holds it');
});

test("home held clock: a let-go leaves a save no page stamped as it stands, since the page's next hello finds it by its sequence", async () => {
  const { S, judge, player, seat, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  later(60_000);
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  later(HOME_LINGER_MS);
  await ring(home);
  assert.equal(home.held, null);
  assert.equal(recordOf(S.env, a.character).held, undefined, 'the boot save goes back as it came');
});
