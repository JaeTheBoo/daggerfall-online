// The page's side of the gain door (src/systems/gainGate.js) against the real home: gold shows at once, the home's
// answer swaps the page's count for the coin it paid, and a save never holds gold with no answer. Over the real vault
// and account service, with the home's object state and the socket faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../../server/src/characterHome.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { addGoldPieces, goldEarned } from '../../src/systems/inventory.js';
import { setGainHome, gainPending, toldWhile, questGold, coinTaken, goldRead, goldPlaced, TOLD } from '../../src/systems/gainGate.js';
import { questBookSeeded, questTaken } from '../../src/net/realm/questBook.js';
import { realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-gate-pins';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;
const tick = () => new Promise((r) => setTimeout(r, 0));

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

/**
 * A home with one character, and a page over it: the player entity, and a session whose `gain` goes to the home and
 * whose frames place the home's changes on the entity, as realmHome.js does. `down` drops the frames while it is set.
 */
async function stood(claims) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const env = { CHAR_HOME: 'on', VAULT_KEY: KEY, IDENTITY_PUBLIC_KEY: pub, ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) }, ...(claims ? { CLAIMS: claims } : {}) };
  const a = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', goldPieces: 100 }) });
  skew += 1000;
  const tok = (await S.call('/v1/auth/token', { character: a.character, home: true }, a.secret)).body.token;
  const state = fakeState();
  const home = new Character(state, env);
  const entity = { goldPieces: 100, items: [], skillUses: [], skills: [] };
  const page = { ca: 0, down: false, sent: 0, n: 0, q: 0 };
  /** @type {Map<number, (f: any) => void>} */
  const waits = new Map();
  let att = { id: a.character, hello: false };
  const ws = {
    frames: [],
    closed: null,
    send: (s) => {
      const f = JSON.parse(s);
      ws.frames.push(f);
      if (page.down) return;
      const own = f.t === 'own' ? f : f.own;
      if (own && Number.isSafeInteger(own.n) && own.n > page.ca) {
        placeChange(entity, own);
        goldPlaced((own.c ?? 0) + (own.p ?? 0));
        page.ca = own.n;
      }
      if (f.t === 'gained') waits.get(f.q)?.(f);
    },
    close: () => {},
    serializeAttachment: (v) => {
      att = structuredClone(v);
    },
    deserializeAttachment: () => att,
  };
  state.sockets.push(ws);
  await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok }));
  assert.ok(home.held, 'the home holds him');
  page.ca = ws.frames.find((f) => f.t === 'ready')?.tn ?? 0;
  const session = {
    gain: (cs, sp = 0) => {
      if (page.down) return Promise.resolve({ ok: false, why: 'offline' });
      const q = ++page.q;
      page.sent += 1;
      return new Promise((resolve) => {
        waits.set(q, (f) => resolve(f.ok ? { ok: true, rs: f.rs } : { ok: false, why: f.why }));
        void home.webSocketMessage(ws, JSON.stringify({ t: 'gain', q, cs, ...(sp > 0 ? { sp } : {}) }));
      });
    },
  };
  /** @type {(() => void)[]} */
  const timers = [];
  setGainHome(session, entity, { later: (fn) => timers.push(fn) });
  /** The page's save as save.js writes its purse, sent as a checkpoint; answers the home's save after. */
  const checkpoint = async (over = {}) => {
    const text = JSON.stringify({ ...JSON.parse(home.held.save), goldPieces: Math.max(0, entity.goldPieces - gainPending(entity)), items: entity.items, ...over });
    await home.webSocketMessage(ws, JSON.stringify({ t: 'ck', n: ++page.n, ca: page.ca, i: 0, of: 1, d: text }));
    const last = ws.frames.filter((f) => f.t === 'ckd' || f.t === 'no').at(-1);
    assert.equal(last.t, 'ckd', JSON.stringify(last));
    return JSON.parse(home.held.save);
  };
  const settled = async () => {
    for (let n = 0; n < 50 && (gainPending(entity) > 0 || home.work !== home.work); n++) await tick();
    for (let n = 0; n < 5; n++) await tick();
  };
  return { home, entity, page, ws, timers, checkpoint, settled };
}

