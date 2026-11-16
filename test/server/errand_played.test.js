// A sworn one's errand played under `claims on`: the page sends it abroad through its real home (test/homeHarness.mjs),
// which books it (server/src/homeErrand.js: its seed, the world's minute it is due), and at the return the real judge
// rolls the haul (game-server/src/errandRolls.js) and the page lays it (systems/revenant/errandServed.js): its gold paid
// by its slot, its pieces proved as they arrive. A cheating page is refused a haul never booked, one asked before it
// is due (kept, and paid then), another character's, a bigger purse, the same gold twice, its own roll's pieces, an
// errand for a sworn one its save does not hold, a third abroad, and a fresh seed by calling one back.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const _store = new Map();
globalThis.localStorage = /** @type {any} */ ({
  getItem: (/** @type {string} */ k) => (_store.has(k) ? _store.get(k) : null),
  setItem: (/** @type {string} */ k, /** @type {string} */ v) => void _store.set(k, String(v)),
  removeItem: (/** @type {string} */ k) => void _store.delete(k),
  clear: () => _store.clear(),
  key: (/** @type {number} */ i) => [..._store.keys()][i] ?? null,
  get length() {
    return _store.size;
  },
});

const { judgeSetup, judgeBody } = await import('../../game-server/src/actVerdict.js');
const { standHome, skew } = await import('../homeHarness.mjs');
const N = await import('../../src/systems/revenant/revenant.js');
const RC = await import('../../src/systems/revenant/revenantCompanions.js');
const E = await import('../../src/systems/revenant/revenantErrands.js');
const S = await import('../../src/systems/companionSlots.js');
const WT = await import('../../src/systems/worldTick.js');
const { setPref, _resetForTests } = await import('../../src/systems/uiPrefs.js');
const { MOBILE_TYPES: M } = await import('../../src/characters/mobile/mobileTypes.js');
const { setSpoilHome } = await import('../../src/systems/spoilHome.js');
const { setPackHome, packRead } = await import('../../src/systems/packWatch.js');
const { setGainHome } = await import('../../src/systems/gainGate.js');
const { errandServedReset } = await import('../../src/systems/revenant/errandServed.js');
const { errandRolledBody } = await import('../../game-server/src/errandRolls.js');
const { spoilBookHeld } = await import('../../server/src/homeSpoils.js');
const { errandRowOf, errandRows } = await import('../../src/net/realm/errandBook.js');
const { ERRAND_DAYS, ERRAND_MAX, ERRAND_VENTURE_KEYS, errandRoadMinutes } = await import('../../src/systems/revenant/errandRoad.js');
const { printOf } = await import('../../src/net/realm/pieceBook.js');
const { ONLINE_MINUTES_PER_MS } = await import('../../src/net/wire.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const DAY = 1440;
const T0 = DAY * 10;
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async (n = 60) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
/** The real clock moved on by `minutes` of the world's (the homes read it). @param {number} minutes */
const pass = (minutes) => {
  skew.ms += Math.ceil(minutes / ONLINE_MINUTES_PER_MS) + 1000;
};

/** The page's player, and a sworn one beside it, as the revenant law makes them. */
function sworn(me) {
  const r = N.revenantDeed(me, { mobileType: M.Orc, level: 6, champion: 'mighty', unquiet: true, health: 5, maxHealth: 50, team: 'Monster' }, 'fled', { mobileType: M.Orc, rolls: () => 0 });
  const s = N.revenantSpared(me, { revenant: { id: r.id } }, { state: 'with' });
  s.companion.loyalty = 60;
  return s;
}

/** A real home under `claims` with the real judge, its save holding the page's sworn, and the page over it. */
async function stand(claims = 'on', o = {}) {
  _resetForTests();
  setPref('lootRarity', true);
  WT.setSharedClock(null);
  N._resetRevenantForTests();
  RC._resetRetinueForTests();
  S._resetCompanionSlotsForTests();
  errandServedReset();
  _store.clear();
  S.registerCompanionCount('revenant', () => RC.revenantsWithYou().length);
  const me = { isPlayer: true, name: 'Aldric', characterId: 'char-errand', level: 12, health: 100, maxHealth: 100, items: [], goldPieces: 100 };
  RC.setRetinuePlayer(me);
  WT.setWorldMinutes(T0);
  const rs = [sworn(me), sworn(me), sworn(me)];
  const inSave = o.unsaved ? rs.slice(1) : rs;
  // a second home of the realm boots as the first did, before the judge stood behind them
  const judge = o.beside ? { JUDGE: o.beside.env.JUDGE, GS_JUDGE_KEY: o.beside.env.GS_JUDGE_KEY } : null;
  if (judge) delete o.beside.env.JUDGE;
  const H = await standHome(claims, o.beside ? {} : { level: 12, modData: { Revenant: { v: 1, list: inSave.map((r) => structuredClone(N.revenantById(r.id))), lastDay: null } } }, o.beside ? { beside: o.beside, name: 'Brenna' } : {});
  if (judge) Object.assign(o.beside.env, judge);
  Object.assign(H.env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  me.characterId = H.a.character;
  let q = 0;
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t, ms = 0) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
    for (const end = Date.now() + ms; !got() && Date.now() < end; ) await new Promise((r) => setTimeout(r, 5));
    return got();
  };
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const f = await ask({ t: 'pack', ...asks }, 'packed');
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
    gain: async (/** @type {any[]} */ cs, sp = 0) => {
      const f = await ask({ t: 'gain', cs, ...(sp > 0 ? { sp } : {}) }, 'gained');
      return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'timeout' };
    },
    spoil: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'spoil', ...word }, 'spoiled', 3_000);
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
    errand: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'errand', ...word }, 'errand');
      return f?.ok ? { ok: true, s: f.s, due: f.due, pl: f.pl, v: f.v } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  if (!o.bare) {
    setPackHome(session, me, { later: () => {} });
    setGainHome(session, me, { later: () => {} });
    setSpoilHome(session, claims);
    await packRead();
  }
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  const book = () => spoilBookHeld(H.home.held);
  return { H, me, rs, session, read, book, purse: () => H.home._goldHeld(H.home.held) };
}
const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
  errandServedReset();
};
const errandOf = (/** @type {any} */ r) => N.revenantById(r.id)?.companion?.errand ?? null;
/** The page's sworn one sent, and its booking taken up. @param {any} P @param {any} r */
async function send(P, r, place = 'HighRock', venture = 'plunder') {
  assert.equal(RC.sendOnErrand(r.id, place, venture, { now: T0, seed: 7 }), null);
  for (let n = 0; n < 200 && typeof errandOf(r)?.hid !== 'string'; n++) await settle(5);
  assert.equal(typeof errandOf(r)?.hid, 'string', 'the home booked it');
  return errandOf(r);
}

