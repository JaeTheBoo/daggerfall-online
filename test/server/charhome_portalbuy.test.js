// Portal Stones bought as a realm act (src/systems/portalActs.js), played under `claims on` over the real vault,
// account service, judge and stock (tools/lib/redHome.mjs openRealm). An honest player in a shop buys stones for
// Welkynd Shards: the home's copy loses the shards and holds the stones, the page lays the home's answer on its pack
// and keeps both through a checkpoint. Before, the page ran the sale itself: the home took the stones back as pieces
// of no source and the shards were gone. A buyer short of shards, outside a building, or asking for none is refused
// and keeps its shards.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { welkyndShards, isWelkyndShard, isPortalStone, PORTAL_STONE_SHARDS } from '../../src/systems/gate/gateSpoils.js';
import { buyPortalStones } from '../../src/systems/portalStone.js';
import { buyPortalsAsked, portalsServed } from '../../src/systems/portalAsk.js';
import { craftKind, SEAT_OF } from '../../src/net/realm/actKinds.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const STORE = 'interior:m233992630.268';
const DUNGEON = 'dungeon:m187853213';
const count = (/** @type {any[]} */ items, /** @type {(it: any) => boolean} */ is) => items.filter(is).reduce((n, it) => n + (it.stackCount ?? 1), 0);

test('portal stones off the realm: the page runs the sale itself, as before, and the act is a craft seated in a building', () => {
  assert.equal(portalsServed(), false, 'no home holds this page');
  const e = { items: [welkyndShards(12)] };
  const r = /** @type {any} */ (buyPortalsAsked(e, 2));
  assert.deepEqual([r.ok, typeof r.then], [true, 'undefined']);
  assert.deepEqual([count(e.items, isWelkyndShard), count(e.items, isPortalStone)], [12 - 2 * PORTAL_STONE_SHARDS, 2]);
  assert.deepEqual([craftKind('portalBuy'), SEAT_OF.portalBuy], [true, 'building']);
});

test('portal stones played under claims on: the home takes the shards and holds the stones, and both are kept; short of shards, outside a building or for none, nothing moves (mutants: the stones no realm act)', { skip, timeout: 120_000 }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 100, items: [welkyndShards(12)] });
  assert.equal(count(x.items(), isWelkyndShard), 12, 'the character starts with its shards (guard)');
  await x.seat(STORE);
  const bought = await x.act('portalBuy', { n: 2 });
  assert.equal(bought?.ok, true, JSON.stringify(bought));
  assert.deepEqual([count(x.items(), isWelkyndShard), count(x.items(), isPortalStone)], [12 - 2 * PORTAL_STONE_SHARDS, 2], 'the home\'s copy: shards out, stones in');
  // the page lays the home's answer on what it carries, and checkpoints it: nothing is taken back
  const page = { items: [welkyndShards(12)] };
  assert.ok(craftLaid(page, bought.pc), JSON.stringify(bought.pc));
  assert.deepEqual([count(page.items, isWelkyndShard), count(page.items, isPortalStone)], [2, 2]);
  const lines = x.lines();
  await x.checkpoint({ items: x.items() });
  assert.deepEqual([count(x.items(), isWelkyndShard), count(x.items(), isPortalStone)], [2, 2], 'kept through the checkpoint');
  assert.deepEqual(x.gains(lines).filter((/** @type {string} */ l) => /pieces:|these:/.test(l)), [], 'and the home took nothing back');
  // two shards left: a third stone is refused in the counter's words, and the shards stay
  const poor = await x.act('portalBuy', { n: 1 });
  assert.equal(poor?.ok, false);
  assert.deepEqual([count(x.items(), isWelkyndShard), count(x.items(), isPortalStone)], [2, 2]);
  // none asked for is no shape of the act, and a dungeon seats no keeper
  assert.equal((await x.act('portalBuy', { n: 0 }))?.ok, false);
  await x.seat(STORE, false);
  await x.seat(DUNGEON);
  assert.equal((await x.act('portalBuy', { n: 1 }))?.why, 'seat');
  // the old way, as a cheat page still may try it: stones the page made itself are taken back, and its shards are its own loss
  const y = await realm.character({ gold: 100, items: [welkyndShards(12)] });
  await y.seat(STORE);
  const own = { items: structuredClone(y.items()) };
  assert.equal(buyPortalStones(own.items, 2).ok, true);
  const stone = own.items.find(isPortalStone);
  const a = await y.pack({ as: [{ i: y.nextId(), k: 'find', it: { ...stone, stackCount: 1 }, n: 2 }] });
  assert.equal(a.rs[0].no, 'source', JSON.stringify(a.rs[0]));
});
