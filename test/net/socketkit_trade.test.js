// A Socket Kit between players, through the account service itself: listed on the Market and found by the gear it is for,
// bought and used by another player, ordered by commission, and never broken down for Essence or asked by a writ.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { layRecord, realmAt, recordOf } from '../realmSeat.mjs';
import { piecePoints } from '../../src/net/alchemyLaw.js';
import { craftProductOf } from '../../src/net/craftWritLaw.js';
import { kitFilterOf, kitFilterRecipes } from '../../src/net/marketJewelLaw.js';
import { auctionable, pieceListable } from '../../src/net/marketLaw.js';
import { madeOfClaims, readProductRecord } from '../../src/net/productRecord.js';
import { PROF_XP_MAX, xpForRank } from '../../src/net/professionLaw.js';
import { SOCKET_KIT_RECIPES } from '../../src/net/recipeLaw.js';
import { commissionable, commissionGemsOk, commissionQualityOk } from '../../src/net/writLaw.js';
import { mintMarketPiece, mintPiece } from '../../src/systems/smithItems.js';
import { shopBuysItem } from '../../src/systems/shopStock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';

const REGION = 17;
const HUBS = { [REGION]: [207, 212] };
const WEAPON_KIT = 'socket-kit-weapon:silver';
const FAILS = 0xffffffff;

const clockS = T0;
const realNow = Date.now;
Date.now = () => clockS * 1000;
test.after(() => {
  Date.now = realNow;
});

/** A Lapidary with silver to spend and one kit made for each of `recipes`, all in the pack; and a buyer. */
async function market(...recipes) {
  const s = await standJeweler({ now: () => clockS });
  const [mac, zoe] = [await s.seated('Mac'), await s.seated('Zoe')];
  s.setXp(mac, PROF_XP_MAX, { spec100: 'lapidary' });
  s.fund(mac, 5000);
  s.fund(zoe, 5000);
  const made = [];
  for (const recipe of recipes) {
    s.stock(mac, recipe);
    const gem = recipe.endsWith(':silver') ? 'gem:chipped-ruby' : 'gem:ruby';
    s.give(mac, gem, 'own', 1);
    const answer = await s.craft(mac, recipe, { gems: [gem] });
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    const [{ provenance, record }] = answer.body.pieces;
    made.push({ provenance, item: mintPiece(madeOfClaims(readProductRecord(record)), provenance) });
  }
  layRecord(s.env, mac.character, { ...recordOf(s.env, mac.character), items: made.map(({ item }) => item) });
  const ask = (who, path, body) =>
    s.call(
      path,
      {
        character: who.character,
        region: REGION,
        hubs: HUBS,
        realm: realmAt(s.env, who.character),
        rid: freshRid(),
        ...body,
      },
      who.secret,
    );
  const list = (provenance, price = 100) =>
    ask(mac, '/v1/market/list', { kind: 'piece', provenance, wear: 1000, price });
  return { s, mac, zoe, made, ask, list };
}

test('a kit sells, is ordered and is never auctioned, broken down, asked by a writ or bought by a shop', async () => {
  const kits = SOCKET_KIT_RECIPES.map(({ id }) => id);
  assert.equal(kits.length, 6);
  for (const id of kits) {
    assert.deepEqual([pieceListable(id), commissionable(id), auctionable(id, 4)], [true, true, false], id);
    assert.deepEqual([commissionQualityOk(id, null), commissionQualityOk(id, 2)], [true, false], `${id}: no quality`);
    assert.deepEqual([commissionGemsOk(id, []), commissionGemsOk(id, ['ruby'])], [true, false], `${id}: no gem named`);
    assert.equal(piecePoints(SOCKET_KIT_RECIPES.find((recipe) => recipe.id === id)), 0);
    assert.equal(craftProductOf(id), null, `${id}: no writ asks for one`);
  }
  const { made, ask, mac } = await market(WEAPON_KIT);
  const { item, provenance } = made[0];
  for (const [name, building] of Object.entries(BUILDING_TYPES))
    assert.equal(shopBuysItem(building, item), false, name);
  assert.deepEqual((await ask(mac, '/v1/prof/disenchant', { provenance })).body, { error: 'prof-no-essence' });
});

