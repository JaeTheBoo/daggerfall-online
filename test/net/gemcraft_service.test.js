// A craft with gems as the account service decides it (server-account/src/gemCraft.js): the gems out of the Stores, their
// roll signed into the piece's record and kept on the craft's row, a Dud's gem kept, a Wild gem's pick, gems combined, the
// crafting switch, a temper's record, a Master's work's gems, a crafting writ for an accessory and a commission that names
// its gems. Driven through the real Worker over node:sqlite with every migration applied (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { layRecord, realmAt } from '../realmSeat.mjs';
import { mintPiece } from '../../src/systems/smithItems.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { GEM_IDS, gemId } from '../../src/systems/loot/gemGrades.js';
import { rollGemCraft, WILD_CHOICES } from '../../src/net/gemCraftLaw.js';
import { commissionGemsMet } from '../../src/net/writLaw.js';
import { craftWritOf } from '../../src/net/craftWritLaw.js';
import { COMBINE_RECIPES, PROF_XP_MAX, xpForRank } from '../../src/net/professionLaw.js';
import { madeOfClaims, MINT_V_JEWEL_KIN, readProductRecord, verifyProductRecord } from '../../src/net/productRecord.js';
import { recipeById } from '../../src/net/recipeLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { WILD_WINDOW_S } from '../../server-account/src/gemCraft.js';
import { GEM_SWITCHES_KEEP_S } from '../../server-account/src/gemHarvest.js';

let clockS = T0;
const realNow = Date.now;
Date.now = () => clockS * 1000;
test.after(() => {
  Date.now = realNow;
});
test.beforeEach(() => {
  clockS = T0;
});

const PERFECT = ['gem:perfect-ruby', 'gem:perfect-emerald', 'gem:perfect-diamond'];
const STANDARD = 1;
/** The quality dice at the middle: Standard at an even margin. */
const MIDDLE = 0x80808080;

/** The first seed whose roll of a recipe with these gems has a result among its gems'. */
function seedGiving(recipe, gems, result) {
  for (let seed = 1; seed < 20_000; seed += 1) {
    const rolled = rollGemCraft({ recipe: recipeById(recipe), gems, quality: STANDARD, seed });
    if (rolled.results.filter((entry) => entry.result === result).length === 1) return seed;
  }
  throw new Error(`no seed gives ${result}`);
}

/** A jeweler at `rank` with the goods and gems of one craft. */
async function jewelerWith(recipe, gems, { rank = 55, ...env } = {}) {
  const s = await standJeweler({ now: () => clockS, ...env });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(rank));
  s.stock(mac, recipe);
  for (const gem of gems) s.give(mac, gem, 'own', 1);
  return { s, mac };
}
const crafts = (s) => s.raw.prepare('SELECT COUNT(*) AS n FROM prof_crafts').get().n;

test('a Platinum Ring with three Perfect gems: every gem spent, the roll signed into the record and answered, and the piece the record mints is lawful', async () => {
  const { s, mac } = await jewelerWith('ring:platinum:set', PERFECT);
  const made = await s.craft(mac, 'ring:platinum:set', { gems: PERFECT });
  assert.equal(made.status, 200, JSON.stringify(made.body));
  const [{ provenance, record }] = made.body.pieces;
  const { ok, claims } = await verifyProductRecord(record, s.identityPublic, { subtle: globalThis.crypto.subtle });
  assert.equal(ok, true);
  assert.deepEqual(
    made.body.gems.results.map((entry) => `gem:${entry.gem}`),
    PERFECT,
    'a result for each gem, in its place',
  );
  for (const gem of PERFECT)
    assert.deepEqual(s.stores(mac, gem), made.body.gems.kept.includes(gem) ? [['own', 1]] : []);
  assert.ok(
    PERFECT.every((gem) => made.body.stores.some((store) => store.material === gem)),
    "the gems' Stores answered",
  );
  const piece = mintPiece({ ...madeOfClaims(claims), marked: false }, provenance);
  assert.ok(piece.affixes.length >= 3);
  assert.deepEqual(itemFindings(piece), []);
  assert.ok(record.length <= 1088);
});

