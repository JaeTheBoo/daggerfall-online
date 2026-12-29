// The play tour, a boss's spoils under `claims on`: the relay mints its receipt as it does at a kill, a page hands it
// to its real home (test/homeHarness.mjs) through the page's own spoils door (systems/spoilHome.js), the real judge
// rolls them at the level the home holds, and the page's own pool, pack watch and gain door take them in. An honest
// page keeps every piece and coin the server rolled; a cheating page that names a bigger purse, its own pieces, its
// own level, the same receipt twice, another account's receipt or a forged one is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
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
import { setSpoilHome, servedGrant, servedSpoils, spoilGold, spoilsNow, tributeServed } from '../../src/systems/spoilHome.js';
import { lostSpoilsMail } from '../../src/net/lostSpoils.js';
import worker from '../../server-account/src/index.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setGainHome } from '../../src/systems/gainGate.js';
import { addGoldPieces, addItem } from '../../src/systems/inventory.js';
import { printOf, stackKeyOf, stacks } from '../../src/net/realm/pieceBook.js';
import { spoilBookHeld } from '../../server/src/homeSpoils.js';
import { createBountyHost } from '../../src/scenes/bountyHost.js';
import { createHuntersMark } from '../../src/scenes/huntersMark.js';
import { bountySites, boardPostings, bountyId, bountyQuarry, bountyTierFor } from '../../src/systems/bounty/bountyBoard.js';
import { mintBountyItem } from '../../src/systems/bounty/bountyReward.js';
import { huntGameDayAt, huntWeekAt, huntMarkId, huntMarkOf, huntMarkGold, HUNT_RUNGS, HUNT_MARK_RUNG } from '../../src/net/huntLaw.js';
import { TROPHY_TEMPLATE } from '../../src/net/trophyLaw.js';
import '../../src/systems/professions/profTemplates.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { stockSheet } from '../../game-server/src/character.js';
import { tellKill, tellAssists, openSeatEvents } from '../../game-server/src/seatEvents.js';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { gsEvDoor } from '../../server/src/characterHome.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';
import { noteFighter } from '../../src/systems/party/partyScale.js';
import { tributeOnKill } from '../../game-server/src/seatTribute.js';
import { wearAct, wearWelcomed } from '../../game-server/src/seatWear.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import { bountyLandWild } from '../../src/systems/bounty/bountyQuarry.js';
import { faunaBandAt } from '../../src/systems/tamrielFauna.js';
import { setLootPowersVoice, lootTributeTold } from '../../src/systems/loot/lootPowers.js';
import { spoilsTidied } from '../../src/net/realm/spoilBook.js';
import { killDayAt, EARNED_DAYS_AHEAD, EARNED_DAYS_BACK, GAME_DAYS_PER_WEEK } from '../../src/net/realm/spoilKills.js';
import { earnedRolledBody } from '../../game-server/src/earnedRolls.js';
import { seatWeekStartMs } from '../../src/net/townSeatLaw.js';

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
 * @param {string} claims @param {Record<string, unknown>} [save] @param {any} [o] standHome's: a home `beside` another's realm
 */
async function stand(claims = 'on', save = {}, o = {}) {
  const H = await standHome(claims, save, o);
  Object.assign(H.env, {
    GATE_SIGNING_KEY: RELAY_KEY,
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const held = JSON.parse(H.home.held.save);
  const entity = { name: held.name, level: held.level ?? 1, items: structuredClone(held.items ?? []), wagonItems: [], bagItems: [], goldPieces: held.goldPieces ?? 0, characterId: H.a.character };
  let q = 0;
  /** one frame to the home, answered by the frame of kind `t` with its number, waited for up to `ms` as a page waits */
  const ask = async (/** @type {any} */ frame, /** @type {string} */ t, ms = 0) => {
    const n = ++q;
    await H.send({ ...frame, q: n });
    const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === n) ?? null;
    if (!got() && ms > 0) await until(() => !!got(), ms);
    return got();
  };
  /** the spoils the page asked, each frame as sent */
  const asked = /** @type {any[]} */ ([]);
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
      asked.push(word);
      const f = await ask({ t: 'spoil', ...word }, 'spoiled', ANSWER_MS);
      return f?.ok ? { ok: true, s: f.s, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
    leftovers: async (/** @type {any} */ word) => {
      const f = await ask({ t: 'lost', ...word }, 'losted');
      return f?.ok ? { ok: true, sent: f.sent, kept: f.kept } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  setGainHome(session, entity, { later: () => {} });
  setSpoilHome(session, claims);
  await packRead();
  /** A spoils ask sent once, as a cheat sends it: the home's answer, or null while the home keeps it unanswered. */
  const spoilOnce = async (/** @type {any} */ word) => {
    const n = ++q;
    await H.sendOnce({ t: 'spoil', ...word, q: n });
    await settle();
    return { q: n, f: H.ws.frames.find((/** @type {any} */ g) => g.t === 'spoiled' && g.q === n) ?? null };
  };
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
  /** The answer the home sent to ask `n`, once it came. */
  const answer = (/** @type {number} */ n) => H.ws.frames.find((/** @type {any} */ g) => g.t === 'spoiled' && g.q === n) ?? null;
  return { H, entity, session, pool, take, read, asked, spoilOnce, answer, player: H.home.held.player, purse: () => H.home._goldHeld(H.home.held) };
}

/** How long the test's page waits for its home's answer, as the page's own HOME_ANSWER_MS does. */
const ANSWER_MS = 15_000;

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
    const before = P.entity.items.map((it) => ({ ...it }));
    // the page's own roll is at the receipt's level (30); the server's at the home's (12), the receipt's cap above it
    assert.equal(await servedGrant(P.pool, name, r, { day: name, roll: () => rolled(30), acct: P.player }), true, name);
    const shown = rolled(12);
    const items = shown.filter((p) => p.kind === 'item');
    // a second gem of a kind joins the first one's stack: the pack gains its count, not a row
    const joins = (it) => before.some((had) => stacks(it) && stackKeyOf(had) === stackKeyOf(it));
    assert.deepEqual(P.entity.items.slice(before.length).map((it) => printOf(it)), items.filter((p) => !joins(p.item)).map((p) => printOf(p.item)), `${name}: the server's pieces`);
    const counted = (list) => list.reduce((n, it) => n + (it.stackCount ?? 1), 0);
    assert.equal(counted(P.entity.items), counted(before) + counted(items.map((p) => p.item)), `${name}: every piece in the pack`);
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
  // a town that held: the server rolls the held town's thanks, a piece and a purse more
  const held = await MINT.raid(P.player, { c: 0x5eed12 });
  const before = P.entity.items.length;
  assert.equal(await servedGrant(P.pool, 'raid', held, { day: 'held', roll: () => raidSpoilsList(0x5eed12, 30, 1, true), acct: P.player }, true), true);
  const thanks = raidSpoilsList(0x5eed12, 12, 1, true).filter((p) => p.kind === 'item');
  assert.ok(thanks.length > raidSpoilsList(0x5eed12, 12, 1, false).filter((p) => p.kind === 'item').length);
  assert.deepEqual(P.entity.items.slice(before).map((it) => printOf(it)), thanks.map((p) => printOf(p.item)), "the held town's pieces");
});

test("spoils played, a frame that cannot wait: nothing shows while the home is asked, then the server's roll (mutants: the page's own shows meanwhile)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const r = await MINT.gate(P.player);
  const local = () => gateSpoilsList(0x5eed01, 30, { x: 'dealt' });
  assert.equal(spoilsNow('gate', r, local), undefined);
  // by the clock: the home's answer is signed and checked, which a loaded runner stretches past a count of turns; a
  // receipt is asked once, so asking again while it waits sends nothing more
  assert.equal(await until(() => typeof spoilsNow('gate', r, local) === 'function'), true, "the home's answer came");
  const roll = spoilsNow('gate', r, local);
  assert.equal(typeof roll, 'function');
  assert.deepEqual(roll().map((p) => p.gold ?? printOf(p.item)), gateSpoilsList(0x5eed01, 1, { x: 'dealt' }).map((p) => p.gold ?? printOf(p.item)));
  // a receipt the home refuses shows nothing at all, never the page's own
  const theirs = await MINT.gate('someone-else-entirely');
  spoilsNow('gate', theirs, local);
  assert.equal(await until(() => spoilsNow('gate', theirs, local) !== undefined), true, "the home's refusal came");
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
  // a deed with no key is a Tribute, which the home pays on the game server's kill: a claim of one is paid nothing
  assert.deepEqual(['bounty-left', 'contract-left', 'deed-left'].map((f) => P.H.home.held.flags?.[f]), [2, 2, 2]);
  after();
  const L = await stand('log', { level: 12 });
  const was = L.purse();
  assert.deepEqual((await L.session.gain([{ i: id(9), k: 'deed', key: 'a-tribute', c: 300 }])).rs.map((x) => x.c), [300]);
  assert.equal(L.purse(), was + 300);
  assert.equal(L.H.home.held.flags?.['log-deed-left'], 1);
});

