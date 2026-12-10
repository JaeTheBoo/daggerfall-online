// The server's fields of a realm save at the character's home (server/src/characterHome.js, src/net/realm/saveOwners.js):
// a checkpoint keeps the home's values of them and tells the page, an act runs only through the game server's judge
// (server/src/homeActs.js), and a checkout's record is booted by the judge as this build writes it. The home runs the
// held clock, takes a night by it and tells its waits. Over the real vault and account service, the home's object state
// and sockets faked, and the judge a stub that answers as told, or the game server's own judge where a case needs its
// rules.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, VaultLine, _resetHomeKey } from '../../server/src/characterHome.js';
import { ActGate } from '../../server/src/homeActs.js';
import { HOME_FLUSH_SOON_MS, HOME_LINGER_MS, CHAR_HOME_PREFIX, HOME_STAMP_FIELD, HOME_CLOSE, HOME_LAW_V, framesOf } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { newHeld, heldOf, heldTicked, heldTrained, HELD_TRAIN_MINUTES, HELD_SESSION_MINUTES } from '../../src/net/realm/heldClock.js';
import { newPractice } from '../../src/net/realm/practicePace.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { setSharedClock, setOwnMinutes, ownMinutes } from '../../src/systems/worldTick.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { stampNight } from '../../src/systems/rest/restAct.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { JUDGE_KEY_HEADER, JUDGE_PATH, ACTS_PER_MINUTE } from '../../src/net/realm/actKinds.js';
import { ownerOf } from '../../src/net/realm/saveOwners.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { HULL_PRICES } from '../../src/systems/comeSailAway/comeSailAwayHulls.js';
import { standService } from '../accountDb.mjs';
import { freshSave, recordOf, layRecord, realmAt } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-field-pins';
const JUDGE_KEY = 'judge-key-for-the-field-pins';
const judgeCtx = await judgeSetup();
/** The game server's own judge, answering a body as the stub hears it. */
const realJudge = (/** @type {any} */ body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), judgeCtx).body;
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
 * The service, a relay env with a stub judge, and helpers. `judge(body)` answers each ask (`{ ok, set }`,
 * `{ ok: false, why }` or a Response of its own; a boot moves nothing until a test says otherwise), or the stub answers
 * 404 when the key it hears is not the judge's.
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
  const judge = {
    answer: (/** @type {any} */ body) => (body?.k === 'boot' ? { ok: true, set: {} } : { ok: false, why: 'no answer set' }),
    hold: null,
  };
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
              const said = judge.answer(body);
              return said instanceof Response ? said : Response.json(said);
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
      return (await S.call('/v1/auth/token', { character: who.character, home: true, ...ask }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const seat = async (p) => {
    const state = fakeState();
    const home = new Character(state, env);
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await p.tok() }));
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

test("home fields: a checkpoint that forges the level, the attributes or the maximum health keeps the home's and says so", async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  const was = JSON.parse(home.held.save);
  const strong = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 100]));
  for (const [n, forged] of /** @type {const} */ ([
    [1, { level: was.level + 5 }],
    [2, { stats: strong }],
    [3, { maxHealth: was.maxHealth * 10 }],
  ])) {
    await ck(home, ws, n, makeup(forged));
    const key = Object.keys(forged)[0];
    assert.deepEqual(ws.last('ckd').set, { [key]: was[key] }, `${key}: the home's, told`);
    assert.deepEqual(JSON.parse(home.held.save)[key], was[key], `${key}: the home's, kept`);
  }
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

const rowSummary = (S, id) => JSON.parse(S.env.DB._raw.prepare('SELECT summary FROM realm_characters WHERE id = ?').get(id).summary ?? 'null');

