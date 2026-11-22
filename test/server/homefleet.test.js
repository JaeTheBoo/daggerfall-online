// The yard and the exchange where the server holds the fleet (`ownMode` `fleet:server`; systems/yardActs.js): a ship
// bought by the judged act gets her number from the home and enters the home's record; she is refitted and sold back
// at that record's worth; a good bought at a port's exchange enters the record and is sold out of it at a price the
// port's day allows. The home then refuses a `trade` gain, and the sea's other sales come as `sea`. Played through the
// real home, vault, account service and judge; the home's state and sockets are fakes, and the shipyard's and the
// exchange's page halves are driven over the real acts.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { YARD_RULES, yardSkills, yardRecOf, portOfPlace } from '../../src/systems/yardActs.js';
import { shipBuyPrice, shipSalePrice, shipWorth, shipSpec } from '../../src/systems/shipyards.js';
import { upgradeCost, UPGRADE_TIERS, fleetShip, fleetShips, shipLabel, titleDeed, _resetFleetForTests } from '../../src/systems/fleet.js';
import { UPGRADE_LINES } from '../../src/systems/fleet.js';
import { yardBuy, yardRecorded, yardCrewRecorded, yardCrewHeld } from '../../src/scenes/yardHeld.js';
import { fleetCarried } from '../../src/systems/fleetCarried.js';
import { FIELD_LAWS, YARD_SHIPS_MOST } from '../../src/net/realm/saveOwners.js';
import { ADMIRALTY_PRICE, CARRACK_HULL } from '../../src/systems/naval/harbourBoard.js';
import { mintDeed } from '../../src/systems/comeSailAway/comeSailAwayItems.js';
import { HULL_PRICES } from '../../src/systems/comeSailAway/comeSailAwayHulls.js';
import { exchangeOf, TRADE_MOST } from '../../src/systems/naval/tradeGoods.js';
import { townExchangeFactors } from '../../src/net/townEconLaw.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { ownModeRefusal, heldGroupsOf } from '../../src/net/realm/ownedFields.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { totalGoldAmount } from '../../src/systems/court.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { createShipyardHost } from '../../src/scenes/shipyardHost.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const MERC = SKILLS.Mercantile;
/** A Bay town, Gothway, and its own map pixel: a port key the page's list writes for it. */
const TOWN = 'town:m233992630';
const TOWN_KEY = '182,160';
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const sheetOf = (/** @type {number} */ gold) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items: [] });
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
/** A good's row at a port as the page's exchange asks it: no captain's stars, a middling town. */
const rowAt = (/** @type {any} */ port, /** @type {string} */ g, edge = 0) => exchangeOf(port, today(), {}, edge, townExchangeFactors(50)).find((r) => r.id === g);
/** The uses of slot `i` each numbered change told the page. */
const told = (/** @type {any} */ X, /** @type {number} */ i) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[i] ?? 0), 0);
const goldOf = (/** @type {any} */ f) => (f?.own?.c ?? 0) + (f?.own?.p ?? 0);

/** A home under claims `claims` and `mode`, holding `gold` and the record's ships `ships`, seated at `room`, the real
 *  judge behind it. */
async function homeIn(/** @type {string} */ claims, /** @type {string | undefined} */ mode, gold = 500_000, room = TOWN, ships = /** @type {any[] | null} */ (null)) {
  const A = await standHome(claims, snapshotPlayer(Object.assign(sheetOf(gold), ships ? { yardShips: ships } : {})));
  if (mode) A.env.OWN_MODE = mode;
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
  let q = 0;
  const gain = async (/** @type {any[]} */ cs) => {
    await A.send({ t: 'gain', q: ++q, cs });
    return A.ws.last('gained');
  };
  return { ...A, ask, gain };
}
test("the setting's words: a held group is `group:server` or `group:page` beside the copy's groups, and `measure` names none of them (mutants: the held words refused)", () => {
  assert.equal(ownModeRefusal('skills:server,fleet:server,guilds:server'), null);
  assert.deepEqual(heldGroupsOf('gold:measure, fleet : server,guilds:page'), ['fleet']);
  assert.notEqual(ownModeRefusal('fleet:measure'), null);
  assert.notEqual(ownModeRefusal('ships:server'), null);
});

const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};