/** The game server's word to the home that the seat killed `n` foes of kind `t`, `o` more of the event (`hm` 1 for a hunter's mark's). */
let told = 0;
const kills = (/** @type {any} */ P, /** @type {number} */ t, n = 1, o = {}) =>
  P.H.home._events('gs', Array.from({ length: n }, () => ({ s: ++told, ci: P.H.home.held.id, k: 'kill', t, l: 5, ...o })));

/** The land's own wild about a town, as the page's board reads it off its composed maps (scenes/world.js). The boards'
 *  tests read the game's files and wait for them; the rest of the file runs without. */
const ARENA2 = process.env.ARENA2_PATH;
const skipWithoutFiles = !ARENA2 || !existsSync(join(ARENA2, 'MAPS.BSA')) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const pageMaps = skipWithoutFiles ? null : composeMaps(judgePlaceFiles(String(ARENA2)).maps);
if (pageMaps) pageMaps.getFaunaBand = faunaBandAt;
const wildAt = pageMaps ? bountyLandWild(pageMaps) : () => null;

/** A bounty board on today's game day at `level`: its host over the page's own entity, and a posting of one group. */
function boardOf(/** @type {any} */ P, level = 5, /** @type {any} */ more = {}) {
  const day = huntGameDayAt(Date.now());
  let found = null;
  for (let px = 300; px < 340 && !found; px++) {
    const sites = bountySites(px, 200, () => true);
    const p = boardPostings({ day, px, py: 200, level, sites, wild: wildAt(px, 200) }).find((q) => q.kind !== 'dungeon' && q.count < 6);
    if (p) found = { p, town: { px, py: 200, name: 'Daggerfall' } };
  }
  assert.ok(found, 'a posting of one group');
  const { p, town } = found;
  const pool = /** @type {any[]} */ ([]);
  const said = /** @type {string[]} */ ([]);
  let board = /** @type {any} */ (null);
  const host = createBountyHost({
    now: () => day * 1440 + 60, level: () => level, entity: () => P.entity, townName: () => town.name, siteOk: () => true, wildAt,
    playerPixel: () => ({ x: p.target.px, y: p.target.py }), canStand: () => true,
    standPack: (/** @type {any} */ { count }) => {
      const foes = Array.from({ length: count }, () => ({ dead: false, corpse: false, entity: { health: 10 } }));
      pool.push(...foes);
      return { foes: Promise.resolve(foes), dx: 0, dz: 80 };
    },
    foePool: () => pool, say: (/** @type {string} */ l) => said.push(l), showNotice: () => true, openBoardWindow: (/** @type {any} */ d) => { board = d; }, rolls: () => 0.3,
    ...more,
  });
  host.openBoard(town);
  /** The pack stood and every beast of it felled on the page. */
  const fell = async () => {
    host.tick(1);
    await settle();
    for (const f of pool) Object.assign(f, { dead: true, corpse: true, entity: { health: 0 } });
    host.tick(1);
  };
  return { host, board: () => board, p, day, town, pool, said, fell };
}

test("a board's bounty played under claims on: the server's kills earn it, and the page keeps the board's purse and the server's piece (mutants: no kill is asked; the purse is the page's; the piece is the page's)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const P = await stand('on', { level: 5 });
  const B = boardOf(P);
  const had = P.purse();
  assert.equal(B.board().take(B.p.id).ok, true);
  // the game server tells the home each beast of the pack it saw the hunter kill, then the page fells the last
  await kills(P, B.p.mobileType, B.p.count);
  await B.fell();
  assert.ok(await until(() => B.said.some((l) => l.startsWith('Bounty fulfilled'))), JSON.stringify(B.said));
  await P.read();
  assert.equal(P.purse(), had + B.p.gold, "the board's purse, paid by the home");
  const served = P.H.ws.all('spoiled').at(-1);
  assert.equal(served.ok, true, JSON.stringify(served));
  const piece = served.ls.find((/** @type {any} */ x) => x.kind === 'item').item;
  assert.ok(P.entity.items.some((it) => printOf(it) === printOf(piece)), "the server's piece is in the pack");
  const own = mintBountyItem(B.p.level, { rolls: () => 0.3 });
  assert.notEqual(printOf(own), printOf(piece), "never the page's own mint");
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length >= 1 && packed.every((x) => !x.no), JSON.stringify(packed));
  // the kills it spent are gone from the book: the same beasts earn no second bounty
  assert.equal((spoilBookHeld(P.H.home.held)?.k ?? []).length, 0);
});

