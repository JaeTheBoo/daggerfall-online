// The sea's sales as the home's acts where the server holds the fleet (systems/yardActs.js): the men aboard a ship of
// the record are counted on it, signed on and off her at an exchange's crew row by their acts; an isle's port past the
// Veil trades its goods by the same acts; a ship is bought with her whole crew. Honest bots sign men on and off and deal
// at an isle; cheating bots sell more men than the record holds, ask over the most a man fetches, deal far from the
// port, and sell off a ship the record never held. Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { YARD_RULES, portOfPlace, hullCrew, yardCrewOf } from '../../src/systems/yardActs.js';
import { exchangeOf, CREW } from '../../src/systems/naval/tradeGoods.js';
import { crewRowOf, crewPayMost } from '../../src/systems/naval/crewTrade.js';
import { townExchangeFactors } from '../../src/net/townEconLaw.js';
import { sharedClassicMinutes, WORLD_CELL } from '../../src/net/wire.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { totalGoldAmount } from '../../src/systems/court.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';
import { veilhaven } from '../../src/world/ethericSea.js';
import { ETHER_REGION } from '../../src/world/etherPlaces.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** Gothway and its own map pixel, a port key the page's list writes for it. */
const TOWN = 'town:m233992630';
const TOWN_KEY = '182,160';
const GOTHWAY = { key: TOWN_KEY, name: 'Gothway', px: 182, py: 160, region: 17, crown: 'Daggerfall' };
/** Veilhaven, the isles' port past the Veil, and the world cell it lies in. */
const HAVEN = veilhaven();
const HAVEN_KEY = `${HAVEN.px},${HAVEN.py}`;
const HAVEN_CELL = `world:${Math.floor(HAVEN.px / WORLD_CELL)},${Math.floor(HAVEN.py / WORLD_CELL)}`;
const HAVEN_PORT = { key: HAVEN_KEY, name: HAVEN.name, px: HAVEN.px, py: HAVEN.py, region: ETHER_REGION, crown: null, ether: true };
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const sheetOf = (/** @type {number} */ gold) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items: [] });
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
const town = townExchangeFactors(50);
const goldOf = (/** @type {any} */ f) => (f?.own?.c ?? 0) + (f?.own?.p ?? 0);
/** Crew's row as the page's exchange reads it at `port`: no captain's stars, a middling town. */
const crewAt = (/** @type {any} */ port) => crewRowOf(port, today(), { town });

/** A home under claims `claims` and `mode`, holding `gold`, seated at `room`, the real judge behind it. */
async function homeIn(/** @type {string} */ claims, /** @type {string} */ mode, gold = 500_000, room = TOWN) {
  const A = await standHome(claims, snapshotPlayer(sheetOf(gold)));
  A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(room, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { ...a, i: U(1000 + n) } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  return { ...A, ask };
}
/** The page's acts sent through home `X` for `entity`, the fleet held. */
function pageOn(/** @type {any} */ X, /** @type {any} */ entity) {
  let n = 500;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
}
const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};
/** A crewed ship's side of the window (scenes/naval/crewDeal.js), `crew` of her `whole` aboard. */
function dealOf(/** @type {number} */ crew, /** @type {number} */ whole) {
  const d = {
    crew,
    stands: () => ({ crewed: true, crew: d.crew, maxCrew: whole, room: whole - d.crew, spare: d.crew, why: 'none' }),
    signOn: (/** @type {number} */ k) => {
      const n = Math.min(k, whole - d.crew);
      d.crew += n;
      return { n, joined: [] };
    },
    signOff: (/** @type {number} */ k) => {
      const n = Math.min(k, d.crew);
      d.crew -= n;
      return { n, left: [] };
    },
  };
  return d;
}

