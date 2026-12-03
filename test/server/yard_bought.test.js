// A horse and a cart bought at a town's Stable and Wagon Yard by a character seated in a cell of the open country, as
// a real page sits it: a town's streets are cells, so a buyer at a yard sits in no town's room. The page names the
// yard and its town with the piece (`at` `yard:0`, `tn`), the stock rolls that town's yard and charges its price, and
// the home keeps the piece. Before, the stock rolled a town's yards only for a `town:` seat, and every horse a player
// bought was taken back as of no source the server knew. A piece no yard made, and a piece of another town's day, is
// still refused. Over a real home and a real stock, as a PTR runs them (tools/lib/redHome.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const CELL = 'world:6,10';
const TOWN = 4646;

test('a yard\'s piece bought from a cell of the open country is kept and charged the yard\'s price; one no yard made is refused (mutants: the named town\'s yard not rolled; the town not handed on)', { skip, timeout: 120_000 }, async () => {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const red = await import('../../tools/lib/redHome.mjs');
  const { yardStock } = await import('../../src/systems/merchantYards.js');
  const { horseCareRules } = await import('../../src/systems/upkeep/upkeepSwitch.js');
  const { skyClassicMinutes } = await import('../../src/net/skyLaw.js');
  const { stacks } = await import('../../src/net/realm/pieceBook.js');
  const { arrivalValid } = await import('../../src/net/realm/pieceBook.js');
  const { stockAskOk, yardAskOf } = await import('../../src/net/realm/stockBook.js');
  const realm = await red.openRealm({ arena2: /** @type {string} */ (ARENA2) });
  try {
    const day = Math.floor(skyClassicMinutes(Date.now()) / 1440);
    const stock = (/** @type {string} */ kind, /** @type {number} */ town) => yardStock(kind, { mapId: town, day, online: true, priced: !!horseCareRules() });
    const horse = stock('stable', TOWN)[0];
    const cart = stock('transport', TOWN).find((/** @type {any} */ it) => !stacks(it));
    assert.ok(horse && cart && !stacks(horse), 'the yards stand a horse and a cart (guard)');
    const x = await realm.character({ gold: 500_000 });
    await x.seat(CELL);
    const buy = async (/** @type {any} */ it, /** @type {any} */ named) => {
      const before = x.held().gold;
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...it, counterBought: true, counterPaid: 1 }, pay: 1, ...named }] });
      return { r: a.rs[0], cost: before - x.held().gold };
    };
    // named with its yard and town: kept, and charged what the yard asks, whatever the page said it paid
    const h = await buy(horse, { at: 'yard:0', tn: TOWN });
    assert.match(h.r.uid ?? '', /^[0-9a-f]{16}$/, JSON.stringify(h.r));
    assert.ok(h.cost > 1 && h.r.cost === h.cost, `charged the yard's price, ${h.cost}`);
    const c = await buy(cart, { at: 'yard:1', tn: TOWN });
    assert.match(c.r.uid ?? '', /^[0-9a-f]{16}$/, JSON.stringify(c.r));
    assert.ok(c.cost > 1);
    assert.ok(x.save().items.some((/** @type {any} */ p) => p.uid === h.r.uid) && x.save().items.some((/** @type {any} */ p) => p.uid === c.r.uid), 'the home holds both');
    // a counter opened as the day turned: the day before's horse and the day after's are the yard's still, and a
    // day further off is no day's
    const on = (/** @type {number} */ d) => yardStock('stable', { mapId: TOWN, day: day + d, online: true, priced: !!horseCareRules() })[0];
    assert.notEqual(on(-1).horseSeed, horse.horseSeed, 'another day stands another horse (guard)');
    assert.match((await buy(on(-1), { at: 'yard:0', tn: TOWN })).r.uid ?? '', /^[0-9a-f]{16}$/, 'yesterday');
    assert.match((await buy(on(1), { at: 'yard:0', tn: TOWN })).r.uid ?? '', /^[0-9a-f]{16}$/, 'tomorrow');
    assert.equal((await buy(on(-3), { at: 'yard:0', tn: TOWN })).r.no, 'source', 'three days back');
    // a page whose player turned horse care the other way prices the same horse the other way: the yard's still
    const turned = yardStock('stable', { mapId: TOWN, day: day + 1, online: true, priced: !horseCareRules() })[1];
    assert.match((await buy(turned, { at: 'yard:0', tn: TOWN })).r.uid ?? '', /^[0-9a-f]{16}$/, 'priced the other way');
    // with no town named, as before the fix: the server knows no yard for a cell
    const other = stock('stable', TOWN + 1)[0];
    assert.equal((await buy(other, {})).r.no, 'source');
    // a horse no yard of the named town stands: another town's, and one made up
    assert.equal((await buy(stock('stable', TOWN + 2)[0], { at: 'yard:0', tn: TOWN })).r.no, 'source');
    assert.equal((await buy({ ...horse, horseSeed: (horse.horseSeed ?? 1) + 7, value: 1 }, { at: 'yard:0', tn: TOWN })).r.no, 'source');
    // the stable's horse asked of the wagon yard is none of its goods
    assert.equal((await buy(stock('stable', TOWN + 3)[0], { at: 'yard:1', tn: TOWN + 3 })).r.no, 'source');
  } finally {
    realm.release();
  }
  // the page mints the yard on the sky's day, the day the server rolls it on
  const { readFileSync } = await import('node:fs');
  assert.ok(readFileSync(new URL('../../src/scenes/worldModes.js', import.meta.url), 'utf8').includes('mapId, day: Math.floor(skyMinutes() / 1440), online: isOnlinePage()'));
  // the shapes: a town is a map id, and only a yard's list is named with one
  const it = { group: 'Transportation', templateIndex: 94 };
  const arrival = (/** @type {any} */ more) => ({ i: '00000000000000a1', k: 'find', it, ...more });
  assert.deepEqual([arrivalValid(arrival({ tn: TOWN })), arrivalValid(arrival({ tn: -1 })), arrivalValid(arrival({ tn: 1.5 })), arrivalValid(arrival({ tn: 2 ** 32 })), arrivalValid(arrival({ tn: '7' }))], [true, false, false, false, false]);
  assert.deepEqual([yardAskOf({ at: 'yard:0', tn: 7 }), yardAskOf({ at: 'yard:1', tn: 7 }), yardAskOf({ at: 'yard:2', tn: 7 }), yardAskOf({ at: 'shelf:1', tn: 7 }), yardAskOf({ at: 'yard:0' }), yardAskOf({ tn: 7 })], [0, 1, -1, -1, -1, -1]);
  assert.deepEqual([stockAskOk({ p: 'x', at: 'yard:0', tn: 7 }), stockAskOk({ p: 'x', tn: -2 })], [true, false]);
});