test("home acts: an act that moves the level moves the tile's with it, so the vault commits no level claim", async () => {
  const { S, judge, player, seat, act, ring } = await stood();
  judge.answer = (b) => (b.k === 'levelUp' ? { ok: true, set: { level: 4 } } : { ok: true, set: {} });
  const a = await player('Aldric', makeup({ level: 3 }));
  const { home, ws } = await seat(a);
  const summary = { level: 3, className: null, race: 'breton', gender: 'female', face: 7 };
  await Promise.all(framesOf({ t: 'ck', n: 1, summary }, JSON.stringify(makeup({ level: 3 }))).map((f) => home.webSocketMessage(ws, JSON.stringify(f))));
  await act(home, ws, 2, 'levelUp', { s: [1, 1, 1, 1, 1, 0, 0, 0], to: 4 });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 2, ok: true, set: { level: 4 } });
  assert.equal(home.held.summary.level, 4);
  later(HOME_FLUSH_SOON_MS);
  await ring(home);
  assert.equal(recordOf(S.env, a.character).level, 4);
  assert.equal(rowSummary(S, a.character).level, 4, "the committed tile claims the save's level");
});

test("home boot: a boot that lowers the level lowers the tile's, before anything is committed", async () => {
  const { S, judge, player, seat } = await stood();
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: { level: 2 } } : { ok: false, why: 'x' });
  const a = await player('Aldric', makeup({ level: 3 }));
  S.env.DB._raw
    .prepare('UPDATE realm_characters SET summary = ? WHERE id = ?')
    .run(JSON.stringify({ level: 3, className: null, race: 'breton', gender: 'male', face: 2 }), a.character);
  const { home } = await seat(a);
  assert.equal(JSON.parse(home.held.save).level, 2);
  assert.deepEqual([home.held.summary.level, home.held.summary.face], [2, 2], "the booted record's level, the page's face");
});

test('home fields: a once flag set and a rising marker climbed at a checkpoint stand; cleared or lowered, they do not', async () => {
  const { judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ binderGift: 1 }));
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, makeup({ pathPrompted: true, binderGift: 2 }));
  assert.equal(ws.last('ckd').set, undefined);
  await ck(home, ws, 2, makeup({ pathPrompted: false, binderGift: 1 }));
  assert.deepEqual(ws.last('ckd').set, { pathPrompted: true, binderGift: 2 });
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

test('home acts: a judge answer with a value no field of its kind holds is refused whole: a sum that is no number, a level past the cap, an attribute past 100, no health (mutants: an answer\'s values unchecked)', async () => {
  const { judge, player, seat, act } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws } = await seat(a);
  const saved = home.held.save;
  const stats = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 50]));
  for (const [n, set] of /** @type {const} */ ([
    [1, { level: 2, currentLevelUpSkillSum: null }],
    [2, { level: 46 }],
    [3, { level: 2, stats: { ...stats, strength: 101 } }],
    [4, { level: 2, maxHealth: 0 }],
  ])) {
    judge.answer = () => ({ ok: true, set });
    await act(home, ws, n, 'levelUp', { s: [5, 0, 0, 0, 0, 0, 0, 0], to: 2 });
    assert.deepEqual(ws.last('did'), { t: 'did', n, ok: false, why: 'judge' }, JSON.stringify(set));
  }
  judge.answer = () => ({ ok: true, set: { startingLevelUpSkillSum: null, currentLevelUpSkillSum: null } });
  await act(home, ws, 5, 'skillSwap', { out: 0, inn: 20, i: '0123456789abcdef' });
  assert.deepEqual(ws.last('did'), { t: 'did', n: 5, ok: false, why: 'judge' }, 'a swap that would store no sums');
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

test('home boot: a page field the judge cannot read stops no boot: a record a checkpoint left with skills 5 or skillUses null still has a level past its sums lowered (mutants: the boot passed through on any refusal)', async () => {
  for (const junk of [{ skills: 5 }, { skillUses: null }]) {
    const { S, judge, asks, player, seat } = await stood();
    judge.answer = realJudge;
    const a = await player('Aldric', makeup());
    layRecord(S.env, a.character, makeup({ level: 9, ...junk }));
    const { home } = await seat(a);
    const what = JSON.stringify(junk);
    assert.equal(JSON.parse(home.held.save).level, 1, `${what}: the level the sums earn`);
    assert.deepEqual(asks.map((x) => x.body.k), ['boot'], `${what}: read the first time`);
  }
});

