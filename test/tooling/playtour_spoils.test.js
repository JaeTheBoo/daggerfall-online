// The play tour, a boss's spoils under `claims on`: the relay mints its receipt as it does at a kill, a page hands it
// to its real home (test/homeHarness.mjs) through the page's own spoils door (systems/spoilHome.js), the real judge
// rolls them at the level the home holds, and the page's own pool, pack watch and gain door take them in. An honest
// page keeps every piece and coin the server rolled; a cheating page that names a bigger purse, its own pieces, its
// own level, the same receipt twice, another account's receipt or a forged one is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { standHome } from '../homeHarness.mjs';
import { mintReceipt } from '../../src/net/gate/gateReceipt.js';
import { mintRaidReceipt } from '../../src/net/raid/raidReceipt.js';
import { mintStaffReceipt } from '../../src/net/staffEvent/staffEventReceipt.js';
import { mintDragonReceipt } from '../../src/net/dragon/dragonReceipt.js';
import { mintSerpentReceipt } from '../../src/net/serpent/serpentReceipt.js';
import { mintSdReceipt } from '../../src/net/superDungeon/sdReceipt.js';
import { mintStarReceipt } from '../../src/net/starfall/starReceipt.js';
import { mintKetchReceipt, readKetchReceipt } from '../../src/net/ketch/ketchReceipt.js';
import { createKetchShares } from '../../src/scenes/ketch/ketchShares.js';
import { ketchSpoilsList } from '../../src/systems/ketch/ketchSpoils.js';
import { createSpoilsPool } from '../../src/scenes/spoilsPool.js';
import { gateSpoilsList } from '../../src/systems/gate/gateSpoils.js';
import { raidSpoilsList } from '../../src/systems/raidSpoils.js';
import { staffSpoilsList } from '../../src/systems/staffEventSpoils.js';
import { dragonSpoilsList } from '../../src/systems/dragon/dragonSpoils.js';
import { serpentSpoilsList } from '../../src/systems/serpent/serpentSpoils.js';
import { sdSpoilsList } from '../../src/systems/superDungeon/sdSpoils.js';
import { starSpoilsList } from '../../src/systems/starfall/starSpoils.js';
import { setSpoilHome, servedGrant, spoilGold, spoilsNow } from '../../src/systems/spoilHome.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setGainHome } from '../../src/systems/gainGate.js';
import { addGoldPieces, addItem } from '../../src/systems/inventory.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { spoilBookHeld } from '../../server/src/homeSpoils.js';

