// What a character's home did to its save and tells the page (src/net/realm/homeChange.js), over the real vault: the
// game server's uses for the server's skill slots wait in the owned copy and fold at the home's points, each batch is
// told as a numbered change, the producers' sequences ride the save across a checkout, and the uses heard while no
// character is held wait for the next checkout. The home's object state and its sockets are fakes of the runtime's
// calls, as in charhome_events.test.js.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, gsEvDoor, _resetHomeKey, RESTART_ROOM_MS } from '../../server/src/characterHome.js';
import { framesOf, HOME_STAMP_FIELD, HOME_LINGER_MS, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';
import { SKILLS, tallySkill } from '../../src/systems/skills.js';
import { SKILL_SOFT_CAP, SKILL_HARD_CAP } from '../../src/systems/skillSoftcap.js';
import { SKILL_WEIGHED_MAX } from '../../src/net/realm/ownSeats.js';
import { SERVER_SKILL_SLOTS } from '../../src/net/realm/saveOwners.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { SEAT_CELLS_MAX } from '../../server/src/homeSeats.js';
import {
  applyChange, placeChange, usesAfter, changeValid, weighedAlike, movedBy, changesAfter, toldOf, USES_CLAMP, SKILL_PASS, SKILL_TOP, TOLD_MAX,
} from '../../src/net/realm/homeChange.js';
import { standService } from '../accountDb.mjs';
import { freshSave, recordOf, layRecord } from '../realmSeat.mjs';
import { ONLINE_CHECKPOINT_MS } from '../../src/systems/online/onlineCheckpoint.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { ACT_KINDS, JUDGE_KEY_HEADER, actFrameMax } from '../../src/net/realm/actKinds.js';
import { actFrameOk } from '../../server/src/homeActs.js';
import { HOME_CLOSE, CHAR_HOME_PREFIX } from '../../src/net/realm/charHome.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { EMPIRE_ACCOUNT_REGION } from '../../src/systems/banking.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-change-pins';
const P = '0011223344556677';
const RUN = SKILLS.Running;
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

function fakeState() {
  const store = new Map();
  const sockets = [];
  const st = {
    store,
    sockets,
    alarm: null,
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
      setAlarm: async (t) => {
        st.alarm = t;
      },
      deleteAlarm: async () => {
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
    all: (t) => ws.frames.filter((f) => f.t === t),
    ready: () => JSON.parse(ws.frames.filter((f) => f.t === 'ready').map((f) => f.d).join('')),
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault, a game server's key, and the relay's env with one home a character, kept across its let-gos. */
/** The game server's judge, run in this process on each ask the homes make. */
const judgeCtx = await judgeSetup();
const JUDGE_KEY = 'judge-key-for-the-change-pins';

/** `judged`: the homes ask the real judge (actVerdict.js judgeBody); `judge.hold` holds each answer until it settles. */
async function stood({ judged = false } = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const gs = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const homes = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_GRANT_PUBLIC_KEY: Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url'),
    GS_GRANT_AUDIENCE: 'beta',
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, { state: fakeState() });
        const at = homes.get(n);
        at.home ??= new Character(at.state, env);
        return { fetch: (req, init) => at.home.fetch(new Request(req, init)) };
      },
    },
  };
  const judge = { asks: /** @type {string[]} */ ([]), hold: /** @type {Promise<unknown> | null} */ (null) };
  if (judged)
    Object.assign(env, {
      GS_JUDGE_KEY: JUDGE_KEY,
      JUDGE: {
        fetch: async (/** @type {Request} */ req) => {
          if (req.headers.get(JUDGE_KEY_HEADER) !== JUDGE_KEY) return new Response('{}', { status: 404 });
          const bytes = new Uint8Array(await req.arrayBuffer());
          judge.asks.push(JSON.parse(new TextDecoder().decode(bytes)).k);
          if (judge.hold) await judge.hold;
          return Response.json(judgeBody(bytes, judgeCtx).body);
        },
      },
    });
  const player = async (handle) => {
    const who = await S.seated(handle, { save: freshSave({ name: handle }) });
    // a record names its own row, as every first save does: the judge restores it by that id
    if (judged) layRecord(S.env, who.character, freshSave({ name: handle, characterId: who.character }));
    const tok = async () => {
      skew += 1000;
      // a mint asked for a home signs the character at rest, once a let-go gave its lease back
      return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  /** The character's home, the same storage each time: a restart reads it back when `restart` says so. */
  const homeOf = (p, { restart = false } = {}) => {
    if (!homes.has(p.character)) homes.set(p.character, { state: fakeState() });
    const at = homes.get(p.character);
    if (restart || !at.home) at.home = new Character(at.state, env);
    return at;
  };
  const hello = async (p, { ca, restart } = {}) => {
    const { home, state } = homeOf(p, { restart });
    const ws = fakeSocket(state, p.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await p.tok(), ...(ca === undefined ? {} : { ca }) }));
    return { home, ws, state };
  };
  /** A checkpoint as the page sends it, stamped as a page stamps it, with the last change it applied. */
  const ck = (home, ws, n, save, ca) =>
    Promise.all(
      framesOf({ t: 'ck', n, ...(ca === undefined ? {} : { ca }), summary: null }, JSON.stringify({ ...save, [HOME_STAMP_FIELD]: `${'ab'.repeat(8)}.${n}` })).map((f) =>
        home.webSocketMessage(ws, JSON.stringify(f)),
      ),
    );
  const post = async (evs) => {
    const sealed = await sealGsEvs(evs, gs.privateKey, { subtle, nowMs: Date.now(), producer: P, audience: 'beta' });
    const res = await gsEvDoor(
      new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: { [GS_EV_SIG_HEADER]: sealed.sig }, body: sealed.body }),
      env,
    );
    return { status: res.status, body: await res.json() };
  };
  /** The page leaves: its bye, then the alarm commits and lets the character go. */
  const leave = async (home, ws) => {
    await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
    await home.alarm();
    assert.equal(home.held, null, 'the home let the character go');
  };
  /** An act as the page asks it. */
  const act = (home, ws, n, k, a) => home.webSocketMessage(ws, JSON.stringify({ t: 'do', n, k, a }));
  /** The relay's word that the character sat down in `room`; `was` the cell the same socket told before. */
  const seat = (home, p, room, on = true, was = undefined) =>
    home.fetch(new Request(`https://home${CHAR_HOME_PREFIX}${p.character}`, { method: 'POST', headers: { [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify({ t: 'seat', room, on, was }) }));
  return { S, env, homes, player, hello, ck, post, leave, judge, act, seat };
}

const runUses = (save) => save?.skillUses?.[RUN] ?? 0;
const useEv = (s, ci, n, more = {}) => ({ s, ci, k: 'use', u: { [RUN]: n }, ...more });

test('homeChange: the clamp, the pass and the top are the tally\'s own', () => {
  assert.equal(SKILL_PASS, SKILL_SOFT_CAP);
  assert.equal(SKILL_TOP, SKILL_HARD_CAP);
  assert.equal(SKILL_TOP, SKILL_WEIGHED_MAX);
  const e = { skills: [], skillUses: [], masteredSkills: [], _online: true };
  e.skills[RUN] = 40;
  e.skillUses[RUN] = USES_CLAMP - 2;
  tallySkill(e, RUN, 5);
  assert.equal(e.skillUses[RUN], USES_CLAMP, "DFU's clamp");
  assert.equal(usesAfter(USES_CLAMP - 2, 5, 40, false), USES_CLAMP);
});

test('homeChange: a change is placed by the tally\'s own branch, page and home alike (mutants: the clamp past 100; nothing at 200)', () => {
  /** [value, mastered, uses before]: below 100, at 100 unmastered, past 100 mastered, at 200 mastered */
  const cases = [
    [40, false, 10],
    [100, false, USES_CLAMP - 1],
    [150, true, USES_CLAMP + 50],
    [SKILL_TOP, true, 7],
  ];
  for (const [value, mastered, have] of cases) {
    const save = { skills: [], skillUses: [], masteredSkills: mastered ? [RUN] : [] };
    save.skills[RUN] = value;
    save.skillUses[RUN] = have;
    const { save: out, rest } = applyChange(save, { n: 1, u: { [RUN]: 5 } });
    assert.equal(out.skillUses[RUN], usesAfter(have, 5, value, mastered), `value ${value}`);
    assert.equal(save.skillUses[RUN], have, 'the save given is left as it was');
    // the page's own tally on a live character, one use at a time, lands where the change does below 100 and at 200
    if (value < SKILL_PASS || value >= SKILL_TOP || !mastered) {
      const e = { ...structuredClone(save), _online: true };
      for (let i = 0; i < 5; i++) tallySkill(e, RUN, 1);
      assert.equal(e.skillUses[RUN], out.skillUses[RUN], `the page's tally at value ${value}`);
    }
    const placed = out.skillUses[RUN] - have;
    assert.deepEqual(rest.u, placed === 5 ? {} : { [RUN]: 5 - placed });
  }
  assert.equal(usesAfter(USES_CLAMP + 50, 5, 150, true), USES_CLAMP + 55, 'past 100 a mastered skill is not clamped');
  assert.equal(usesAfter(7, 5, SKILL_TOP, true), 7, 'nothing at 200');
});

test('homeChange: shifts never take a slot below 0, `only` keeps a change to its slots, and the told list keeps its last', () => {
  const save = { skillUses: [] };
  save.skillUses[RUN] = 4;
  const { save: out, rest } = applyChange(save, { n: 1, d: { [RUN]: -9, [SKILLS.LongBlade]: 3 } }, SERVER_SKILL_SLOTS);
  assert.equal(out.skillUses[RUN], 0);
  assert.deepEqual(rest.d, { [RUN]: -5 });
  assert.equal(out.skillUses[SKILLS.LongBlade] ?? 0, 0, 'a slot past `only` is left');
  assert.equal(changeValid({ n: 1, u: { [RUN]: 0 } }), false, 'a use is a count past 0');
  assert.equal(changeValid({ n: 0, u: { [RUN]: 1 } }), false);
  assert.equal(changeValid({ n: 2, d: { 40: 1 } }), false, 'a slot past the sheet');
  assert.equal(changeValid({ n: 2 }), false);
  assert.deepEqual(movedBy([{ n: 1, u: { [RUN]: 3 } }, { n: 2, d: { [RUN]: -1 } }]), { [RUN]: 2 });
  assert.deepEqual(changesAfter([{ n: 1, u: { 3: 1 } }, { n: 2, u: { 3: 2 } }], 1), [{ n: 2, u: { 3: 2 } }]);
  const many = Array.from({ length: TOLD_MAX + 5 }, (_, i) => ({ n: i + 1, u: { 3: 1 } }));
  assert.equal(toldOf(many, TOLD_MAX + 5).length, TOLD_MAX);
  assert.equal(toldOf(many, 3).length, 3, 'none past the last numbered');
  const raw = { minutes: 5, seconds: 60, raise: null, train: null, night: null, at: { [P]: 9, bad: 3 }, tn: 4, tl: [{ n: 4, u: { 3: 1 } }, { n: 9, u: { 3: 1 } }] };
  assert.deepEqual(heldOf(raw), { minutes: 5, seconds: 60, raise: null, train: null, night: null, at: { [P]: 9 }, tn: 4, tl: [{ n: 4, u: { 3: 1 } }] });
  assert.equal(heldOf({ ...raw, tn: -1 }).tn, undefined, 'a sequence it cannot read starts again, the clock still read');
});

test('homeChange: a use weighed on another value or mastery than the save\'s goes in only below 100', () => {
  assert.equal(weighedAlike(40, false, [55, 0]), true, 'two values below 100 weigh alike');
  assert.equal(weighedAlike(40, false, undefined), true);
  assert.equal(weighedAlike(120, true, undefined), false);
  assert.equal(weighedAlike(120, true, [120, 1]), true);
  assert.equal(weighedAlike(120, true, [119, 1]), false);
  assert.equal(weighedAlike(120, true, [120, 0]), false);
  assert.equal(weighedAlike(100, false, [99, 0]), false);
});

test('home changes: a use for a server slot waits in the copy, is told as a numbered change, and folds at a checkpoint (mutants: fold at each event)', async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws, state } = await hello(a);
  const base = runUses(ws.ready());
  assert.equal(ws.all('ready')[0].tn, 0);
  const r = await post([useEv(1, a.character, 5, { w: { [RUN]: [3, 0] } }), { s: 2, ci: a.character, k: 'use', u: { [SKILLS.LongBlade]: 2 } }]);
  assert.equal(r.body.applied, 2);
  assert.deepEqual(home.held.owned.pend, { [RUN]: 5 }, 'only the server slot waits');
  assert.deepEqual(ws.all('own').filter((f) => f.n), [{ t: 'own', n: 1, u: { [RUN]: 5 } }]);
  assert.equal(runUses(JSON.parse(home.held.save)), base, 'an event writes no save');
  const parts = [...state.store.keys()].filter((k) => k.startsWith('home:s')).length;
  await post([useEv(3, a.character, 2)]);
  assert.equal([...state.store.keys()].filter((k) => k.startsWith('home:s')).length, parts);
  assert.deepEqual(ws.all('own').filter((f) => f.n).at(-1), { t: 'own', n: 2, u: { [RUN]: 2 } });
  // the page applied both, and its checkpoint says so
  const save = freshSave({ name: 'Aldric', characterId: a.character });
  save.skillUses = [];
  save.skillUses[RUN] = base + 7;
  await ck(home, ws, 1, save, 2);
  const kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 7, 'once');
  assert.deepEqual(home.held.owned.pend, {});
  assert.deepEqual(heldOf(kept.held).at, { [P]: 3 });
  assert.equal(heldOf(kept.held).tn, 2);
  assert.equal(heldOf(kept.held).tl, undefined, 'the page holds every change told');
});

