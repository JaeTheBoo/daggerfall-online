// The homes' door (server-account/src/vault.js homeDoorOf). Where homes run, what goes around a character's home is
// logged under `measure` and refused under `refuse`: a tab's join of a character with a save, and a tab's save past
// the first. A checkout answers the door, the home hands it to its page in `ready`, and the home logs what the page
// says its device's copy changed. Over the real account service and vault, with the home's state and sockets faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey, homeDoorOf } from '../../server-account/src/vault.js';
import { LEVEL_RISE_S } from '../../server-account/src/verdict.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH } from '../../src/net/realm/vaultWire.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-door-pins';
const BASE = 'https://accounts.invalid';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

/** The door's lines and the homes' own, as the code says them while the test listens; any other line is passed on. */
function listen() {
  const was = console.log;
  /** @type {string[]} */
  const lines = [];
  console.log = (/** @type {any[]} */ ...a) => {
    const l = a.join(' ');
    if (/^(homes|own): /.test(l)) lines.push(l);
    else was(...a);
  };
  return { lines, done: () => { console.log = was; } };
}

function fakeState() {
  const store = new Map();
  /** @type {any[]} */
  const sockets = [];
  return {
    store,
    sockets,
    storage: {
      get: async (/** @type {any} */ k) =>
        Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k)),
      put: async (/** @type {any} */ k, /** @type {any} */ v) => {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (/** @type {any} */ k) => { for (const x of [k].flat()) store.delete(x); },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    acceptWebSocket: (/** @type {any} */ ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
}
function fakeSocket(/** @type {any} */ state, /** @type {string} */ id) {
  let att = { id, hello: false };
  const ws = {
    /** @type {any[]} */ frames: [],
    /** @type {any} */ closed: null,
    send: (/** @type {string} */ s) => ws.frames.push(JSON.parse(s)),
    close: (/** @type {number} */ code, /** @type {string} */ why) => { ws.closed = { code, why }; },
    serializeAttachment: (/** @type {any} */ a) => { att = structuredClone(a); },
    deserializeAttachment: () => att,
  };
  state.sockets.push(ws);
  return ws;
}

/** The account service with its vault (`env` over it: HOME_DOOR, or VAULT_KEY '' for a service with no homes). */
async function stood(env = {}) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY, ...env });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const ask = async (/** @type {string} */ path, /** @type {any} */ init) => {
    const res = await worker.fetch(new Request(`${BASE}${path}`, init), S.env);
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const auth = (/** @type {any} */ p) => ({ authorization: `Bearer ${p.secret}` });
  const join = (/** @type {any} */ p, id = p.character) =>
    ask('/v1/realm/join', { method: 'POST', headers: { 'content-type': 'application/json', ...auth(p) }, body: JSON.stringify({ id }) });
  const put = (/** @type {any} */ p, /** @type {string} */ lease, /** @type {number} */ seq, /** @type {any} */ save, id = p.character) =>
    ask(`/v1/realm/${id}/data`, { method: 'PUT', headers: { ...auth(p), 'x-realm-lease': lease, 'x-realm-seq': String(seq) }, body: JSON.stringify(save) });
  const create = (/** @type {any} */ p, /** @type {string} */ name) =>
    ask('/v1/realm/create', { method: 'POST', headers: { 'content-type': 'application/json', ...auth(p) }, body: JSON.stringify({ name }) });
  const vault = (/** @type {string} */ path, /** @type {any} */ body) =>
    ask(path, { method: 'POST', headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY }, body: JSON.stringify(body) });
  /** A realm character made and first saved by a tab, as the realm makes one, and a fresh token of its player's. */
  const player = async (/** @type {string} */ handle) => {
    const who = await S.seated(handle);
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const row = (/** @type {string} */ id) =>
    S.env.DB._raw.prepare('SELECT seq, lease, lease_home, lease_epoch FROM realm_characters WHERE id = ?').get(id);
  /** The relay's env for the character's home: the vault over the line. */
  const relayEnv = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: { fetch: (/** @type {Request} */ req) => worker.fetch(req, S.env) },
    CHARACTERS: { idFromName: (/** @type {string} */ n) => n, get: () => ({ fetch: async () => new Response('{}') }) },
  };
  return { S, join, put, create, vault, player, row, relayEnv };
}