test('refused with nothing spent: more gems than the metal holds, a word that is no gem, gems a piece never takes, and a page too old to mint the piece', async () => {
  const { s, mac } = await jewelerWith('ring:silver:set', ['gem:ruby', 'gem:jade']);
  s.stock(mac, 'arrows:north');
  for (const [recipe, asked, status, error] of [
    ['ring:silver:set', { gems: ['gem:ruby', 'gem:jade'] }, 400, 'prof-gems'],
    ['ring:silver:set', { gems: ['gem:pearl'] }, 400, 'prof-gems'],
    ['ring:silver:set', { gems: 'gem:ruby' }, 400, 'prof-gems'],
    ['arrows:north', { gems: ['gem:ruby'] }, 400, 'prof-gems'],
    ['ring:silver:set', { mint: MINT_V_JEWEL_KIN }, 409, 'prof-reload'],
    ['ring:silver:set', { mint: undefined }, 409, 'prof-reload'],
  ]) {
    const asks = await s.craft(mac, recipe, asked);
    assert.deepEqual([asks.status, asks.body], [status, { error }], `${recipe} ${JSON.stringify(asked)}`);
  }
  assert.equal(crafts(s), 0);
  assert.equal(
    (await s.craft(mac, 'ring:silver:set', { gems: ['gem:diamond'] })).body.error,
    'stores-short',
    'a gem the Stores do not hold',
  );
});

test('the crafting switch closed: a piece is made without gems, and gems are neither set nor combined', async () => {
  const { s, mac } = await jewelerWith('ring:silver:set', ['gem:ruby']);
  s.setPart('gemCrafting', 'off');
  s.give(mac, 'gem:chipped-ruby', 'own', 3);
  const refused = await s.craft(mac, 'ring:silver:set', { gems: ['gem:ruby'] });
  assert.deepEqual([refused.status, refused.body], [403, { error: 'prof-gems-closed' }]);
  const combined = await s.call(
    '/v1/prof/smelt',
    { character: mac.character, recipe: 'combine:flawed-ruby', count: 1, rid: freshRid() },
    mac.secret,
  );
  assert.deepEqual([combined.status, combined.body], [403, { error: 'prof-gems-closed' }]);
  const plain = await drawing([MIDDLE, 1], () => s.craft(mac, 'ring:silver:set')); // short of a Masterwork, whose weakest affix is stronger
  assert.equal(plain.status, 200, JSON.stringify(plain.body));
  assert.equal(plain.body.gems, null);
  assert.deepEqual(
    readProductRecord(plain.body.pieces[0].record).g.map((line) => line[1]),
    ['minor', 'minor', 'minor'],
    'its three places Minor',
  );
});

test('a Dud keeps its gem: the affix is on the piece and the gem still in the Stores, though it had to be held', async () => {
  const seed = seedGiving('ring:platinum:set', PERFECT, 'dud');
  const { s, mac } = await jewelerWith('ring:platinum:set', PERFECT.slice(0, 2));
  assert.equal(
    (await drawing([MIDDLE, seed], () => s.craft(mac, 'ring:platinum:set', { gems: PERFECT }))).body.error,
    'stores-short',
    'every gem is asked for first',
  );
  s.give(mac, PERFECT[2], 'own', 1);
  const made = await drawing([MIDDLE, seed], () => s.craft(mac, 'ring:platinum:set', { gems: PERFECT }));
  const at = made.body.gems.results.findIndex((entry) => entry.result === 'dud');
  assert.deepEqual(made.body.gems.kept, [PERFECT[at]]);
  PERFECT.forEach((gem, place) => assert.deepEqual(s.stores(mac, gem), place === at ? [['own', 1]] : [], gem));
});