test('home changes: an own that crosses a queued checkpoint is neither lost nor taken twice (mutants: skip the re-apply; drop tl before the checkpoint\'s ca)', async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  const save = (uses) => {
    const s = freshSave({ name: 'Aldric', characterId: a.character });
    s.skillUses = [];
    s.skillUses[RUN] = uses;
    return s;
  };
  await post([useEv(1, a.character, 3)]);
  // the page took this checkpoint before the change came, so it names none
  await ck(home, ws, 1, save(base), 0);
  assert.equal(runUses(JSON.parse(home.held.save)), base + 3, 'the change told after it is placed in it');
  assert.deepEqual(home.held.owned.tl.map((c) => c.n), [1], 'and told again until the page says it holds it');
  // the next checkpoint holds the change, as the page applied it
  await ck(home, ws, 2, save(base + 3), 1);
  assert.equal(runUses(JSON.parse(home.held.save)), base + 3, 'not twice');
  assert.deepEqual(home.held.owned.tl, []);
  // a checkpoint older than one the home heard re-applies only what came after its own `ca`
  await post([useEv(2, a.character, 4)]);
  await ck(home, ws, 3, save(base + 3), 1);
  assert.equal(runUses(JSON.parse(home.held.save)), base + 7);
});

test('home changes: a batch sent again across a checkout applies once (mutants: held.at not kept)', async () => {
  const { S, player, hello, ck, post, leave } = await stood();
  const a = await player('Aldric');
  let { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character }), 0);
  const batch = [useEv(1, a.character, 6), useEv(2, a.character, 1)];
  await post(batch);
  await leave(home, ws);
  const rec = recordOf(S.env, a.character);
  assert.equal(runUses(rec), base + 7, "the let-go's commit folds the uses");
  assert.deepEqual(heldOf(rec.held).at, { [P]: 2 }, 'and the sequences ride the save');
  ({ home, ws } = await hello(a));
  const again = await post(batch);
  assert.deepEqual([again.status, again.body.applied], [200, 0], 'a batch sent again applies once');
  assert.equal(runUses(ws.ready()), base + 7);
  assert.deepEqual(home.held.owned.pend, {});
});

