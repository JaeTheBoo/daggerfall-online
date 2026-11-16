// A sea fight's prize and a treasure chart's cache, played through the page's own modules against a real home with
// its claims held. No server sees a sea fight (the page that stands a sea sails its ships), so a prize's coin is the
// page's word: it is claimed as the kind `prize`, never as a container's `take`, and the stock's law word `prizes`
// holds it apart from `takes` and `sea`. A chart's cache is claimed by its chart, once, at the chart's own sum.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setGainHome, gainLeft } from '../../src/systems/gainGate.js';
import { giveNavalItems, prizeMarked } from '../../src/systems/naval/navalTransfer.js';
import { goldStack, takeOneInto } from '../../src/systems/inventory.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';
import { cacheGold, CHART_SITE } from '../../src/systems/naval/treasureCharts.js';
import { addGold } from '../../src/systems/court.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { standHome } from '../homeHarness.mjs';
import { seaPaid, seaKindOf } from '../../src/scenes/yardHeld.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { groupsHeard, holdGroups } from '../../src/net/realm/heldGroups.js';
import { knowShip, _resetFleetForTests } from '../../src/systems/fleet.js';
import { prizeDeedValue } from '../../src/systems/naval/navalPlunder.js';
import { HULL_PRICES } from '../../src/systems/comeSailAway/comeSailAwayHulls.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const CELL = 'world:10,20';
/** Every word of the stock's law but `prizes`: what a PTR switches on to refuse nothing an honest captain earns. */
const SEA_LAW = 'takes,sales,buys,wagers,sea';
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};

/** A character at sea whose home holds the claims under the stock's `law` (or only watches them, `mode` `log`), and the
 *  page's gain door to it. */
async function atSea(/** @type {string | null} */ law, mode = 'on') {
  const H = await standHome(mode, { items: [], goldPieces: 100 });
  if (law) H.env.STOCK_LAW = law;
  await H.home._seat(CELL, true);
  let q = 0;
  /** @type {any[]} */
  const claims = [];
  const session = {
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      claims.push(...cs);
      await H.send({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) });
      return H.ws.last('gained');
    },
  };
  const entity = { gender: 'male', level: H.home._fieldsOf(H.home.held).level ?? 1, goldPieces: 100, items: [] };
  const gained = async (/** @type {any[]} */ cs) => {
    await H.send({ t: 'gain', q: ++q, cs });
    return H.ws.last('gained');
  };
  setGainHome(session, entity, { later: (fn) => fn() });
  return { H, session, entity, claims, gained, room: () => H.home.held.heldClock?.cb?.rf ?? 0 };
}

/** A taken ship's hold as the world's roll hands it: a blade and a handful of gold, the gold marked a prize's. */
const hold = (/** @type {number} */ n) => prizeMarked([createWeapon(WEAPONS.Dagger, 0, () => 0.5), goldStack(n)]);

test('a prize\'s gold, taken into a boat at the helm or into the pack, is claimed as a prize and paid under the sea\'s law', async () => {
  const A = await atSea(SEA_LAW);
  try {
    const boat = { Cargo: { Items: [] } };
    // at the helm: the blade goes into her hold, the gold into the purse, claimed as the prize's
    giveNavalItems(hold(120), boat, A.entity);
    await settle();
    assert.equal(boat.Cargo.Items.length, 1, 'the blade is in her hold');
    assert.ok(!boat.Cargo.Items.some((it) => it.group === 'Currency'), 'no gold left in her hold');
    // off the hold's loot window, one stack taken as the window takes it
    const items = hold(80);
    takeOneInto(A.entity, items, items[1]);
    await settle();
    assert.deepEqual(A.claims.map((c) => [c.k, c.c]), [['prize', 120], ['prize', 80]], 'claimed as a prize, never a take');
    assert.deepEqual(A.H.ws.all('gained').flatMap((g) => g.rs.map((r) => [r.c, r.why ?? null])), [[120, null], [80, null]]);
    assert.equal(A.room(), 200, 'a soft kind: the purse may rise by it at the checkpoint');
  } finally {
    gainLeft(A.session);
  }
});

test('the law: a bare take and a bare sea sale pay nothing; `prizes` refuses the prize too; with no law the prize is the soft claim it was', async () => {
  const A = await atSea(SEA_LAW);
  const r = await A.gained([
    { i: U(1), k: 'take', c: 500 },
    { i: U(2), k: 'sea', c: 50_000 },
    { i: U(3), k: 'prize', c: 300 },
  ]);
  const by = (/** @type {any} */ g, /** @type {number} */ i) => g.rs.find((/** @type {any} */ x) => x.i === U(i));
  assert.deepEqual([1, 2, 3].map((i) => [by(r, i).c, by(r, i).why ?? null]), [[0, 'proof'], [0, 'proof'], [300, null]]);
  // a page that says a hold it never won: the sea fight is the page's, so only the soft kind's ceilings bound it (the
  // kind's, and the hour's every gain shares)
  const lv = A.H.home._fieldsOf(A.H.home.held).level ?? 1;
  const forged = await A.gained([{ i: U(4), k: 'prize', c: 900_000_000 }]);
  assert.equal(forged.rs[0].why, 'cap', 'a prize past its kind\'s ceiling is trimmed');
  assert.ok(forged.rs[0].c > 0 && forged.rs[0].c <= 100_000 + 50_000 * lv, String(forged.rs[0].c));
  const B = await atSea('all');
  const all = await B.gained([{ i: U(5), k: 'prize', c: 300 }, { i: U(6), k: 'cache', key: `${CHART_SITE}7`, c: 100 }]);
  assert.deepEqual([5, 6].map((i) => [by(all, i).c, by(all, i).why]), [[0, 'proof'], [0, 'proof']], 'under `prizes` (in `all`) no prize pays');
  assert.equal(B.room(), 0, 'and gives the purse no room');
  const C = await atSea(null);
  assert.equal((await C.gained([{ i: U(7), k: 'prize', c: 300 }])).rs[0].c, 300, 'no law: paid as a soft claim');
});