test("a board's bounty, cheated under claims on: a bigger purse, a bounty no kill earned, the same hunt twice, a level above its own, a lapsed day and a pack it does not have are refused (mutants: the purse is not held to the posting's; the hunt pays twice; the level is not checked; the day is not checked; no kill is asked)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const P = await stand('on', { level: 5 });
  const B = boardOf(P);
  const p = B.p;
  const said = { g: 999_999, n: p.count, b: p.mobileType, u: 0 };
  // no kill told: the home answers nothing yet, and keeps the ask for the kill
  const first = await P.spoilOnce({ p: 'bounty', r: p.id, w: said });
  assert.equal(first.f, null, JSON.stringify(first.f));
  // a kill of another beast a board posts earns nothing, even with the page naming that beast as the posting's
  const other = bountyTierFor(p.level).foes.find((x) => x !== p.mobileType);
  await kills(P, other, p.count);
  const named = await P.spoilOnce({ p: 'bounty', r: p.id, w: { ...said, b: other } });
  await settle();
  assert.equal(named.f, null, JSON.stringify(named.f));
  assert.equal(P.answer(first.q), null, 'the kept ask is not answered by another beast');
  // the posting's own beast, told: the ask kept is answered then, the newest of it
  await kills(P, p.mobileType, p.count);
  assert.ok(await until(() => !!P.answer(named.q)), 'answered when the kill came');
  const got = P.answer(named.q);
  assert.equal(got.ok, true, JSON.stringify(got));
  const gold = got.ls.find((/** @type {any} */ x) => x.kind === 'gold');
  assert.equal(gold.gold, p.gold, "a purse no bigger than the posting's");
  const had = P.purse();
  const claim = (/** @type {number} */ n, /** @type {any} */ c) => P.session.gain([{ i: id(n), k: 'bounty', ...c }]);
  assert.deepEqual((await claim(30, { key: gold.key, c: 999_999 })).rs.map((/** @type {any} */ x) => x.c), [p.gold]);
  assert.deepEqual((await claim(31, { key: gold.key, c: p.gold })).rs.map((/** @type {any} */ x) => x.c), [0], 'paid once');
  assert.deepEqual((await claim(32, { key: p.id, c: p.gold })).rs.map((/** @type {any} */ x) => x.c), [0], "a key of the page's own");
  assert.equal(P.purse(), had + p.gold);
  // the same hunt asked at another level, after more kills: what is left of its one roll, its purse spent
  await kills(P, p.mobileType, p.count);
  const lower = bountyId(p.day, p.town.px, p.town.py, p.slot, 4);
  const again = await P.session.spoil({ p: 'bounty', r: lower, w: { ...said, g: p.gold } });
  assert.deepEqual(again.ls.map((/** @type {any} */ x) => x.kind), ['item'], JSON.stringify(again));
  const left = (spoilBookHeld(P.H.home.held)?.k ?? []).map((k) => [k[0], k[3]]).sort((a, b) => a[0] - b[0]);
  assert.deepEqual(left, [[p.mobileType, p.count], [other, p.count]].sort((a, b) => a[0] - b[0]), 'the kills told since, and the other beast, are not spent');
  // a level above the home's, a day long gone, and a pack size the posting does not have
  const slot = (p.slot + 1) % 2;
  assert.equal((await P.session.spoil({ p: 'bounty', r: bountyId(p.day, p.town.px, p.town.py, slot, 30) })).why, 'level');
  assert.equal((await P.session.spoil({ p: 'bounty', r: bountyId(p.day - 9, p.town.px, p.town.py, slot, 5) })).why, 'lapsed');
  assert.equal((await P.session.spoil({ p: 'bounty', r: bountyId(p.day, p.town.px, p.town.py, 2, 5), w: { n: 99 } })).why, 'terms');
  // a piece of its own minting: refused
  const own = mintBountyItem(5, { rolls: () => 0.42 });
  assert.equal((await P.session.pack({ as: [{ i: id(40), k: 'find', it: own }] })).rs[0].no, 'source');
  assert.equal(P.purse(), had + p.gold);
});

test("a board's bounty no kill of the hunter's earned pays nothing under claims on, and is the page's own under claims log (mutants: on pays the page's word; log refuses)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const P = await stand('on', { level: 5 });
  const B = boardOf(P);
  const had = P.purse();
  B.board().take(B.p.id);
  await B.fell();
  // the home keeps the page's ask for a kill that never comes: nothing is given, and nothing is said paid
  assert.ok(await until(() => P.asked.length === 1));
  await new Promise((r) => setTimeout(r, 300));
  await P.read();
  assert.deepEqual(P.H.ws.all('spoiled'), []);
  assert.equal(P.purse(), had);
  assert.ok(!B.said.some((l) => l.startsWith('Bounty fulfilled')), JSON.stringify(B.said));
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('bounty-')), JSON.stringify(P.H.home.held.flags));
  after();
  const L = await stand('log', { level: 5 });
  const C = boardOf(L);
  const was = L.purse();
  C.board().take(C.p.id);
  await C.fell();
  assert.ok(await until(() => C.said.some((l) => l.startsWith('Bounty fulfilled')), 20_000), JSON.stringify(C.said));
  await L.read();
  assert.equal(L.purse(), was + C.p.gold, "log: the page's purse, as before");
  assert.equal(L.H.home.held.flags?.['log-bounty-earned'], 1);
});

test("a board's bounty asked before its kill reached the home, played under claims on: the home keeps the page's one ask and answers it when the game server's kill comes, the board's purse paid (mutants: the ask is refused or left unanswered; the page must ask again)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const P = await stand('on', { level: 5 });
  const B = boardOf(P);
  // the land's own wild names the town's beasts, not the board's ladder: the judge reads the same land
  assert.notDeepEqual([...bountyQuarry(5, wildAt(B.town.px, B.town.py))], [...bountyTierFor(5).foes]);
  const had = P.purse();
  assert.equal(B.board().take(B.p.id).ok, true);
  // the page fells the pack and asks at once; the game server's word of the kills comes after
  await B.fell();
  assert.ok(await until(() => P.asked.length === 1));
  await settle();
  assert.deepEqual(P.H.ws.all('spoiled'), [], 'no answer while no kill is told');
  await kills(P, B.p.mobileType, B.p.count);
  assert.ok(await until(() => B.said.some((l) => l.startsWith('Bounty fulfilled'))), JSON.stringify(B.said));
  await P.read();
  assert.equal(P.asked.length, 1, 'the page asked once');
  assert.equal(P.purse(), had + B.p.gold, "the board's purse, paid by the home");
  assert.ok(P.H.ws.all('packed').flatMap((f) => f.rs).every((x) => !x.no));
});

test("a board's bounty whose kill was followed by a hundred other kills before its turn-in, played under claims on: the kill is kept and the bounty paid (mutant: the home keeps its last 64 kills)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const P = await stand('on', { level: 5 });
  const B = boardOf(P);
  const had = P.purse();
  assert.equal(B.board().take(B.p.id).ok, true);
  await kills(P, B.p.mobileType, B.p.count);
  // a hundred and twenty kills since: other beasts a board posts, and foes no board posts
  const other = bountyTierFor(5).foes.find((x) => x !== B.p.mobileType);
  for (let n = 0; n < 60; n++) await kills(P, n % 2 ? other : 9, 2);
  await B.fell();
  assert.ok(await until(() => B.said.some((l) => l.startsWith('Bounty fulfilled'))), JSON.stringify(B.said));
  await P.read();
  assert.equal(P.purse(), had + B.p.gold);
  assert.equal(P.asked.length, 1);
  // the book keeps a row a kind a day, never a foe no board posts
  const rows = spoilBookHeld(P.H.home.held)?.k ?? [];
  assert.deepEqual([...new Set(rows.map((k) => k[0]))], [other]);
  assert.equal(rows.reduce((n, k) => n + k[3], 0), 60);
});