test("the yard's rules: a ship bought at the counter's haggle enters the record with her value, a refit costs her next tier, a sale reads the record's worth; a ship the record lacks is refused (mutants: the price not read; the record not read; the refit's tier not read)", () => {
  const e = sheetOf(500_000);
  const sk = yardSkills(e);
  const price = shipBuyPrice(shipSpec(1).price, sk);
  assert.equal(YARD_RULES.shipyardBuy(e, { h: 1, u: 77 }).ok, true);
  assert.deepEqual([totalGoldAmount(e), e.yardShips], [500_000 - price, [{ u: 77, h: 1, v: HULL_PRICES[1] }]]);
  assert.equal(YARD_RULES.shipyardBuy(e, { h: 1, u: 77 }).ok, false, 'a number the record holds already');
  assert.equal(YARD_RULES.shipyardBuy(e, { h: 9, u: 78 }).ok, false, 'no such hull');
  assert.equal(YARD_RULES.shipyardBuy(sheetOf(10), { h: 2, u: 79 }).ok, false, 'a purse short');
  // her refits: each tier at the shipwright's gold, none past the last
  let left = totalGoldAmount(e);
  for (let tier = 0; tier < UPGRADE_TIERS; tier++) {
    assert.equal(YARD_RULES.shipRefit(e, { u: 77, l: 'hold' }).ok, true, `tier ${tier}`);
    left -= /** @type {any} */ (upgradeCost(1, 'hold', tier)).gold;
    assert.equal(totalGoldAmount(e), left);
  }
  assert.equal(YARD_RULES.shipRefit(e, { u: 77, l: 'hold' }).ok, false, 'every refit of that kind');
  assert.equal(YARD_RULES.shipRefit(e, { u: 78, l: 'hold' }).ok, false, 'no such ship of the record');
  // sold back at her record's worth, her hull four fifths whole, her refits in it
  const offer = shipSalePrice(shipWorth(yardRecOf(e.yardShips[0]), 0.8), sk);
  assert.equal(YARD_RULES.shipyardSell(e, { u: 77, s: 800 }).ok, true);
  assert.deepEqual([totalGoldAmount(e), e.yardShips], [left + offer, []]);
  assert.equal(YARD_RULES.shipyardSell(e, { u: 77, s: 1000 }).ok, false, 'sold once');
});

test("the fleet from before carried into the record once: each ship of the save's fleet the record lacks, at her hull's price with her refits to the last tier and her hull's whole crew, marked from before; a ship the record holds, a hull it has none of and a bad number left out; none past the record's room (mutants: a ship the record holds carried again; the refits dropped; the mark left off; the room unread)", () => {
  const save = {
    yardShips: [{ u: 5, h: 1, v: HULL_PRICES[1] }],
    modData: {
      Fleet: {
        ships: [
          { uid: 5, hull: 1, upgrades: { guns: 2 } },
          { uid: 6, hull: 4, value: 9_999_999, upgrades: { guns: 2, hull: 99, hold: 0 } },
          { uid: 7, hull: 9 },
          { uid: -1, hull: 2 },
          { uid: 8, hull: 0 },
        ],
      },
    },
  };
  assert.equal(fleetCarried(save), 2);
  assert.deepEqual(save.yardShips, [
    { u: 5, h: 1, v: HULL_PRICES[1] },
    { u: 6, h: 4, v: HULL_PRICES[4], r: { guns: 2, hull: UPGRADE_TIERS }, b: 1 },
    { u: 8, h: 0, v: HULL_PRICES[0], b: 1 },
  ]);
  assert.equal(FIELD_LAWS.yardShips(save.yardShips), true, "the record's law takes them");
  assert.equal(FIELD_LAWS.yardShips([{ u: 9, h: 1, v: 1, b: 2 }]), false, 'a mark that is none');
  assert.equal(fleetCarried(save), 0, "carried once: each is the record's now");
  assert.equal(fleetCarried({ yardShips: [] }), 0, 'a save with no fleet');
  const full = { yardShips: Array.from({ length: YARD_SHIPS_MOST }, (_, i) => ({ u: i + 1, h: 1, v: 1 })), modData: { Fleet: { ships: [{ uid: 9999, hull: 1 }] } } };
  assert.equal(fleetCarried(full), 0, "no room past the record's most");
});

