// A rite's chest at the game server's stock (game-server/src/stock.js, src/net/realm/stockBook.js `rite`): one chest a
// breach for each character, wherever its circle stands, and none for a breach whose circle does not stand.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createStock, riteChestAskable, RITE_ASK_SLACK_MS } from '../../game-server/src/stock.js';
import { stockAskOf } from '../../src/net/realm/stockBook.js';
import { goldStack } from '../../src/systems/inventory.js';
import { gateAt, gateTimes, GATE_LANES, GATE_COLLAPSE_MS } from '../../src/net/gate/gateLaw.js';
import { riteStands } from '../../src/net/gate/gateRite.js';
import { gateNumberOk } from '../../src/net/wire.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';

const CELL = 'world:10,20';
const FAR_CELL = 'world:40,20';
const CHEST_GOLD = 100;
const MINUTE_MS = 60_000;
/** A day of the real clock the breaches below are found on. */
const DAY_MS = Date.UTC(2026, 11, 6);
const skyDayAt = (/** @type {number} */ ms) => Math.floor(skyClassicMinutes(ms) / 1440);
const rite = (/** @type {number} */ breach) => ({ k: 'rite', i: 0, n: breach });

/** The Bay's breach that day, a moment its circle stands beside another lane's, and that other breach. */
function twoBreachesStanding() {
  const breach = gateAt(DAY_MS, 0).day;
  const times = gateTimes(breach);
  for (let at = times.omenAt; at < times.wrathAt; at += MINUTE_MS)
    for (let lane = 1; lane < GATE_LANES; lane++) {
      const other = gateAt(at, lane).day;
      if (gateNumberOk(other) && riteStands(other, at)) return { breach, other, at };
    }
  return null;
}
/** Two breaches one after the other on one sky day: a moment in the first's last minute, and a moment the second's
 *  circle stands after it, the first's circle gone by then. */
function breachesOneAfterAnother() {
  const numbers = new Set();
  for (let at = DAY_MS; at < DAY_MS + 12 * 3600_000; at += 30 * MINUTE_MS)
    for (let lane = 0; lane < GATE_LANES; lane++) numbers.add(gateAt(at, lane).day);
  const breaches = [...numbers].filter(gateNumberOk).map((n) => ({ n, times: gateTimes(n) }));
  for (const first of breaches)
    for (const next of breaches) {
      const lootAt = first.times.wrathAt - MINUTE_MS;
      const nextAt = next.times.omenAt + MINUTE_MS;
      const oneAfter = nextAt >= first.times.wrathAt + GATE_COLLAPSE_MS + RITE_ASK_SLACK_MS;
      if (oneAfter && skyDayAt(lootAt) === skyDayAt(nextAt) && riteStands(first.n, lootAt) && riteStands(next.n, nextAt))
        return { first: first.n, lootAt, next: next.n, nextAt };
    }
  return null;
}

/** A stock whose rolls are each a chest of CHEST_GOLD gold, on a clock the test sets, and one character's doors. */
function riteStock() {
  let now = 0;
  const stock = createStock({ run: async () => ({ body: { ok: true, items: [goldStack(CHEST_GOLD)] } }), clock: () => now });
  const askChest = async (/** @type {number} */ breach, seat = CELL) =>
    (await stock.ask({ id: 'a', seat, lv: 5, g: 'male', asks: [rite(breach)] })).body.lists[0];
  const takeGold = async (/** @type {number} */ count) =>
    (await stock.ask({ id: 'a', seat: CELL, wide: true, take: [{ ...stockAskOf(goldStack(count)), at: 'rite:0' }] })).body.got[0];
  return { setClock: (/** @type {number} */ ms) => void (now = ms), askChest, takeGold };
}
const goldIn = (/** @type {any[] | null} */ list) => list?.reduce((n, it) => n + (it.stackCount ?? 1), 0) ?? null;

test('a rite\'s chest is one a breach for each character: the same breach\'s chest wherever it is asked, and another breach\'s its own though it stands the same sky day (mutants: the chest kept a day)', async () => {
  const found = twoBreachesStanding();
  assert.ok(found, 'two breaches standing at once (guard)');
  const { breach, other, at } = found;
  const S = riteStock();
  S.setClock(at);
  assert.equal(goldIn(await S.askChest(breach)), CHEST_GOLD);
  assert.equal(await S.takeGold(CHEST_GOLD), true, 'taken once');
  assert.equal(goldIn(await S.askChest(breach)), 0, 'emptied');
  assert.equal(goldIn(await S.askChest(breach, FAR_CELL)), 0, 'the same chest wherever its breach is asked');
  assert.equal(goldIn(await S.askChest(other)), CHEST_GOLD, 'another breach the same sky day: a chest of its own');

  const later = breachesOneAfterAnother();
  assert.ok(later, 'two breaches one after the other on one sky day (guard)');
  const T = riteStock();
  T.setClock(later.lootAt);
  assert.equal(goldIn(await T.askChest(later.first)), CHEST_GOLD);
  assert.equal(await T.takeGold(CHEST_GOLD), true);
  T.setClock(later.nextAt);
  assert.equal(await T.askChest(later.first), null, 'the first breach gone: its chest with it');
  assert.equal(goldIn(await T.askChest(later.next)), CHEST_GOLD, 'the next breach, the same sky day: the next chest');
});

test('a rite\'s chest is asked only for a breach whose circle stands, a minute\'s slack past its end; a breach past, to come or no gate gets none, and nothing is kept for it (mutants: any breach rolled; no slack)', async () => {
  const breach = gateAt(DAY_MS, 0).day;
  const times = gateTimes(breach);
  const end = times.wrathAt + GATE_COLLAPSE_MS;
  assert.equal(RITE_ASK_SLACK_MS, MINUTE_MS);
  assert.equal(riteChestAskable(breach, times.omenAt - 1), false, 'before the omen');
  assert.equal(riteChestAskable(breach, times.omenAt), true);
  assert.equal(riteChestAskable(breach, end + RITE_ASK_SLACK_MS - 1), true, 'just gone: the page\'s clock may run behind');
  assert.equal(riteChestAskable(breach, end + RITE_ASK_SLACK_MS), false);
  assert.equal(riteChestAskable(breach + 0.5, times.omenAt), false, 'no gate\'s number');
  assert.equal(riteChestAskable(GATE_LANES * 100_000_000 + breach, times.omenAt), false, 'no lane the world has');

  const S = riteStock();
  S.setClock(times.omenAt - MINUTE_MS);
  assert.equal(await S.askChest(breach), null, 'a breach to come: no chest');
  S.setClock(end + RITE_ASK_SLACK_MS);
  assert.equal(await S.askChest(breach), null, 'a breach gone: no chest');
  S.setClock(times.omenAt + MINUTE_MS);
  assert.equal(goldIn(await S.askChest(breach)), CHEST_GOLD, 'once it stands, its chest whole: nothing was kept for the early ask');
});