test("the kills a home keeps go only by the boards' own law: a bounty's kill once no posting it earns may be claimed, a mark's once its week and the next have turned (mutants: a kill goes early; a kill is kept past its law)", () => {
  const now = Date.now();
  const day = killDayAt(now);
  const at = (/** @type {number} */ d) => Math.floor((now + (d - day) * 7_200_000) / 1000);
  const book = { k: [[4, 0, day, 3], [4, 1, day, 1]] };
  const kept = (/** @type {number} */ d) => (spoilsTidied(/** @type {any} */ (book), at(d))?.k ?? []).map((k) => k[1]);
  assert.equal(killDayAt(now + 7_200_000), day + 1, 'a game day is two real hours');
  assert.deepEqual(kept(day + EARNED_DAYS_AHEAD + EARNED_DAYS_BACK), [0, 1], 'the last day a posting it earns is claimed');
  assert.deepEqual(kept(day + EARNED_DAYS_AHEAD + EARNED_DAYS_BACK + 1), [1]);
  assert.deepEqual(kept(day + 2 * GAME_DAYS_PER_WEEK), [1]);
  assert.deepEqual(kept(day + 2 * GAME_DAYS_PER_WEEK + 1), []);
});

test("the judge's word on the kills: a bounty is earned by its posting's own beast from the day before the posting's on, never by another beast or a mark's kill; a mark by its week's own kill (mutants: the beast is the page's; an old kill earns a new posting; a mark's kill earns a bounty; last week's mark kill pays this week's)", { skip: skipWithoutFiles }, () => {
  const now = Date.now();
  const nowS = Math.floor(now / 1000);
  const day = huntGameDayAt(now);
  let p = null;
  for (let px = 300; px < 340 && !p; px++) p = boardPostings({ day, px, py: 200, level: 5, sites: bountySites(px, 200, () => true), wild: wildAt(px, 200) }).find((q) => q.kind !== 'dungeon') ?? null;
  assert.ok(p);
  const other = bountyTierFor(5).foes.find((x) => x !== p.mobileType);
  const bounty = (/** @type {any[]} */ k, w = {}) => earnedRolledBody({ p: 'bounty', c: 1, lv: 5, t: { r: p.id, w, k, now: nowS } }).body;
  assert.deepEqual(bounty([[p.mobileType, 0, day - 1, p.count + 2]]).sp, [[0, p.count]]);
  assert.deepEqual(bounty([[p.mobileType, 0, day - 2, p.count]]).sp, [], 'a kill from before the posting was up');
  assert.deepEqual(bounty([[p.mobileType, 1, day, p.count]]).sp, [], "a mark's kill");
  assert.deepEqual(bounty([[other, 0, day, p.count]], { b: other }).sp, [], 'another beast, whatever the page names');
  const week = huntWeekAt(now);
  const { foe } = huntMarkOf(week, 16);
  const start = killDayAt(seatWeekStartMs(week));
  const mark = (/** @type {any[]} */ k) => earnedRolledBody({ p: 'mark', c: 1, lv: 16, t: { r: huntMarkId(week, 300, 200, 16), k, now: nowS } }).body;
  assert.deepEqual(mark([[foe, 1, start, 1]]).sp, [[0, 1]]);
  assert.deepEqual(mark([[foe, 1, start - 1, 1]]).sp, [], "last week's kill");
});

/** A hunter's mark board over the page's own entity, on the real clock, its rank the mark's rung. */
function markOf(/** @type {any} */ P, level = 16) {
  const at = { here: /** @type {any} */ (null) };
  const door = {
    account: () => 'acct-1',
    state: async () => ({ ok: true, data: { clears: HUNT_RUNGS[HUNT_MARK_RUNG].at, marks: 0, markDone: false, regions: {}, account: { clears: 99 } } }),
    clear: async () => ({ ok: false, error: 'offline' }),
  };
  const store = new Map();
  const said = /** @type {string[]} */ ([]);
  const notices = /** @type {any[]} */ ([]);
  const pool = /** @type {any[]} */ ([]);
  const mark = createHuntersMark({
    hunt: { door, storage: { getItem: (/** @type {string} */ k) => store.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {any} */ v) => store.set(k, String(v)) }, character: () => P.H.a.character },
    now: () => 0, wallNow: () => Date.now(), level: () => level, entity: () => P.entity,
    townName: () => 'Daggerfall', regionAt: () => 5, sitesFor: () => [[302, 203]],
    playerPixel: () => at.here, canStand: () => true, foePool: () => pool,
    standPack: (/** @type {any} */ o) => {
      const foes = Array.from({ length: o.count }, () => ({ dead: false, corpse: false, entity: { health: 40, maxHealth: 40, mobileType: o.mobileType } }));
      pool.push(...foes);
      return { foes: Promise.resolve(foes), dx: 30, dz: 40 };
    },
    say: (/** @type {string} */ l) => said.push(l), notice: (/** @type {any} */ n) => notices.push(n), repaint: () => {},
  });
  return { mark, at, said, notices, pool };
}

test("a hunter's mark played under claims on: the server's kill of the week's mark earns its purse and the server's trophy, once a week; a mark no kill earned, another week's and a second take are refused (mutants: the mark's flag is not asked; the beast is not the week's; the week pays twice)", async (t) => {
  t.after(after);
  const P = await stand('on', { level: 16 });
  const M = markOf(P);
  await M.mark.book.refresh();
  const week = huntWeekAt(Date.now());
  const { foe } = huntMarkOf(week, 16);
  const posting = M.mark.boardMark({ px: 300, py: 200 }).posting;
  assert.equal(M.mark.take(posting.id).ok, true);
  M.at.here = { x: posting.target.px, y: posting.target.py };
  M.mark.tick(1);
  await settle();
  // a kill of the beast not stood as the mark, and the mark's kill of another beast, earn nothing
  await kills(P, foe);
  await kills(P, foe + 1, 1, { hm: 1 });
  const early = await P.spoilOnce({ p: 'mark', r: posting.id });
  assert.equal(early.f, null, 'kept, unanswered, for the mark\'s kill');
  // the game server saw the mark fall to the hunter: the ask kept is answered
  await kills(P, foe, 1, { hm: 1 });
  assert.ok(await until(() => P.answer(early.q)?.ok === true), JSON.stringify(P.answer(early.q)));
  const had = P.purse();
  Object.assign(M.pool[0], { dead: true, corpse: true });
  M.mark.tick(1);
  assert.ok(await until(() => M.notices.length === 1), JSON.stringify(M.said));
  await P.read();
  assert.equal(P.purse(), had + huntMarkGold(16), "the mark's purse");
  const trophy = P.entity.items.find((it) => it.templateIndex === TROPHY_TEMPLATE);
  assert.ok(trophy, 'the trophy in the pack');
  const packed = P.H.ws.all('packed').flatMap((f) => f.rs);
  assert.ok(packed.length >= 1 && packed.every((x) => !x.no), JSON.stringify(packed));
  // the week's mark at another board, after another kill: spent; another week's: lapsed; a level far past: refused
  await kills(P, foe, 1, { hm: 1 });
  assert.equal((await P.session.spoil({ p: 'mark', r: huntMarkId(week, 310, 210, 16) })).why, 'spent');
  assert.equal((await P.session.spoil({ p: 'mark', r: huntMarkId(week - 3, 300, 200, 16) })).why, 'lapsed');
  assert.equal((await P.session.spoil({ p: 'mark', r: huntMarkId(week, 300, 200, 40) })).why, 'level');
  // a purse of its own, keyed by the mark: nothing
  assert.deepEqual((await P.session.gain([{ i: id(50), k: 'bounty', key: posting.id, c: 600 }])).rs.map((/** @type {any} */ x) => x.c), [0]);
  assert.equal(P.purse(), had + huntMarkGold(16));
});