test('home boot: a boot refused for anything but the judge away or full is asked again of the server\'s fields alone, and the page\'s stay as they were; the judge away leaves the record (mutants: no second ask)', async () => {
  const { S, judge, asks, player, seat } = await stood();
  judge.answer = (b) => (Object.hasOwn(b.save, 'items') ? { ok: false, why: 'save' } : realJudge(b));
  const a = await player('Aldric', makeup());
  layRecord(S.env, a.character, makeup({ level: 9, goldPieces: 77 }));
  const { home } = await seat(a);
  assert.deepEqual(asks.map((x) => x.body.k), ['boot', 'boot']);
  assert.deepEqual(Object.keys(asks[1].body.save).filter((k) => ownerOf(k) !== 'server'), [], 'the page\'s fields left out');
  const held = JSON.parse(home.held.save);
  assert.deepEqual([held.level, held.goldPieces], [1, 77], 'the level the sums earn, the purse as it was');
  const b = await player('Brenna', makeup({ name: 'Brenna' }));
  layRecord(S.env, b.character, makeup({ name: 'Brenna', level: 9 }));
  judge.answer = () => ({ ok: false, why: 'judge' });
  const other = await seat(b);
  assert.equal(asks.length, 3, 'the judge away is asked once');
  assert.equal(JSON.parse(other.home.held.save).level, 9, 'and the record stays as the vault holds it');
});