test('gain gate: gold shows at once, the home\'s answer leaves exactly what it paid, and the save agrees', async () => {
  const { home, entity, checkpoint, settled } = await stood('on');
  addGoldPieces(entity, 30, 'pick');
  assert.equal(entity.goldPieces, 130, 'shown before any answer');
  assert.equal(gainPending(entity), 30);
  await settled();
  assert.deepEqual([entity.goldPieces, gainPending(entity)], [130, 0], 'the home paid it all');
  // past the small kind's cap the home pays the cap, and the purse says so within the answer
  addGoldPieces(entity, 500, 'pick');
  assert.equal(entity.goldPieces, 630);
  await settled();
  assert.equal(entity.goldPieces, 280, 'cut to what the home paid');
  // a source nobody named is the page's word alone: shown, and taken off at the answer
  addGoldPieces(entity, 20);
  assert.equal(entity.goldPieces, 300);
  await settled();
  assert.equal(entity.goldPieces, 280, 'paid nothing');
  const save = await checkpoint();
  assert.equal(save.goldPieces, 280);
  assert.equal(home.held.flags?.purse, undefined, 'the purse agrees with the home');
  assert.equal(home.held.flags?.cap, 2);
});

test('gain gate: several gains of one tick go in one frame; gold out, another entity\'s gold and gold the server told are not claimed', async () => {
  const { entity, page, settled } = await stood('on');
  addGoldPieces(entity, 5, 'pick');
  addGoldPieces(entity, 6, 'pick');
  addGoldPieces(entity, 7, 'pick');
  addGoldPieces(entity, -4);
  addGoldPieces({ goldPieces: 0 }, 99);
  addGoldPieces(entity, 1000, TOLD);
  toldWhile(() => addGoldPieces(entity, 200));
  assert.equal(gainPending(entity), 18);
  await settled();
  assert.equal(page.sent, 1, 'one frame');
  assert.equal(entity.goldPieces, 100 + 18 - 4 + 1000 + 200);
});

test('gain gate: a save made before the answer leaves the gold out, and the home places it once', async () => {
  const { home, entity, page, ws, checkpoint, settled } = await stood('on');
  addGoldPieces(entity, 40, 'pick');
  // the claim and the checkpoint go before any answer is read: the save holds 100, and the page's `ca` is behind
  const sent = JSON.stringify({ ...JSON.parse(home.held.save), goldPieces: entity.goldPieces - gainPending(entity) });
  assert.equal(JSON.parse(sent).goldPieces, 100);
  await settled();
  await home.webSocketMessage(ws, JSON.stringify({ t: 'ck', n: 9, ca: page.ca - 1, i: 0, of: 1, d: sent }));
  assert.equal(JSON.parse(home.held.save).goldPieces, 140, 'placed by the home, once');
  assert.equal(home.held.flags ?? null, null, 'and no rule spoke');
  assert.equal(entity.goldPieces, 140);
  assert.equal((await checkpoint()).goldPieces, 140);
});

test('gain gate: a frame that never went is asked again by the same ids and paid once', async () => {
  const { entity, page, timers, settled } = await stood('on');
  page.down = true;
  addGoldPieces(entity, 25, 'pick');
  await settled();
  assert.deepEqual([entity.goldPieces, gainPending(entity), timers.length], [125, 25, 1], 'shown, waiting, and a retry set');
  page.down = false;
  timers.shift()();
  await settled();
  assert.deepEqual([entity.goldPieces, gainPending(entity)], [125, 0]);
  assert.equal(page.sent, 1);
});