test('home changes: a use after a let-go is kept and applied at the next checkout, and one the let-go did not fold too (mutants: late uses spent; _empty deletes the late keys)', async () => {
  const { S, player, hello, ck, post, leave } = await stood();
  const a = await player('Aldric');
  let { home, ws, state } = await hello(a);
  const base = runUses(ws.ready());
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character }), 0);
  await leave(home, ws);
  assert.deepEqual([...state.store.keys()], [], 'nothing waits');
  const r = await post([useEv(1, a.character, 4), { s: 2, ci: a.character, k: 'loot', gold: 9 }]);
  assert.deepEqual([r.status, r.body.unheld], [200, 1]);
  assert.deepEqual(Object.keys(state.store.get('late:uses').evs), [P], 'the use waits, by its producer');
  ({ home, ws } = await hello(a, { ca: 0 }));
  assert.equal(runUses(ws.ready()), base + 4, 'the boot plays it');
  assert.equal(ws.all('ready')[0].tn, 1);
  assert.equal(state.store.has('late:uses'), false, 'and lets it go once the save holds it');
  assert.equal((await post([useEv(1, a.character, 4)])).body.applied, 0, 'its sequence rides the save');
  // a commit folds what waits, the let-go's too
  await post([useEv(3, a.character, 2)]);
  await leave(home, ws);
  assert.equal(runUses(recordOf(S.env, a.character)), base + 6);
});

test('home changes: a let-go that writes no save parks what waits, and the next checkout takes it once (mutants: _empty deletes the late keys)', async () => {
  const { S, player, hello, post } = await stood();
  const b = await player('Brenna');
  // a save no page stamped, and nothing to commit: the let-go writes nothing
  let { home, ws, state } = await hello(b);
  const base = runUses(ws.ready());
  await post([useEv(3, b.character, 2)]);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'bye' }));
  await home.alarm();
  assert.equal(home.held, null);
  assert.deepEqual(state.store.get('late:uses'), { pend: { [RUN]: 2 }, at: { [P]: 3 } });
  assert.deepEqual([...state.store.keys()], ['late:uses'], 'every other key went');
  assert.equal(runUses(recordOf(S.env, b.character)), base, 'no commit carried it');
  await post([useEv(4, b.character, 1)]);
  ({ home, ws } = await hello(b));
  assert.equal(runUses(ws.ready()), base + 3, 'the next checkout takes both once');
  assert.equal(state.store.has('late:uses'), false);
  assert.equal((await post([useEv(3, b.character, 2), useEv(4, b.character, 1)])).body.applied, 0);
});

test('home changes: a page that comes back hears again each change after the last it applied, or is told to skip when the home keeps them no more', async () => {
  const { player, hello, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  await post([useEv(1, a.character, 1)]);
  await post([useEv(2, a.character, 2)]);
  await post([useEv(3, a.character, 3)]);
  const back = (await hello(a, { ca: 1 })).ws;
  assert.deepEqual(back.all('own').filter((f) => f.n), [
    { t: 'own', n: 2, u: { [RUN]: 2 } },
    { t: 'own', n: 3, u: { [RUN]: 3 } },
  ]);
  assert.deepEqual(home.held.owned.tl.map((c) => c.n), [2, 3], 'what it says it holds is told no more');
  home.held.owned.tl = home.held.owned.tl.slice(1);
  const gap = (await hello(a, { ca: 1 })).ws;
  assert.deepEqual(gap.all('own').filter((f) => f.n), [{ t: 'own', n: 3, all: true }]);
  assert.ok(ws.closed, 'the socket it replaced');
});

test('home changes: a page ahead of a home that restarted before storing its copy numbers the next change past it', async () => {
  const { player, hello, post } = await stood();
  const a = await player('Aldric');
  const { home } = await hello(a);
  await post([useEv(1, a.character, 1)]);
  assert.equal(home.held.owned.tn, 1);
  // the copy was stored before the use: a restart reads it back behind the page
  const { home: again, ws } = await hello(a, { ca: 1, restart: true });
  assert.equal(again.held.owned.tn, 1, 'the next change is numbered past what the page applied');
  await post([useEv(5, a.character, 2)]);
  assert.deepEqual(ws.all('own').filter((f) => f.n).at(-1), { t: 'own', n: 2, u: { [RUN]: 2 } });
});

test('home changes: the game server reads the save with the uses that wait, and no write comes of it', async () => {
  const { player, hello, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  await post([useEv(1, a.character, 3)]);
  const before = home.held.save;
  const rec = await home._record(home.held.player, null);
  assert.equal(runUses(JSON.parse(rec.save)), base + 3);
  assert.equal(home.held.save, before);
  assert.deepEqual(home.held.owned.pend, { [RUN]: 3 });
});

test('home changes: an act is judged on a save with every use heard, and a commit carries them', async () => {
  const { S, player, hello, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  await post([useEv(1, a.character, 3)]);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n: 1 }));
  assert.equal(runUses(recordOf(S.env, a.character)), base + 3, 'the commit before the lend folds them');
  assert.deepEqual(home.held.owned.pend, {});
  assert.ok(ws.all('lent').length);
  skew += HOME_LINGER_MS;
});

/** A checkpoint's save as the page writes it, with Running's uses and Long Blade's at `lb`. */
const pageSave = (a, uses, lb = 0, more = {}) => {
  const s = freshSave({ name: 'Aldric', characterId: a.character });
  s.skillUses = new Array(35).fill(0);
  s.skillUses[RUN] = uses;
  s.skillUses[SKILLS.LongBlade] = lb;
  return { ...s, ...more };
};