test("home boot: a record the judge refuses twice is never played: the checkout is refused with its own word and the lease given back, and the log names the character and the judge's word, never the save; the judge away or full still plays (mutants: the record passed through on a second refusal, the lease kept, a full judge refused, the judge away at the second ask refused)", async () => {
  const log = console.log;
  for (const why of ['save', 'shape', 'error']) {
    const { S, judge, asks, player, seat } = await stood();
    judge.answer = () => (why === 'error' ? Response.json({ ok: false, why }, { status: 500 }) : { ok: false, why });
    const a = await player('Aldric', makeup({ name: 'Quillon' }));
    /** @type {string[]} */
    const said = [];
    console.log = (...x) => said.push(x.join(' '));
    const { home, ws } = await seat(a).finally(() => {
      console.log = log;
    });
    assert.equal(asks.length, 2, `${why}: asked twice`);
    assert.equal(home.held, null, `${why}: nothing held`);
    assert.equal(ws.last('ready'), undefined, `${why}: no record sent`);
    assert.deepEqual([ws.last('no')?.why, ws.closed], ['unbooted', { code: HOME_CLOSE.refused, why: 'unbooted' }], why);
    assert.equal(realmAt(S.env, a.character).lease, null, `${why}: the lease given back`);
    assert.ok(said.includes(`fields: ${a.character} boot refused: ${why}`), `${why}: ${said.join(' | ')}`);
    assert.equal(said.some((l) => l.includes('Quillon')), false, `${why}: no save text`);
  }
  for (const answers of [['save', 'judge'], ['busy', 'busy']]) {
    const { S, judge, asks, player, seat } = await stood();
    const queue = [...answers];
    judge.answer = () => ({ ok: false, why: queue.shift() });
    const a = await player('Aldric', makeup());
    layRecord(S.env, a.character, makeup({ level: 9 }));
    const { home, ws } = await seat(a);
    assert.equal(asks.length, answers[0] === 'busy' ? 1 : 2, `${answers}: asked`);
    assert.equal(JSON.parse(home.held.save).level, 9, `${answers}: the record as the vault holds it`);
    assert.equal(ws.last('ready')?.t, 'ready', `${answers}: played`);
  }
});
test("home boot: where the fleet is held, the first boot of the whole save carries the fleet from before into the record and the held clock marks it, with none to carry too; a marked clock, a fleet the page holds, a judge that did not count it, or a boot asked again on the server's fields carries none and marks none (mutants: the fleet never asked; asked again once marked; never marked; the mark on an empty fleet lost; marked on a judge that did not count it)", async () => {
  const fleet = { Fleet: { v: 1, ships: [{ uid: 6, hull: 2, upgrades: {} }], crossed: [] } };
  const crossedClock = { ...newHeld(), dx: 1 };
  /** A checkout of a record `record` under `ownMode`, the judge answering by `answer`: its asks, held save and clock. */
  const checkout = async (/** @type {string | undefined} */ ownMode, /** @type {any} */ record, /** @type {(body: any) => any} */ answer) => {
    const { S, env, judge, asks, player, seat } = await stood();
    if (ownMode) /** @type {any} */ (env).OWN_MODE = ownMode;
    judge.answer = answer;
    const a = await player('Aldric', makeup());
    layRecord(S.env, a.character, record);
    const { home } = await seat(a);
    return { asks: asks.map((x) => x.body.a), save: JSON.parse(home.held.save), clock: home.held.heldClock };
  };
  const carried = await checkout('fleet:server', makeup({ modData: fleet }), realJudge);
  assert.deepEqual(carried.asks, [{ fx: 1 }]);
  assert.deepEqual(carried.save.yardShips, [{ u: 6, h: 2, v: HULL_PRICES[2], b: 1 }], 'her record, from before');
  assert.equal(carried.clock.fx, 1, 'and marked once');
  const none = await checkout('fleet:server', makeup({ held: crossedClock }), (b) => (b.k === 'boot' ? { ok: true, set: {}, report: { fleet: 0 } } : { ok: false, why: 'x' }));
  assert.equal(none.clock.fx, 1, 'a fleet of none is carried too, so no ship written in after is');
  const marked = await checkout('fleet:server', makeup({ modData: fleet, held: { ...crossedClock, fx: 1 } }), realJudge);
  assert.deepEqual([marked.asks, marked.save.yardShips ?? []], [[{}], []], 'carried once');
  const paged = await checkout(undefined, makeup({ modData: fleet }), realJudge);
  assert.deepEqual([paged.asks, paged.save.yardShips ?? [], paged.clock.fx], [[{}], [], undefined], "the fleet the page's");
  const uncounted = await checkout('fleet:server', makeup({ modData: fleet, held: crossedClock }), (b) => (b.k === 'boot' ? { ok: true, set: {} } : { ok: false, why: 'x' }));
  assert.equal(uncounted.clock.fx, undefined, 'a judge that did not count the fleet marks none');
  const again = await checkout('fleet:server', makeup({ modData: fleet }), (b) => (Object.hasOwn(b.save, 'items') ? { ok: false, why: 'save' } : realJudge(b)));
  assert.deepEqual([again.asks, again.save.yardShips ?? [], again.clock.fx], [[{ fx: 1 }, {}], [], undefined], "the server's fields alone carry none");
});
/** The character's own clock a test starts from: the realm's minute at the start of play. */
const OWN = 600_000;
/** A held clock without its pace, which the practice pins read (charhome_changes.test.js), and without the proof
 *  book a checkout stamps with the load gifts it owes (homeGifts.js). @param {any} held */
const bare = (held) => {
  const { pr: _pr, dx: _dx, pv: _pv, cm: _cm, ...clock } = held ?? {};
  return clock;
};

test('home held clock: a checkout that finds none starts it; it runs while a socket holds the character, and the wait after a drop only', async () => {
  const { S, env, judge, player, seat, ck, ring } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws, state } = await seat(a);
  assert.deepEqual(
    home.held.heldClock,
    { ...newHeld(), dx: 1, pr: newPractice(0), pv: { gift: { b: { o: ['wallet', 'binder', 'picks', 'stones', 'book'] } } }, cm: { m: 'off' } },
    'a checkout that finds none starts it, its pace, the mark of the boot that crossed the deeds, the gifts a load still owes, and the claims mode its page booted under',
  );
  later(60_000);
  await ck(home, ws, 1, makeup());
  assert.deepEqual(bare(JSON.parse(home.held.save).held), { ...newHeld(), seconds: 60, minutes: 12 }, 'twelve held minutes a live minute');
  // ten minutes with no socket count only the wait for a reconnect
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  later(10 * 60_000);
  const back = fakeSocket(state, a.character);
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  await ck(home, back, 2, makeup());
  const kept = { ...newHeld(), seconds: 60 + HOME_LINGER_MS / 1000, minutes: 18 };
  assert.deepEqual(bare(JSON.parse(home.held.save).held), kept);
  assert.equal(back.last('ckd').set, undefined, 'the page sends none, and is told none');
  // it rides the save: the commit carries it, and the next checkout keeps it
  await home.webSocketMessage(back, JSON.stringify({ t: 'bye' }));
  await ring(home);
  assert.deepEqual(bare(recordOf(S.env, a.character).held), kept);
  const at = fakeState();
  const two = new Character(at, env);
  await two.webSocketMessage(fakeSocket(at, a.character), JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok({ home: true }) }));
  assert.deepEqual(bare(two.held.heldClock), kept);
});

