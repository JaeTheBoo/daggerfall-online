// A crafting station's fee on the page (src/scenes/stationFeeHost.js): where a home holds the character and the service
// checks vouchers, the page asks the home for the fee and the work carries its voucher; a refused work's fee comes back
// once. Offline, or against a service from before vouchers, the page pays the fee itself as before. The home is a fake
// that runs the home's own station rule (server/src/stationActs.js); the service is the real Worker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { createStationFees, stationRoomOf, visitedCaravanOf, workRefusalText } from '../../src/scenes/stationFeeHost.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stationAnswer, stationKeptMark, stationKeptVoucher } from '../../server/src/stationActs.js';
import { ENCHANT_FEE, FORGE_FEE, LOOM_FEE, xpForRank } from '../../src/net/professionLaw.js';
import { voucherTrue, decorStationOf, OWN_STATION_FEE, STATION_FEES } from '../../src/net/stationLaw.js';
import { cacheScene, createSceneCache } from '../../src/systems/sceneCache.js';
import { CARAVAN_SCENE_NAME } from '../../src/systems/caravanRoom.js';
import { accountProf, SESSION_KEY, accountRefusalText } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { standService, sessionStorageOf } from '../accountDb.mjs';
import { _resetVaultKey } from '../../server-account/src/vault.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const KEY = 'vault-key-for-the-station-pins';
const CI = 'r0123456789abcdef0123';
const STEEL = 'ingot:steel';
const SWORD = 'longsword:steel';
const noWait = () => Promise.resolve();
const memStorage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) };
};
const ticks = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
/** Until `so` holds, bounded by time and not by turns: the home's WebCrypto works off the loop, and a busy machine
 *  needs more turns than a quiet one. It waits on the home's answers, not on what they pay, so a wrong payment
 *  still fails. */
const until = async (/** @type {() => boolean} */ so, ms = 10_000) => {
  const end = Date.now() + ms;
  while (!so() && Date.now() < end) await new Promise((r) => setImmediate(r));
  assert.ok(so(), 'the home answered');
};

/** A realm character's page entity with `gold` coins and the pack's `items`. */
function entityOf({ gold = 0, items = [], id = CI } = {}) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, { goldPieces: gold, characterId: id, items });
  return e;
}

/** A home that works the station acts out by the home's own rule on the page's save, places its numbered change as a
 *  session places it, and keeps what it took by id. `asked` holds each act asked, `answered` counts those it answered. */
function stationHome(entity, ci = CI) {
  let n = 0;
  /** @type {unknown} */
  let clock = null;
  /** @type {Map<string, any>} */
  const byId = new Map();
  const home = {
    lost: null,
    ca: 0,
    /** @type {string[]} */ asked: [],
    /** @type {any[]} */ args: [],
    answered: 0,
    async act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      try {
        return await answer(k, a, settle);
      } finally {
        home.answered++;
      }
    },
  };
  async function answer(/** @type {string} */ k, /** @type {any} */ a, /** @type {(r: any, x: boolean) => any} */ settle) {
    home.asked.push(k);
    home.args.push(a);
    if (byId.has(a.i)) return settle({ ...byId.get(a.i), ...(await stationKeptVoucher({ VAULT_KEY: KEY }, ci, clock, k, a.i)) }, false);
    const save = JSON.parse(JSON.stringify(snapshotPlayer(entity)));
    const r = await stationAnswer({ VAULT_KEY: KEY }, ci, k, a, save, clock);
    if (!r.ok) return settle({ ok: false, why: r.why }, false);
    const own = { ...r.own, n: ++n };
    placeChange(entity, own);
    home.ca = n;
    clock = stationKeptMark(clock, k, a, a.i, r.own);
    byId.set(a.i, { ok: true, set: {}, own });
    return settle({ ok: true, set: {}, own, ...(r.v ? { v: r.v } : {}) }, false);
  }
  return home;
}

/** A book as the press reads it: the service's word on vouchers, and who it hands a refusal to. */
const bookOf = (stations) => {
  const book = { state: { stations }, refund: /** @type {any} */ (null), setStationRefund: (fn) => (book.refund = fn) };
  return book;
};

test('station fees: offline the page pays itself; a fee is never asked of a home that is not there', async () => {
  setActHome(null);
  const fees = createStationFees({ book: bookOf(true) });
  const press = fees.press('forge', FORGE_FEE);
  assert.equal(press.home, false);
  assert.deepEqual(await press.pay(), { ok: true, st: null });
});