/**
 * The game server's fight as it tells it: each seat's events (game-server/src/seatEvents.js) through its feed
 * (homeFeed.js), signed with its grant key, through the relay's door to each character's home. `fell` fells a foe of
 * kind `t` by `killer`'s blow, `struck` the others whose blows struck it, `bodies` the cell's seats and where each stands.
 * @param {any} env the homes' environment
 */
async function fightOf(env) {
  const gs = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  env.GS_GRANT_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url');
  env.GS_GRANT_AUDIENCE = 'beta';
  const door = (/** @type {any} */ init) => gsEvDoor(new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: init.headers, body: init.body }), env);
  const feed = createHomeFeed({ url: 'http://relay', key: gs.privateKey, audience: 'beta', fetch: async (/** @type {string} */ _u, /** @type {any} */ init) => door(init), log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5 });
  /** @type {any[]} every event the game server told */
  const told = [];
  const seatOf = (/** @type {any} */ H) => {
    const seat = /** @type {any} */ ({ account: H.a.id, name: H.a.id, ci: H.home.held.id, sheet: stockSheet(), sheetFrom: 'record', nonce: '0123456789abcdef' });
    openSeatEvents(seat, (/** @type {any} */ ev) => {
      told.push(ev);
      feed.push(ev);
    });
    seat.events.kin = new Set();
    return seat;
  };
  /** the relay's word to each seat of a party: its mates */
  const party = (/** @type {any[]} */ ...seats) => {
    for (const s of seats) s.events.kin = new Set(seats.filter((o) => o !== s).map((o) => o.account));
  };
  let now = 100_000;
  const fell = async (/** @type {number} */ t, /** @type {any} */ killer, /** @type {[any, number[]][]} */ bodies, /** @type {{ struck?: any[], mark?: any }} */ o = {}) => {
    now += 1000;
    const f = { t, entity: { level: 5 }, ai: { feet: [0, 0, 0] }, ...(o.mark ? { hunt: 1, asker: o.mark.account } : {}) };
    for (const s of [...(o.struck ?? []), killer]) noteFighter(f, s.account, now - 500);
    tellKill(killer, f, false, now);
    tellAssists(bodies.map(([seat, feet]) => ({ seat, feet })), killer, f, now);
    await feed.flush();
    await settle();
  };
  return { seatOf, party, fell, told, feed, gs };
}

/** What the game server told seat `s`, by kind and its mark. */
const toldTo = (/** @type {any} */ G, /** @type {any} */ s) => G.told.filter((ev) => ev.ci === s.ci).map((ev) => `${ev.k}${ev.as ? ' as' : ''}${ev.hm ? ' hm' : ''}`);
/** The kill rows a home keeps, as `[kind, flags, count]`. */
const rowsOf = (/** @type {any} */ H) => (spoilBookHeld(H.home.held)?.k ?? []).map((/** @type {any} */ k) => [k[0], k[1], k[3]]);
/** A page's ask of an earned reward over a home's own socket, as the page sends it, and the answer once it came. */
let raw = 9000;
async function askRaw(/** @type {any} */ H, /** @type {any} */ word, ms = 3000) {
  const q = ++raw;
  await H.sendOnce({ t: 'spoil', q, ...word });
  const got = () => H.ws.frames.find((/** @type {any} */ g) => g.t === 'spoiled' && g.q === q) ?? null;
  await until(() => !!got(), ms);
  return { q, f: got(), now: got };
}
/** A gold claim keyed by the reward's slot, over a home's own socket: what it paid. */
async function claimRaw(/** @type {any} */ H, /** @type {any} */ c) {
  const q = ++raw;
  await H.send({ t: 'gain', q, cs: [{ i: id(q), k: 'bounty', ...c }] });
  return H.ws.frames.find((/** @type {any} */ g) => g.t === 'gained' && g.q === q)?.rs?.map((/** @type {any} */ x) => x.c);
}

test("a party's bounty played under claims on: one mate lands every killing blow, the other stood in the fight and struck none; both held the posting and both are paid the board's purse, each once, the mate's one ask, made before the kill, answered when the game server's word came (mutants: a mate beside is told nothing; the feed drops it; the home does not hear it)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const K = await standHome('on', { level: 5 }, { name: 'Bran' });
  const P = await stand('on', { level: 5 }, { beside: K });
  const G = await fightOf(P.H.env);
  t.after(() => G.feed.close(10));
  const ann = G.seatOf(P.H);
  const bran = G.seatOf(K);
  G.party(ann, bran);
  const clear = { at: 0 };
  /** @type {any} */
  let B = null;
  B = boardOf(P, 5, { social: () => ({ acct: P.H.a.id, inParty: true, mates: [{ acct: K.a.id, name: 'Bran', p: clear.at ? { bq: [{ i: B.p.id, c: 1, t: clear.at }] } : {} }] }) });
  const had = P.purse();
  assert.equal(B.board().take(B.p.id).ok, true);
  // Bran's pose says he cleared it: Aldric's page asks its home before the game server's word of the kills
  clear.at = B.day * 1440 + 61;
  B.host.tick(1);
  assert.ok(await until(() => P.asked.length === 1), 'the page asks on its mate\'s clear');
  await settle();
  assert.deepEqual(P.H.ws.all('spoiled'), [], 'kept for the kill');
  // Bran fells the pack; Aldric stands twenty metres off, healing, striking none of it
  for (let n = 0; n < B.p.count; n++) await G.fell(B.p.mobileType, bran, [[bran, [2, 0, 1]], [ann, [20, 0, 15]]]);
  assert.deepEqual(toldTo(G, ann), Array(B.p.count).fill('beside'), 'told beside, never a kill of hers: no Renown, no quest step');
  assert.ok(await until(() => B.said.some((l) => l.startsWith('Bounty fulfilled'))), JSON.stringify(B.said));
  await P.read();
  assert.equal(P.purse(), had + B.p.gold, "the board's purse, paid by her home");
  assert.ok(P.H.ws.all('packed').flatMap((f) => f.rs).every((x) => !x.no));
  await new Promise((r) => setTimeout(r, 300));
  assert.equal(P.asked.length, 1, 'her one ask, answered: no ask again');
  // Bran's own kills pay him, once
  const was = K.home._goldHeld(K.home.held);
  const his = await askRaw(K, { p: 'bounty', r: B.p.id, w: { g: B.p.gold, n: B.p.count, b: B.p.mobileType, u: 0 } });
  assert.equal(his.f?.ok, true, JSON.stringify(his.f));
  const gold = his.f.ls.find((/** @type {any} */ x) => x.kind === 'gold');
  assert.deepEqual(await claimRaw(K, { key: gold.key, c: gold.gold }), [B.p.gold]);
  assert.deepEqual(await claimRaw(K, { key: gold.key, c: gold.gold }), [0], 'paid once');
  assert.equal(K.home._goldHeld(K.home.held), was + B.p.gold);
  assert.deepEqual(rowsOf(K), [], 'his kills spent');
  // her ask was answered at the first kill told, which it spent; the kills told after it are hers for another posting
  assert.deepEqual(rowsOf(P.H), [[B.p.mobileType, 0, B.p.count - 1]]);
});