test('errand road: the home\'s copy of the places, ventures and the most abroad is the page\'s (mutants: a place\'s days moved; the Road share not read)', () => {
  assert.deepEqual(Object.fromEntries(E.ERRAND_PLACES.map((p) => [p.key, p.days])), ERRAND_DAYS);
  assert.deepEqual([...ERRAND_VENTURE_KEYS], E.VENTURE_KEYS);
  assert.equal(ERRAND_MAX, E.ERRAND.MAX);
  for (const p of E.ERRAND_PLACES)
    for (const road of [0, 0.1, 0.15]) {
      const e = E.newErrand({ id: 'x' }, p.key, 'plunder', 0, 1, 0);
      const sky = { odds: 0, haul: 0, road, bold: false };
      assert.equal(errandRoadMinutes(p.key, sky), Math.round(p.days * (1 - road) * DAY), p.key);
      if (road === 0) assert.equal(errandRoadMinutes(p.key, sky), e.until - e.at);
    }
});

test('errand played: an honest page sends a sworn one, its home books it, and at the due minute the server\'s haul is paid whole under claims on (mutants: the page draws its own; the seed is the page\'s; the gold slot is not kept)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on');
  const [r] = P.rs;
  const had = P.purse();
  const e = await send(P, r);
  const row = errandRowOf(P.book(), e.hid);
  assert.ok(row, 'the home keeps the booking');
  assert.equal(row[1], r.id);
  assert.notEqual(row[4], 7, 'the haul\'s seed is the home\'s, never the page\'s');
  assert.ok(row[5] > 0 && e.due === row[5], 'the page takes up the home\'s due');
  // home before it is due: the page asks, and the home keeps the ask; nothing is paid
  pass(DAY + 60);
  for (let n = 0; n < 400 && N.revenantById(r.id)?.companion?.state === 'errand'; n++) {
    await RC.revenantParty().wake(T0 + DAY + 60);
    await settle(5);
  }
  assert.notEqual(N.revenantById(r.id)?.companion?.state, 'errand', 'back from abroad');
  await P.read();
  await settle(200);
  const want = errandRolledBody({ p: 'errand', c: row[4], lv: 12, t: { pl: row[2], v: row[3], rid: row[1], sky: { odds: row[6][0], haul: row[6][1], road: row[6][2], bold: row[6][3] === 1 }, rec: N.revenantById(r.id) } }).body;
  assert.equal(want.ok, true);
  const gold = want.ls.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0);
  assert.ok(gold > 0);
  assert.equal(P.purse(), had + gold, 'the server\'s gold, paid');
  const pieces = want.ls.filter((p) => p.kind === 'item');
  for (const p of pieces) assert.ok(P.me.items.some((it) => printOf(it) === printOf(p.item)), `the page laid ${p.item.name}`);
  const save = JSON.parse(P.H.home.held.save);
  for (const p of pieces.filter((x) => !x.item.stackable)) assert.ok(save.items.some((it) => printOf(it) === printOf(p.item)), `the home holds ${p.item.name}`);
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.every((x) => !x.no), JSON.stringify(packed));
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k.startsWith('errand-') || k === 'cap' || k === 'purse' || k === 'deed-left'), JSON.stringify(P.H.home.held.flags));
  assert.equal(N.revenantById(r.id).companion.state, want.ls[0].won ? 'away' : 'resting', 'its fate the server\'s');
});