test('home changes: uses of a server slot the home never heard are taken back by a numbered change, and practice since the save stands (mutants: no shift at a checkpoint)', async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  await post([useEv(1, a.character, 3)]);
  // the page claims 50 it never had, and its own slot's practice
  await ck(home, ws, 1, pageSave(a, base + 3 + 50, 12), 1);
  const ckd = ws.all('ckd').at(-1);
  assert.deepEqual(ckd.own, { n: 2, d: { [RUN]: -50 } }, 'numbered after the use it told');
  assert.equal(ckd.set?.skillUses, undefined, 'the uses go as a shift, never as a list');
  const kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 3);
  assert.equal(kept.skillUses[SKILLS.LongBlade], 12, "the page's slot is its own");
  assert.equal(heldOf(kept.held).tn, 2);
  // the page, two uses on since its save, places the shift on what it holds now
  const page = { skillUses: [] };
  page.skillUses[RUN] = base + 53 + 2;
  placeChange(page, ckd.own);
  assert.equal(page.skillUses[RUN], base + 5);
  // a page that has the shift says so, and nothing more is taken
  await ck(home, ws, 2, pageSave(a, base + 3, 12), 2);
  assert.equal(ws.all('ckd').at(-1).own, undefined);
  assert.deepEqual(home.held.owned.tl, []);
});

test("home changes: a server slot's value or progress the page forged is kept and told; one that holds no count is set (mutants: the slot pass)", async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const was = ws.ready();
  const forged = pageSave(a, runUses(was), 0, { skills: [...was.skills], skillProgress: new Array(35).fill(0) });
  forged.skills[RUN] = 99;
  forged.skills[SKILLS.LongBlade] = was.skills[SKILLS.LongBlade] + 1;
  forged.skillProgress[RUN] = 0.75;
  await ck(home, ws, 1, forged, 0);
  const ckd = ws.all('ckd').at(-1);
  assert.equal(ckd.set.skills[RUN], was.skills[RUN]);
  assert.equal(ckd.set.skillProgress[RUN], 0);
  const kept = JSON.parse(home.held.save);
  assert.equal(kept.skills[RUN], was.skills[RUN]);
  assert.equal(kept.skills[SKILLS.LongBlade], was.skills[SKILLS.LongBlade] + 1, "the page's slot passes");
  // a count that is no count: the merge sets the slot and tells the list
  await ck(home, ws, 2, { ...pageSave(a, 0), skillUses: Object.assign(new Array(35).fill(0), { [RUN]: 2.5 }) }, 0);
  const odd = ws.all('ckd').at(-1);
  assert.equal(odd.own, undefined);
  assert.equal(odd.set.skillUses[RUN], runUses(was));
  assert.equal(runUses(JSON.parse(home.held.save)), runUses(was));
});

test("home changes: an act's uses go as a change on the save as it stands, after the uses heard while the judge ran (mutants: the act's lists whole)", async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const h = home.held;
  // the server holds 20 uses of Running, heard and folded
  await post([useEv(1, a.character, 20)]);
  await ck(home, ws, 1, pageSave(a, 20), 1);
  const judged = JSON.parse(h.save);
  const base = runUses(judged);
  assert.equal(base, 20);
  // a use heard while the judge ran: told, and waiting
  await post([useEv(2, a.character, 3)]);
  const set = { skills: [...judged.skills], skillUses: [...judged.skillUses] };
  set.skills[RUN] += 1;
  set.skillUses[RUN] = 0;
  set.skillUses[SKILLS.LongBlade] = (judged.skillUses[SKILLS.LongBlade] ?? 0) + 10;
  home._fold(h);
  const { next, set: told, own } = home._actWrite(h, JSON.parse(h.save), judged, set);
  assert.deepEqual(own, { n: 3, d: { [RUN]: -base, [SKILLS.LongBlade]: 10 } });
  assert.equal(runUses(next), 3, 'the use heard after the judge read the save stands');
  assert.equal(next.skills[RUN], judged.skills[RUN] + 1);
  assert.equal(told.skillUses, undefined, 'the uses are told as the change');
  assert.deepEqual(told.skills, next.skills);
  assert.equal(heldOf(next.held).tn, 3, 'the change rides the save, so a stop before the copy finds it');
  // the page places both changes in order and lands where the home does
  const page = { skills: [...judged.skills], skillUses: [...judged.skillUses] };
  placeChange(page, ws.all('own').at(-1));
  placeChange(page, own);
  assert.deepEqual(page.skillUses, next.skillUses);
  // a home with no copy to number it writes the uses whole and tells them
  const bare = { ...h, owned: null };
  const whole = home._actWrite(bare, JSON.parse(h.save), judged, set);
  assert.equal(whole.own, null);
  assert.deepEqual(whole.set.skillUses, set.skillUses);
});

const heldSeconds = (save) => heldOf(save.held)?.seconds ?? 0;

test("home practice: a checkpoint takes the rise of the page's practice within the time since the last, and a count sent twice claims nothing twice (mutants: no claim; the claim past its pace)", async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  skew += 60_000;
  await ck(home, ws, 1, pageSave(a, base + 200, 0, { practice: { [RUN]: 200 } }));
  let kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 200, 'a minute held allows 240 runs');
  assert.equal(ws.all('ckd').at(-1).own, undefined, 'the page holds what the home took');
  assert.deepEqual(heldOf(kept.held)?.pr?.seen, { [RUN]: 200 });
  await ck(home, ws, 2, pageSave(a, base + 200, 0, { practice: { [RUN]: 200 } }));
  assert.equal(runUses(JSON.parse(home.held.save)), base + 200, 'the same count again');
  // a forged count is cut to four runs a second since the last checkpoint, and the page is told the rest is not its own
  skew += 30_000;
  await ck(home, ws, 3, pageSave(a, base + 50_200, 0, { practice: { [RUN]: 50_200 } }));
  kept = JSON.parse(home.held.save);
  assert.equal(heldSeconds(kept), 90);
  assert.equal(runUses(kept), base + 200 + 120);
  assert.deepEqual(ws.all('ckd').at(-1).own?.d, { [RUN]: 320 - 50_200 });
});

test('home practice: a seat in a served room puts no claim off: what the page claims there is taken within the pace as it comes, and the seated time is not claimed again after the leave (mutants: seated claims wait)', async () => {
  const { env, player, hello, ck, post } = await stood();
  env.GAME_SERVER_FOES = 'wss://gs.example';
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  const CLIMB = SKILLS.Climbing;
  const seat = 'aa00aa00aa00aa00';
  await post([{ s: 1, ci: a.character, k: 'join', n: seat }]);
  skew += 60_000;
  // a buffed run the page sent free, which the game server never steps, and a climb it counts none of
  const save = pageSave(a, base + 100, 0, { practice: { [RUN]: 100, [CLIMB]: 50 } });
  save.skillUses[CLIMB] = 50;
  await ck(home, ws, 1, save);
  let kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 100, 'the run is taken while seated');
  assert.equal(kept.skillUses[CLIMB], 50);
  await post([{ s: 2, ci: a.character, k: 'leave', n: seat }]);
  skew += 1000;
  await ck(home, ws, 2, pageSave(a, base + 20_000, 0, { practice: { [RUN]: 20_000, [CLIMB]: 50 } }));
  kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 104, 'after the leave, only the second since');
});

test("home practice: the game server's uses spend the pace when they fold, so a claim beside them takes only what is left (mutants: the checkpoint spends nothing)", async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  skew += 10_000;
  await post([useEv(1, a.character, 30)]);
  await ck(home, ws, 1, pageSave(a, base + 30 + 40, 0, { practice: { [RUN]: 40 } }));
  const kept = JSON.parse(home.held.save);
  assert.equal(runUses(kept), base + 4 * heldSeconds(kept), 'ten seconds held: forty runs, thirty of them the server\'s');
  assert.equal(heldOf(kept.held)?.pr?.r, 4 * heldSeconds(kept) * 250);
});