test("homes' door: the mode from the service's env - none where no home runs, refuse unless it says measure", () => {
  assert.equal(homeDoorOf({}), null);
  assert.equal(homeDoorOf({ HOME_DOOR: 'measure' }), null, 'no vault key: no homes, no door');
  assert.equal(homeDoorOf({ VAULT_KEY: 'k' }), 'refuse');
  assert.equal(homeDoorOf({ VAULT_KEY: 'k', HOME_DOOR: 'measure' }), 'measure');
  assert.equal(homeDoorOf({ VAULT_KEY: 'k', HOME_DOOR: 'Measure' }), 'refuse', 'any other word refuses');
});

test("homes' door: where no home runs, a tab joins and saves as it always has, and nothing is said", async () => {
  const { join, put, player } = await stood({ VAULT_KEY: '' });
  const ears = listen();
  try {
    const a = await player('Aldric');
    const j = await join(a);
    assert.equal(j.status, 200);
    assert.equal((await put(a, j.body.lease, 2, freshSave({ name: 'Aldric', goldPieces: 120 }))).status, 200);
    assert.deepEqual(ears.lines, []);
  } finally {
    ears.done();
  }
});

test("homes' door, measure: a tab's join of a character with a save and its saves past the first land, and each is said", async () => {
  const { join, put, vault, player, row } = await stood({ HOME_DOOR: 'measure' });
  const ears = listen();
  try {
    const a = await player('Aldric');
    assert.deepEqual(ears.lines, [], 'the first save, made by the tab that made the character, is judged as one');
    const j = await join(a);
    assert.equal(j.status, 200, 'the join lands');
    assert.equal((await put(a, j.body.lease, 2, freshSave({ name: 'Aldric', goldPieces: 120 }))).status, 200, 'and its save');
    const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
    assert.equal(out.door, 'measure', 'the checkout answers the door');
    assert.equal(row(a.character).lease_home, 1);
    skew += 5000;
    assert.equal((await join(a)).status, 200);
    assert.equal(row(a.character).lease_home, 0, "the tab took the home's lease");
    assert.deepEqual(ears.lines.map((l) => l.replace(/after \d+ s$/, 'after N s')), [
      `homes: ${a.character} joined by a tab`,
      `homes: ${a.character} saved by a tab at 2`,
      `homes: ${a.character} joined by a tab, its home's lease taken after N s`,
    ]);
    assert.ok(Number(/after (\d+) s$/.exec(ears.lines[2])?.[1]) >= 5, 'the seconds the home held it');
  } finally {
    ears.done();
  }
});

test("homes' door, refuse: a tab joins no character with a save and saves nothing past the first; the home keeps its lease and commits", async () => {
  const { join, put, vault, player, row } = await stood({ HOME_DOOR: 'refuse' });
  const ears = listen();
  try {
    const a = await player('Aldric');
    const made = row(a.character);
    const j = await join(a);
    assert.deepEqual([j.status, j.body?.error], [409, 'home'], 'the join is refused');
    assert.deepEqual(row(a.character), made, 'and takes nothing');
    const p = await put(a, made.lease, 2, freshSave({ name: 'Aldric', goldPieces: 999 }));
    assert.deepEqual([p.status, p.body?.error], [409, 'home'], "the making tab's lease saves nothing past the first");
    assert.equal(row(a.character).seq, 1);
    const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
    assert.equal(out.door, 'refuse');
    const held = row(a.character);
    assert.equal((await join(a)).status, 409);
    assert.deepEqual(row(a.character), held, "the home keeps its lease: no epoch counted, nothing taken");
    const entry = { player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq: out.seq + 1, save: JSON.stringify(freshSave({ name: 'Aldric', goldPieces: 130 })) };
    assert.equal((await vault(VAULT_COMMIT_PATH, { entries: [entry] })).body.results[0].ok, true, "the home's commit lands");
    assert.deepEqual(
      ears.lines,
      [
        `homes: ${a.character} join by a tab refused`,
        `homes: ${a.character} save by a tab refused at 2`,
        `homes: ${a.character} join by a tab refused`,
      ],
      'each refusal is said, so the digest counts the tries; the home commit is not',
    );
  } finally {
    ears.done();
  }
});