const { subtle } = globalThis.crypto;
const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const RELAY_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', pair.privateKey))).toString('base64');
const stranger = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
const nowS = () => Math.floor(Date.now() / 1000);
const id = (n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** Waits, a turn at a time, until `fn` holds or `ms` pass: for what the page sets going and does not wait on. */
const until = async (/** @type {() => boolean} */ fn, ms = 5_000) => {
  const end = Date.now() + ms;
  while (!fn() && Date.now() < end) await new Promise((r) => setTimeout(r, 5));
  return fn();
};

/** The relay's own mints, as it signs each pool's receipt at a kill. */
const MINT = {
  gate: (s, o = {}) => mintReceipt({ d: 41, b: 'tithe', s, c: 0x5eed01, x: 'dealt', l: 30, ...o }, o.key ?? pair.privateKey, { subtle, nowS: nowS() }),
  raid: (s, o = {}) => mintRaidReceipt({ w: '17:4:41', s, c: 0x5eed02, y: 1, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  staff: (s, o = {}) => mintStaffReceipt({ v: 'ev00000001', s, c: 0x5eed03, r: 2, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  dragon: (s, o = {}) => mintDragonReceipt({ q: 3, p: 1, b: 0, s, c: 0x5eed04, x: 'dealt', l: 30, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  serpent: (s, o = {}) => mintSerpentReceipt({ d: 41, b: 'sethrakul', s, c: 0x5eed05, x: 'dealt', h: 2, l: 30, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  sd: (s, o = {}) => mintSdReceipt({ d: 7, s, c: 0x5eed06, x: 'dealt', l: 30, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  star: (s, o = {}) => mintStarReceipt({ n: 12, k: 1, s, c: 0x5eed07, l: 30, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
  ketch: (s, o = {}) => mintKetchReceipt({ d: 9, o: 'a1b2c3d4e5f60718', s, c: 0x5eed08, x: 'dealt', l: 30, ...o }, pair.privateKey, { subtle, nowS: nowS() }),
};

/**
 * A real home under `claims`, the real judge behind it, the relay's key in its environment, and a page over it: the
 * page's own pack watch and gain door, a pool that takes the spoils into the page's pack, and the spoils door.
 * @param {string} claims @param {Record<string, unknown>} [save]
 */
async function stand(claims = 'on', save = {}) {
  const H = await standHome(claims, save);
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const held = JSON.parse(H.home.held.save);
  const entity = { name: held.name, level: held.level ?? 1, items: structuredClone(held.items ?? []), wagonItems: [], bagItems: [], goldPieces: held.goldPieces ?? 0, characterId: H.a.character };
  let q = 0;
  /** one frame to the home, answered by the frame of kind `t` with its number */
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    return H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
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
      const f = await ask({ t: 'spoil', ...word }, 'spoiled');
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  setGainHome(session, entity, { later: () => {} });
  setSpoilHome(session);
  await packRead();
  const take = (/** @type {any} */ p) => {
    if (p.kind === 'gold') addGoldPieces(entity, p.gold, spoilGold(p));
    else if (p.item) addItem(entity.items, p.item);
  };
  const pool = createSpoilsPool({ ray: () => null, now: () => Date.now(), take, who: () => H.a.character });
  /** What the page took into its pack, laid in at the home: the watch's read, then the gold's answers. */
  const read = async () => {
    await settle();
    await packRead();
    await settle();
  };
  return { H, entity, session, pool, take, read, player: H.home.held.player, purse: () => H.home._goldHeld(H.home.held) };
}

const after = () => {
  setPackHome(null);
  setGainHome(null);
  setSpoilHome(null);
};

test('spoils played: an honest page shows the server\'s roll of a gate receipt at its home\'s level, and keeps every piece and coin of it under claims on (mutants: the page rolls its own; a piece arrives unproved; the gold is refused)', async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await MINT.gate(P.player);
  const had = P.purse();
  // the page's own grant through its door: the server's list, rolled at the home's level (1), never the receipt's 30
  assert.equal(await servedGrant(P.pool, 'gate', r, { day: 41, seed: 0x5eed01, level: 30, acct: P.player, claims: { x: 'dealt' } }), true);
  const shown = gateSpoilsList(0x5eed01, 1, { x: 'dealt' });
  const items = P.entity.items.filter((it) => shown.some((p) => p.kind === 'item' && printOf(p.item) === printOf(it)));
  assert.equal(items.length, shown.filter((p) => p.kind === 'item').length, 'every piece of the level-1 roll is in the pack');
  await P.read();
  // the home took every piece in, each under its own id, and paid the gold out of the roll
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length >= 1 && packed.every((x) => !x.no), JSON.stringify(packed));
  const gold = shown.find((p) => p.kind === 'gold').gold;
  assert.equal(P.purse(), had + gold, 'the roll\'s gold, paid');
  const save = JSON.parse(P.H.home.held.save);
  for (const p of shown.filter((x) => x.kind === 'item' && !x.item.stackable && x.item.templateIndex !== 570))
    assert.ok(save.items.some((it) => printOf(it) === printOf(p.item)), `the home's save holds ${p.item.name}`);
  // and a checkpoint of the page's pack keeps them all
  const kept = await P.H.checkpoint({ ...save, items: P.entity.items, goldPieces: P.entity.goldPieces });
  assert.equal(kept.items.filter((it) => items.some((x) => printOf(x) === printOf(it))).length, items.length);
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k === 'cap'), JSON.stringify(P.H.home.held.flags));
});

test('spoils played: a cheating page is refused its bigger purse, its own pieces and level, a second take, another\'s receipt and a forged one (mutants: the account is not checked; a slot pays twice; the signature is not read)', async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await MINT.gate(P.player);
  const spoil = await P.session.spoil({ p: 'gate', r });
  assert.equal(spoil.ok, true, JSON.stringify(spoil));
  const gold = spoil.ls.find((p) => p.kind === 'gold');
  const had = P.purse();
  // the purse its own roll at the receipt's level would hold, under the roll's own key: paid only what the server
  // rolled at the home's level, then nothing; a purse with no key: nothing
  const own30 = gateSpoilsList(0x5eed01, 30, { x: 'dealt' }).find((p) => p.kind === 'gold').gold;
  assert.ok(own30 > gold.gold);
  const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), k: 'spoil', ...c }]);
  assert.deepEqual((await claim(1, { key: gold.key, c: own30 })).rs.map((x) => x.c), [gold.gold]);
  assert.deepEqual((await claim(2, { key: gold.key, c: gold.gold })).rs.map((x) => x.c), [0]);
  // a purse with no key, or a key of its own making: nothing
  assert.deepEqual((await claim(3, { c: 5_000 })).rs.map((x) => x.c), [0]);
  assert.deepEqual((await claim(4, { key: 'zzzz.0', c: 5_000 })).rs.map((x) => x.c), [0]);
  assert.equal(P.purse(), had + gold.gold);
  // pieces of its own roll, on a seed of its own: none of it is the server's, and none arrives
  const served = new Set(spoil.ls.filter((x) => x.item).map((x) => printOf(x.item)));
  const own = gateSpoilsList(0x0badf00d, 30, { x: 'dealt' }).filter((p) => p.kind === 'item' && !p.item.stackable && !served.has(printOf(p.item)));
  assert.ok(own.length >= 3);
  const at = (/** @type {number} */ n, /** @type {any} */ it) => P.session.pack({ as: [{ i: id(n), k: 'find', it }] });
  for (const [n, p] of own.entries()) assert.equal((await at(10 + n, p.item)).rs[0].no, 'source', p.item.name);
  // a server piece made better on the page: refused; the server's piece itself: taken once, a second copy refused
  const piece = spoil.ls.find((p) => p.kind === 'item' && !p.item.stackable).item;
  assert.equal((await at(20, { ...piece, value: piece.value * 50 })).rs[0].no, 'source');
  assert.ok((await at(21, piece)).rs[0].uid);
  assert.equal((await at(22, structuredClone(piece))).rs[0].no, 'source');
  // the same receipt asked again: what is left of the one roll, never a second roll
  const again = await P.session.spoil({ p: 'gate', r });
  assert.ok(again.ok && again.ls.length === spoil.ls.length - 2, JSON.stringify(again.ls.map((p) => p.kind)));
  assert.ok(!again.ls.some((p) => p.kind === 'gold'));
  // another account's receipt, a receipt with its level changed, one signed by another key, one unsigned
  assert.equal((await P.session.spoil({ p: 'gate', r: await MINT.gate('someone-else-entirely') })).why, 'acct');
  const [v, body, sig] = r.split('.');
  const claims = JSON.parse(Buffer.from(body, 'base64url').toString());
  const raised = Buffer.from(JSON.stringify({ ...claims, l: 60, c: 7 })).toString('base64url');
  assert.equal((await P.session.spoil({ p: 'gate', r: `${v}.${raised}.${sig}` })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'gate', r: await MINT.gate(P.player, { key: stranger.privateKey }) })).why, 'sign');
  assert.equal((await P.session.spoil({ p: 'gate', r: `${v}.${body}.` })).why, 'sign');
  // a receipt of one pool handed as another's
  assert.equal((await P.session.spoil({ p: 'raid', r })).why, 'sign');
});

/** Each pool's own roll of its minted receipt (MINT) at `lv`: what the server rolls, and what a page would roll itself. */
const ROLLED = {
  raid: (/** @type {number} */ lv) => raidSpoilsList(0x5eed02, lv, 1, false),
  staff: (/** @type {number} */ lv) => staffSpoilsList(0x5eed03, lv, 2),
  dragon: (/** @type {number} */ lv) => dragonSpoilsList(0x5eed04, lv, 'dealt'),
  serpent: (/** @type {number} */ lv) => serpentSpoilsList(0x5eed05, lv, 'dealt'),
  sd: (/** @type {number} */ lv) => sdSpoilsList(0x5eed06, lv),
  star: (/** @type {number} */ lv) => starSpoilsList(0x5eed07, lv, 12, 1),
};

test("spoils played, every pool: a town's thanks, a staff event's, a dragon's, a serpent's, the Hour's and a star's are the server's roll at the home's level, kept whole (mutants: a pool's roll is the page's; the raid's held town is dropped)", async (t) => {
  t.after(after);
  const P = await stand('on', { level: 12 });
  for (const [name, rolled] of Object.entries(ROLLED)) {
    const r = await MINT[/** @type {keyof typeof MINT} */ (name)](P.player);
    const had = P.purse();
    const before = P.entity.items.length;
    // the page's own roll is at the receipt's level (30); the server's at the home's (12), the receipt's cap above it
    assert.equal(await servedGrant(P.pool, name, r, { day: name, roll: () => rolled(30), acct: P.player }), true, name);
    const shown = rolled(12);
    const items = shown.filter((p) => p.kind === 'item');
    assert.deepEqual(P.entity.items.slice(before).map((it) => printOf(it)), items.map((p) => printOf(p.item)), `${name}: the server's pieces`);
    await P.read();
    const gold = shown.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0);
    assert.equal(P.purse(), had + gold, `${name}: the server's gold`);
    const save = JSON.parse(P.H.home.held.save);
    for (const p of items.filter((x) => !x.item.stackable)) assert.ok(save.items.some((it) => printOf(it) === printOf(p.item)), `${name}: the home holds ${p.item.name}`);
  }
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.every((x) => !x.no), JSON.stringify(packed.filter((x) => x.no)));
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('item-') || k === 'cap' || k.startsWith('spoil-')), JSON.stringify(P.H.home.held.flags));
  // every receipt booked, none rolled twice: asked again, each answers only what is left of its one roll
  const book = spoilBookHeld(P.H.home.held);
  assert.equal((book?.o?.length ?? 0) + (book?.d?.length ?? 0), Object.keys(ROLLED).length);
});

