// A sale is paid by the home in the step that takes its pieces (server/src/homeCounter.js salesPaidAtOnce): the
// counter's price, told as a change, with no room and no claim to wait for it. The counter is the building the seat
// stands in, else the last one it stood in, since a page tells its sold pieces a read after the sale and the seller may
// have walked out. Before, a sale told after its seller left was refused for ever and its page asked again for ever.
// The whole sale, with a stock, is test/server/counter_played.test.js; the cheats are the red team's shelves.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { counterSeat, salesPaidAtOnce, saleClaimsAnswered, saleHeldBack } from '../../server/src/homeCounter.js';

const SHOP = 'interior:m206728581.50462731';
const owned = (rooms, shop = undefined) => ({ owned: { rooms, ...(shop === undefined ? {} : { shop }) } });

test('sale at once: the counter is the building the seat stands in, else the last it stood in, never a room that is no building', () => {
  assert.equal(counterSeat(owned(['world:6,9', SHOP])), SHOP);
  assert.equal(counterSeat(owned(['world:6,9'], SHOP)), SHOP, 'walked out: the sale is still that counter\'s');
  assert.equal(counterSeat(owned(['world:6,9', 'interior:m1.2'], SHOP)), 'interior:m1.2', 'the one it stands in comes first');
  for (const none of [owned(['world:6,9']), owned(['dungeon:m5'], null), owned([], 'dungeon:m5'), owned([], 'world:6,9'), owned([], 7), {}]) assert.ok(!counterSeat(none), JSON.stringify(none));
});

test('sale at once: only where the rules are held and the law holds sales, and then a sale\'s claim is answered at once and pays nothing', () => {
  const law = new Set(['buys', 'sales']);
  assert.deepEqual([salesPaidAtOnce('on', law), salesPaidAtOnce('log', law), salesPaidAtOnce('on', new Set(['buys'])), salesPaidAtOnce('off', law)], [true, false, false, false]);
  const m = { cs: [{ i: 'a', k: 'sale', c: 57 }, { i: 'b', k: 'take', c: 4 }, { i: 'c', k: 'sale', c: 9000 }] };
  assert.deepEqual(saleClaimsAnswered(m, 'on', law), [{ i: 'a', c: 0, pv: 1 }, { i: 'c', c: 0, pv: 1 }]);
  assert.deepEqual(m.cs, [{ i: 'b', k: 'take', c: 4 }], 'the other claims go on to the claim book');
  // where the home only watches, or the law holds no sales, the claims stand as they were
  const watched = { cs: [{ i: 'a', k: 'sale', c: 57 }] };
  assert.deepEqual([saleClaimsAnswered(watched, 'log', law), saleClaimsAnswered(watched, 'on', new Set())], [[], []]);
  assert.equal(watched.cs.length, 1);
});

test('sale at once: a sold piece no counter priced is named with why, and a priced one is not', () => {
  const law = new Set(['sales']);
  const offer = { uid: '0000000000000001', sold: 1 };
  const pieceOf = () => ({ worthOf: {} });
  assert.equal(saleHeldBack(owned(['world:6,9']), [offer], new Map(), pieceOf, law), 'seat');
  assert.equal(saleHeldBack(owned(['world:6,9'], SHOP), [offer], new Map(), pieceOf, law), 'busy', 'a counter stands, and the stock did not price it');
  assert.equal(saleHeldBack(owned(['world:6,9'], SHOP), [offer], new Map([[offer, 57]]), pieceOf, law), null);
  assert.equal(saleHeldBack(owned(['world:6,9']), [offer], new Map(), pieceOf, new Set()), null, 'the law holds no sales');
  assert.equal(saleHeldBack(owned(['world:6,9']), [{ uid: offer.uid }], new Map(), pieceOf, law), null, 'a piece put down is no sale');
});