test('home held clock: a forged clock in a checkpoint is never taken; a restart holds none of the time it cannot know', async () => {
  const { env, judge, player, seat, ck } = await stood();
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup());
  const { home, ws, state } = await seat(a);
  later(30_000);
  const forged = { minutes: 99_999, seconds: 99_999, train: null, night: null };
  await ck(home, ws, 1, makeup({ held: forged }));
  const held = { ...newHeld(), seconds: 30, minutes: 6 };
  assert.deepEqual(Object.keys(ws.last('ckd').set), ['held']);
  assert.deepEqual(bare(ws.last('ckd').set.held), held);
  assert.deepEqual(bare(JSON.parse(home.held.save).held), held);
  // the restart takes the socket, and no close reaches the home
  ws.closed = { code: 1006 };
  later(60_000);
  const woke = new Character(state, env);
  const back = fakeSocket(state, a.character);
  await woke.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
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
  await home.webSocketMessage(back, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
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
  await home.webSocketMessage(tab, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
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

test("home skill acts: a session the held clock holds shut is refused before the judge, and a raise is never held; a session kept stamps its mark, training's before its three hours, and a lesson shares training's gate and a seed of the home's (mutants: the held gate; a raise held to a wait; the marks; the seed)", async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const AR = SKILLS.Archery;
  const { judge, asks, player, seat, act } = await stood();
  judge.answer = (b) =>
    b.k === 'raise' ? { ok: true, set: { lastSkillCheckTime: OWN } } : b.k === 'train' ? { ok: true, set: { timeOfLastSkillTraining: OWN } } : { ok: true, set: {} };
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  const held = () => JSON.parse(home.held.save).held;
  later(60_000);
  await act(home, ws, 1, 'raise', {});
  assert.equal(ws.last('did').ok, true);
  assert.equal('raise' in held(), false, 'a raise stamps no mark');
  const asked = asks.length;
  await act(home, ws, 2, 'raise', {});
  assert.equal(ws.last('did').ok, true, 'a raise asked again at once is judged');
  assert.equal(asks.length, asked + 1, 'by the judge');
  assert.equal(ws.last('did').w?.raise, undefined, 'and no raise wait is told');
  // a session is asked in its hall, the seat the relay told, and paid by its own id
  await home.fetch(new Request(`https://home${CHAR_HOME_PREFIX}${a.character}`, { method: 'POST', headers: { [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify({ t: 'seat', room: 'interior:m12.3', on: true }) }));
  await act(home, ws, 3, 'train', { g: 'Akatosh', k: AR, f: 1, i: '00000000000000a1' });
  assert.equal(asks.at(-1).body.a.at, 'interior:m12.3', 'the seat the home read');
  const first = asks.at(-1).body.a.r;
  assert.match(first, /^[0-9a-f]{64}$/, 'the home\'s seed');
  assert.equal(ws.last('did').ok, true);
  assert.equal(held().minutes - held().train, HELD_SESSION_MINUTES, 'the mark, then the session\'s three hours');
  assert.equal(held().ts, 1);
  await act(home, ws, 4, 'lesson', { k: AR });
  assert.deepEqual([ws.last('did').ok, ws.last('did').why], [false, 'soon'], 'a lesson waits on training\'s gate');
  later((HELD_TRAIN_MINUTES - HELD_SESSION_MINUTES) * 5_000);
  await act(home, ws, 5, 'lesson', { k: AR, r: 'ff'.repeat(32) });
  assert.equal(ws.last('did').ok, true);
  const second = asks.at(-1).body.a.r;
  assert.notEqual(second, 'ff'.repeat(32), 'the page\'s own seed is written over');
  assert.notEqual(second, first, 'each session rolls anew');
  assert.equal(held().ts, 2);
});

test('home skill acts: a raise spends the pace of each skill it reset, so practice held back past it counts only the time after it (mutants: the spend at a raise)', async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const RUN = SKILLS.Running;
  const { judge, player, seat, ck, act } = await stood();
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: {} } : realJudge(b));
  const base = makeup({ classicMinutes: OWN, lastSkillCheckTime: 0, chargenDone: true });
  const uses = Array.isArray(base.skillUses) ? [...base.skillUses] : new Array(35).fill(0);
  uses[RUN] = 20_000;
  const save = { ...base, skillUses: uses };
  const a = await player('Aldric', save);
  const { home, ws } = await seat(a);
  later(120_000);
  await ck(home, ws, 1, paged(save, 1));
  await act(home, ws, 2, 'raise', {});
  assert.equal(ws.last('did').ok, true);
  const raised = JSON.parse(home.held.save);
  assert.equal(raised.skills[RUN], save.skills[RUN] + 1);
  assert.equal(raised.skillUses[RUN], 0);
  // two minutes of running the page held back, claimed after the raise
  const page = { ...save, skills: raised.skills, skillUses: raised.skillUses.map((n, i) => (i === RUN ? 480 : n)), practice: { [RUN]: 480 } };
  await ck(home, ws, 3, paged(page, 3));
  const kept = JSON.parse(home.held.save);
  assert.ok(kept.skillUses[RUN] <= 8, `only the time since the raise: ${kept.skillUses[RUN]}`);
});

test('home skill acts: a mastery drops the plain uses at 100 of a server slot, as the rule does, and spends its pace to the act (mutants: the mastery keeps the uses; the act spends nothing)', async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const JUMP = SKILLS.Jumping;
  const { S, judge, asks, player, seat, ck, act } = await stood();
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: {} } : realJudge(b));
  const base = makeup({ classicMinutes: OWN, lastSkillCheckTime: 0, chargenDone: true });
  assert.ok(base.career.majorSkills.includes(JUMP), 'a skill of the class');
  const skills = [...base.skills];
  skills[JUMP] = 100;
  const uses = Array.isArray(base.skillUses) ? [...base.skillUses] : new Array(35).fill(0);
  uses[JUMP] = 20_000;
  const save = { ...base, skills, skillUses: uses };
  const a = await player('Aldric', makeup());
  layRecord(S.env, a.character, save);
  const { home, ws } = await seat(a);
  await ck(home, ws, 1, paged(save, 1));
  later(120_000);
  await act(home, ws, 2, 'master', { id: JUMP });
  assert.equal(ws.last('did').ok, true, JSON.stringify(ws.last('did')));
  const m = JSON.parse(home.held.save);
  assert.deepEqual(m.masteredSkills, [JUMP]);
  assert.equal(m.skillUses[JUMP], 0, 'the plain uses at 100 are dropped');
  // the page dropped them too, and jumps it held back past the mastery count only the time after it
  const honest = { ...save, masteredSkills: [JUMP], skillUses: uses.map((n, i) => (i === JUMP ? 0 : n)) };
  await ck(home, ws, 3, paged({ ...honest, practice: { [JUMP]: 1000 } }, 3));
  assert.ok(JSON.parse(home.held.save).skillUses[JUMP] <= 2, "the jump's own bank alone");
  // and the raise has nothing to land past 100
  await act(home, ws, 5, 'raise', {});
  assert.equal(ws.last('did').ok, true);
  assert.equal(JSON.parse(home.held.save).skills[JUMP], 100);
  assert.deepEqual(
    asks.map((x) => x.body.k),
    ['boot', 'master', 'raise'],
  );
});