test("spoils played, a frame that cannot wait: nothing shows while the home is asked, then the server's roll (mutants: the page's own shows meanwhile)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await MINT.gate(P.player);
  const local = () => gateSpoilsList(0x5eed01, 30, { x: 'dealt' });
  assert.equal(spoilsNow('gate', r, local), undefined);
  await settle();
  const roll = spoilsNow('gate', r, local);
  assert.equal(typeof roll, 'function');
  assert.deepEqual(roll().map((p) => p.gold ?? printOf(p.item)), gateSpoilsList(0x5eed01, 1, { x: 'dealt' }).map((p) => p.gold ?? printOf(p.item)));
  // a receipt the home refuses shows nothing at all, never the page's own
  const theirs = await MINT.gate('someone-else-entirely');
  spoilsNow('gate', theirs, local);
  await settle();
  assert.equal(spoilsNow('gate', theirs, local), null);
});

test("spoils played, the sky ketch: a share the hold paid is the server's roll, off the ship and from the chest alike, and a share of another's is nothing (mutants: the share keeps no receipt; the chest spills the page's own)", async (t) => {
  t.after(after);
  const P = await stand('on', { level: 12 });
  let aboard = false;
  const store = new Map();
  const shares = createKetchShares({ store: { get: (k) => store.get(k), set: (k, v) => store.set(k, v) }, pool: P.pool, level: () => 12, me: () => P.player, aboard: () => aboard });
  // off the ship: the share goes into the pack as the hold pays it
  const r = await MINT.ketch(P.player);
  const had = P.purse();
  assert.equal(shares.paid(/** @type {any} */ (readKetchReceipt(r)), r), true);
  await until(() => shares.owed().length === 0);
  const shown = ketchSpoilsList(0x5eed08, 12);
  const items = shown.filter((p) => p.kind === 'item');
  assert.ok(items.every((p) => P.entity.items.some((it) => printOf(it) === printOf(p.item))), "the server's pieces");
  assert.deepEqual(shares.owed(), []);
  await P.read();
  assert.equal(P.purse(), had + shown.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0));
  assert.ok(P.H.ws.all('packed').flatMap((f) => f.rs).every((x) => !x.no));
  // aboard: the chest throws the next share once the home answered, the server's roll again
  aboard = true;
  const r2 = await MINT.ketch(P.player, { d: 10, c: 0x5eed09 });
  shares.paid(/** @type {any} */ (readKetchReceipt(r2)), r2);
  await until(() => P.H.ws.all('spoiled').length === 2);
  /** @type {any[]} */
  const thrown = [];
  const spew = P.pool.spew;
  P.pool.spew = (/** @type {any} */ o) => {
    thrown.push(...o.roll());
    return true;
  };
  assert.equal(shares.chest([0, 0, 0], 0), true);
  await until(() => thrown.length > 0);
  P.pool.spew = spew;
  assert.deepEqual(thrown.map((p) => p.gold ?? printOf(p.item)), ketchSpoilsList(0x5eed09, 12).map((p) => p.gold ?? printOf(p.item)));
  // a share signed for another account gives nothing
  aboard = false;
  const theirs = await MINT.ketch('someone-else-entirely', { d: 11 });
  const before = P.entity.items.length;
  shares.paid(/** @type {any} */ ({ ...readKetchReceipt(theirs), s: P.player }), theirs);
  await until(() => P.H.ws.all('spoiled').length === 3);
  await settle();
  assert.equal(P.entity.items.length, before);
});