test("home practice: the game server's uses a let-go folds spend the pace too (mutants: the fold spends nothing)", async () => {
  const { S, player, hello, ck, post, leave } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character }), 0);
  skew += 5_000;
  await post([useEv(1, a.character, 6)]);
  await leave(home, ws);
  assert.equal(heldOf(recordOf(S.env, a.character).held)?.pr?.r, 6 * 250, "six runs of the server's: a second and a half");
});

const JUMP = SKILLS.Jumping;
const jumpUses = (save) => save?.skillUses?.[JUMP] ?? 0;

test("home practice: two held hours of checkpoints that claim nothing bank nothing: a claim after them takes the second since the last and the jump's own bank (mutants: the floor)", async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  const jumps = jumpUses(ws.ready());
  for (let n = 1; n <= 12; n++) {
    skew += 600_000;
    await ck(home, ws, n, pageSave(a, base));
  }
  assert.equal(heldSeconds(JSON.parse(home.held.save)), 7200);
  skew += 1000;
  const save = pageSave(a, base, 0, { practice: { [JUMP]: 1_000_000 } });
  save.skillUses[JUMP] = jumps + 1_000_000;
  await ck(home, ws, 13, save);
  assert.equal(jumpUses(JSON.parse(home.held.save)) - jumps, 4, 'a second of jumps and the two banked');
});

test('home practice: a record the pace never saw starts its pace at the checkout, so none of its held life is room (mutants: the start at hello)', async () => {
  const { S, player, hello, ck } = await stood();
  const a = await player('Aldric');
  const laid = freshSave({
    name: 'Aldric',
    characterId: a.character,
    held: { minutes: 72_000, seconds: 360_000, raise: null, train: null, night: null },
  });
  layRecord(S.env, a.character, laid);
  const { home, ws } = await hello(a);
  const jumps = jumpUses(ws.ready());
  skew += 1000;
  const save = pageSave(a, runUses(ws.ready()), 0, { practice: { [JUMP]: 10_000_000 } });
  save.skillUses[JUMP] = jumps + 10_000_000;
  await ck(home, ws, 1, save);
  assert.equal(jumpUses(JSON.parse(home.held.save)) - jumps, 4, 'a second of jumps and the two banked');
});

test('home practice: an honest page at full pace counts in full, between checkpoints and across a dropped socket (mutants: the floor past the checkpoint)', async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const first = await hello(a);
  const { home } = first;
  let { ws } = first;
  const base = runUses(ws.ready());
  skew += 300_000;
  await ck(home, ws, 1, pageSave(a, base + 1200, 0, { practice: { [RUN]: 1200 } }));
  assert.equal(runUses(JSON.parse(home.held.save)), base + 1200);
  // running on: the socket drops at 450 s, the page is back 20 s later, and checkpoints at 600 s
  skew += 150_000;
  await home.webSocketClose(ws);
  ws.closed = { code: 1006 };
  skew += 19_000;
  ({ ws } = await hello(a, { ca: 0 }));
  skew += 130_000;
  await ck(home, ws, 2, pageSave(a, base + 2400, 0, { practice: { [RUN]: 2400 } }));
  const kept = JSON.parse(home.held.save);
  assert.equal(heldSeconds(kept), 600);
  assert.equal(runUses(kept), base + 2400, 'every run the page made');
});

test("home practice: a restart gives the pace back the time it could not hold, at most a checkpoint's period and the wait (mutants: the room a restart lost)", async () => {
  assert.equal(RESTART_ROOM_MS, ONLINE_CHECKPOINT_MS + HOME_LINGER_MS);
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const first = await hello(a);
  const base = runUses(first.ws.ready());
  skew += 300_000;
  await ck(first.home, first.ws, 1, pageSave(a, base + 1200, 0, { practice: { [RUN]: 1200 } }));
  // four minutes on, a deploy stops the home: the socket goes with it, and no close reaches the home
  skew += 239_000;
  first.ws.closed = { code: 1006 };
  const { home, ws } = await hello(a, { ca: 0, restart: true });
  skew += 60_000;
  await ck(home, ws, 2, pageSave(a, base + 2400, 0, { practice: { [RUN]: 2400 } }));
  const kept = JSON.parse(home.held.save);
  assert.equal(heldSeconds(kept), 360, 'the clock holds none of the four minutes');
  assert.equal(runUses(kept), base + 2400, 'and the pace takes every run');
});

test("home practice: a pupil the relay vouches for goes at the pupil's pace, until the state says no mentor (mutants: the pupil unread)", async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  await home._relayed([{ ci: a.character, k: 'pupil', pl: 1, ml: 20 }]);
  skew += 60_000;
  await ck(home, ws, 1, pageSave(a, base + 288, 0, { practice: { [RUN]: 288 } }));
  assert.equal(runUses(JSON.parse(home.held.save)), base + 288, "a minute's runs at the pupil's factor");
  await home._relayed([{ ci: a.character, k: 'pupil', pl: 1, ml: 0 }]);
  skew += 60_000;
  await ck(home, ws, 2, pageSave(a, base + 288 + 288, 0, { practice: { [RUN]: 576 } }));
  assert.equal(runUses(JSON.parse(home.held.save)), base + 288 + 240, 'and the plain pace with no mentor');
});

test("home practice: with no seat that plays it, a pupil goes at the pupil's pace while the room its page names says a mentor stands by; a seat that plays wins (mutants: the checkpoint's ask; the room's word unread)", async () => {
  const { env, player, hello } = await stood();
  const asks = [];
  env.ROOMS = {
    idFromName: (n) => n,
    get: (id) => ({
      fetch: async (req) => {
        asks.push([id, await req.json()]);
        return Response.json({ ok: true, here: true, pl: 1, ml: 20 });
      },
    }),
  };
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = runUses(ws.ready());
  const ckIn = (n, save, room) =>
    Promise.all(
      framesOf({ t: 'ck', n, summary: null, ...room }, JSON.stringify({ ...save, [HOME_STAMP_FIELD]: `${'ab'.repeat(8)}.${n}` })).map((f) =>
        home.webSocketMessage(ws, JSON.stringify(f)),
      ),
    );
  skew += 60_000;
  await ckIn(1, pageSave(a, base + 288, 0, { practice: { [RUN]: 288 } }), { wr: 'interior:m5.3' });
  assert.deepEqual(asks, [['interior:m5.3', { ci: a.character, wr: 'interior:m5.3' }]], 'the room the page names, asked once');
  assert.equal(runUses(JSON.parse(home.held.save)), base + 288, "a minute's runs at the pupil's factor");
  // a game server's seat reads the record and plays the character: its own word wins, and it says no mentor
  home.held.owned.seat = { n: P, at: 0 };
  home.held.owned.heard = Date.now();
  skew += 60_000;
  home.held.owned.heard = Date.now();
  await ckIn(2, pageSave(a, base + 576, 0, { practice: { [RUN]: 576 } }), { wr: 'interior:m5.3' });
  assert.equal(asks.length, 1, 'no ask while a seat plays');
  assert.equal(runUses(JSON.parse(home.held.save)), base + 288 + 240, 'the plain pace');
});