test("the crew's rules: a ship is bought with her whole aboard, men are signed on at no less than the day's least and off at no more than a man fetches, never more than the record holds, near the port alone (mutants: the record's count not read; the most a man fetches not read; the whole not read where no act ran)", { skip }, () => {
  const e = sheetOf(500_000);
  assert.equal(YARD_RULES.shipyardBuy(e, { h: 3, u: 31 }).ok, true);
  assert.equal(yardCrewOf(e.yardShips[0]), hullCrew(3));
  assert.ok(hullCrew(3) > 42 && hullCrew(0) === 0);
  e.yardShips = [{ ...e.yardShips[0], c: 40 }];
  // Gothway wants men: it signs on two a day and takes thirty off
  const r = crewAt(GOTHWAY);
  assert.ok(r.sells >= 2 && r.buys >= 4, JSON.stringify(r));
  const at = { k: TOWN_KEY, at: TOWN };
  const gold = totalGoldAmount(e);
  assert.equal(YARD_RULES.crewBuy(e, { u: 31, n: 2, p: r.sell, ...at }).ok, true);
  assert.deepEqual([yardCrewOf(e.yardShips[0]), totalGoldAmount(e)], [42, gold - 2 * r.sell]);
  assert.equal(YARD_RULES.crewBuy(e, { u: 31, n: r.sells + 1, p: r.sell, ...at }).ok, false, 'more than the exchange signs on');
  assert.equal(YARD_RULES.crewBuy(e, { u: 31, n: 2, p: 1, ...at }).ok, false, 'under the least');
  assert.equal(YARD_RULES.crewBuy(e, { u: 99, n: 1, p: r.sell, ...at }).ok, false, 'a ship the record never held');
  assert.equal(YARD_RULES.crewSell(e, { u: 31, n: 2, p: r.buy, ...at }).ok, true);
  assert.deepEqual([yardCrewOf(e.yardShips[0]), totalGoldAmount(e)], [40, gold - 2 * r.sell + 2 * r.buy]);
  // the cheats: more men than the record holds, a price over the most a man fetches, a port far from the seat
  assert.equal(YARD_RULES.crewSell(e, { u: 31, n: 41, p: r.buy, k: '1,1' }).ok, false, 'more than the record holds');
  assert.equal(YARD_RULES.crewSell(e, { u: 31, n: 1, p: crewPayMost(0) + 1, ...at }).ok, false, 'over the most');
  assert.equal(YARD_RULES.crewSell(e, { u: 31, n: 1, p: r.buy, k: '500,300', at: TOWN }).ok, false, 'a port far away');
  assert.equal(YARD_RULES.crewSell(e, { u: 99, n: 1, p: r.buy, ...at }).ok, false, 'a ship the record never held');
  assert.equal(yardCrewOf(e.yardShips[0]), 40);
  // men she lost at sea no server saw: the record counts her full at her whole, whatever she signs on past it
  e.yardShips = [{ ...e.yardShips[0], c: hullCrew(3) }];
  assert.equal(YARD_RULES.crewBuy(e, { u: 31, n: 2, p: r.sell, ...at }).ok, true, 'a buy to replace men lost');
  assert.equal(yardCrewOf(e.yardShips[0]), hullCrew(3));
  assert.equal(YARD_RULES.crewBuy(e, { u: 31, n: hullCrew(3) + 1, p: r.sell, k: '1,1' }).ok, false, 'more than her whole at once');
});

test("an isle's port past the Veil deals by the acts: its goods and its men at the isle's own rows, near its pixel alone (mutants: the isle's port not read)", { skip }, () => {
  assert.equal(HAVEN.kind, 'port');
  assert.deepEqual(portOfPlace({ room: HAVEN_CELL, regionIndex: ETHER_REGION }, HAVEN_KEY), { key: HAVEN_KEY, px: HAVEN.px, py: HAVEN.py, region: ETHER_REGION, crown: null, ether: true });
  const row = /** @type {any} */ (exchangeOf(HAVEN_PORT, today(), {}, 0, null).find((g) => g.sells > 2));
  assert.ok(row, 'the isle deals in a good today');
  const e = sheetOf(500_000);
  const at = { k: HAVEN_KEY, at: HAVEN_CELL };
  assert.equal(YARD_RULES.cargoBuy(e, { g: row.id, n: 2, p: row.sell, ...at }).ok, true);
  assert.deepEqual(e.yardCargo, { [row.id]: 2 });
  assert.equal(YARD_RULES.cargoSell(e, { g: row.id, n: 1, p: row.sell * 3, ...at }).ok, false, 'over the most');
  assert.equal(YARD_RULES.cargoSell(e, { g: row.id, n: 2, p: row.buy, ...at }).ok, true);
  assert.equal(YARD_RULES.cargoBuy(e, { g: row.id, n: 1, p: row.sell, k: HAVEN_KEY, at: 'world:20,10' }).ok, false, 'a cell far from it');
  // the isle's men
  assert.equal(YARD_RULES.shipyardBuy(e, { h: 3, u: 8 }).ok, true);
  const c = crewAt(HAVEN_PORT);
  assert.equal(YARD_RULES.crewSell(e, { u: 8, n: 2, p: c.buy, ...at }).ok, true);
  assert.equal(yardCrewOf(e.yardShips[0]), hullCrew(3) - 2);
});

