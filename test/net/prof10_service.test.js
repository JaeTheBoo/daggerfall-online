// The jeweler's bench as the account service keeps it: an accessory on the craft route (/v1/prof/craft), its metal out of
// the Stores, its quality on the margin, its signed record, Jewelcrafting's experience and its first of each piece in each
// metal, its rank asked, a Goldsmith's hand on a Silver piece, a Master Jeweler's Masterwork points, and the Market's view
// of it. Driven through the real Worker over node:sqlite with every migration applied (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { holdPieces } from '../realmSeat.mjs';
import { xpForRank, PROF_XP_MAX } from '../../src/net/professionLaw.js';
import { MINT_VERSION, readProductRecord, verifyProductRecord } from '../../src/net/productRecord.js';
import { ACCOUNT_VERSION } from '../../server-account/src/service.js';

const realNow = Date.now;
Date.now = () => T0 * 1000;
test.after(() => { Date.now = realNow; });

/** What the first of an accessory in a metal pays beside its own experience. */
const FIRST_JEWEL = 2000;
const DF = 17;
const HUBS = { [DF]: [207, 212], 23: [590, 166] };
/** The dice at the middle, at the bottom, and at nine tenths. */
const MIDDLE = [0x80808080];
const LOWEST = [0];
const NINE_TENTHS = [0xe6e6e6e6];

test('a Silver Ring at the bench: its Silver out of the Stores (bought first), one signed piece, 20 experience and the first time\'s 2,000; asked twice, nothing moves twice', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.stock(mac, 'ring:silver:set', 2);
  s.give(mac, 'metal:silver', 'bought', 1);
  const ask = { character: mac.character, recipe: 'ring:silver:set', clean: false, name: 'Silverthorn', mint: MINT_VERSION, rid: freshRid() };
  const made = await drawing(MIDDLE, () => s.call('/v1/prof/craft', ask, mac.secret));
  assert.equal(made.status, 200, JSON.stringify(made.body));
  assert.deepEqual(
    [made.body.recipe, made.body.quality, made.body.count, made.body.maker, made.body.marked, made.body.first, made.body.xp, made.body.hand, made.body.gems],
    ['ring:silver:set', 1, 1, 'Silverthorn', false, true, 20 + FIRST_JEWEL, null, null],
    'margin 0 at the middle is Standard, and no gem was set',
  );
  assert.deepEqual([made.body.track.profession, made.body.track.xp], ['jewelcrafting', 2020]);
  const [piece] = made.body.pieces;
  const verified = await verifyProductRecord(piece.record, s.identityPublic, { subtle: globalThis.crypto.subtle });
  assert.deepEqual([verified.ok, verified.claims?.r, verified.claims?.q, verified.claims?.m, verified.claims?.f], [true, 'ring:silver:set', 1, 'Silverthorn', undefined]);
  const row = s.product(piece.provenance);
  assert.deepEqual([row.owner, row.char_id, row.recipe, row.template, row.material, row.quality, row.hand], [mac.id, mac.character, 'ring:silver:set', 135, 0, 1, null]);
  assert.deepEqual(s.stores(mac, 'metal:silver'), [['own', 2]], 'the bought Silver spent first');
  assert.deepEqual(made.body.stores.map((store) => store.material), ['metal:silver'], 'what it spent');
  const again = await s.call('/v1/prof/craft', ask, mac.secret);
  assert.deepEqual([again.body.repeat, again.body.xp, again.body.pieces[0]], [true, 2020, piece], 'asked twice: the row\'s answer');
  assert.equal(s.xpOf(mac), 2020, 'nothing moved twice');
  const second = await s.craft(mac, 'ring:silver:set');
  assert.deepEqual([second.status, second.body.first, second.body.xp], [200, false, 20], 'the second: its own experience alone');
  await s.craft(mac, 'ring:silver:set');
  assert.deepEqual((await s.craft(mac, 'ring:silver:set')).body, { error: 'stores-short' });
  assert.match(ACCOUNT_VERSION, /^acct308$/);
});

test('the first of each piece in each metal pays once, whatever its gems', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(25));
  const crafts = [['ring:silver:set', []], ['ring:silver:set', ['gem:ruby']], ['mark:silver:set', []], ['ring:gold:set', ['gem:ruby', 'gem:ruby']]];
  s.give(mac, 'gem:ruby', 'own', 3);
  const firsts = [];
  for (const [recipe, gems] of crafts) {
    s.stock(mac, recipe);
    const made = await s.craft(mac, recipe, { gems });
    assert.equal(made.status, 200, JSON.stringify(made.body));
    firsts.push(made.body.first);
  }
  assert.deepEqual(firsts, [true, false, true, true]);
});