test('home folds: with nothing waiting and the clock as the save holds it, a fold reads no save (mutants: the parse)', async () => {
  const { player, hello, ck } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  skew += 10_000;
  await ck(home, ws, 1, pageSave(a, runUses(ws.ready())));
  const parse = JSON.parse;
  let n = 0;
  JSON.parse = (...args) => {
    // the save read, not a held book's own copy (proofBook.js)
    if (args[0] === home.held.save) n++;
    return parse(...args);
  };
  try {
    assert.equal(home._folded(home.held), null);
    assert.equal(home._folded(home.held, true), null);
  } finally {
    JSON.parse = parse;
  }
  assert.equal(n, 0);
});

// ── gold: the home's own, as numbered changes (coin `c`, paper `p`) ──

const I1 = '00000000000000a1';
const I2 = '00000000000000b2';
const ticks = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
const goldOf = (save) => save?.goldPieces ?? 0;
const empireGold = (save) => save?.bankAccounts?.[EMPIRE_ACCOUNT_REGION]?.accountGold ?? 0;

test("home gold: a page from before the home's law is closed with reload, and nothing is checked out for it", async () => {
  const { player, env } = await stood({ judged: true });
  const a = await player('Aldric');
  const state = fakeState();
  const home = new Character(state, env);
  const ws = fakeSocket(state, a.character);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', tok: await a.tok() }));
  assert.deepEqual(ws.closed, { code: HOME_CLOSE.refused, why: 'reload' });
  assert.equal(home.held, null);
});

test("home law: a page of the law before paid sessions, spells, services, journeys and station fees reloads; this law's page plays", async () => {
  // the older page pays each of those itself, so it never meets a home that pays them too
  assert.equal(HOME_LAW_V, 2);
  const { player, env } = await stood({ judged: true });
  const a = await player('Aldric');
  const state = fakeState();
  const home = new Character(state, env);
  const old = fakeSocket(state, a.character);
  await home.webSocketMessage(old, JSON.stringify({ t: 'hello', hv: HOME_LAW_V - 1, tok: await a.tok() }));
  assert.deepEqual(old.closed, { code: HOME_CLOSE.refused, why: 'reload' });
  assert.equal(home.held, null);
  const now = fakeSocket(state, a.character);
  await home.webSocketMessage(now, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
  assert.equal(now.closed ?? null, null);
  assert.ok(home.held, 'checked out for the page of this law');
});

/** Charing's bank and a bank of region 64, as the relay names their rooms, and the judge's reading of each. */
const BANK = 'interior:m4326545.66833';
const BANK_64 = 'interior:m4326545.1';
const bankPlaces = (/** @type {string} */ room) =>
  room === BANK || room === BANK_64
    ? { room, kind: /** @type {const} */ ('interior'), regionIndex: room === BANK ? 17 : 64, mapPixel: null, mapId: null, building: { type: 3, quality: 10, factionId: null } }
    : null;
afterEach(() => setActPlaces(null));

test('home gold: the boot is asked once a checkout, and marks the deeds crossed once (mutants: ask the boot twice)', async () => {
  const { player, hello, judge } = await stood({ judged: true });
  const a = await player('Aldric');
  const { ws } = await hello(a);
  assert.deepEqual(judge.asks, ['boot']);
  assert.equal(heldOf(ws.ready().held)?.dx, 1, 'a newborn starts its held clock with the mark');
});

test("home gold: a loot's coin crossing a queued checkpoint is placed once, never lost (mutants: skip the re-apply)", async () => {
  const { player, hello, ck, post } = await stood();
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = goldOf(ws.ready());
  await post([{ s: 1, ci: a.character, k: 'loot', gold: 30 }]);
  assert.deepEqual(ws.all('own').filter((f) => f.n), [{ t: 'own', n: 1, c: 30 }], 'told as a numbered change');
  assert.equal(goldOf(JSON.parse(home.held.save)), base, 'an event writes no save');
  const save = (gold) => freshSave({ name: 'Aldric', characterId: a.character, goldPieces: gold });
  await ck(home, ws, 1, save(base), 0);
  assert.equal(goldOf(JSON.parse(home.held.save)), base + 30, 'the change told after it is placed in it');
  await ck(home, ws, 2, save(base + 30), 1);
  assert.equal(goldOf(JSON.parse(home.held.save)), base + 30, 'not twice');
});

test("home gold: a loot's coin heard after a let-go waits, and the next checkout takes it once", async () => {
  const { S, player, hello, ck, post, leave } = await stood();
  const a = await player('Aldric');
  let { home, ws, state } = await hello(a);
  const base = goldOf(ws.ready());
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character }), 0);
  await leave(home, ws);
  assert.equal((await post([{ s: 1, ci: a.character, k: 'loot', gold: 9 }])).body.unheld, 1);
  assert.ok(state.store.has('late:uses'), 'the coin waits with the uses');
  ({ home, ws } = await hello(a, { ca: 0 }));
  assert.equal(goldOf(ws.ready()), base + 9, 'the boot plays it');
  await leave(home, ws);
  assert.equal(goldOf(recordOf(S.env, a.character)), base + 9, 'once');
});

test('home gold: a deposit is judged, numbered and placed once; a checkpoint queued before its answer and a restart after keep the vault right (mutants: skip the re-apply)', async () => {
  const { S, player, hello, ck, judge, act, homes, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws, state } = await hello(a);
  // an account's acts stand at a bank of its region: the relay seats the character in one, and the judge reads it
  setActPlaces(bankPlaces);
  await seat(home, a, BANK_64);
  const base = goldOf(ws.ready());
  const tn = ws.all('ready')[0].tn;
  const page = freshSave({ name: 'Aldric', characterId: a.character, goldPieces: base });
  await ck(home, ws, 1, page, tn);
  await act(home, ws, 2, 'deposit', { r: 64, g: 60, i: I1 });
  const did = ws.all('did').at(-1);
  assert.deepEqual([did.ok, did.i, did.own], [true, I1, { n: tn + 1, c: -60 }]);
  assert.equal(empireGold({ bankAccounts: did.set.bankAccounts }), 60, 'online the Empire holds it, though the bank is past the Bay');
  // the page's checkpoint was taken before the answer came, so it names no change and holds the coin
  await ck(home, ws, 2, page, tn);
  const kept = JSON.parse(home.held.save);
  assert.deepEqual([goldOf(kept), empireGold(kept)], [base - 60, 60], 'the coin went once, into the account once');
  assert.deepEqual(judge.asks, ['boot', 'deposit']);
  // the home restarts with its socket gone: what it kept is committed, gold and account as one
  ws.closed = { code: 1006 };
  const at = homes.get(a.character);
  at.home = new Character(state, at.home.env);
  await at.home.alarm();
  skew += HOME_LINGER_MS + 1000;
  await at.home.alarm();
  const rec = recordOf(S.env, a.character);
  assert.deepEqual([goldOf(rec), empireGold(rec)], [base - 60, 60]);
});

test("home gold: a checkpoint and a lend while an act's judge runs: the checkpoint is answered, never busy, and the lend waits for the act's write (mutants: answer busy to a checkpoint; clear acting before the write)", async () => {
  const { player, hello, ck, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  // an account's acts stand at a bank of its region: the relay seats the character in one, and the judge reads it
  setActPlaces(bankPlaces);
  await seat(home, a, BANK);
  const base = goldOf(ws.ready());
  const tn = ws.all('ready')[0].tn;
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const acting = act(home, ws, 3, 'deposit', { r: 17, g: 40, i: I1 });
  await ticks();
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character, goldPieces: base }), tn);
  assert.equal(ws.all('ckd').at(-1)?.n, 1, 'the checkpoint is kept while the judge runs');
  assert.equal(ws.all('no').length, 0, 'never busy');
  const lending = home.webSocketMessage(ws, JSON.stringify({ t: 'lend', n: 9 }));
  await ticks();
  assert.equal(ws.all('lent').length, 0, 'the lend waits for the act');
  judge.hold = null;
  release();
  await acting;
  await lending;
  const order = ws.frames.map((f) => f.t).filter((t) => t === 'did' || t === 'lent');
  assert.deepEqual(order, ['did', 'lent'], "the lent record holds the act's write");
  assert.equal(goldOf(JSON.parse(home.held.save)), base - 40);
});