test('gain gate: a named source is paid to its own cap, and a soft kind\'s gold stands until the save settles it', async () => {
  const { home, entity, checkpoint, settled } = await stood('on');
  // a quest's gold names the item that pays it, and the home pays it out of the quest's take (questBook.js)
  const key = 'S0000008|0|totemReward1';
  // a script that names no foe, taken long enough ago for its steps (questBook.js questStepsSeen)
  home.held.heldClock = { ...home.held.heldClock, seconds: 1000, qb: questTaken(questBookSeeded(null, () => '00000000000000aa'), { s: 'S0000008', n: 0, at: 0, gold: { totemReward1: 25_000 } }) };
  assert.deepEqual(questGold(25_000, key), { kind: 'quest', key });
  assert.deepEqual(coinTaken({ questKey: key }), { kind: 'quest', key }, 'a reward taken off its pile is the quest\'s too');
  assert.equal(coinTaken({ stackCount: 5 }), 'take');
  assert.equal(questGold(25_000, { resources: new Map([['a', { daggerfallUnityItem: { questKey: key } }]]) }).key, 'S0000008|0|*', 'a quest names its gold as a whole');
  assert.equal(questGold(900, null), 'quest');
  addGoldPieces(entity, 25_000, questGold(25_000, key));
  await settled();
  assert.equal(entity.goldPieces, 25_100, 'a script\'s own large purse is paid whole');
  addGoldPieces(entity, 25_000, questGold(25_000, key));
  assert.equal(entity.goldPieces, 50_100, 'shown');
  await settled();
  assert.equal(entity.goldPieces, 25_100, 'and what its take does not hold is taken off: what was minted, and no more');
  addGoldPieces(entity, 900, questGold(900, null));
  await settled();
  assert.equal(entity.goldPieces, 25_100, 'gold that names no quest is paid nothing');
  assert.deepEqual(home.held.flags, { cap: 2 });
  // a pile taken: within the cap the home gives the purse room, and the save keeps it
  addGoldPieces(entity, 2500, 'take');
  await settled();
  assert.equal(entity.goldPieces, 27_600);
  assert.equal((await checkpoint()).goldPieces, 27_600);
  assert.deepEqual(home.held.flags, { cap: 2 }, 'no rule spoke of the pile');
  // past the cap the gold still shows, and the save cuts what no room covers
  addGoldPieces(entity, 9000, 'take');
  await settled();
  assert.equal(entity.goldPieces, 36_600, 'shown until the save');
  assert.equal((await checkpoint()).goldPieces, 27_600 + 3000, 'the cap at level 1 is 3000');
  assert.equal(entity.goldPieces, 30_600);
  assert.deepEqual(home.held.flags, { cap: 3, purse: 1 });
});

test('gain gate: quest gold asked before its kill is asked once, comes off, and the home\'s change pays it when the kill comes', async () => {
  const { home, entity, page, timers, checkpoint, settled } = await stood('on');
  const key = 'M0B00Y16|0|_gold_';
  const steps = { _gold_: [['k16']] };
  home.held.heldClock = { ...home.held.heldClock, qb: questTaken(questBookSeeded(null, () => '00000000000000aa'), { s: 'M0B00Y16', n: 0, at: 0, gold: { _gold_: 400 }, steps }) };
  addGoldPieces(entity, 400, questGold(400, key));
  await settled();
  assert.deepEqual([entity.goldPieces, gainPending(entity), timers.length, page.sent], [100, 0, 0, 1], 'kept by the home: no ask again');
  await home._events('f'.repeat(16), [{ s: 1, ci: home.held.id, k: 'kill', t: 16, l: 9 }]);
  assert.equal(entity.goldPieces, 500, 'paid by the home\'s change on the kill');
  assert.equal(page.sent, 1);
  assert.equal((await checkpoint()).goldPieces, 500);
});

test('gain gate: gold paid out is told to the home as it goes, beside a gain of the same moment, and a change the home told is no payment', async () => {
  const { home, entity, checkpoint, settled } = await stood('on');
  assert.equal(goldRead(), 0, 'the first read only takes the purse as it stands');
  entity.goldPieces -= 30;
  assert.equal(goldRead(), 30);
  await settled();
  assert.equal(home._goldHeld(home.held), 70, 'the home\'s count is the purse');
  // a gain and a payment in the same moment: the payment is still seen
  addGoldPieces(entity, 20, 'pick');
  entity.goldPieces -= 15;
  assert.equal(goldRead(), 15);
  await settled();
  assert.deepEqual([entity.goldPieces, home._goldHeld(home.held)], [75, 75]);
  // the home's own change (the quest's coin told, the page's count taken off) was no payment
  assert.equal(goldRead(), 0);
  assert.equal((await checkpoint()).goldPieces, 75);
  assert.equal(home.held.flags ?? null, null, 'and the save agrees, with nothing said');
});