test("a ship from before in the yard's rules: refitted at the shipwright's gold, sold back for none of the record's gold and gone from it, her men dealt by no act; the Admiralty's carrack bought at her price and value, never short or in a dungeon (mutants: the sale paid; the men sold by the act; the men bought by the act; the carrack's price unread; the carrack's value the yard's)", () => {
  const entity = sheetOf(500_000);
  entity.yardShips = [{ u: 6, h: 2, v: HULL_PRICES[2], b: 1 }];
  assert.equal(YARD_RULES.shipRefit(entity, { u: 6, l: 'guns' }).ok, true, 'refitted by the act');
  const refit = /** @type {any} */ (upgradeCost(2, 'guns', 0)).gold;
  assert.equal(totalGoldAmount(entity), 500_000 - refit);
  assert.equal(YARD_RULES.crewBuy(entity, { u: 6, n: 1, p: 50, k: '1,1' }).ok, false, 'her men are signed on as the page did');
  assert.equal(YARD_RULES.crewSell(entity, { u: 6, n: 1, p: 50, k: '1,1' }).ok, false, 'and signed off so');
  assert.equal(YARD_RULES.shipyardSell(entity, { u: 6, s: 1000 }).ok, true);
  assert.deepEqual([totalGoldAmount(entity), entity.yardShips], [500_000 - refit, []], "none of the record's gold");
  const commodore = sheetOf(ADMIRALTY_PRICE + 10);
  assert.equal(YARD_RULES.admiraltyCarrack(commodore, { u: 40 }).ok, true);
  assert.deepEqual([totalGoldAmount(commodore), commodore.yardShips], [10, [{ u: 40, h: CARRACK_HULL, v: ADMIRALTY_PRICE }]]);
  assert.equal(YARD_RULES.admiraltyCarrack(commodore, { u: 41 }).ok, false, 'a purse short');
  assert.equal(YARD_RULES.admiraltyCarrack(sheetOf(1_000_000), { u: 40, at: 'dungeon:m233992630' }).ok, false, 'never in a dungeon');
});

test("the judge's boot carries the fleet in where the home asks it (`fx`), and counts it; asked nothing, it carries none (mutants: the ask unread)", { skip }, () => {
  const save = { ...snapshotPlayer(sheetOf(100)), modData: { Fleet: { v: 1, ships: [{ uid: 6, hull: 2, upgrades: { guns: 1 } }], crossed: [] } } };
  const boot = (/** @type {any} */ a) => judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'c1', k: 'boot', a, save })), /** @type {any} */ (judgeCtx)).body;
  const asked = boot({ fx: 1 });
  assert.equal(asked.ok, true, JSON.stringify(asked));
  assert.deepEqual([asked.set.yardShips, asked.report.fleet], [[{ u: 6, h: 2, v: HULL_PRICES[2], r: { guns: 1 }, b: 1 }], 1]);
  const unasked = boot({});
  assert.deepEqual([unasked.set.yardShips ?? [], 'fleet' in unasked.report], [[], false]);
});