test('home gold: a paid act asked again by its id is answered from what the home kept, and runs once', async () => {
  const { player, hello, ck, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  // an account's acts stand at a bank of its region: the relay seats the character in one, and the judge reads it
  setActPlaces(bankPlaces);
  await seat(home, a, BANK);
  const base = goldOf(ws.ready());
  const tn = ws.all('ready')[0].tn;
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character, goldPieces: base }), tn);
  await act(home, ws, 4, 'deposit', { r: 17, g: 25, i: I1 });
  const first = ws.all('did').at(-1);
  // the page's answer was late: it asks again with the same id
  await act(home, ws, 5, 'deposit', { r: 17, g: 25, i: I1 });
  const again = ws.all('did').at(-1);
  assert.deepEqual([again.n, again.ok, again.i, again.own], [5, true, I1, first.own], 'the kept answer, with the change it told');
  assert.deepEqual(judge.asks, ['boot', 'deposit'], 'the judge ran it once');
  assert.equal(goldOf(JSON.parse(home.held.save)), base - 25);
  // the same amount under a new id is a new deposit
  await act(home, ws, 6, 'deposit', { r: 17, g: 25, i: I2 });
  assert.equal(goldOf(JSON.parse(home.held.save)), base - 50);
  assert.deepEqual(heldOf(JSON.parse(home.held.save).held).ma.map((e) => e.i), [I1, I2]);
});