test('the gear filter names the kits for that gear, and nothing for a gear no kit is for', () => {
  assert.deepEqual(
    ['weapon', 'armour', 'accessory', 'clothing', 7, null].map((gear) => kitFilterOf({ gear })?.gear ?? null),
    ['weapon', 'armour', 'accessory', null, null, null],
  );
  assert.deepEqual([kitFilterOf(null), kitFilterOf({ nth: 4 }), kitFilterOf({ nth: '1' })], [null, null, null]);
  const kits = (asked) => kitFilterRecipes(/** @type {any} */ (kitFilterOf(asked)));
  assert.deepEqual(kits({ gear: 'armour' }), ['socket-kit-armour:silver', 'socket-kit-armour:gold']);
  assert.equal(kits({ gear: 'weapon' }).length, 3);
  assert.deepEqual(kits({ nth: 2 }), ['socket-kit-weapon:gold', 'socket-kit-armour:gold']);
  assert.deepEqual(kits({ gear: 'accessory', nth: 3 }), []);
});

test('listed on the Market, found by its gear, bought, and used by its buyer: a failed try gives them the gem', async () => {
  const { s, mac, zoe, made, ask, list } = await market(WEAPON_KIT, 'socket-kit-accessory:gold');
  const listed = [];
  for (const { provenance } of made) {
    const answer = await list(provenance);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    listed.push(answer.body.listing.id);
  }
  assert.deepEqual(recordOf(s.env, mac.character).items, [], 'both left the pack for the Market');
  const read = async (asked) => {
    const { body } = await ask(zoe, '/v1/market/read', { view: 'crafted', family: 'socket-kits', ...asked });
    return [body.total, body.rows.map((row) => row.piece.recipe).sort()];
  };
  assert.deepEqual(await read({}), [2, ['socket-kit-accessory:gold', WEAPON_KIT]]);
  assert.deepEqual(await read({ kit: { gear: 'weapon' } }), [1, [WEAPON_KIT]]);
  assert.deepEqual(await read({ kit: { gear: 'armour' } }), [0, []]);
  const bought = await ask(zoe, '/v1/market/buy', { listing: listed[0], max: 100, realm: undefined });
  assert.equal(bought.status, 200, JSON.stringify(bought.body));
  const kit = mintMarketPiece(bought.body.piece);
  assert.deepEqual([kit.recipe, kit.provenance, kit.gemBack], [WEAPON_KIT, made[0].provenance, 'chipped-ruby']);
  layRecord(s.env, zoe.character, { ...recordOf(s.env, zoe.character), items: [kit] });
  s.setXp(zoe, xpForRank(0));
  const tried = await drawing([FAILS], () =>
    ask(zoe, '/v1/prof/socket', { gear: 'weapon', nth: 1, fails: 0, hard: false, kit: kit.provenance }),
  );
  assert.deepEqual(
    [tried.body.opened, tried.body.kept, tried.body.xp],
    [false, 'chipped-ruby', 0],
    JSON.stringify(tried.body),
  );
  assert.deepEqual(s.stores(zoe, 'gem:chipped-ruby'), [['bought', 1]]);
});

test('ordered by commission: the crafter makes one and hands it in, and another kit does not fill it', async () => {
  const { mac, zoe, made, ask } = await market('socket-kit-accessory:gold', WEAPON_KIT);
  const order = { crafter: 'Mac', recipe: WEAPON_KIT, quality: null, pay: 300 };
  assert.equal((await ask(zoe, '/v1/writs/commission', { ...order, quality: 2 })).body.error, 'bad-quality');
  const posted = await ask(zoe, '/v1/writs/commission', order);
  assert.equal(posted.status, 200, JSON.stringify(posted.body));
  const fulfil = ({ provenance }) =>
    ask(mac, '/v1/writs/fulfil', { commission: posted.body.commission.id, provenance, wear: 1000 });
  assert.equal((await fulfil(made[0])).body.error, 'commission-piece');
  const filled = await fulfil(made[1]);
  assert.equal(filled.status, 200, JSON.stringify(filled.body));
  assert.equal(filled.body.commission.state, 'filled');
});