test('the ladder asked: Gold at 25 and Platinum at 55, refused below with nothing spent; a clean cut\'s step; a full track is credited nothing', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.stock(mac, 'ring:gold:set');
  const below = await s.craft(mac, 'ring:gold:set');
  assert.deepEqual([below.status, below.body], [403, { error: 'prof-rank' }]);
  assert.deepEqual([s.stores(mac, 'metal:gold'), s.raw.prepare('SELECT COUNT(*) AS n FROM prof_crafts').get().n], [[['own', 1]], 0]);
  s.setXp(mac, xpForRank(25));
  const gold = await drawing(LOWEST, () => s.craft(mac, 'ring:gold:set', { clean: true }));
  assert.deepEqual([gold.status, gold.body.quality, gold.body.xp], [200, 1, 60 + FIRST_JEWEL], 'margin 0\'s bottom (Crude) and a clean cut\'s step');
  s.stock(mac, 'torc:platinum:set');
  s.setXp(mac, xpForRank(54));
  assert.deepEqual((await s.craft(mac, 'torc:platinum:set')).body, { error: 'prof-rank' });
  s.setXp(mac, xpForRank(55));
  assert.equal((await s.craft(mac, 'torc:platinum:set')).body.xp, 100 + FIRST_JEWEL);
  s.setXp(mac, PROF_XP_MAX);
  s.stock(mac, 'bracelet:silver:set');
  const full = await s.craft(mac, 'bracelet:silver:set');
  assert.deepEqual([full.status, full.body.xp, s.xpOf(mac)], [200, 0, PROF_XP_MAX]);
});

test('the older accessories are made no more: a recipe that named its gem, a Cloth Amulet and a Wand are refused, and nothing is spent', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.setXp(mac, PROF_XP_MAX);
  for (const recipe of ['ring:silver:ruby', 'ring:silver', 'clothamulet:linen:ruby', 'wand:ironwood:jade']) {
    s.stock(mac, recipe);
    const asked = await s.craft(mac, recipe);
    assert.deepEqual([asked.status, asked.body], [404, { error: 'bad-recipe' }], recipe);
  }
  assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM prof_crafts').get().n, 0);
});

test('a Goldsmith\'s Silver piece carries their hand, on its record and its row; their Gold carries none, and a Gemcutter\'s piece none', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  const handOf = async (recipe) => {
    s.stock(mac, recipe);
    const made = await s.craft(mac, recipe);
    assert.equal(made.status, 200, JSON.stringify(made.body));
    const [piece] = made.body.pieces;
    return [made.body.hand, readProductRecord(piece.record).f, s.product(piece.provenance).hand];
  };
  s.setXp(mac, xpForRank(50), { spec50: 'goldsmith' });
  assert.deepEqual(await handOf('ring:silver:set'), [1, 1, 1]);
  assert.deepEqual(await handOf('ring:gold:set'), [null, undefined, null]);
  s.setXp(mac, xpForRank(50), { spec50: 'gemcutter' });
  assert.deepEqual(await handOf('ring:silver:set'), [null, undefined, null]);
});

test('a Master Jeweler\'s Masterwork points: a roll at 90 of 100 is a Masterwork with the maker\'s mark, where a Lapidary\'s is Superior', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.stock(mac, 'ring:silver:set', 2);
  s.setXp(mac, xpForRank(100), { spec100: 'lapidary' });
  const plain = await drawing(NINE_TENTHS, () => s.craft(mac, 'ring:silver:set'));
  assert.deepEqual([plain.body.quality, plain.body.marked], [3, false]);
  s.setXp(mac, xpForRank(100), { spec100: 'master-jeweller' });
  const master = await drawing(NINE_TENTHS, () => s.craft(mac, 'ring:silver:set'));
  assert.deepEqual([master.body.quality, master.body.marked, readProductRecord(master.body.pieces[0].record).a], [4, true, 1]);
});

test('an accessory lists among the Jewellery with its hand and its affixes, and an affix it carries finds it', async () => {
  const s = await standJeweler();
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(50), { spec50: 'goldsmith' });
  s.stock(mac, 'mark:silver:set');
  const made = await s.craft(mac, 'mark:silver:set');
  const [{ provenance }] = made.body.pieces;
  holdPieces(s.env, mac.character, [{ provenance }]);
  s.fund(mac, 100);
  const listed = await s.call('/v1/market/list', { character: mac.character, region: DF, kind: 'piece', provenance, wear: 1000, price: 25, hubs: HUBS, rid: freshRid() }, mac.secret);
  assert.equal(listed.status, 200, JSON.stringify(listed.body));
  const rowsOf = async (asked) =>
    (await s.call('/v1/market/read', { character: mac.character, region: DF, hubs: HUBS, ...asked }, mac.secret)).body.rows
      .filter((row) => row.piece?.provenance === provenance)
      .map((row) => row.piece);
  const [mine] = await rowsOf({ view: 'mine' });
  assert.deepEqual([mine.recipe, mine.hand, mine.template, mine.gemCraft.affixes.length], ['mark:silver:set', 1, 137, 3]);
  assert.equal((await rowsOf({ view: 'crafted', family: 'jewellery' }))[0].hand, 1);
  assert.deepEqual(await rowsOf({ view: 'crafted', family: 'weapons' }), []);
  assert.equal((await rowsOf({ view: 'crafted', jewel: { piece: 'mark', metal: 'silver' } })).length, 1);
  const [{ id, param = null, value }] = mine.gemCraft.affixes;
  assert.equal((await rowsOf({ view: 'crafted', affixes: [{ id, param, min: value }] })).length, 1, 'found by what it carries');
  assert.equal((await rowsOf({ view: 'crafted', affixes: [{ id: 'magicFind', param: null, min: 1 }, { id: 'thorns', param: null, min: 1 }, { id: 'leechHealth', param: null, min: 1 }] })).length, 0);
});