test('station fees: a new page meeting an old service pays the fee itself, and sends no voucher', async () => {
  const e = entityOf({ gold: 100 });
  const home = stationHome(e);
  setActHome(home, e);
  const press = createStationFees({ book: bookOf(false) }).press('forge', FORGE_FEE);
  assert.equal(press.home, false);
  assert.deepEqual(await press.pay(), { ok: true, st: null });
  assert.deepEqual(home.asked, [], 'no fee asked of the home');
  assert.equal(e.goldPieces, 100, 'the host pays it on the answer, as before');
  setActHome(null);
});

test('station fees: through the home the fee is the home\'s change, coin first, and its voucher is the work\'s', async () => {
  const e = entityOf({ gold: 20, items: [realmLetterOfCredit(100)] });
  const home = stationHome(e);
  setActHome(home, e);
  const press = createStationFees({ book: bookOf(true) }).press('forge', FORGE_FEE);
  assert.equal(press.home, true);
  const paid = await press.pay();
  assert.equal(paid.ok, true, JSON.stringify(paid));
  const parts = await voucherTrue(KEY, CI, paid.st.v);
  assert.deepEqual([parts?.f, parts?.g], ['forge', FORGE_FEE]);
  assert.equal(e.goldPieces, 0);
  assert.equal(e.items[0].value, 100 - (FORGE_FEE - 20), 'the rest from the letter');
  // a free station's work names its room, and asks the home nothing
  const room = /** @type {[number, number]} */ ([1050578, 12]);
  const at = (/** @type {string} */ f) => (f === 'forge' ? room : null);
  assert.deepEqual(await createStationFees({ book: bookOf(true), freeRoom: at }).press('forge', 0).pay(), { ok: true, st: { free: room } });
  assert.deepEqual(home.asked, ['stationFee']);
  setActHome(null);
});

test("station fees: a free station in a room the service cannot find pays the station's fee through the home; a shop's never names a room (mutants: a free station on the page's word)", async () => {
  const e = entityOf({ gold: 200 });
  const home = stationHome(e);
  setActHome(home, e);
  const fees = createStationFees({ book: bookOf(true), freeRoom: (f) => (f === 'forge' ? [1050578, 12] : null) });
  const loom = await fees.press('loom', 0).pay();
  assert.deepEqual([loom.ok, typeof loom.st?.v, loom.st?.free], [true, 'string', undefined], 'a caravan or a cabin');
  assert.equal(e.goldPieces, 200 - LOOM_FEE);
  const shop = await fees.press('forge', FORGE_FEE).pay();
  assert.deepEqual([shop.ok, typeof shop.st?.v], [true, 'string'], "a smith's forge pays, whatever room the player's home is");
  assert.deepEqual(await fees.press('', 0).pay(), { ok: true, st: null }, 'a work that asks no fee');
  assert.deepEqual(home.asked, ['stationFee', 'stationFee']);
  setActHome(null);
});