test("the exchange's rules: a good bought enters the record, a sale needs the record's count, and at a port the price keeps within the day's least and most, past the Bay too (mutants: the count not read; the least price not read; the most not read; the port's ring not read)", { skip }, () => {
  const e = sheetOf(100_000);
  // off the server's run, with no seat, the record alone
  assert.equal(YARD_RULES.cargoBuy(e, { g: 'wine', n: 5, p: 30, k: '1,1' }).ok, true);
  assert.deepEqual([totalGoldAmount(e), e.yardCargo], [100_000 - 150, { wine: 5 }]);
  assert.equal(YARD_RULES.cargoSell(e, { g: 'wine', n: 6, p: 10, k: '1,1' }).ok, false, 'more than the record holds');
  assert.equal(YARD_RULES.cargoSell(e, { g: 'wine', n: 5, p: 10, k: '1,1' }).ok, true);
  assert.deepEqual(e.yardCargo, {});
  // at Gothway's exchange: the page's prices pass, one under the day's least or over its most does not
  const port = { key: TOWN_KEY, crown: 'Daggerfall' };
  const row = /** @type {any} */ (rowAt(port, 'grain'));
  const b = sheetOf(100_000);
  assert.equal(YARD_RULES.cargoBuy(b, { g: 'grain', n: 2, p: row.sell, k: TOWN_KEY, at: TOWN }).ok, true, JSON.stringify(row));
  // the captain's best stars and the town's cheapest ask still ask more than one coin a unit
  const least = /** @type {any} */ (exchangeOf(port, today(), {}, TRADE_MOST, { ask: 0.75, pay: 0.75 }).find((r) => r.id === 'grain'));
  assert.ok(least.sell > 1);
  assert.equal(YARD_RULES.cargoBuy(b, { g: 'grain', n: 2, p: 1, k: TOWN_KEY, at: TOWN }).ok, false, 'under the least');
  assert.equal(YARD_RULES.cargoSell(b, { g: 'grain', n: 1, p: row.buy, k: TOWN_KEY, at: TOWN }).ok, true);
  assert.equal(YARD_RULES.cargoSell(b, { g: 'grain', n: 1, p: row.sell * 3, k: TOWN_KEY, at: TOWN }).ok, false, 'over the most');
  assert.equal(YARD_RULES.cargoBuy(b, { g: 'grain', n: 1, p: row.sell, k: '500,300', at: TOWN }).ok, false, 'a port not near the seat');
  assert.equal(YARD_RULES.cargoBuy(b, { g: 'grain', n: 1, p: row.sell, k: TOWN_KEY, at: 'dungeon:m233992630' }).ok, false, 'never in a dungeon');
  // a town's exchange is within the sea's ring of its own pixel, here and past the Bay
  for (const [x, y] of [[182, 160], [1285, 165]]) {
    const town = { mapPixel: { x, y }, regionIndex: 0 };
    assert.equal(portOfPlace(town, `${x + 2},${y - 2}`)?.key, `${x + 2},${y - 2}`);
    assert.equal(portOfPlace(town, `${x + 3},${y}`), null, 'a port past the ring');
  }
  // past the Bay, on the road's cell by a port of the world's: its crown the nearest capital's, as the page's list reads it
  const far = { key: '1285,165', crown: /** @type {any} */ (portOfPlace({ room: 'world:80,10', regionIndex: 0 }, '1285,165')).crown };
  const farRow = /** @type {any} */ (rowAt(far, 'iron'));
  const c = sheetOf(100_000);
  assert.equal(YARD_RULES.cargoBuy(c, { g: 'iron', n: 1, p: farRow.sell, k: far.key, at: 'world:80,10' }).ok, true);
  assert.equal(YARD_RULES.cargoBuy(c, { g: 'iron', n: 1, p: farRow.sell, k: far.key, at: 'world:20,10' }).ok, false, 'a cell far from it');
});

test('through the home: a ship bought gets the home\'s number and the home\'s gold change, a checkpoint never writes the record, the sale pays the record\'s worth; and the home says the fleet is held (mutants: the number the page\'s; the held groups not told)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'fleet:server');
  const did = await X.ask('shipyardBuy', { h: 1, u: 5 });
  assert.equal(did?.ok, true, JSON.stringify(did));
  const [rec] = did.set.yardShips;
  assert.ok(rec.u > 1e15 && rec.u !== 5, 'the home\'s number');
  assert.equal(goldOf(did), -shipBuyPrice(shipSpec(1).price, yardSkills(sheetOf(0))));
  assert.deepEqual(did.hg, ['fleet']);
  assert.deepEqual(X.kept().yardShips, [rec]);
  // a page that writes a ship of its own into the record is answered with the home's
  const save = await X.checkpoint({ ...X.kept(), yardShips: [rec, { u: 99, h: 3, v: 200_000 }] });
  assert.deepEqual(save.yardShips, [rec]);
  const sold = await X.ask('shipyardSell', { u: rec.u, s: 1000 });
  assert.equal(sold?.ok, true);
  // the judge runs as an online page, whose counter pays at most half its least ask (shopStock.js ONLINE_SALE_SHARE)
  const offer = asOnlinePage(() => shipSalePrice(shipWorth(yardRecOf(rec), 1), yardSkills(sheetOf(0))));
  assert.deepEqual([sold.set.yardShips, goldOf(sold)], [[], offer]);
  assert.equal((await X.ask('shipyardSell', { u: 99, s: 1000 }))?.ok, false, 'a ship the record never held');
});