/** Another posting of beast `t` on the open ground, at another board, on the same game day. */
function postingOfBeast(/** @type {number} */ t, /** @type {string} */ not, level = 5) {
  const day = huntGameDayAt(Date.now());
  for (let px = 300; px < 600; px++) {
    const p = boardPostings({ day, px, py: 200, level, sites: bountySites(px, 200, () => true), wild: wildAt(px, 200) }).find((q) => q.kind !== 'dungeon' && q.mobileType === t && q.id !== not);
    if (p) return p;
  }
  return null;
}

test("a party's bounty, cheated under claims on: a character in no party with the killer, one who joined after the kill, one far off, one in another cell, a mate of one side only and a kill of another beast earn nothing; a forged assist from the page's side is refused at the door; one mate's kill pays one posting once (mutants: the party, the reach, the cell or one side's kin not asked; the beast not matched; a row spent twice)", { skip: skipWithoutFiles }, async (t) => {
  t.after(after);
  const K = await standHome('on', { level: 5 }, { name: 'Bran' });
  const P = await stand('on', { level: 5 }, { beside: K });
  const G = await fightOf(P.H.env);
  t.after(() => G.feed.close(10));
  const cyra = G.seatOf(P.H);
  const bran = G.seatOf(K);
  const B = boardOf(P);
  const p = B.p;
  const said = { g: p.gold, n: p.count, b: p.mobileType, u: 0 };
  const other = bountyTierFor(5).foes.find((x) => x !== p.mobileType);
  const near = /** @type {[any, number[]]} */ ([cyra, [10, 0, 10]]);
  const by = /** @type {[any, number[]]} */ ([bran, [1, 0, 1]]);
  // in no party with the killer, beside the fight: told nothing; she joins after, and the kill is still none of hers
  await G.fell(p.mobileType, bran, [by, near]);
  G.party(cyra, bran);
  // a mate far off, three hundred metres and more from the beast
  await G.fell(p.mobileType, bran, [by, [cyra, [250, 0, 250]]]);
  // a mate in another cell: not among the bodies of the cell that felled it
  await G.fell(p.mobileType, bran, [by]);
  // a mate on one side's word only: the relay says Bran's party holds her, hers does not hold him
  cyra.events.kin = new Set();
  await G.fell(p.mobileType, bran, [by, near]);
  G.party(cyra, bran);
  // a mate beside the kill of another beast
  await G.fell(other, bran, [by, near]);
  assert.deepEqual(toldTo(G, cyra), ['beside'], 'only the other beast');
  // a forged assist: the page's own socket writes no event of the game server's, and a batch it signs is refused
  const ev = { s: 1, ci: cyra.ci, k: 'kill', t: p.mobileType, l: 5, as: 1 };
  await P.H.sendOnce({ t: 'ev', p: 'ab'.repeat(8), evs: [ev] });
  const mine = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  const sealed = await sealGsEvs([ev], mine.privateKey, { subtle, nowMs: Date.now(), producer: 'ab'.repeat(8), audience: 'beta' });
  const res = await gsEvDoor(new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: { [GS_EV_SIG_HEADER]: sealed.sig }, body: sealed.body }), P.H.env);
  assert.equal(res.status, 403);
  await settle();
  assert.deepEqual(rowsOf(P.H), [[other, 0, 1]], 'no row of the posted beast');
  const first = await askRaw(P.H, { p: 'bounty', r: p.id, w: said }, 300);
  assert.equal(first.f, null, 'kept: no kill of hers earned it');
  // standing in the fight, in the party, near: the kept ask is answered, so each refusal above was the rule's
  await G.fell(p.mobileType, bran, [by, near]);
  assert.ok(await until(() => !!first.now()), 'answered when the kill came');
  assert.equal(first.now().ok, true, JSON.stringify(first.now()));
  const gold = first.now().ls.find((/** @type {any} */ x) => x.kind === 'gold');
  assert.deepEqual(await claimRaw(P.H, { key: gold.key, c: gold.gold }), [p.gold]);
  assert.deepEqual(await claimRaw(P.H, { key: gold.key, c: gold.gold }), [0], 'paid once');
  // the one kill is spent: another posting of the same beast is not earned by it
  const second = postingOfBeast(p.mobileType, p.id);
  assert.ok(second, 'another posting of the beast');
  const again = await askRaw(P.H, { p: 'bounty', r: second.id, w: { g: second.gold, n: second.count, b: second.mobileType, u: 0 } }, 300);
  assert.equal(again.f, null, JSON.stringify(again.f));
  assert.deepEqual(rowsOf(P.H), [[other, 0, 1]]);
});

test("a hunter's mark played by a party under claims on: the holder whose own copy a mate felled is paid its purse and trophy, struck or standing by; a copy of another's pays nothing (mutants: the mark's flag not on an assist; nor beside; a mark that is not the seat's own pays it)", async (t) => {
  t.after(after);
  const K = await standHome('on', { level: 16 }, { name: 'Bran' });
  const P = await stand('on', { level: 16 }, { beside: K });
  const G = await fightOf(P.H.env);
  t.after(() => G.feed.close(10));
  const ann = G.seatOf(P.H);
  const bran = G.seatOf(K);
  G.party(ann, bran);
  const M = markOf(P);
  await M.mark.book.refresh();
  const week = huntWeekAt(Date.now());
  const { foe } = huntMarkOf(week, 16);
  const posting = M.mark.boardMark({ px: 300, py: 200 }).posting;
  assert.equal(M.mark.take(posting.id).ok, true);
  M.at.here = { x: posting.target.px, y: posting.target.py };
  M.mark.tick(1);
  await settle();
  const early = await askRaw(P.H, { p: 'mark', r: posting.id }, 300);
  const brans = await askRaw(K, { p: 'mark', r: huntMarkId(week, 310, 210, 16) }, 300);
  assert.equal(early.f, null);
  assert.equal(brans.f, null);
  // Bran fells Aldric's copy, which Aldric struck: hers is the mark's kill, his is no mark of his
  await G.fell(foe, bran, [[bran, [1, 0, 1]], [ann, [4, 0, 3]]], { struck: [ann], mark: ann });
  assert.deepEqual([toldTo(G, ann), toldTo(G, bran)], [['kill as hm'], ['kill']]);
  assert.ok(await until(() => early.now()?.ok === true), JSON.stringify(early.now()));
  await settle();
  assert.equal(brans.now(), null, "another's copy pays Bran nothing");
  // her page sees its copy fall and takes the purse and the trophy the home rolled
  const had = P.purse();
  Object.assign(M.pool[0], { dead: true, corpse: true });
  M.mark.tick(1);
  assert.ok(await until(() => M.notices.length === 1), JSON.stringify(M.said));
  await P.read();
  assert.equal(P.purse(), had + huntMarkGold(16), "the mark's purse");
  assert.ok(P.entity.items.some((it) => it.templateIndex === TROPHY_TEMPLATE), 'the trophy');
  // Aldric fells Bran's copy while Bran stands by, striking none: his copy, so his mark
  await G.fell(foe, ann, [[ann, [1, 0, 1]], [bran, [30, 0, 0]]], { mark: bran });
  assert.deepEqual(toldTo(G, bran), ['kill', 'beside hm']);
  assert.ok(await until(() => brans.now()?.ok === true), JSON.stringify(brans.now()));
  const gold = brans.now().ls.find((/** @type {any} */ x) => x.kind === 'gold');
  assert.deepEqual(await claimRaw(K, { key: gold.key, c: gold.gold }), [huntMarkGold(16)]);
  // her kill of his copy is no mark of hers: the week's mark is spent once, and nothing of his is left to her
  assert.deepEqual(rowsOf(P.H), [[foe, 0, 1]]);
});