test("home skill acts: a raise is judged whenever it is asked, and the uses a clock still owes pass first and are then let go; the page's own owed uses are written over (mutants: a raise held to a wait; the owed pass; the owed uses kept)", async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const LB = SKILLS.LongBlade;
  const { judge, asks, player, seat, ck, act } = await stood();
  judge.answer = (b) => (b.k === 'boot' ? { ok: true, set: {} } : realJudge(b));
  const base = makeup({ classicMinutes: OWN, lastSkillCheckTime: 0, chargenDone: true });
  const at = (/** @type {number} */ lb, /** @type {number} */ minutes, /** @type {any} */ from = base) => {
    const uses = Array.isArray(from.skillUses) ? [...from.skillUses] : new Array(35).fill(0);
    uses[LB] = lb;
    return { ...from, skillUses: uses, classicMinutes: minutes };
  };
  const a = await player('Aldric', base);
  const { home, ws } = await seat(a);
  later(60_000);
  await ck(home, ws, 1, paged(at(0, OWN), 1));
  await act(home, ws, 2, 'raise', { o: new Array(35).fill(9_999) });
  assert.equal(ws.last('did').ok, true);
  assert.equal(asks.at(-1).body.a.o, undefined, "the page's own owed uses are none of the judge's");
  const raised = JSON.parse(home.held.save);
  // a minute on, a journey's arrival with enough Long Blade for a point: the raise is judged at once
  later(60_000);
  await ck(home, ws, 3, paged(at(5_000, OWN + 2_000, raised), 3));
  await act(home, ws, 4, 'raise', {});
  assert.equal(ws.last('did').ok, true, JSON.stringify(ws.last('did')));
  const again = JSON.parse(home.held.save);
  assert.equal(again.skills[LB], raised.skills[LB] + 1);
  // a clock that still owes uses: the owed point, then the pass on the uses since, and nothing owed after
  home.held.heldClock = { ...heldOf(home.held.heldClock), ro: at(5_000, OWN, again).skillUses };
  later(60_000);
  await ck(home, ws, 5, paged(at(10_000, OWN + 3_000, again), 5));
  await act(home, ws, 6, 'raise', {});
  assert.equal(ws.last('did').ok, true, JSON.stringify(ws.last('did')));
  assert.equal(asks.at(-1).body.a.o[LB], 5_000);
  assert.equal(JSON.parse(home.held.save).skills[LB], again.skills[LB] + 2);
  assert.equal(heldOf(home.held.heldClock)?.ro, undefined, 'nothing is owed any more');
});