test('through the home: the exchange\'s goods go into the record and out of it at the port\'s price; where the fleet is held a trade gain is refused and the sea\'s is not, and where the home only watches it is counted (mutants: the trade gain paid; the sea kind unknown)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'fleet:server');
  const port = { key: TOWN_KEY, crown: 'Daggerfall' };
  const row = /** @type {any} */ (rowAt(port, 'grain'));
  const bought = await X.ask('cargoBuy', { g: 'grain', n: 4, p: row.sell, k: TOWN_KEY });
  assert.deepEqual([bought?.ok, bought?.set.yardCargo, goldOf(bought)], [true, { grain: 4 }, -4 * row.sell]);
  assert.equal((await X.ask('cargoSell', { g: 'grain', n: 5, p: row.buy, k: TOWN_KEY }))?.ok, false, 'more than the record holds');
  const sold = await X.ask('cargoSell', { g: 'grain', n: 4, p: row.buy, k: TOWN_KEY });
  assert.deepEqual([sold?.ok, sold?.set.yardCargo, goldOf(sold)], [true, {}, 4 * row.buy]);
  const g = await X.gain([{ i: U(1), k: 'trade', c: 500 }, { i: U(2), k: 'sea', c: 500 }]);
  assert.deepEqual(g.rs.find((/** @type {any} */ r) => r.i === U(1)), { i: U(1), c: 0, why: 'kind' });
  assert.notEqual(g.rs.find((/** @type {any} */ r) => r.i === U(2))?.why, 'kind');
  assert.equal(X.home.held.flags?.['trade-held'], 1);
  free();
  const L = await homeIn('log', 'fleet:server');
  const watched = await L.gain([{ i: U(3), k: 'trade', c: 500 }]);
  assert.notEqual(watched.rs[0]?.why, 'kind');
  assert.equal(L.home.held.flags?.['log-trade-held'], 1);
  free();
  const P = await homeIn('on', undefined);
  const page = await P.gain([{ i: U(4), k: 'trade', c: 500 }]);
  assert.notEqual(page.rs[0]?.why, 'kind');
  assert.equal(P.home.held.flags?.['trade-held'], undefined, 'the fleet the page\'s: a trade as before');
});

test('where every skill is held too, a ship bought or sold at the yard gives Mercantile once, a good at the exchange none (mutants: the yard\'s use not given)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'skills:server,fleet:server');
  const did = await X.ask('shipyardBuy', { h: 2 });
  assert.equal(told(X, MERC), 1);
  await X.ask('shipyardSell', { u: did.set.yardShips[0].u, s: 500 });
  assert.equal(told(X, MERC), 2);
  const row = /** @type {any} */ (rowAt({ key: TOWN_KEY, crown: 'Daggerfall' }, 'wool'));
  assert.equal((await X.ask('cargoBuy', { g: 'wool', n: 1, p: row.sell, k: TOWN_KEY }))?.ok, true);
  assert.equal(told(X, MERC), 2);
});

/** The page's character played through the home `X`: its acts go over the home's socket. */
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

test("the shipyard's window played where the fleet is held: the deed is the home's number, the purse the home's change, the sale the record's; a ship the record lacks is paid as the sea's (mutants: the deed's number the page's; the sale paid twice; the unrecorded sale a trade)", { skip }, async (t) => {
  t.after(() => {
    free();
    _resetFleetForTests();
  });
  _resetFleetForTests();
  const X = await homeIn('on', 'fleet:server');
  const entity = sheetOf(500_000);
  pageOn(X, entity);
  const log = { paid: /** @type {number[]} */ ([]), credited: /** @type {number[]} */ ([]) };
  const host = createShipyardHost({
    fleet: () => ({
      model: () => ({ ships: fleetShips().map((rec) => ({ uid: rec.uid, hull: rec.hull, label: shipLabel(rec), status: { hull: 100, maxHull: 100 }, can: {} })) }),
      whereIs: () => ({ where: 'laidup', boat: null }),
      act: () => ({ ok: true, text: '' }),
    }),
    naval: () => null,
    csa: () => ({ state: { PackedCargoes: new Map() } }),
    gold: () => totalGoldAmount(entity),
    pay: (/** @type {number} */ n) => log.paid.push(n),
    credit: (/** @type {number} */ n) => log.credited.push(n),
    skills: () => yardSkills(entity),
    mintUid: () => 3,
    cabinBack: () => null,
    pack: () => [],
  });
  const r = await host.act({ townName: 'Gothway' }, 'buy', 1);
  assert.equal(r.ok, true, r.text);
  const u = entity.yardShips[0].u;
  assert.deepEqual([r.uid, fleetShip(u)?.hull, log.paid], [u, 1, []], 'her number the home\'s, nothing paid on the page');
  assert.equal(fleetShip(3), null, "never the page's own number");
  const g0 = totalGoldAmount(entity);
  const s = await host.act({ townName: 'Gothway' }, 'sell', u);
  assert.equal(s.ok, true, s.text);
  assert.deepEqual([fleetShip(u), entity.yardShips, log.credited, totalGoldAmount(entity)], [null, [], [], g0], 'the home paid the sale, by its change alone');
  // a ship the record never held: the sea's gain, never a trade's
  const before = totalGoldAmount(entity);
  titleDeed(mintDeed(1, 0, 4242, HULL_PRICES[1]));
  const p = await host.act({ townName: 'Gothway' }, 'sell', 4242);
  assert.equal(p.ok, true, p.text);
  assert.deepEqual([log.credited, totalGoldAmount(entity)], [[], before + p.gold], "paid here, as the sea's");
});