test('errand played: a cheating page is refused a haul never booked, one before it is due (kept, paid at due), a bigger purse, the gold twice, a bare errand coin and its own pieces (mutants: the due is not read; the row is not the home\'s; a slot pays twice)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on', { bare: true });
  const [r] = P.rs;
  const go = await P.session.errand({ a: 'go', r: r.id, pl: 'Skyrim', v: 'contract' });
  assert.equal(go.ok, true, JSON.stringify(go));
  // never booked: nothing
  assert.equal((await P.session.spoil({ p: 'errand', r: 'zzzzzzzzzz' })).why, 'none');
  // before it is due: the ask is kept, no answer, and no slot to claim
  const early = await P.session.spoil({ p: 'errand', r: go.s });
  assert.equal(early.ok, false);
  assert.equal(early.why, 'timeout', 'kept, not answered');
  const had = P.purse();
  const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), k: 'deed', ...c }]);
  assert.deepEqual((await claim(1, { key: 'errand', c: 900 })).rs.map((x) => x.c), [0], 'the old page\'s bare errand coin');
  assert.deepEqual((await claim(2, { c: 900 })).rs.map((x) => x.c), [0]);
  // at its due minute: paid what the server rolled, once
  pass(errandRoadMinutes('Skyrim', { road: 0 }) + 60);
  const back = await P.session.spoil({ p: 'errand', r: go.s });
  assert.equal(back.ok, true, JSON.stringify(back));
  assert.ok(back.ls.some((p) => p.kind === 'fate'), 'its fate told with the roll');
  const g = back.ls.find((p) => p.kind === 'gold');
  assert.ok(g?.key);
  assert.deepEqual((await claim(3, { key: g.key, c: g.gold * 40 })).rs.map((x) => x.c), [g.gold], 'a bigger purse: the roll\'s');
  assert.deepEqual((await claim(4, { key: g.key, c: g.gold })).rs.map((x) => x.c), [0], 'the gold twice: nothing');
  assert.equal(P.purse(), had + g.gold);
  // the same errand asked again: the one roll, its gold gone; never a second roll
  const again = await P.session.spoil({ p: 'errand', r: go.s });
  assert.ok(again.ok ? !again.ls.some((p) => p.kind === 'gold') : again.why === 'spent', JSON.stringify(again));
  // a piece the page made better than the roll's: refused
  const piece = back.ls.find((p) => p.kind === 'item' && !p.item.stackable)?.item;
  if (piece) assert.equal((await P.session.pack({ as: [{ i: id(10), k: 'find', it: { ...piece, value: piece.value * 50 } }] })).rs[0].no, 'source');
});