test("station fees: a free station's room is the online home or hall the player stands in, or the palace, where that station stands free; a deed's house, a cabin, a caravan, a private visit and a room without the station name none, in the Bay and past it (mutants: a free station on the page's word; a deed's room named; the station unread)", () => {
  const free = () => ({ kind: 'home', fee: 0 });
  const modes = (/** @type {any} */ b, /** @type {any} */ house, /** @type {any} */ here = { forgeHere: free }) => ({ interiorBuilding: b, portalBookHere: () => house, ...here });
  for (const map of [1050578, 3_400_123]) {
    const b = { townMapId: map, buildingKey: 12, buildingType: BUILDING_TYPES.House1 };
    const home = { home: { own: true }, deed: false, mapId: map, buildingKey: 12 };
    assert.deepEqual(stationRoomOf(modes(b, home), 'forge'), [map, 12], 'an online home or a hall');
    assert.equal(stationRoomOf(modes(b, home), 'loom'), null, "no loom stands in the room: a chain's work at one pays its fee");
    assert.equal(stationRoomOf(modes(b, home, { forgeHere: () => ({ kind: 'shop', fee: FORGE_FEE }) }), 'forge'), null, 'a station that asks a fee');
    assert.equal(stationRoomOf(modes(b, home, { forgeHere: () => null }), 'forge'), null, 'no station here');
    assert.equal(stationRoomOf(modes(b, { home: null, deed: true, mapId: map, buildingKey: 12 }), 'forge'), null, "a deed's house: its pieces stand in no record of the service");
    assert.equal(stationRoomOf(modes(b, { home: null, deed: false, mapId: map, buildingKey: 12 }), 'forge'), null);
    assert.equal(stationRoomOf(modes(b, null), 'forge'), null, 'a cabin, a caravan or a private visit');
    const palace = { townMapId: map, buildingKey: 3, buildingType: BUILDING_TYPES.Palace };
    assert.deepEqual(stationRoomOf(modes(palace, null), 'forge'), [map, 3], "the palace's Charter Room");
    assert.equal(stationRoomOf(modes(b, home), 'anvil'), null, 'no such station');
  }
  assert.equal(stationRoomOf(modes(null, null), 'forge'), null, 'outdoors');
  assert.equal(stationRoomOf(null, 'forge'), null);
  // every station that asks a fee has its reader on the world's modes, by the name the host reads it
  const world = src('src/scenes/worldModes.js');
  const names = { alchemy: 'alchemyHere', enchant: 'enchantHere', forge: 'forgeHere', jewel: 'jewellerHere', loom: 'loomHere', mason: 'masonHere', workbench: 'workbenchHere' };
  assert.deepEqual(Object.keys(names).sort(), Object.keys(STATION_FEES).sort());
  const b = { townMapId: 1050578, buildingKey: 12, buildingType: BUILDING_TYPES.House1 };
  for (const [f, name] of Object.entries(names)) {
    assert.ok(world.includes(`\n    ${name}() {\n`), `${name} is a reader of the world's modes`);
    assert.deepEqual(stationRoomOf(modes(b, { home: { own: true }, mapId: 1050578, buildingKey: 12 }, { [name]: free }), f), [1050578, 12], f);
  }
  const host = src('src/scenes/professionsHost.js');
  assert.match(host, /createStationFees\(\{ book: profBook, say: \(text\) => townTalk\.say\(text\), freeRoom: \(f\) => stationRoomOf\(host\.modes, f\), visitedCaravan: \(\) => visitedCaravanOf\(host\.modes\) \}\)/);
});

test("station fees: in another player's caravan a free station names that caravan to the home; a shop's, and one in the player's own caravan, name none", async () => {
  const parkKey = '0123456789abcdef01234567';
  assert.equal(visitedCaravanOf({ caravanVisit: { privateRoom: `caravan:${parkKey}` } }), parkKey);
  assert.equal(visitedCaravanOf({ caravanVisit: null }), null, 'my own caravan, or no caravan');
  assert.equal(visitedCaravanOf({ caravanVisit: { privateRoom: 'owned:x' } }), null, 'no caravan room');
  assert.equal(visitedCaravanOf(null), null);
  const visitor = entityOf({ gold: 200 });
  const home = stationHome(visitor);
  setActHome(home, visitor);
  let standsIn = /** @type {string | null} */ (parkKey);
  const fees = createStationFees({ book: bookOf(true), visitedCaravan: () => standsIn });
  await fees.press('alchemy', 0).pay();
  await fees.press('forge', FORGE_FEE).pay();
  standsIn = null;
  await fees.press('loom', 0).pay();
  assert.deepEqual(
    home.args.map((a) => [a.f, a.own, a.cv]),
    [
      ['alchemy', 1, parkKey],
      ['forge', undefined, undefined],
      ['loom', 1, undefined],
    ],
  );
  setActHome(null);
});

/** A realm character with `gold` coins whose caravan, as its save keeps it, holds a station of each kind in `stations`. */
function caravanOwner(gold, stations) {
  const owner = entityOf({ gold });
  owner.sceneCache = createSceneCache();
  const decor = stations.map((station, i) => ({ id: `piece${i}`, station: decorStationOf(station), pos: [0, 0, 0], rot: [0, 0, 0] }));
  cacheScene(owner.sceneCache, CARAVAN_SCENE_NAME, { decor });
  return owner;
}