/** A record's sheet as the game server restores it, wearing a Legendary of power `id`. @param {string} id */
function servedSheetWearing(id) {
  const lcg = (/** @type {number} */ seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
  const rec = LR.legendaryById(id);
  const it = Object.assign(LR.applyRarity(mintCondition({ group: rec.group, templateIndex: rec.templates?.[0] ?? 135, name: 'X', flags: 0 }), 'legendary', lcg(1), [rec]), { isIdentified: true });
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, peer: false });
  sheet.items = [...(sheet.items ?? []), it];
  equipItem(sheet, it);
  return sheet;
}

test("a Tribute follows the seat's gear through a visit: a piece put on after a kill pays from the next, and one taken off pays no more", () => {
  const killsTold = /** @type {any[]} */ ([]);
  const sheet = servedSheetWearing('kings-mark');
  const piece = Object.assign(sheet.items.at(-1), { uid: 'a'.repeat(16) });
  const slot = piece.equipSlot;
  const events = { onEvent: (/** @type {any} */ event) => event.k === 'kill' && killsTold.push(event) };
  const seat = /** @type {any} */ ({ ci: 'c1', sheet, sheetFrom: 'record', events });
  wearWelcomed(seat, { clock: () => 0 });
  // the page tells the server its worn set, then fells a foe of level 12
  for (const worn of [[], [[piece.uid, slot]], []]) {
    wearAct(seat, { q: killsTold.length + 1, worn: /** @type {[string, number][]} */ (worn), keep: [] });
    tellKill(seat, { t: 7, entity: { level: 12 } });
  }
  assert.deepEqual(killsTold.map((event) => event.tg), [undefined, 60, undefined], 'the piece off, on, and off again');
  assert.equal(seat.sheet, sheet, 'the one sheet all along');
  assert.equal(tributeOnKill({ sheet: null }, { t: 7, entity: {} }, 12), 0, 'a seat with no sheet pays none');
});

test("a Tribute played under claims on: the game server says what a worn Tribute pays on each kill, and the home pays it on the kill with no claim and no wait; the page's own claim, a forged Tribute and one on a kill the seat never struck are paid nothing (mutants: the kill says no Tribute; the home pays no Tribute on the kill; a keyless claim is paid)", async (t) => {
  t.after(after);
  // the game server's word: five gold a level, on a kill the seat struck, never on the watch or an ally
  const got = /** @type {any[]} */ ([]);
  const seat = { ci: 'c1', sheet: servedSheetWearing('kings-mark'), events: { onEvent: (/** @type {any} */ ev) => got.push(ev) } };
  tellKill(seat, { t: 7, entity: { level: 12 } });
  tellKill(seat, { t: 7, entity: { level: 12, team: 'PlayerAlly' } });
  tellKill(seat, { t: 7, entity: { level: 12 } }, true);
  assert.deepEqual(got.map((ev) => ev.tg), [60, undefined, undefined]);
  assert.equal(tributeOnKill({ sheet: Object.assign(stockSheet(), { servedPlayer: true, peer: false }) }, { t: 7, entity: {} }, 12), 0, 'none worn: none');
  // past any worn piece's own: a Tribute at a high level is paid whole, never cut to a bound
  assert.equal(tributeOnKill(seat, { t: 7, entity: {} }, 50_000), 250_000);
  const P = await stand('on', { level: 12 });
  assert.equal(tributeServed(), true, 'the page adds no Tribute of its own (lootPowers.js lootKill)');
  const voice = /** @type {string[]} */ ([]);
  setLootPowersVoice({ say: (/** @type {string} */ l) => voice.push(l) });
  t.after(() => setLootPowersVoice({ say: () => {} }));
  const had = P.purse();
  // the game server's kill reaches the home: its Tribute is paid with it, and told as the Tribute it was
  await kills(P, 7, 1, { l: 12, tg: 60 });
  assert.equal(P.purse(), had + 60, 'the Tribute the game server told, paid on the kill');
  const told = P.H.ws.all('own').at(-1);
  assert.deepEqual([told.c, told.tg], [60, 60]);
  lootTributeTold(told);
  assert.deepEqual(voice, ['Tribute: 60 gold.']);
  assert.deepEqual(P.H.ws.all('gained'), [], 'no claim was asked');
  // the page's own claim of a Tribute, keyless or with an errand's key: nothing, at once
  assert.deepEqual((await P.session.gain([{ i: id(60), k: 'deed', c: 60 }])).rs.map((/** @type {any} */ x) => x.c), [0]);
  assert.deepEqual((await P.session.gain([{ i: id(61), k: 'deed', key: 'errand', c: 60 }])).rs.map((/** @type {any} */ x) => x.c), [0]);
  assert.equal(P.H.home.held.flags?.['deed-left'], 2);
  // a forged Tribute: not a whole number, or below one; and one on a kill the seat struck no blow of
  for (const tg of [60.5, 0, -60, '60']) await kills(P, 7, 1, { l: 12, tg });
  // `nb` rides only on a tagged foe's kill (eventKillLaw.js)
  const tagged = { l: 12, tg: 60, e: 's.ab12cd34ef', r: 0, q: 'world:12,27', a: 'acctA', h: 40, w: [] };
  await kills(P, 7, 1, { ...tagged, nb: 1 });
  assert.equal(P.purse(), had + 60, 'none of them paid');
  assert.equal(spoilBookHeld(P.H.home.held)?.tp, undefined, 'under on nothing is kept for a claim');
  await kills(P, 7, 1, tagged);
  assert.equal(P.purse(), had + 120, 'the same tagged kill, the seat\'s own blow, pays');
  after();
  // under log: the page's claim is paid out of what the kills told, and with none told it is paid whole and counted,
  // never asked to wait
  const L = await stand('log', { level: 12 });
  const was = L.purse();
  await kills(L, 7, 1, { l: 12, tg: 60 });
  assert.equal(L.purse(), was, 'under log the home pays no Tribute of its own');
  assert.deepEqual((await L.session.gain([{ i: id(70), k: 'deed', c: 60 }])).rs.map((/** @type {any} */ x) => x.c), [60]);
  assert.equal(L.H.home.held.flags?.['log-deed-left'], undefined);
  assert.deepEqual((await L.session.gain([{ i: id(71), k: 'deed', c: 60 }])).rs.map((/** @type {any} */ x) => x.c), [60]);
  assert.equal(L.purse(), was + 120);
  assert.equal(L.H.home.held.flags?.['log-deed-left'], 1);
});

/**
 * The Lost and Found as the PTR runs it (LOST_SPOILS=home): the page's mailbox door (net/lostSpoils.js) over a box
 * that takes post, and the post's rows for the account. `day` and `slot` are the floors whose kills the service has.
 */