test('a Wild gem: three choices answered with the first on the piece; the pick is signed into the record once, a second ask changes nothing', async () => {
  const seed = seedGiving('ring:platinum:set', PERFECT, 'wild');
  const { s, mac } = await jewelerWith('ring:platinum:set', PERFECT);
  const rid = freshRid();
  const made = await drawing([MIDDLE, seed], () => s.craft(mac, 'ring:platinum:set', { gems: PERFECT, rid }));
  const [{ at, offers }] = made.body.gems.wild;
  assert.equal(offers.length, WILD_CHOICES);
  assert.equal(made.body.gems.wildLeftS, WILD_WINDOW_S);
  const affixAt = (body) => readProductRecord(body.pieces[0].record).g[at];
  const lineOf = (affix) => [
    affix.gemTable,
    affix.strength,
    affix.id,
    affix.value,
    ...(affix.param === undefined ? [] : [affix.param]),
  ];
  assert.deepEqual(affixAt(made.body), lineOf(offers[0]), 'the first stands until the player picks');
  const pick = (picks, who = mac) => s.call('/v1/prof/wild', { character: who.character, rid, picks }, who.secret);
  for (const wrong of [undefined, [], [WILD_CHOICES], [-1], [1, 1], ['1']])
    assert.deepEqual((await pick(wrong)).body, { error: 'prof-wild' }, JSON.stringify(wrong));
  const zoe = await s.seated('Zoe');
  assert.deepEqual((await pick([1], zoe)).body, { error: 'prof-wild' }, "another player's craft");
  const picked = await pick([2]);
  assert.equal(picked.status, 200, JSON.stringify(picked.body));
  assert.deepEqual(affixAt(picked.body), lineOf(offers[2]));
  assert.deepEqual(picked.body.gems.wild, [], 'nothing left to choose');
  const { ok, claims } = await verifyProductRecord(picked.body.pieces[0].record, s.identityPublic, {
    subtle: globalThis.crypto.subtle,
  });
  assert.equal(ok, true);
  assert.deepEqual(itemFindings(mintPiece({ ...madeOfClaims(claims), marked: false }, claims.p)), []);
  assert.deepEqual((await pick([1])).body.pieces, picked.body.pieces, 'the first pick stands');
  assert.equal(s.xpOf(mac), xpForRank(55) + made.body.xp, 'a pick pays nothing');
});

test('a Wild pick comes too late after its ten minutes, and once a checkpoint has seen the piece', async () => {
  const seed = seedGiving('ring:platinum:set', PERFECT, 'wild');
  for (const spoil of [
    (s) => {
      clockS += WILD_WINDOW_S + 1;
      return s;
    },
    (s) => s.raw.prepare('UPDATE products SET credited = 1').run(),
  ]) {
    clockS = T0;
    const { s, mac } = await jewelerWith('ring:platinum:set', PERFECT);
    const rid = freshRid();
    const made = await drawing([MIDDLE, seed], () => s.craft(mac, 'ring:platinum:set', { gems: PERFECT, rid }));
    spoil(s);
    const late = await s.call('/v1/prof/wild', { character: mac.character, rid, picks: [1] }, mac.secret);
    assert.deepEqual([late.status, late.body], [409, { error: 'prof-wild-late' }]);
    assert.equal(
      s.product(made.body.pieces[0].provenance).record,
      made.body.pieces[0].record,
      'the record as it stood',
    );
  }
});

test('three gems combine into one of the next grade, as many at once as the Stores hold, for 5, 10 and 15 experience a gem at any rank; no work makes a Perfect gem', async () => {
  const s = await standJeweler({ now: () => clockS });
  const mac = await s.seated('Mac');
  const combine = (recipe, count) =>
    s.call('/v1/prof/smelt', { character: mac.character, recipe, count, rid: freshRid() }, mac.secret);
  s.give(mac, 'gem:chipped-ruby', 'own', 7);
  const two = await combine('combine:flawed-ruby', 2);
  assert.equal(two.status, 200, JSON.stringify(two.body));
  assert.deepEqual([two.body.own, two.body.xp, two.body.track.profession], [2, 10, 'jewelcrafting']);
  assert.deepEqual([s.stores(mac, 'gem:chipped-ruby'), s.stores(mac, 'gem:flawed-ruby')], [[['own', 1]], [['own', 2]]]);
  assert.deepEqual((await combine('combine:flawed-ruby', 1)).body, { error: 'stores-short' });
  s.setXp(mac, xpForRank(90));
  s.give(mac, 'gem:flawed-jade', 'own', 3);
  s.give(mac, 'gem:jade', 'bought', 3);
  assert.equal((await combine('combine:jade', 1)).body.xp, 10, 'no less at a high rank');
  assert.deepEqual(
    [(await combine('combine:flawless-jade', 1)).body.xp, s.stores(mac, 'gem:flawless-jade')],
    [15, [['bought', 1]]],
    'a bought gem makes a bought one',
  );
  assert.equal((await combine('combine:perfect-ruby', 1)).status, 404);
  assert.deepEqual(
    new Set(COMBINE_RECIPES.map((work) => work.out)),
    new Set(GEM_IDS.flatMap((kind) => ['flawed', 'plain', 'flawless'].map((grade) => `gem:${gemId(kind, grade)}`))),
  );
});