test("spoils played under claims log: an honest page shows the server's roll, and a refused receipt is only counted, the page rolling its own as before (mutants: log refuses)", async (t) => {
  t.after(after);
  const P = await stand('log');
  const r = await MINT.gate(P.player);
  const local = () => gateSpoilsList(0x5eed01, 30, { x: 'dealt' });
  assert.equal(await servedGrant(P.pool, 'gate', r, { day: 41, roll: local, acct: P.player }), true);
  const served = gateSpoilsList(0x5eed01, 1, { x: 'dealt' }).filter((p) => p.kind === 'item').map((p) => printOf(p.item));
  assert.deepEqual(P.entity.items.slice(-served.length).map((it) => printOf(it)), served);
  // another account's receipt: the page's own roll, and the home counts what `on` would have refused
  const theirs = await MINT.gate('someone-else-entirely', { c: 0x5eed0a });
  const before = P.entity.items.length;
  assert.equal(await servedGrant(P.pool, 'gate', theirs, { day: 42, roll: () => gateSpoilsList(0x5eed0a, 1, { x: 'dealt' }), acct: P.player }), true);
  assert.ok(P.entity.items.length > before);
  assert.ok(Object.keys(P.H.home.held.flags ?? {}).includes('log-spoil-acct'), JSON.stringify(P.H.home.held.flags));
});

