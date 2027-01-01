// The Temple of Dibella's writs for accessories (src/net/craftWritLaw.js, server-account/src/craftWrits.js): asked of an
// account that makes them, within its rank and never of one with gems, and filled by the jeweler's own make alone.
import test from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { layRecord } from '../realmSeat.mjs';
import { utcDay } from '../../src/net/marksLaw.js';
import {
  CRAFT_WRIT_PAY_MAX,
  craftProductOf,
  craftWritChoices,
  craftWritOf,
  craftWritsFor,
} from '../../src/net/craftWritLaw.js';
import { tierOpen, xpForRank } from '../../src/net/professionLaw.js';
import { JEWELCRAFTING_RECIPES, recipeById } from '../../src/net/recipeLaw.js';
import { DIVINES } from '../../src/systems/guild/guildFactions.js';

const ACCOUNT = 'AbCdEfGhIjKlMnOpQrStUv-_';
const DAYS = Array.from({ length: 400 }, (_, index) => 20_000 + index);
const thirdKinds = (ranks) => DAYS.map((day) => craftWritsFor(day, ACCOUNT, ranks)[2].kind);

test('the third writ asks an accessory of an account that makes them alone, and a kit or an accessory by the day of one that also smiths', () => {
  const [jeweled, smithed] = [
    { jewelcrafting: 40, jeweled: true },
    { smithing: 40, smithed: true },
  ];
  assert.deepEqual([...new Set(thirdKinds(jeweled))], ['jewel']);
  assert.deepEqual([...new Set(thirdKinds(smithed))], ['kit']);
  assert.deepEqual([...new Set(thirdKinds({}))], ['potion']);
  const both = thirdKinds({ ...jeweled, ...smithed });
  assert.deepEqual(both, thirdKinds({ ...jeweled, ...smithed }), 'the same day, the same writ');
  const share = both.filter((kind) => kind === 'jewel').length / DAYS.length;
  assert.ok(Math.abs(share - 0.5) < 0.08 && both.every((kind) => kind === 'jewel' || kind === 'kit'), `${share}`);
});

test("an accessory's writ is Dibella's, one piece, within the rank, and pays for its metal alone", () => {
  for (const recipe of JEWELCRAFTING_RECIPES) {
    const writ = craftWritOf(recipe.id);
    assert.deepEqual(
      [writ.kind, writ.qty, writ.faction, writ.track],
      ['jewel', 1, DIVINES.Dibella, 'jewelcrafting'],
      recipe.id,
    );
    assert.ok(writ.pay > 0 && writ.pay <= CRAFT_WRIT_PAY_MAX, `${recipe.id}: ${writ.pay}`);
    assert.equal(
      recipe.inputs.some(({ key }) => key.startsWith('gem:')),
      false,
      recipe.id,
    );
  }
  for (const rank of [0, 10, 40, 70, 100])
    for (const key of craftWritChoices('jewel', rank))
      assert.ok(tierOpen(rank, craftProductOf(key).tier), `${key} at ${rank}`);
  assert.equal(craftProductOf('ring:gold:ruby'), null, 'none of a closed recipe');
});

const NOON = utcDay(T0) * 86_400 + 43_200;
const RING = 'ring:gold:set';

test('a jeweler fills the writ with a ring of its own make, never one made with gems, and the ring leaves the record', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const s = await standJeweler({ now: () => NOON, CHAPTERS_OPEN: 'on' });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(60));
  const board = async () =>
    (await s.call('/v1/writs/list', { character: mac.character, region: 17 }, mac.secret)).body.crafts.writs;
  assert.equal((await board())[2].kind, 'jewel');
  const writ = craftWritOf(RING);
  s.raw
    .prepare(
      'UPDATE craft_writs SET product = ?, tier = ?, faction = ?, qty = ?, pay = ?, xp = ?, renown = ?, track = ? WHERE slot = 2',
    )
    .run(writ.product, writ.tier, writ.faction, writ.qty, writ.pay, writ.xp, writ.renown, writ.track);
  const make = async (gems) => {
    s.stock(mac, RING);
    for (const gem of gems) s.give(mac, gem, 'own', 1);
    const made = await drawing([0x80808080], () => s.craft(mac, RING, { gems }));
    assert.equal(made.status, 200, JSON.stringify(made.body));
    return made.body.pieces[0].provenance;
  };
  const jewelled = await make(['gem:ruby']);
  assert.deepEqual((await board())[2].pieces, [], 'a ring with a gem is worth more than a writ pays');
  const plain = await make([]);
  assert.deepEqual((await board())[2].pieces, [plain]);
  const { templateIndex } = recipeById(RING);
  const ring = (provenance) => ({ group: 'Jewellery', templateIndex, provenance, recipe: RING, name: 'Gold Ring' });
  await layRecord(s.env, mac.character, { items: [ring(jewelled), ring(plain)] });
  const { id } = (await board())[2];
  const deliver = (pieces) =>
    s.call('/v1/writs/craft', { character: mac.character, id, rid: freshRid(), realm: mac.at(), pieces }, mac.secret);
  assert.deepEqual((await deliver([jewelled])).body, { error: 'craft-pieces' });
  const before = s.xpOf(mac);
  const filled = await deliver([plain]);
  assert.equal(filled.status, 200, JSON.stringify(filled.body));
  assert.deepEqual(
    [filled.body.pay, filled.body.track.profession, s.xpOf(mac) - before],
    [writ.pay, 'jewelcrafting', writ.xp],
  );
  assert.deepEqual(
    [s.product(plain) ?? null, s.product(jewelled).recipe],
    [null, RING],
    'the ring given is gone, the other stays',
  );
});