test('a weapon takes gems as an accessory does, and a temper keeps what they gave it: the record signed again holds the same affixes', async () => {
  const { s, mac } = await jewelerWith('longsword:iron', ['gem:chipped-ruby']);
  const made = await drawing([MIDDLE, 7], () => s.craft(mac, 'longsword:iron', { gems: ['gem:chipped-ruby'] }));
  assert.equal(made.status, 200, JSON.stringify(made.body));
  assert.equal(made.body.track.profession, 'smithing');
  const [{ provenance, record }] = made.body.pieces;
  s.give(mac, 'ingot:iron', 'own', 9);
  const tempered = await s.call(
    '/v1/prof/temper',
    { character: mac.character, recipe: 'longsword:iron', quality: made.body.quality, provenance, rid: freshRid() },
    mac.secret,
  );
  assert.equal(tempered.status, 200, JSON.stringify(tempered.body));
  const [before, after] = [readProductRecord(record), readProductRecord(tempered.body.record)];
  assert.deepEqual([after.q, after.g, after.x, after.v], [before.q + 1, before.g, before.x, before.v]);
});

test("a crafting writ asks for an accessory: 20 silver for Silver, made without gems and not enchanted since; the Temple of Dibella's, on Jewelcrafting's track", async () => {
  const s = await standJeweler({ now: () => clockS, CHAPTERS_OPEN: 'on' });
  const mac = await s.seated('Mac');
  s.setXp(mac, 100);
  const board = async () =>
    (await s.call('/v1/writs/list', { character: mac.character, region: 17 }, mac.secret)).body.crafts;
  const third = (await board()).writs[2];
  assert.deepEqual(
    [third.kind, third.qty, third.pay, third.faction, third.track],
    ['jewel', 1, 20, 29, 'jewelcrafting'],
    'an account that has only made accessories is asked for one',
  );
  s.stock(mac, third.product, 2);
  s.give(mac, 'gem:chipped-ruby', 'own', 1);
  // set draws: a gem's Prized affix enchants the piece, and the record would refuse it before the gems are looked at
  const gemmed = await drawing([MIDDLE], () => s.craft(mac, third.product, { gems: ['gem:chipped-ruby'] }));
  const plain = await s.craft(mac, third.product);
  const pieceOf = (made) =>
    mintPiece(
      { ...madeOfClaims(readProductRecord(made.body.pieces[0].record)), marked: false },
      made.body.pieces[0].provenance,
    );
  assert.deepEqual((await board()).writs[2].pieces, [plain.body.pieces[0].provenance], 'never the one made with a gem');
  layRecord(s.env, mac.character, { items: [gemmed, plain].map((made) => ({ ...pieceOf(made), stackCount: 1 })) });
  const deliver = (made) =>
    s.call(
      '/v1/writs/craft',
      {
        character: mac.character,
        id: third.id,
        rid: freshRid(),
        realm: realmAt(s.env, mac.character),
        pieces: [made.body.pieces[0].provenance],
      },
      mac.secret,
    );
  assert.equal((await deliver(gemmed)).body.error, 'craft-pieces');
  const filled = await deliver(plain);
  assert.equal(filled.status, 200, JSON.stringify(filled.body));
  assert.deepEqual([filled.body.pay, filled.body.xp, filled.body.track.profession], [20, 40, 'jewelcrafting']);
  assert.deepEqual([craftWritOf('ring:gold:set').pay, craftWritOf('torc:platinum:set').pay], [60, 100]);
  assert.equal(utcDay(clockS), utcDay(T0));
});