test('rewards the server did not roll, played: a bounty, a contract and a deed claimed with keys of the page\'s own are paid nothing under claims on, and paid and counted under log (mutants: a rolled kind left out; log refuses)', async (t) => {
  t.after(after);
  const P = await stand('on', { level: 12 });
  const had = P.purse();
  const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), ...c }]);
  for (const [n, k] of ['bounty', 'contract', 'deed'].entries()) {
    assert.deepEqual((await claim(n * 2, { k, key: `${k}-forged-${n}`, c: 9_000 })).rs.map((x) => x.c), [0], k);
    assert.deepEqual((await claim(n * 2 + 1, { k, c: 9_000 })).rs.map((x) => x.c), [0], `${k} with no key`);
  }
  assert.equal(P.purse(), had);
  assert.deepEqual(['bounty-left', 'contract-left', 'deed-left'].map((f) => P.H.home.held.flags?.[f]), [2, 2, 2]);
  after();
  const L = await stand('log', { level: 12 });
  const was = L.purse();
  assert.deepEqual((await L.session.gain([{ i: id(9), k: 'deed', key: 'a-tribute', c: 300 }])).rs.map((x) => x.c), [300]);
  assert.equal(L.purse(), was + 300);
  assert.equal(L.H.home.held.flags?.['log-deed-left'], 1);
});