test("station fees: every station in the character's own caravan is free through the home, with no gold at all, and nothing moves", async () => {
  const stations = Object.keys(STATION_FEES);
  const owner = caravanOwner(0, stations);
  const home = stationHome(owner);
  setActHome(home, owner);
  const fees = createStationFees({ book: bookOf(true) });
  for (const station of stations) {
    const paid = await fees.press(station, 0).pay();
    assert.equal(paid.ok, true, `${station}: ${JSON.stringify(paid)}`);
    const parts = await voucherTrue(KEY, CI, paid.st.v);
    assert.deepEqual([parts?.f, parts?.g], [station, OWN_STATION_FEE], station);
  }
  assert.equal(home.asked.length, stations.length, 'each asked of the home, never refused on the page');
  assert.equal(owner.goldPieces, 0);
  setActHome(null);
});

test("station fees: an own station the home's save does not hold is the home's to refuse, and a full purse pays the station's fee", async () => {
  const poor = caravanOwner(0, ['forge']);
  const home = stationHome(poor);
  setActHome(home, poor);
  const refused = await createStationFees({ book: bookOf(true) }).press('loom', 0).pay();
  assert.equal(refused.ok, false);
  assert.deepEqual(home.asked, ['stationFee'], 'the home answered it');
  assert.equal(poor.goldPieces, 0);
  const rich = caravanOwner(200, ['forge']);
  setActHome(stationHome(rich), rich);
  const paid = await createStationFees({ book: bookOf(true) }).press('loom', 0).pay();
  assert.equal(paid.ok, true, JSON.stringify(paid));
  assert.equal(rich.goldPieces, 200 - LOOM_FEE);
  setActHome(null);
});

test('station fees: a fee the purse and letters cannot meet is refused in the page\'s words, and nothing moves', async () => {
  const e = entityOf({ gold: 10 });
  const home = stationHome(e);
  setActHome(home, e);
  const paid = await createStationFees({ book: bookOf(true) }).press('forge', FORGE_FEE).pay();
  assert.deepEqual(paid, { ok: false, text: 'You do not have enough gold for the fee.' });
  assert.deepEqual(home.asked, [], 'refused before the home is asked');
  assert.equal(e.goldPieces, 10);
  assert.equal(workRefusalText({ error: 'station-fee', text: paid.text }), paid.text);
  assert.equal(workRefusalText({ error: 'voucher-used' }), accountRefusalText('voucher-used'));
  setActHome(null);
});

test("station fees: a disenchant of many pieces asks one payment of a fee for each, and a purse short of them all is refused before the home is asked (mutants: one fee for them all)", async () => {
  const e = entityOf({ gold: 3 * ENCHANT_FEE });
  const home = stationHome(e);
  setActHome(home, e);
  const fees = createStationFees({ book: bookOf(true) });
  const pieces = 2;
  const { ok, st } = await fees.press('enchant', ENCHANT_FEE, undefined, pieces).pay();
  assert.equal(ok, true);
  assert.equal(home.args[0].n, pieces);
  assert.equal((await voucherTrue(KEY, CI, st.v))?.g, pieces * ENCHANT_FEE);
  assert.equal(e.goldPieces, ENCHANT_FEE);
  const short = await fees.press('enchant', ENCHANT_FEE, undefined, pieces).pay();
  assert.deepEqual(short, { ok: false, text: 'You do not have enough gold for the fee.' });
  assert.equal(home.asked.length, 1, 'refused before the home is asked');
  await fees.press('enchant', ENCHANT_FEE, undefined, 1).pay();
  assert.equal(Object.hasOwn(home.args[1], 'n'), false, 'one piece: the act as it always was');
  assert.equal(e.goldPieces, 0);
  setActHome(null);
});

test('station fees: a refusal gives the fee back once, and says so once (mutants: refund paid twice)', async () => {
  const e = entityOf({ gold: 100 });
  const home = stationHome(e);
  setActHome(home, e);
  const said = [];
  const book = bookOf(true);
  const fees = createStationFees({ book, say: (t) => said.push(t) });
  const { st } = await fees.press('forge', FORGE_FEE).pay();
  assert.equal(e.goldPieces, 100 - FORGE_FEE);
  const { refusalSig } = await import('../../src/net/stationLaw.js');
  const rs = await refusalSig(KEY, CI, st.v.split('.')[0]);
  book.refund(st.v, rs);
  await until(() => home.answered === 2);
  await ticks();
  assert.equal(e.goldPieces, 100);
  book.refund(st.v, rs);
  await until(() => home.answered === 3);
  await ticks();
  assert.equal(e.goldPieces, 100, 'once');
  assert.deepEqual(said, ['The work was not made, so the station fee was given back.']);
  assert.deepEqual(home.asked, ['stationFee', 'stationRefund', 'stationRefund']);
  setActHome(null);
});