test("the exchange played where the fleet is held: a good bought goes into the record by the act, a sale sells the record's part by the act and the rest as the sea's (mutants: the record's part not asked; the rest a trade)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('on', 'fleet:server');
  const entity = sheetOf(100_000);
  pageOn(X, entity);
  const credited = /** @type {[number, string][]} */ ([]);
  const ledger = { dealtAt: () => ({}), stats: () => ({ trade: 0 }), deal: () => {}, note: () => {} };
  const office = createHarbourOffice({
    ledger,
    day: today,
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays a dealing'),
    credit: (/** @type {number} */ n, kind = 'trade') => credited.push([n, kind]),
    port: () => ({ key: TOWN_KEY, name: 'Gothway', px: 182, py: 160, region: 17, crown: 'Daggerfall' }),
    stow: (/** @type {any[]} */ hold, /** @type {any} */ it) => hold.push(it),
    town: { exchangeAt: () => townExchangeFactors(50) },
  });
  const hold = /** @type {any[]} */ ([]);
  const row = /** @type {any} */ (rowAt({ key: TOWN_KEY, crown: 'Daggerfall' }, 'grain'));
  const x = /** @type {any} */ (office.exchange({ cargo: hold }));
  const b = await x.buy('grain', 3);
  assert.equal(b.ok, true, b.text);
  assert.deepEqual(entity.yardCargo, { grain: 3 });
  // two more of it come aboard from a prize: the record holds three
  hold[0].stackCount = 5;
  const s = await /** @type {any} */ (office.exchange({ cargo: hold })).sell('grain', Infinity);
  assert.equal(s.ok, true, s.text);
  // as many as the exchange takes today, the record's three by the act and the rest as the sea's
  assert.ok(row.buys > 3, JSON.stringify(row));
  assert.deepEqual([entity.yardCargo, credited], [{}, [[(Math.min(5, row.buys) - 3) * row.buy, 'sea']]]);
});

test("the fleet shown from the home's record: a ship bought has her deed whatever the window did, a refit stands whatever the shipwright's work here said, a sale the home made is carried out though the world moved (mutants: the record not shown at the buy; the record not shown at the yard; the record not shown at an act; the refit's work here believed; the sale checked again)", { skip }, async (t) => {
  t.after(() => {
    free();
    _resetFleetForTests();
  });
  _resetFleetForTests();
  const X = await homeIn('on', 'fleet:server');
  const entity = sheetOf(500_000);
  let fighting = false;
  let n = 700;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      // the world moves while the home's answer is out: she is in a fight when it comes
      if (k === 'shipyardSell') fighting = true;
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
  const bought = await yardBuy(1);
  assert.equal(bought.ok, true, bought.text);
  assert.equal(fleetShip(bought.uid)?.hull, 1, 'her deed, with no window to write it');
  const host = createShipyardHost({
    fleet: () => ({
      model: () => ({ ships: fleetShips().map((rec) => ({ uid: rec.uid, hull: rec.hull, label: shipLabel(rec), status: { hull: 100, maxHull: 100, inFight: fighting }, can: {} })) }),
      whereIs: () => ({ where: 'laidup', boat: null }),
      act: (/** @type {number} */ _uid, /** @type {string} */ verb) => (verb === 'refit' ? { ok: false, text: 'The shipwright is busy.' } : { ok: true, text: '' }),
    }),
    naval: () => null,
    csa: () => ({ state: { PackedCargoes: new Map() } }),
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays'),
    credit: () => assert.fail('the home credits'),
    skills: () => yardSkills(entity),
    mintUid: () => 3,
    cabinBack: () => null,
    pack: () => [],
  });
  // a deed lost here comes back at the yard's next look, and at its next act
  _resetFleetForTests();
  host.model({ townName: 'Gothway' });
  assert.equal(fleetShip(bought.uid)?.hull, 1, 'listed by the yard');
  _resetFleetForTests();
  const line = UPGRADE_LINES[0].id;
  const r = await host.act({ townName: 'Gothway' }, 'refit', bought.uid, line);
  assert.equal(r.ok, true, r.text);
  assert.deepEqual([entity.yardShips[0].r?.[line], fleetShip(bought.uid)?.upgrades?.[line]], [1, 1], "the record's refit, shown");
  const s = await host.act({ townName: 'Gothway' }, 'sell', bought.uid);
  assert.equal(s.ok, true, s.text);
  assert.deepEqual([fleetShip(bought.uid), entity.yardShips], [null, []], 'sold by the home, gone here');
});