test("homes' door, refuse: a character with no save yet is joined, and its first save lands by a tab; the next is its home's", async () => {
  const { join, put, create, player } = await stood({ HOME_DOOR: 'refuse' });
  const ears = listen();
  try {
    const a = await player('Aldric');
    const made = await create(a, 'Brenna');
    assert.equal(made.status, 200, 'a new character is made by a tab');
    const j = await join(a, made.body.id);
    assert.equal(j.status, 200, 'and joined while it has no save: its first save is judged as one');
    assert.equal((await put(a, j.body.lease, 1, freshSave({ name: 'Brenna', characterId: made.body.id }), made.body.id)).status, 200, 'the first save lands');
    const next = await put(a, j.body.lease, 2, freshSave({ name: 'Brenna', goldPieces: 101 }), made.body.id);
    assert.deepEqual([next.status, next.body?.error], [409, 'home']);
    assert.deepEqual(ears.lines, [`homes: ${made.body.id} save by a tab refused at 2`]);
  } finally {
    ears.done();
  }
});

test("the home hands its page the door in ready, and logs once a socket what the page's device copy changed", async () => {
  const { player, relayEnv } = await stood({ HOME_DOOR: 'refuse' });
  const a = await player('Aldric');
  const ears = listen();
  try {
    const state = fakeState();
    const home = new Character(state, relayEnv);
    const ws = fakeSocket(state, a.character);
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
    const ready = ws.frames.find((f) => f.t === 'ready');
    assert.equal(ready?.door, 'refuse', "the checkout's door rides in ready");
    const stranger = fakeSocket(state, a.character);
    await home.webSocketMessage(stranger, JSON.stringify({ t: 'copy', g: ['gold'], kept: true }));
    assert.deepEqual(ears.lines, [], 'a socket that said no hello says no copy, while the home holds the character');
    await home.webSocketMessage(ws, JSON.stringify({ t: 'copy', g: ['items', 'gold', 'nonsense'], kept: false }));
    await home.webSocketMessage(ws, JSON.stringify({ t: 'copy', g: ['gold'], kept: true }));
    assert.deepEqual(ears.lines, [`own: ${a.character} device copy set aside: gold, items`], "once, in the groups' order, words it does not know dropped");
    const again = new Character(state, relayEnv);
    const ws2 = fakeSocket(state, a.character);
    await again.webSocketMessage(ws2, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await a.tok() }));
    assert.equal(ws2.frames.find((f) => f.t === 'ready')?.door, 'refuse', 'the door is kept with the record across a restart');
    await again.webSocketMessage(ws2, JSON.stringify({ t: 'copy', g: [], kept: true }));
    assert.equal(ears.lines.at(-1), `own: ${a.character} device copy played: no values`);
  } finally {
    ears.done();
  }
});

test("the trusted level: where homes run, a tab's save keeps it and a home's commit moves it; where none run, a tab's save moves it (mutants: the tab's level taken)", async () => {
  const seen = (/** @type {any} */ S, /** @type {string} */ id) =>
    S.env.DB._raw.prepare('SELECT level_seen FROM realm_characters WHERE id = ?').get(id).level_seen;
  const played = (/** @type {any} */ S, /** @type {any} */ who) =>
    S.env.DB._raw.prepare('UPDATE players SET played_s = ? WHERE id = ?').run(20 * LEVEL_RISE_S, who.id);
  const homed = await stood({ HOME_DOOR: 'measure' });
  const ears = listen();
  try {
    const a = await homed.player('Aldric');
    assert.equal(seen(homed.S, a.character), 1, 'the first save, a newborn');
    played(homed.S, a);
    const j = await homed.join(a);
    assert.equal((await homed.put(a, j.body.lease, 2, freshSave({ name: 'Aldric', level: 5 }))).status, 200);
    assert.equal(seen(homed.S, a.character), 1, "a tab's save around the home moves no level");
    const out = (await homed.vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
    const entry = { player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq: out.seq + 1, save: JSON.stringify(freshSave({ name: 'Aldric', level: 5 })) };
    assert.equal((await homed.vault(VAULT_COMMIT_PATH, { entries: [entry] })).body.results[0].ok, true);
    assert.equal(seen(homed.S, a.character), 5, "the home's commit does");
  } finally {
    ears.done();
  }
  const bare = await stood({ VAULT_KEY: '' });
  const b = await bare.player('Brynja');
  played(bare.S, b);
  const j = await bare.join(b);
  assert.equal((await bare.put(b, j.body.lease, 2, freshSave({ name: 'Brynja', level: 5 }))).status, 200);
  assert.equal(seen(bare.S, b.character), 5, 'with no home, the tab is the only writer');
});