test('a chart\'s cache: claimed by the page off its chart: where the home holds the rules it is refused whatever its sum, as a forged sum, a chart raised twice and no chart are (mutants: the cache claim left to the claim book)', async () => {
  const A = await atSea(SEA_LAW);
  try {
    const seed = 0x1234abcd;
    const lv = A.H.home._fieldsOf(A.H.home.held).level ?? 1;
    let charts = [{ id: `${CHART_SITE}${seed}`, seed }];
    const office = createHarbourOffice({
      ledger: { raiseChart: (/** @type {string} */ id) => { const c = charts.find((x) => x.id === `${CHART_SITE}${id}` || x.id === id) ?? null; charts = charts.filter((x) => x !== c); return c; } },
      level: () => lv,
      credit: (/** @type {number} */ n, /** @type {any} */ kind) => addGold(A.entity, n, kind),
    });
    const g = office.raiseCache(`${CHART_SITE}${seed}`);
    await settle();
    assert.equal(g, cacheGold(seed, lv));
    assert.deepEqual(A.claims.map((c) => [c.k, c.key, c.c]), [['cache', `${CHART_SITE}${seed}`, g]], 'claimed by its chart');
    // where the home holds the rules a cache is the act's, off the chart the home holds (seacharts_played.test.js): the
    // page's claim is refused whatever its sum
    assert.deepEqual(A.H.ws.last('gained').rs.map((r) => [r.c, r.why ?? null]), [[0, 'kind']]);
    // a changed page: the same chart raised again, a sum past the chart's, a key that names no chart
    const again = await A.gained([{ i: U(10), k: 'cache', key: `${CHART_SITE}${seed}`, c: g }]);
    assert.deepEqual([again.rs[0].c, again.rs[0].why], [0, 'kind'], 'the same chart twice');
    const other = 0x0badf00d;
    const greedy = await A.gained([{ i: U(11), k: 'cache', key: `${CHART_SITE}${other}`, c: 1_000_000 }]);
    assert.deepEqual([greedy.rs[0].c, greedy.rs[0].why], [0, 'kind'], 'a made-up chart');
    const none = await A.gained([{ i: U(12), k: 'cache', key: 'chart:nothing', c: 500 }, { i: U(13), k: 'cache', c: 500 }]);
    assert.deepEqual(none.rs.map((r) => r.c), [0, 0], 'no chart, no cache');
  } finally {
    gainLeft(A.session);
  }
  // where the home only watches, the claim book pays a chart's own sum, once
  const W = await atSea(SEA_LAW, 'log');
  try {
    const seed = 0x1234abcd;
    const lv = W.H.home._fieldsOf(W.H.home.held).level ?? 1;
    const g = cacheGold(seed, lv);
    const first = await W.gained([{ i: U(20), k: 'cache', key: `${CHART_SITE}${seed}`, c: g }]);
    assert.deepEqual([first.rs[0].c, first.rs[0].why ?? null], [g, null]);
    const again = await W.gained([{ i: U(21), k: 'cache', key: `${CHART_SITE}${seed}`, c: g }]);
    assert.equal(again.rs[0].why, 'paid', 'the same chart twice is found, though the watching home pays it');
    const other = 0x0badf00d;
    const greedy = await W.gained([{ i: U(22), k: 'cache', key: `${CHART_SITE}${other}`, c: cacheGold(other, lv) + 5 }]);
    assert.equal(greedy.rs[0].why, 'cap', "a sum past the chart's own is found, though the watching home pays it");
  } finally {
    gainLeft(W.session);
  }
});

test("a prize ship's sale where the fleet is held: claimed as the prize's, a bought ship's as the sea's; under the sea's law the prize pays and the sea's sale does not (mutants: the prize ship's sale the sea's)", async () => {
  const A = await atSea(SEA_LAW);
  try {
    setActHome({ act: async () => assert.fail('no act') }, A.entity);
    groupsHeard({ hg: ['fleet'] });
    _resetFleetForTests();
    knowShip(41, 1, 0, prizeDeedValue(1));
    knowShip(42, 1, 0, HULL_PRICES[1]);
    assert.deepEqual([seaKindOf(41), seaKindOf(42), seaKindOf(43)], ['prize', 'sea', 'sea']);
    seaPaid(300, { hull: 1, value: prizeDeedValue(1) });
    await settle();
    seaPaid(300, { hull: 1, value: HULL_PRICES[1] });
    await settle();
    assert.deepEqual(A.claims.map((c) => [c.k, c.c]), [['prize', 300], ['sea', 300]]);
    assert.deepEqual(A.H.ws.all('gained').flatMap((g) => g.rs.map((r) => [r.c, r.why ?? null])), [[300, null], [0, 'proof']]);
  } finally {
    gainLeft(A.session);
    setActHome(null);
    holdGroups([]);
    _resetFleetForTests();
  }
});