test("the exchange's men played where the fleet is held: signed on and off a ship of the record by the acts, the men the record never held paid as the sea's; the home refuses a sale past the record, over the most, or far from the port (mutants: the crew sold unasked; the rest a trade; the record's count not read)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'fleet:server');
  const entity = sheetOf(500_000);
  pageOn(X, entity);
  const bought = await X.ask('shipyardBuy', { h: 2 });
  assert.equal(bought?.ok, true, JSON.stringify(bought));
  const uid = bought.set.yardShips[0].u;
  entity.yardShips = bought.set.yardShips;
  assert.equal(yardCrewOf(entity.yardShips[0]), hullCrew(2));
  const credited = /** @type {[number, string][]} */ ([]);
  const ledger = { dealtAt: () => ({}), stats: () => ({ trade: 0 }), rank: () => ({ rank: 0, title: '' }), deal: () => {}, note: () => {} };
  const office = createHarbourOffice({
    ledger,
    day: today,
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays a dealing'),
    credit: (/** @type {number} */ n, kind = 'trade') => credited.push([n, kind]),
    port: () => GOTHWAY,
    town: { exchangeAt: () => town },
  });
  const r = crewAt(GOTHWAY);
  const deal = dealOf(hullCrew(2), hullCrew(2));
  const x = () => /** @type {any} */ (office.exchange({ uid, cargo: [], crewDeal: deal }));
  // the honest bot: ten men off at the server's price, two back on (Gothway signs on two), the gold the home's change
  const lastDid = () => X.ws.all('did').at(-1);
  const off = await x().sell(CREW.id, 10);
  assert.equal(off.ok, true, off.text);
  assert.deepEqual([yardCrewOf(entity.yardShips[0]), deal.crew, credited], [hullCrew(2) - 10, hullCrew(2) - 10, []]);
  assert.equal(goldOf(lastDid()), 10 * r.buy);
  const on = await x().buy(CREW.id, 5);
  assert.equal(on.ok, true, on.text);
  assert.deepEqual([yardCrewOf(entity.yardShips[0]), deal.crew], [hullCrew(2) - 8, hullCrew(2) - 8]);
  assert.equal(goldOf(lastDid()), -2 * r.sell);
  // the cheating bots through the home
  assert.equal((await X.ask('crewSell', { u: uid, n: hullCrew(2), p: r.buy, k: TOWN_KEY }))?.ok, false, 'more men than the record holds');
  assert.equal((await X.ask('crewSell', { u: uid, n: 1, p: crewPayMost(0) + 1, k: TOWN_KEY }))?.ok, false, 'over the most');
  assert.equal((await X.ask('crewSell', { u: uid, n: 1, p: r.buy, k: '500,300' }))?.ok, false, 'a port far away');
  assert.equal((await X.ask('crewSell', { u: uid + 1, n: 1, p: r.buy, k: TOWN_KEY }))?.ok, false, 'a ship it never had');
  // the record's men sold through the home but two, the page's ship keeping hers (as men the yard put aboard): of four
  // sold, the record's two go by the act and the rest are the sea's
  let left = yardCrewOf(entity.yardShips[0]);
  while (left > 2) {
    const n = Math.min(left - 2, r.buys);
    const d = await X.ask('crewSell', { u: uid, n, p: r.buy, k: TOWN_KEY });
    assert.equal(d?.ok, true, JSON.stringify(d));
    entity.yardShips = d.set.yardShips;
    left -= n;
  }
  const rest = await x().sell(CREW.id, 4);
  assert.equal(rest.ok, true, rest.text);
  assert.deepEqual([yardCrewOf(entity.yardShips[0]), credited], [0, [[2 * r.buy, 'sea']]]);
});

test("an isle's goods played where the fleet is held: bought into the record and sold out of it by the acts, none of it paid as the sea's (mutants: an isle's goods kept off the acts)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'fleet:server', 500_000, HAVEN_CELL);
  const entity = sheetOf(500_000);
  pageOn(X, entity);
  const credited = /** @type {[number, string][]} */ ([]);
  const ledger = { dealtAt: () => ({}), stats: () => ({ trade: 0 }), rank: () => ({ rank: 0, title: '' }), deal: () => {}, note: () => {} };
  const office = createHarbourOffice({
    ledger,
    day: today,
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays a dealing'),
    credit: (/** @type {number} */ n, kind = 'trade') => credited.push([n, kind]),
    port: () => HAVEN_PORT,
    stow: (/** @type {any[]} */ hold, /** @type {any} */ it) => hold.push(it),
  });
  const row = /** @type {any} */ (exchangeOf(HAVEN_PORT, today(), {}, 0, null).find((g) => g.sells > 2 && g.buys > 2));
  const hold = /** @type {any[]} */ ([]);
  const b = await /** @type {any} */ (office.exchange({ cargo: hold })).buy(row.id, 2);
  assert.equal(b.ok, true, b.text);
  assert.deepEqual(entity.yardCargo, { [row.id]: 2 });
  const s = await /** @type {any} */ (office.exchange({ cargo: hold })).sell(row.id, 2);
  assert.equal(s.ok, true, s.text);
  assert.deepEqual([entity.yardCargo, credited], [{}, []]);
});