test('errand played: the home books only a sworn one its save holds, at most two abroad, keeps a recalled seed, and another character\'s errand is none of its (mutants: the save is not read; the most is not counted; a recall draws a new seed)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('on', { bare: true, unsaved: true });
  const [ghost, a, b] = P.rs;
  assert.equal((await P.session.errand({ a: 'go', r: ghost.id, pl: 'HighRock', v: 'plunder' })).why, 'none', 'not in the save');
  assert.equal((await P.session.errand({ a: 'go', r: 'nobody-at-all', pl: 'HighRock', v: 'plunder' })).why, 'none');
  assert.equal((await P.session.errand({ a: 'go', r: a.id, pl: 'Atlantis', v: 'plunder' })).why, 'shape');
  const one = await P.session.errand({ a: 'go', r: a.id, pl: 'HighRock', v: 'plunder' });
  assert.equal(one.ok, true);
  // the same sworn one again: its own booking, never a second
  const same = await P.session.errand({ a: 'go', r: a.id, pl: 'BlackMarsh', v: 'forage' });
  assert.deepEqual([same.s, same.due, same.pl], [one.s, one.due, 'HighRock']);
  const seed = errandRowOf(P.book(), one.s)[4];
  // called back and sent again: the same seed
  assert.equal((await P.session.errand({ a: 'call', r: a.id })).ok, true);
  assert.equal(errandRows(P.book()).length, 0);
  const re = await P.session.errand({ a: 'go', r: a.id, pl: 'Imperial', v: 'plunder' });
  assert.equal(errandRowOf(P.book(), re.s)[4], seed, 'a recall draws no new haul');
  assert.equal((await P.session.errand({ a: 'go', r: b.id, pl: 'HighRock', v: 'plunder' })).ok, true);
  const more = sworn(P.me);
  const save = JSON.parse(P.H.home.held.save);
  save.modData.Revenant.list.push(structuredClone(N.revenantById(more.id)));
  await P.H.checkpoint(save);
  assert.equal((await P.session.errand({ a: 'go', r: more.id, pl: 'HighRock', v: 'plunder' })).why, 'most');
  // another character of the realm asks this one's errand: none of its
  const Q = await stand('on', { bare: true, beside: P.H });
  assert.equal((await Q.session.spoil({ p: 'errand', r: re.s })).why, 'none');
});

test('errand played: under claims log an early ask is refused and counted, and the page draws its own (mutants: log refuses nothing)', { skip }, async (t) => {
  t.after(after);
  const P = await stand('log', { bare: true });
  const go = await P.session.errand({ a: 'go', r: P.rs[0].id, pl: 'HighRock', v: 'plunder' });
  assert.equal(go.ok, true);
  assert.equal((await P.session.spoil({ p: 'errand', r: go.s })).why, 'off');
  assert.ok((P.H.home.held.flags ?? {})['log-errand-early'] >= 1, JSON.stringify(P.H.home.held.flags));
});