function lostStage(/** @type {any} */ P) {
  P.H.S.env.LOST_SPOILS = 'home';
  const raw = P.H.S.env.DB._raw;
  const io = { fetch: (/** @type {any} */ url, /** @type {any} */ init) => worker.fetch(new Request(url, init), P.H.S.env), base: 'https://accounts.invalid', secret: P.H.a.secret };
  const mail = lostSpoilsMail({ box: () => ({ state: 'ready', ioOf: () => io }) });
  const killed = (/** @type {number} */ day) => raw.prepare('INSERT OR IGNORE INTO gate_kills (day, account, boss, earned, at) VALUES (?, ?, ?, ?, ?)').run(day, P.player, 'tithe', 'dealt', nowS());
  const post = () => raw.prepare('SELECT item FROM server_post WHERE to_id = ?').all(P.player).map((/** @type {any} */ r) => JSON.parse(r.item));
  return { mail, killed, post };
}
/** A roll's items as a floor leaves them: each its place in the roll. */
const leftOf = (/** @type {any[]} */ ls) => ls.map((p, i) => ({ i, p })).filter((x) => x.p.kind === 'item').map((x) => ({ i: x.i, item: x.p.item }));

test("the Lost and Found played under claims on: a floor's leftovers reach the post through the home, the server's own pieces, once, and none of them reaches the pack as well (mutants: the home's send is not heard; the pieces are not spent from the roll; a repeat is refused)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const L = lostStage(P);
  L.killed(41);
  const r = await MINT.gate(P.player);
  // the court's burst asks the home for its roll; what is left on the floor as the player goes is mailed
  const roll = await servedSpoils('gate', r, () => []);
  assert.ok(roll);
  const left = leftOf(roll());
  assert.ok(left.length >= 1, 'the roll has pieces');
  assert.equal(await L.mail.send({ day: 41, pieces: left }), 'ok');
  assert.deepEqual(L.post().map(printOf).sort(), left.map((x) => printOf(x.item)).sort(), 'the post holds the server\'s pieces');
  // spent from the roll: the same pieces are never taken into the pack as well
  const one = left.find((x) => !x.item.stackable) ?? left[0];
  assert.equal((await P.session.pack({ as: [{ i: id(90), k: 'find', it: one.item }] })).rs[0].no, 'source');
  // the same send again, as when its answer was lost: a yes, and nothing new in the post
  assert.equal(await L.mail.send({ day: 41, pieces: left }), 'ok');
  assert.equal(L.post().length, left.length);
  // an Hour's floor by its own key, `sd:<slot>`
  P.H.S.env.DB._raw.prepare('INSERT INTO sd_kills (slot, account, boss, earned, lv, nonce, at) VALUES (?, ?, ?, ?, ?, ?, ?)').run(7, P.player, 'remnant', 'dealt', 30, 'n7', nowS());
  const hour = leftOf((await servedSpoils('sd', await MINT.sd(P.player), () => []))());
  assert.ok(hour.length >= 1, "the Hour's roll has pieces");
  assert.equal(await L.mail.send({ day: 'sd:7', pieces: hour }), 'ok');
  assert.equal(L.post().length, left.length + hour.length);
  assert.ok(!Object.keys(P.H.home.held.flags ?? {}).some((k) => k.startsWith('lost-')), JSON.stringify(P.H.home.held.flags));
});

test("the Lost and Found played under claims on: a cheating page is refused a piece the server never rolled, another fight's floor, another account's receipt, a forged one and its own send to the post (mutants: the source, the day, the account and the signature are not read; the post takes the page's own send)", async (t) => {
  t.after(after);
  const P = await stand('on');
  const L = lostStage(P);
  L.killed(41);
  L.killed(42);
  const r = await MINT.gate(P.player);
  const served = leftOf((await servedSpoils('gate', r, () => []))());
  const prints = new Set(served.map((x) => printOf(x.item)));
  // a Daedric longsword the floor never rolled, and a piece of the page's own roll: refused, and back to the pack
  const blade = createWeapon(WEAPONS.Longsword, 9, () => 0.5);
  const own = gateSpoilsList(0x0badf00d, 30, { x: 'dealt' }).find((p) => p.kind === 'item' && !p.item.stackable && !prints.has(printOf(p.item))).item;
  assert.equal(await L.mail.send({ day: 41, pieces: [{ i: 0, item: blade }] }), 'refused');
  assert.equal(await L.mail.send({ day: 41, pieces: [served[0], { i: served.at(-1).i + 1, item: own }] }), 'refused');
  assert.equal(P.H.home.held.flags?.['lost-source'], 2, 'both refused by the home, for their source');
  // the server's pieces sent as another fight's floor: no receipt of the page's is that floor's
  assert.equal(await L.mail.send({ day: 42, pieces: served }), 'refused');
  assert.equal((await P.session.leftovers({ p: 'gate', r, day: 42, pieces: served })).why, 'day');
  // another account's receipt, a receipt signed by another key, one with its seed changed
  assert.equal((await P.session.leftovers({ p: 'gate', r: await MINT.gate('someone-else-entirely'), day: 41, pieces: served })).why, 'acct');
  assert.equal((await P.session.leftovers({ p: 'gate', r: await MINT.gate(P.player, { key: stranger.privateKey }), day: 41, pieces: served })).why, 'sign');
  const [v, body, sig] = r.split('.');
  const seeded = Buffer.from(JSON.stringify({ ...JSON.parse(Buffer.from(body, 'base64url').toString()), c: 7 })).toString('base64url');
  assert.equal((await P.session.leftovers({ p: 'gate', r: `${v}.${seeded}.${sig}`, day: 41, pieces: served })).why, 'sign');
  // the page's own send to the post, the longsword as left on the floor: refused
  const direct = await P.H.S.call('/v1/post/lost', { day: 41, pieces: [{ i: 0, item: blade }] }, P.H.a.secret);
  assert.equal(direct.body?.error, 'lost-home', JSON.stringify(direct.body));
  assert.equal(L.post().length, 0, 'nothing reached the post');
  for (const why of ['source', 'day', 'acct', 'sign']) assert.ok(P.H.home.held.flags?.[`lost-${why}`] >= 1, why);
  // and the honest send of the same floor still goes
  assert.equal(await L.mail.send({ day: 41, pieces: served }), 'ok');
  assert.equal(L.post().length, served.length);
});

test("the Lost and Found under claims log: a refusal is counted and the page's own send goes to the post as before (mutant: log refuses)", async (t) => {
  t.after(after);
  const P = await stand('log');
  const L = lostStage(P);
  P.H.S.env.LOST_SPOILS = 'page';
  L.killed(41);
  const r = await MINT.gate(P.player);
  const served = leftOf((await servedSpoils('gate', r, () => []))());
  assert.equal((await P.session.leftovers({ p: 'gate', r, day: 41, pieces: [{ i: 0, item: createWeapon(WEAPONS.Longsword, 9, () => 0.5) }] })).why, 'off');
  assert.equal(P.H.home.held.flags?.['log-lost-source'], 1);
  assert.equal(await L.mail.send({ day: 41, pieces: served }), 'ok');
  assert.equal(L.post().length, served.length);
});