test('gain gate: with the door off the gold stands as written; under log every claim is paid whole', async () => {
  const off = await stood(null);
  addGoldPieces(off.entity, 500);
  await off.settled();
  assert.deepEqual([off.entity.goldPieces, gainPending(off.entity)], [600, 0]);
  assert.equal((await off.checkpoint()).goldPieces, 600, 'no rule is held');
  const log = await stood('log');
  addGoldPieces(log.entity, 500);
  await log.settled();
  assert.equal(log.entity.goldPieces, 600);
  assert.equal((await log.checkpoint()).goldPieces, 600);
  assert.deepEqual(log.home.held.flags, { 'log-cap': 1 });
});

test('purse check: a rise the home did not pay is cut where the rules are held and only counted where they are watched; a fall and coin turned to paper pass', async () => {
  const on = await stood('on');
  on.entity.goldPieces += 5000;
  const cutSave = await on.checkpoint();
  assert.equal(cutSave.goldPieces, 100, 'the home\'s save holds none of it');
  assert.equal(on.entity.goldPieces, 100, 'and the page is told to take it off');
  assert.deepEqual(on.home.held.flags, { purse: 1 });
  on.entity.goldPieces -= 60;
  assert.equal((await on.checkpoint()).goldPieces, 40, 'a fall passes');
  on.entity.goldPieces -= 30;
  on.entity.items = [realmLetterOfCredit(30)];
  const paper = await on.checkpoint();
  assert.deepEqual([paper.goldPieces, paper.items.length, on.home.held.flags], [10, 1, { purse: 1 }], 'coin turned to paper is no rise');
  // gold that fell may come back for a while with no claim: an undone payment; later it may not
  on.entity.goldPieces += 60;
  assert.equal((await on.checkpoint()).goldPieces, 70, 'the sixty that fell came back');
  assert.deepEqual(on.home.held.flags, { purse: 1 }, 'and no rule spoke');
  on.entity.goldPieces += 1;
  assert.equal((await on.checkpoint()).goldPieces, 70, 'one more than fell is cut');
  assert.deepEqual(on.home.held.flags, { purse: 2 });
  const log = await stood('log');
  log.entity.goldPieces += 5000;
  assert.equal((await log.checkpoint()).goldPieces, 5100, 'kept');
  assert.deepEqual(log.home.held.flags, { 'log-purse': 1 });
  const off = await stood(null);
  off.entity.goldPieces += 5000;
  assert.equal((await off.checkpoint()).goldPieces, 5100);
  assert.equal(off.home.held.flags ?? null, null, 'the door off counts nothing');
});

test('gain gate: the count the page wrote comes off the whole purse, coin first and then the letter it was written as', async () => {
  // a sale by a seller too heavy for coin is written as a letter; the home pays the sale itself and answers the claim
  // with the mark that takes the page's count off, so the count comes off the letter where the coin does not hold it
  const answers = [];
  const session = { gain: async (cs) => (answers.push(cs), { ok: true, rs: cs.map((c) => ({ i: c.i, c: 0, pv: 1 })) }) };
  const entity = { goldPieces: 10, items: [], skillUses: [] };
  setGainHome(session, entity);
  goldEarned(entity, 500, 'sale');
  assert.deepEqual([entity.goldPieces, entity.items.map((it) => it.value)], [10, [500]], 'shown at once, as a letter');
  await tick();
  await tick();
  assert.deepEqual(answers.map((cs) => cs.map((c) => [c.k, c.c])), [[['sale', 500]]]);
  assert.deepEqual([entity.goldPieces, entity.items.map((it) => it.value)], [0, [10]], 'all 500 came off: 10 in coin, 490 off the letter');
  assert.equal(goldRead(), 0, 'and none of it reads as gold paid out');
  // with coin enough, the coin alone answers
  entity.goldPieces = 800;
  goldRead();
  goldEarned(entity, 300, 'sale');
  await tick();
  await tick();
  assert.deepEqual([entity.goldPieces, entity.items.map((it) => it.value)], [500, [300, 10]]);
  setGainHome(null);
});