test('a commission names the gems of its piece, each a kind at its lowest grade: the crafter brings them, and a piece made with less fills nothing', async () => {
  assert.equal(commissionGemsMet(['flawed-ruby'], ['perfect-ruby']), true);
  assert.equal(
    commissionGemsMet(['ruby', 'flawed-ruby'], ['flawed-ruby', 'flawless-ruby']),
    true,
    'the best stands for the most asked',
  );
  assert.equal(commissionGemsMet(['ruby', 'ruby'], ['perfect-ruby', 'flawed-ruby']), false);
  assert.equal(commissionGemsMet(['ruby'], ['perfect-jade']), false);
  const s = await standJeweler({ now: () => clockS });
  const [mac, zoe] = [await s.seated('Mac'), await s.seated('Zoe')];
  s.setXp(mac, PROF_XP_MAX);
  s.fund(zoe, 5000);
  const post = (asked) =>
    s.call(
      '/v1/writs/commission',
      {
        character: zoe.character,
        region: 17,
        crafter: 'Mac',
        recipe: 'ring:gold:set',
        quality: 0,
        pay: 500,
        rid: freshRid(),
        ...asked,
      },
      zoe.secret,
    );
  assert.deepEqual((await post({ gems: ['ruby', 'ruby', 'ruby'] })).body, { error: 'prof-gems' }, 'Gold holds two');
  assert.equal((await post({ recipe: 'ring:gold:ruby' })).body.error, 'commission-recipe', 'a recipe made no more');
  const posted = await post({ gems: ['flawless-ruby'] });
  assert.equal(posted.status, 200, JSON.stringify(posted.body));
  assert.deepEqual(posted.body.commission.gems, ['flawless-ruby']);
  s.stock(mac, 'ring:gold:set', 2);
  s.give(mac, 'gem:ruby', 'own', 1);
  s.give(mac, 'gem:perfect-ruby', 'own', 1);
  const low = await s.craft(mac, 'ring:gold:set', { gems: ['gem:ruby'] });
  const high = await s.craft(mac, 'ring:gold:set', { gems: ['gem:perfect-ruby'] });
  const idOf = (made) => made.body.pieces[0].provenance;
  layRecord(s.env, mac.character, {
    items: [low, high].map((made) => ({
      ...mintPiece({ ...madeOfClaims(readProductRecord(made.body.pieces[0].record)), marked: false }, idOf(made)),
      stackCount: 1,
    })),
  });
  const offered = (
    await s.call('/v1/writs/list', { character: mac.character, region: 17 }, mac.secret)
  ).body.commissions.find((row) => row.id === posted.body.commission.id);
  assert.deepEqual(
    offered.eligible.map((piece) => piece.provenance),
    [idOf(high)],
  );
  const fulfil = (made) =>
    s.call(
      '/v1/writs/fulfil',
      {
        character: mac.character,
        region: 17,
        commission: posted.body.commission.id,
        provenance: idOf(made),
        wear: 1000,
        rid: freshRid(),
        realm: realmAt(s.env, mac.character),
      },
      mac.secret,
    );
  assert.equal((await fulfil(low)).body.error, 'commission-piece');
  const filled = await fulfil(high);
  assert.equal(filled.status, 200, JSON.stringify(filled.body));
  assert.equal(filled.body.commission.state, 'filled');
});

test('the page is told whether gems are open to crafting', async () => {
  const s = await standJeweler({ now: () => clockS });
  const mac = await s.seated('Mac');
  const word = async () => (await s.call('/v1/prof/tables', { character: mac.character }, mac.secret)).body.gems;
  assert.equal((await word()).crafting, true);
  s.setPart('gemCrafting', 'off');
  clockS += GEM_SWITCHES_KEEP_S + 1;
  assert.equal((await word()).crafting, false);
});