test("a ship from before played where the fleet is held: her men are the page's to deal; the yard sells her by the act for none of the record's gold and pays her sale here as the sea's, once; the Admiralty's carrack is the record's by its act, at the home's number and change (mutants: the men dealt by the act; the sea's gain unpaid; the carrack paid on the page)", { skip }, async (t) => {
  t.after(() => {
    free();
    _resetFleetForTests();
  });
  _resetFleetForTests();
  const before = { u: 4243, h: 1, v: HULL_PRICES[1], b: 1 };
  const X = await homeIn('on', 'fleet:server', 500_000, TOWN, [before]);
  const entity = Object.assign(sheetOf(500_000), { yardShips: [before] });
  pageOn(X, entity);
  titleDeed(mintDeed(1, 0, before.u, HULL_PRICES[1]));
  assert.deepEqual([yardRecorded(before.u), yardCrewRecorded(before.u), yardCrewHeld(before.u)], [true, false, 0], 'the record holds her, never her men');
  const credited = /** @type {number[]} */ ([]);
  const host = createShipyardHost({
    fleet: () => ({
      model: () => ({ ships: fleetShips().map((rec) => ({ uid: rec.uid, hull: rec.hull, label: shipLabel(rec), status: { hull: 100, maxHull: 100 }, can: {} })) }),
      whereIs: () => ({ where: 'laidup', boat: null }),
      act: () => ({ ok: true, text: '' }),
    }),
    naval: () => null,
    csa: () => ({ state: { PackedCargoes: new Map() } }),
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays'),
    credit: (/** @type {number} */ n) => credited.push(n),
    skills: () => yardSkills(entity),
    mintUid: () => 3,
    cabinBack: () => null,
    pack: () => [],
  });
  const gold = totalGoldAmount(entity);
  const sold = await host.act({ townName: 'Gothway' }, 'sell', before.u);
  assert.equal(sold.ok, true, sold.text);
  assert.ok(sold.gold > 0);
  assert.equal(goldOf(X.ws.all('did').at(-1)), 0, "the home pays none of it");
  assert.deepEqual([fleetShip(before.u), entity.yardShips, X.kept().yardShips], [null, [], []], 'gone here and from the record');
  assert.deepEqual([credited, totalGoldAmount(entity)], [[], gold + sold.gold], "paid here once, as the sea's");
  const office = createHarbourOffice({
    ledger: { dealtAt: () => ({}), stats: () => ({ trade: 0 }), deal: () => {}, note: () => {}, rank: () => ({ rank: 3 }) },
    day: today,
    gold: () => totalGoldAmount(entity),
    pay: () => assert.fail('the home pays the carrack'),
    port: () => ({ key: TOWN_KEY, name: 'Gothway', px: 182, py: 160, region: 17, crown: 'Daggerfall' }),
    carrack: (/** @type {number} */ price, /** @type {any} */ port, /** @type {number} */ uid) => !!titleDeed(mintDeed(CARRACK_HULL, 0, uid, price), { port: { name: port.name } }),
  });
  const carrack = await /** @type {any} */ (office).buyCarrack();
  assert.equal(carrack.ok, true, carrack.text);
  const [ship] = entity.yardShips;
  assert.deepEqual([ship?.h, ship?.v, fleetShip(ship?.u)?.value, goldOf(X.ws.all('did').at(-1))], [CARRACK_HULL, ADMIRALTY_PRICE, ADMIRALTY_PRICE, -ADMIRALTY_PRICE]);
  assert.ok(ship.u > 1e15, "her number the home's");
  assert.deepEqual(X.kept().yardShips, [ship]);
});
