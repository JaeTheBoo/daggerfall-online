import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService, T0 } from '../../accountDb.mjs';
import { goodsWordsOf } from '../../../server-account/src/market.js';

// MARKET-SEARCH (2026-11-08): the Goods view searched by the pieces' own names - every word, read without spaces, hyphens
// and apostrophes, bound as data; the count and the page both narrowed (mutants: one word enough; the spaces kept; the
// search unread; spliced into the SQL)
test('MARKET-SEARCH Goods by name: every word in the piece\'s name, "shortbow" finds a Short Bow, the count narrowed, a quote is data', async () => {
  assert.deepEqual(goodsWordsOf('  Short BOW '), ['short', 'bow']);
  assert.deepEqual(goodsWordsOf("dai-katana o'neil"), ['daikatana', 'oneil']);
  assert.deepEqual(goodsWordsOf('a b c d e f g h'), ['a', 'b', 'c', 'd', 'e', 'f'], 'six words at most');
  for (const q of [null, 42, {}, [], '   ']) assert.deepEqual(goodsWordsOf(q), [], JSON.stringify(q));
  const realNow = Date.now;
  Date.now = () => T0 * 1000;
  try {
    const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
    const buyer = await service.registered('Buyer');
    const db = service.env.DB._raw;
    db.prepare('INSERT INTO players (id, handle, handle_lc, guest_name, created_at, last_seen) VALUES (?, ?, ?, ?, ?, ?)')
      .run('fixture-seller', 'Seller', 'seller', 'Fixture Seller', T0 - 10000, T0);
    const insert = db.prepare(`INSERT INTO market_listings (id, seller, char_id, region, kind, units, price, fee, at, expires_at, rid, n, currency, item)
      VALUES (?, 'fixture-seller', 'char-seller', 17, 'item', 1, ?, 1, ?, ?, ?, '', 'gold', ?)`);
    const piece = (name, group = 'Weapons') => JSON.stringify({ group, name, templateIndex: 120, material: 1, flags: 0, value: 60, maxCondition: 2400, currentCondition: 2400 });
    insert.run('bow', 10, T0, T0 + 86400, 'r1', piece('Iron Short Bow'));
    insert.run('sword', 20, T0, T0 + 86400, 'r2', piece('Steel Longsword'));
    insert.run('dai', 30, T0, T0 + 86400, 'r3', piece('Ebony Dai-katana'));
    const read = (find) => service.call('/v1/market/read', { character: buyer.character, region: 17, view: 'goods', hubs: { 17: [207, 212] }, ...(find === undefined ? {} : { find }) }, buyer.secret);
    const ids = async (find) => { const r = await read(find); assert.equal(r.status, 200, JSON.stringify(r.body)); return [r.body.rows.map((x) => x.id).sort(), r.body.total]; };
    assert.deepEqual(await ids(undefined), [['bow', 'dai', 'sword'], 3], 'no search: every piece');
    assert.deepEqual(await ids('bow'), [['bow'], 1]);
    assert.deepEqual(await ids('SHORTBOW'), [['bow'], 1], 'its spaces dropped');
    assert.deepEqual(await ids('daikatana'), [['dai'], 1], 'its hyphen dropped');
    assert.deepEqual(await ids('iron bow'), [['bow'], 1]);
    assert.deepEqual(await ids('iron sword'), [[], 0], 'every word');
    assert.deepEqual(await ids("' OR 1=1 --"), [[], 0], 'the words are data');
    assert.deepEqual(await ids(42), [['bow', 'dai', 'sword'], 3], 'no string: no search');
  } finally { Date.now = realNow; }
});
