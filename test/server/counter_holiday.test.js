// A counter's holiday played on the server's stock: on the day a region keeps the Merchants Festival a shop's shelf
// costs half, as the trade window halves it, so the honest buyer is charged what its window showed. A page that pays
// the festival's half on a plain day is charged the whole price. A guild's shelf reads its hall's guild: Tales and
// Tallow halves the Mages Guild's, and the festivals of the street pass it by.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { createStock, holidayAt } from '../../game-server/src/stock.js';
import { stockRolledBody, counterTerms } from '../../game-server/src/stockRolls.js';
import { stockReady } from '../../game-server/src/lootRolls.js';
import { judgePlacesSetup } from '../../game-server/src/judgePlaces.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { counterPriceOf } from '../../src/systems/counterPrice.js';
import { getHolidayId } from '../../src/systems/holidays.js';
import { HOLIDAYS } from '../../src/systems/holidayTables.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { stockAskOf } from '../../src/net/realm/stockBook.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A general store whose block and region the files name. */
const SHOP = 'interior:m56939654.65792';
const HG = [40, 55];
/** The building's type as the files name it. */
let BT = -1;
if (!skip) {
  await stockReady({ arena2: ARENA2 });
  judgePlacesSetup({ arena2: ARENA2 });
  await interiorLevel(loadGameFiles(ARENA2), SHOP, new URL('../../', import.meta.url));
  BT = /** @type {any} */ (actPlaceOf({ at: SHOP })).building.type;
}

/** The first real instant from now whose sky day the region keeps `holiday` (or keeps none, for `HOLIDAYS.None`). */
function dayOf(/** @type {number} */ holiday, /** @type {number} */ region) {
  for (let ms = Date.UTC(2026, 10, 15), n = 0; n < 60 * 24 * 60; n++, ms += 60_000)
    if (getHolidayId(Math.floor(skyClassicMinutes(ms)), region) === holiday) return ms;
  throw new Error('no such day');
}
/** A stock on the clock `ms`, and the store's first shelf as the page asks it. */
async function shelfAt(/** @type {number} */ ms) {
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))), clock: () => ms });
  const asked = await stock.ask({ id: 'c1', seat: SHOP, lv: 5, g: 'male', asks: [{ k: 'shelf', i: 0, bt: BT }] });
  const body = /** @type {any} */ (asked.body);
  const piece = (body.lists[0] ?? []).find((/** @type {any} */ it) => !stacks(it));
  return { stock, body, piece };
}
/** What the trade window shows for `piece` at the roll's terms, on the holiday its page reads. */
const windowPrice = (/** @type {any} */ body, /** @type {any} */ piece, /** @type {number} */ holidayId) =>
  counterPriceOf('Buy', piece, { quality: body.qy, priceAdjustment: body.pa, mercantile: HG[0], personality: HG[1], holidayId });

test('on the Merchants Festival a shop\'s piece costs what the window halves it to; a page that pays the half on a plain day is charged the whole', { skip }, async () => {
  const region = actPlaceOf({ at: SHOP })?.regionIndex;
  assert.ok(Number.isSafeInteger(region), 'the files name the armorer\'s region (guard)');
  // the honest buyer on the festival: its window halves the price, and the stock charges that
  const fest = await shelfAt(dayOf(HOLIDAYS.Merchants_Festival, /** @type {number} */ (region)));
  assert.ok(fest.piece, 'a single piece on the shelf (guard)');
  const half = windowPrice(fest.body, fest.piece, HOLIDAYS.Merchants_Festival);
  const whole = windowPrice(fest.body, fest.piece, HOLIDAYS.None);
  assert.ok(half < whole, 'the festival halves it (guard)');
  const got = /** @type {any} */ (await fest.stock.ask({ id: 'c1', seat: SHOP, take: [{ ...stockAskOf(fest.piece), at: 'shelf:0', pay: half }], gold: 100_000, hg: HG })).body;
  assert.deepEqual([got.got[0], got.cost[0]], [true, half], 'charged the window\'s festival price');
  // the cheat: the festival's half paid on a plain day
  const plain = await shelfAt(dayOf(HOLIDAYS.None, /** @type {number} */ (region)));
  const cheap = windowPrice(plain.body, plain.piece, HOLIDAYS.Merchants_Festival);
  const full = windowPrice(plain.body, plain.piece, HOLIDAYS.None);
  assert.ok(cheap < full);
  const cheat = /** @type {any} */ (await plain.stock.ask({ id: 'c1', seat: SHOP, take: [{ ...stockAskOf(plain.piece), at: 'shelf:0', pay: cheap }], gold: 100_000, hg: HG })).body;
  assert.deepEqual([cheat.got[0], cheat.cost[0]], [true, full], 'no festival: the whole price');
  // one with just the half in the purse on a plain day takes nothing
  const plain2 = await shelfAt(dayOf(HOLIDAYS.None, /** @type {number} */ (region)));
  const poor = /** @type {any} */ (await plain2.stock.ask({ id: 'c2', seat: SHOP, lv: 5, g: 'male', asks: [{ k: 'shelf', i: 0, bt: BT }] })).body;
  const p2 = poor.lists[0].find((/** @type {any} */ it) => !stacks(it));
  const short = /** @type {any} */ (await plain2.stock.ask({ id: 'c2', seat: SHOP, take: [{ ...stockAskOf(p2), at: 'shelf:0', pay: windowPrice(poor, p2, HOLIDAYS.Merchants_Festival) }], gold: windowPrice(poor, p2, HOLIDAYS.Merchants_Festival), hg: HG })).body;
  assert.equal(short.got[0], false, 'short of the whole price: nothing taken');
});

test('a guild\'s shelf reads its hall\'s guild: Tales and Tallow halves the Mages Guild\'s, a street festival passes it by', () => {
  const mages = GUILDS.MagesGuild.factionId;
  const place = { regionIndex: 17, building: { type: 0, quality: 10, factionId: mages } };
  const terms = counterTerms({ s: { k: 'guild', i: 1 }, day: 100 }, 10, place);
  assert.deepEqual([terms.rg, terms.gf], [17, mages], 'the hall\'s guild rides the terms');
  assert.equal(counterTerms({ s: { k: 'shelf', i: 0 }, day: 100 }, 10, place).gf, undefined, 'a shop\'s shelf names none');
  const it = { group: 'Weapons', templateIndex: 3, value: 400, name: 'blade' };
  const at = (/** @type {number} */ holidayId) => ({ ...holidayAt([10, 1000, 17, mages], 0), holidayId });
  const price = (/** @type {any} */ o) => counterPriceOf('Buy', it, { quality: 10, mercantile: HG[0], personality: HG[1], ...o });
  assert.ok(price(at(HOLIDAYS.Tales_and_Tallow)) < price(at(HOLIDAYS.None)), 'the Mages Guild\'s half');
  assert.equal(price(at(HOLIDAYS.Merchants_Festival)), price(at(HOLIDAYS.None)), 'a street festival is no guild\'s');
  assert.deepEqual(holidayAt([10, 1000], 0), {}, 'terms with no region read no holiday');
});