/** Mac at the real service with Smithing 10 and Steel; his book and the page's fees through a fake home on his entity. */
async function realStand({ old = false } = {}) {
  _resetVaultKey();
  const s = await standService({ VAULT_KEY: KEY, PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, 'smithing', xpForRank(10));
  const give = (n) =>
    raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
      ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`).run(mac.id, mac.character, STEEL, n);
  give(8);
  const bodies = [];
  // an old service: its state says nothing of vouchers
  const fetch = async (u, i) => {
    if (String(u).endsWith('/v1/prof/temper')) bodies.push(JSON.parse(i.body));
    const res = await s.fetch(u, i);
    if (!old || !String(u).endsWith('/v1/prof/state')) return res;
    const { stations, ...rest } = await res.json();
    return Response.json(rest, { status: res.status });
  };
  const door = accountProf({ fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  const e = entityOf({ gold: 100, id: mac.character });
  const home = stationHome(e, mac.character);
  setActHome(home, e);
  const said = [];
  const fees = createStationFees({ book, say: (t) => said.push(t) });
  const held = () => Number(raw.prepare('SELECT COALESCE(SUM(qty), 0) AS n FROM prof_stores WHERE player = ? AND material = ?').get(mac.id, STEEL).n);
  return { s, raw, mac, give, book, e, home, fees, said, bodies, held };
}

test('station fees: new page, new service: the work carries its voucher, a refused one gives the fee back once, and a made one keeps it', async () => {
  const t = await realStand();
  assert.equal(t.book.state.stations, true);
  // the Stores emptied behind the page's back: the service refuses, and its signed refusal brings the fee back
  t.give(0);
  const press = t.fees.press('forge', FORGE_FEE);
  assert.equal(press.home, true);
  const refused = await t.book.temper(SWORD, 1, null, { pay: press.pay });
  assert.equal(refused.ok, false);
  assert.equal(typeof t.bodies.at(-1).v, 'string', 'the work carried its voucher');
  await until(() => t.home.answered === 2);
  await ticks();
  assert.equal(t.e.goldPieces, 100, 'given back');
  assert.deepEqual(t.home.asked, ['stationFee', 'stationRefund']);
  assert.equal(t.said.length, 1);
  // the Stores back: the work is made, and its fee stays paid once
  t.give(8);
  const made = await t.book.temper(SWORD, 1, null, { pay: t.fees.press('forge', FORGE_FEE).pay });
  assert.equal(made.ok, true, JSON.stringify(made));
  await until(() => t.home.answered === 3);
  await ticks();
  assert.equal(t.e.goldPieces, 100 - FORGE_FEE);
  assert.equal(t.held(), 8 - 2);
  assert.deepEqual(t.home.asked, ['stationFee', 'stationRefund', 'stationFee']);
  setActHome(null);
});

test('station fees: new page, old service: no voucher is sent and the home is asked nothing', async () => {
  const t = await realStand({ old: true });
  assert.equal(t.book.state.stations, false);
  const press = t.fees.press('forge', FORGE_FEE);
  assert.equal(press.home, false);
  const r = await t.book.temper(SWORD, 1, null, { pay: press.pay });
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.equal('v' in t.bodies.at(-1), false);
  assert.deepEqual(t.home.asked, []);
  assert.equal(t.e.goldPieces, 100, 'the host pays it on the answer, as before');
  setActHome(null);
});

/** A home with no room for the first `full` asks, and a clock that its page waits on. */
function fullHome(entity, full) {
  const home = stationHome(entity);
  const { act } = home;
  const clock = { now: 0, slept: 0 };
  let refused = 0;
  home.act = async (k, a, settle = (r) => r) => (refused < full ? (refused++, settle({ ok: false, why: 'busy' }, false)) : act(k, a, settle));
  setActHome(home, entity);
  const said = [];
  const fees = createStationFees({
    book: bookOf(true),
    say: (text) => said.push(text),
    now: () => clock.now,
    sleep: async (ms) => {
      clock.now += ms;
      clock.slept++;
      clock.onSleep?.();
    },
  });
  return { home, fees, clock, said, refused: () => refused };
}

test('station fees: a home with no room this minute is asked again until it takes the fee, which is paid once and the wait said once (mutants: refused at the first; the wait said each time)', async () => {
  const e = entityOf({ gold: 200 });
  const t = fullHome(e, 4);
  const told = [];
  const paid = await t.fees.press('forge', FORGE_FEE, (text) => told.push(text)).pay();
  assert.deepEqual([paid.ok, typeof paid.st?.v, t.clock.slept], [true, 'string', 4], JSON.stringify(paid));
  assert.equal(e.goldPieces, 200 - FORGE_FEE);
  assert.deepEqual(told, ['The realm takes a few station fees at a time. Your work goes on within a minute.']);
  assert.deepEqual(t.said, [], 'the page that hears it says it, not the HUD');
  setActHome(null);
});

test('station fees: a home full past the minute is given up, and so is a fee whose character has gone; a fee refused for its gold is asked once (mutants: asked for ever; another character pays; every refusal asked again)', async () => {
  const e = entityOf({ gold: 200 });
  const stuck = fullHome(e, Infinity);
  assert.equal((await stuck.fees.press('forge', FORGE_FEE).pay()).ok, false);
  assert.ok(stuck.clock.now >= 60_000 && stuck.clock.now <= 90_000, String(stuck.clock.now));
  assert.equal(stuck.said.length, 1, 'with no page to hear it, the HUD says it');
  const left = fullHome(e, 1);
  const other = entityOf({ gold: 200, id: 'r1111111111111111111' });
  left.clock.onSleep = () => setActHome(left.home, other);
  assert.equal((await left.fees.press('forge', FORGE_FEE).pay()).ok, false);
  assert.deepEqual([left.home.asked, other.goldPieces, e.goldPieces], [[], 200, 200]);
  const poor = entityOf({ gold: 1 });
  const broke = fullHome(poor, 0);
  assert.equal((await broke.fees.press('forge', FORGE_FEE).pay()).ok, false);
  assert.deepEqual([broke.clock.slept, broke.said.length], [0, 0]);
  setActHome(null);
});

test('station fees: the host asks the fee through the module, and pays itself only where the home does not', () => {
  const host = src('src/scenes/professionsHost.js');
  assert.match(host, /createStationFees\(\{ book: profBook/);
  for (const station of ["'alchemy'", "loom ? 'loom' : 'forge'", "workStation('smelt', { recipe }) ?? 'forge'", "station ?? ''"])
    assert.ok(host.includes(`fees.press(${station}`), station);
  assert.match(host, /const station = workStation\('craft', \{ recipe \}\);/, "a craft's own station, none for a dish or a Socket Kit");
  assert.match(host, /disenchant: createDisenchant\(\{\n\s*playerEntity, book: profBook, fees, session: realmSession,\n\s*stationHere: \(\) => host\.modes\?\.enchantHere\?\.\(\) \?\? null,/);
  // every fee the page pays itself is off the home's path; a disenchant's is disenchantHost.js's own
  const lines = host.split('\n').filter((l) => /deductGold\(playerEntity/.test(l));
  assert.equal(lines.length, 3);
  for (const l of lines) assert.match(l, /press\.home/, l.trim());
  // the kept craft's and mix's fee, paid by the world host on the answer, is nought through the home; a mix away
  // from a station has no press and no fee
  assert.equal((host.match(/fee: press\.home \? 0 : fee,/g) ?? []).length, 1);
  assert.ok(host.includes('fee: press && !press.home ? fee : 0'));
  // a craft's chain works each press their own station, which the book asks once a work
  assert.ok(host.includes("const payAt = (/** @type {string} */ w) => fees.press(workStation('smelt', { recipe: w }) ?? 'forge', f.fee > 0 ? f.fee : 0, more.told).pay;"));
  assert.match(host, /pay: press\.pay, payAt \}, profMintCraft\)/);
});

test("station fees: new page, new service: a free station's work carries its room to the service, and the home is asked nothing (mutants: a free station on the page's word)", async () => {
  const t = await realStand();
  const room = /** @type {[number, number]} */ ([1050578, 12]);
  const r = await t.book.temper(SWORD, 1, null, { pay: createStationFees({ book: t.book, freeRoom: () => room }).press('forge', 0).pay });
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.deepEqual([t.bodies.at(-1).free, 'v' in t.bodies.at(-1)], [room, false]);
  assert.deepEqual(t.home.asked, []);
  setActHome(null);
});