test("home skill acts: a session and a lesson carry the level of the mentor the relay says stands by the pupil, and never the page's (mutants: the mentor unsent)", async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const AR = SKILLS.Archery;
  const { judge, asks, player, seat, act } = await stood();
  judge.answer = (b) => (b.k === 'lesson' ? { ok: true, set: {} } : { ok: true, set: {} });
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  await act(home, ws, 1, 'lesson', { k: AR, u: 50 });
  assert.equal(asks.at(-1).body.a.u, undefined, "the page's word on a mentor is none");
  await home._relayed([{ ci: a.character, k: 'pupil', pl: 1, ml: 20 }]);
  later((HELD_TRAIN_MINUTES + 1) * 5_000);
  await act(home, ws, 2, 'lesson', { k: AR });
  assert.equal(ws.last('did').ok, true);
  assert.equal(asks.at(-1).body.a.u, 20);
});

test("home skill acts: with no seat that plays it, a session and a lesson carry the mentor the room the page names says stands by (mutants: the act's ask)", async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const AR = SKILLS.Archery;
  const { env, judge, asks, player, seat } = await stood();
  const rooms = [];
  env.ROOMS = {
    idFromName: (n) => n,
    get: (id) => ({
      fetch: async (req) => {
        rooms.push([id, await req.json()]);
        return Response.json({ ok: true, here: true, pl: 1, ml: 30 });
      },
    }),
  };
  judge.answer = () => ({ ok: true, set: {} });
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'do', n: 1, k: 'lesson', a: { k: AR }, wr: 'interior:m5.3', ly: 2 }));
  assert.equal(ws.last('did').ok, true);
  assert.deepEqual(rooms, [['interior:m5.3#2', { ci: a.character, wr: 'interior:m5.3' }]]);
  assert.equal(asks.at(-1).body.a.u, 30);
});