test('home gold: a checkpoint that spends the coin while the judge runs leaves the act short, and the page is asked to ask again', async () => {
  const { player, hello, ck, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  // an account's acts stand at a bank of its region: the relay seats the character in one, and the judge reads it
  setActPlaces(bankPlaces);
  await seat(home, a, BANK);
  const base = goldOf(ws.ready());
  const tn = ws.all('ready')[0].tn;
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const acting = act(home, ws, 3, 'deposit', { r: 17, g: base, i: I1 });
  await ticks();
  await ck(home, ws, 1, freshSave({ name: 'Aldric', characterId: a.character, goldPieces: 5 }), tn);
  judge.hold = null;
  release();
  await acting;
  const did = ws.all('did').at(-1);
  assert.deepEqual([did.n, did.i, did.ok, did.why], [3, I1, false, 'again']);
  const kept = JSON.parse(home.held.save);
  assert.deepEqual([goldOf(kept), empireGold(kept)], [5, 0], 'nothing moved');
});

test('home gold: a ship is bought only where the relay told a seat in a town; until one is told the page asks again', async () => {
  const { player, hello, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  await act(home, ws, 2, 'shipBuy', { r: 17, s: 0, p: 1, i: I1 });
  assert.equal(ws.all('did').at(-1).why, 'again');
  await seat(home, a, 'dungeon:Privateers~Hold');
  await act(home, ws, 3, 'shipBuy', { r: 17, s: 0, p: 1, i: I2 });
  assert.equal(ws.all('did').at(-1).why, 'seat');
  await seat(home, a, 'town:Daggerfall');
  await act(home, ws, 4, 'shipBuy', { r: 17, s: 0, p: 1, i: '00000000000000c3' });
  assert.equal(ws.all('did').at(-1).why, 'You cannot afford this ship.', 'seated in town, the judge hears it');
  assert.deepEqual(judge.asks, ['boot', 'shipBuy']);
});

test("home seats: each socket's cell is kept beside the place rooms, a tell lets go the cell its socket told before, and the newest few stay; a cell's unseat leaves the others (mutants: cell seat)", async () => {
  const { player, hello, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home } = await hello(a);
  await seat(home, a, 'town:Daggerfall');
  await seat(home, a, 'world:3,4');
  await seat(home, a, 'world:-3,4');
  assert.deepEqual(home.held.owned.rooms, ['town:Daggerfall', 'world:3,4', 'world:-3,4'], 'two sockets on the road, each in its cell');
  await seat(home, a, 'world:-4,4', true, 'world:-3,4');
  assert.deepEqual(home.held.owned.rooms, ['town:Daggerfall', 'world:3,4', 'world:-4,4'], 'a socket that crossed lets go the cell it told before');
  await seat(home, a, 'world:3,4', false);
  assert.deepEqual(home.held.owned.rooms, ['town:Daggerfall', 'world:-4,4'], 'a leave unseats its own cell alone');
  await seat(home, a, 'world:3,4', false);
  assert.deepEqual(home.held.owned.rooms, ['town:Daggerfall', 'world:-4,4'], 'an unseat of a cell no longer kept moves nothing');
  // cells whose leave the home never heard fall off behind the newest
  for (let i = 0; i < SEAT_CELLS_MAX; i++) await seat(home, a, `world:${20 + i},1`);
  assert.deepEqual(home.held.owned.rooms, ['town:Daggerfall', ...Array.from({ length: SEAT_CELLS_MAX }, (_, i) => `world:${20 + i},1`)]);
  const bad = await seat(home, a, 'world:1,1', true, 'town:Daggerfall');
  assert.equal(bad.status, 400, 'the cell before is a cell');
});

test('home seats: a seat left while the judge runs makes the act ask again, and nothing moves (mutants: seat changed mid-ask)', async () => {
  const { player, hello, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const before = home.held.save;
  await seat(home, a, 'town:Daggerfall');
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const acting = act(home, ws, 2, 'shipBuy', { r: 17, s: 0, p: 1, i: I1 });
  await ticks();
  await seat(home, a, 'town:Daggerfall', false);
  judge.hold = null;
  release();
  await acting;
  const did = ws.all('did').at(-1);
  assert.deepEqual([did.n, did.i, did.ok, did.why], [2, I1, false, 'again']);
  assert.equal(home.held.save, before, 'nothing kept');
});

test("home gold: a paid act's frame is held to its kind's bound, and one past it is refused", () => {
  const cases = [
    ['deposit', { r: 64, g: 5, i: I1 }],
    ['shipSell', { r: 64, p: 1, i: I1 }],
    ['specReset', { family: 'arcane', i: I1 }],
    ['master', { id: 3 }],
  ];
  for (const [k, a] of cases) {
    const m = { t: 'do', n: 1, k, a };
    const raw = JSON.stringify(m);
    const bound = actFrameMax(k);
    assert.ok(raw.length < bound, k);
    assert.equal(actFrameOk(raw + ' '.repeat(bound - raw.length), m), true, `${k} at its bound`);
    assert.equal(actFrameOk(raw + ' '.repeat(bound - raw.length + 1), m), false, `${k} past it`);
    assert.equal(ACT_KINDS[k].gold === true, k !== 'master');
  }
  assert.equal(actFrameMax('deposit'), 160);
});

// ── journeys: the fare and the minutes from the seat the home read ──

const { setActPlaces } = await import('../../src/systems/actPlace.js');
const { setJourneyGround } = await import('../../src/systems/travel/journeyAct.js');
const { journeyHubInternal } = await import('../../server/src/journeyRide.js');
const { JOURNEY_WAYS, JOURNEY_RIDE_MS } = await import('../../src/net/realm/actKinds.js');

/** The judge's world for these pins: woodland everywhere, and a world cell placed as its own room. */
function journeyWorld() {
  setJourneyGround({ climateAt: () => 231 });
  setActPlaces((room) => (room.startsWith('world:') ? { room, kind: 'world', regionIndex: 17, mapPixel: null, mapId: null } : null));
}
function journeyWorldGone() {
  setJourneyGround(null);
  setActPlaces(null);
}
/** A journey of 60 pixels east from the cell `world:12,9`, stopping at inns: 13 gold online, 6240 minutes. */
const trip = (i, extra = {}) => ({ i, to: [260, 150], o: [200, 150], sp: 1, inn: 1, ship: 0, w: JOURNEY_WAYS.fast, ...extra });
const heldMinutes = (home) => heldOf(home.held.heldClock)?.minutes ?? 0;

test('home journeys: a journey from the cell the relay told is paid by the judge, and its minutes pass on the held clock (mutants: the minutes onto the held clock)', async (t) => {
  journeyWorld();
  t.after(journeyWorldGone);
  const { player, hello, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const base = goldOf(ws.ready());
  await act(home, ws, 2, 'journey', trip(I1));
  assert.equal(ws.all('did').at(-1).why, 'again', 'no seat told yet');
  await seat(home, a, 'world:12,9');
  const before = heldMinutes(home);
  await act(home, ws, 3, 'journey', trip(I2));
  const did = ws.all('did').at(-1);
  assert.deepEqual([did.ok, did.i, did.own?.c], [true, I2, -13]);
  assert.equal(goldOf(JSON.parse(home.held.save)), base - 13);
  const moved = heldMinutes(home) - before;
  assert.ok(moved >= 6240 && moved <= 6241, `the held clock moved ${moved}`);
  assert.equal(heldOf(JSON.parse(home.held.save).held).minutes, heldMinutes(home), 'and the save keeps it');
  assert.deepEqual(judge.asks, ['boot', 'journey']);
});

test("home journeys: an origin outside the told cell is asked again, past the Bay too, and nothing moves (mutants: journey from the page's position)", async (t) => {
  journeyWorld();
  t.after(journeyWorldGone);
  const { player, hello, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  const before = home.held.save;
  const minutes = heldMinutes(home);
  await seat(home, a, 'world:-3,4');
  await act(home, ws, 2, 'journey', trip(I1, { o: [200, 150] }));
  assert.deepEqual([ws.all('did').at(-1).ok, ws.all('did').at(-1).why], [false, 'again'], 'the cell may trail the page: a code the page asks again on');
  assert.equal(home.held.save, before, 'nothing kept');
  assert.equal(heldMinutes(home), minutes, 'no minutes passed');
  await act(home, ws, 3, 'journey', trip(I2, { o: [-40, 70] }));
  assert.equal(ws.all('did').at(-1).ok, true, 'from inside the cell past the Bay');
});

test("home journeys: with two sockets on the road, a journey sets out from the seated cell that holds its origin, the older one too (mutants: the journey's seat unread by the home)", async (t) => {
  journeyWorld();
  t.after(journeyWorldGone);
  const { player, hello, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  // the player crossed into the next node and walked back: its first socket still holds the cell it stands in
  await seat(home, a, 'world:12,9');
  await seat(home, a, 'world:13,9');
  assert.deepEqual(home.held.owned.rooms, ['world:12,9', 'world:13,9']);
  await act(home, ws, 2, 'journey', trip(I1));
  assert.equal(ws.all('did').at(-1).ok, true, 'from the older socket\'s cell, which holds the origin');
  await act(home, ws, 3, 'journey', trip(I2, { o: [210, 150] }));
  assert.equal(ws.all('did').at(-1).ok, true, 'and from the newer one\'s');
  await act(home, ws, 4, 'journey', trip('00000000000000c3', { o: [400, 150] }));
  assert.deepEqual([ws.all('did').at(-1).ok, ws.all('did').at(-1).why], [false, 'again'], 'an origin in no seated cell is asked again');
});

test('home journeys: a seat left while the judge runs makes the journey ask again, and nothing moves (mutants: seat changed mid-ask)', async (t) => {
  journeyWorld();
  t.after(journeyWorldGone);
  const { player, hello, judge, act, seat } = await stood({ judged: true });
  const a = await player('Aldric');
  const { home, ws } = await hello(a);
  await seat(home, a, 'world:12,9');
  const before = home.held.save;
  const minutes = heldMinutes(home);
  let release = () => {};
  judge.hold = new Promise((r) => {
    release = r;
  });
  const acting = act(home, ws, 2, 'journey', trip(I1));
  await ticks();
  await seat(home, a, 'world:13,9', true, 'world:12,9');
  judge.hold = null;
  release();
  await acting;
  const did = ws.all('did').at(-1);
  assert.deepEqual([did.n, did.i, did.ok, did.why], [2, I1, false, 'again']);
  assert.equal(home.held.save, before, 'nothing kept');
  assert.equal(heldMinutes(home), minutes);
});

test("home journeys: a wagon rider rides free on its leader's journey in its party within the hold, and pays out of it or past it (mutants: the wagon rider's party check)", async (t) => {
  journeyWorld();
  t.after(journeyWorldGone);
  const { env, player, hello, act, seat } = await stood({ judged: true });
  const members = /** @type {string[]} */ ([]);
  const room = { _acct: async () => ({ party: 'p' }), _myParty: async () => [{ members }] };
  env.ROOMS = {
    idFromName: (/** @type {string} */ n) => n,
    get: () => ({ fetch: (/** @type {Request} */ req) => journeyHubInternal(room, new URL(req.url).pathname, req) }),
  };
  const lead = await player('Aldric');
  const ride = await player('Brenna');
  const L = await hello(lead);
  const R = await hello(ride);
  await seat(L.home, lead, 'world:12,9');
  await seat(R.home, ride, 'world:12,9');
  const riderGold = () => goldOf(JSON.parse(R.home.held.save));
  const base = riderGold();
  await act(L.home, L.ws, 2, 'journey', trip(I1, { rd: 1 }));
  assert.equal(L.ws.all('did').at(-1).ok, true);
  // out of the party: the rider pays the map's fare
  members.push(R.home.held.player);
  await act(R.home, R.ws, 2, 'journey', trip(I1, { w: JOURNEY_WAYS.rider, rp: 1 }));
  assert.deepEqual([R.ws.all('did').at(-1).ok, riderGold()], [true, base - 13], "the page's word is struck");
  // in it: free
  members.push(L.home.held.player);
  await act(R.home, R.ws, 3, 'journey', trip(I2, { w: JOURNEY_WAYS.rider }));
  assert.deepEqual([R.ws.all('did').at(-1).ok, riderGold()], [true, base - 13], 'the leader vouched');
  // past the hold: the word lapsed
  skew += JOURNEY_RIDE_MS + 1000;
  await act(R.home, R.ws, 4, 'journey', trip('00000000000000c3', { w: JOURNEY_WAYS.rider }));
  assert.deepEqual([R.ws.all('did').at(-1).ok, riderGold()], [true, base - 26]);
});