test("home loiter: a loiter told passes for a raise's wait and a session's, never the night's; one told sooner than it could have run, or of no whole hours, is not taken (mutants: the hours not counted; the live check gone)", async () => {
  const { SKILLS } = await import('../../src/systems/skills.js');
  const { HELD_LOITER_HOURS_MOST } = await import('../../src/net/realm/heldClock.js');
  const AR = SKILLS.Archery;
  const { judge, player, seat, act } = await stood();
  judge.answer = (b) =>
    b.k === 'raise' ? { ok: true, set: { lastSkillCheckTime: OWN } } : b.k === 'train' ? { ok: true, set: { timeOfLastSkillTraining: OWN } } : { ok: true, set: {} };
  const a = await player('Aldric', makeup({ classicMinutes: OWN }));
  const { home, ws } = await seat(a);
  const held = () => home.held.heldClock;
  const loiter = async (/** @type {any} */ m) => {
    await home.webSocketMessage(ws, JSON.stringify({ t: 'loiter', ...m }));
    return ws.last('loitered');
  };
  later(60_000);
  await act(home, ws, 1, 'raise', {});
  assert.equal(ws.last('did').ok, true);
  await home.fetch(new Request(`https://home${CHAR_HOME_PREFIX}${a.character}`, { method: 'POST', headers: { [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify({ t: 'seat', room: 'interior:m12.3', on: true }) }));
  await act(home, ws, 2, 'train', { g: 'Akatosh', k: AR, f: 1, i: '00000000000000a1' });
  assert.equal(ws.last('did').ok, true);
  await act(home, ws, 3, 'train', { g: 'Akatosh', k: AR, f: 1, i: '00000000000000a2' });
  assert.deepEqual([ws.last('did').ok, ws.last('did').why], [false, 'soon'], 'a second session waits its twelve hours');
  const before = { ...held() };
  // no whole hours, or more than a loiter passes: no shape of a loiter
  for (const h of [0, -3, 2.5, HELD_LOITER_HOURS_MOST + 1, '3', null]) assert.deepEqual([(await loiter({ q: 9, h })).ok, ws.last('loitered').why], [false, 'shape'], String(h));
  // nine hours loitered, three at a time as a page plays them (each takes real seconds): the session's wait is over
  for (let n = 0; n < 3; n++) {
    later(4_000);
    const r = await loiter({ q: 10 + n, h: 3 });
    assert.equal(r.ok, true, JSON.stringify(r));
  }
  assert.equal(held().minutes - before.minutes, 9 * 60 + Math.floor(12_000 / 5_000), 'nine held hours, and the live seconds between');
  assert.equal(held().raise, before.raise, 'the raise\'s mark stands, so its wait counts the hours');
  assert.equal(held().night, before.night, 'the night\'s wait is not moved');
  assert.ok(!(ws.last('loitered').w?.raise > 0) && !(ws.last('loitered').w?.train > 0), JSON.stringify(ws.last('loitered').w));
  await act(home, ws, 4, 'raise', {});
  assert.equal(ws.last('did').ok, true, 'a raise is open: more than six hours loitered since the last');
  await act(home, ws, 5, 'train', { g: 'Akatosh', k: AR, f: 1, i: '00000000000000a3' });
  assert.equal(ws.last('did').ok, true, 'the session is open: three hours of its own and nine loitered');
  // words alone: twelve hours told the moment after another loiter are not taken, and move nothing
  later(4_000);
  assert.equal((await loiter({ q: 20, h: 3 })).ok, true);
  const stood2 = { ...held() };
  assert.deepEqual([(await loiter({ q: 21, h: 12 })).ok, ws.last('loitered').why], [false, 'soon']);
  assert.equal(held().minutes, stood2.minutes);
});
