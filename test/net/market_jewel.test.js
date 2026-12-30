// The Market's jewellery and gem filters (src/net/marketJewelLaw.js) as the account service reads them: accessories by
// piece and metal in Crafted and Auctions, loose gems by kind and grade in Goods. A page and its count hold only matches.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService, T0 } from '../accountDb.mjs';
import { MASTERWORK, RECIPES_EVER, recipeById } from '../../src/net/recipeLaw.js';
import {
  GEM_GRADE_CHOICES, GEM_SORTS, imprintPowerIds, JEWEL_METAL_CHOICES, JEWEL_PIECE_CHOICES, gemFilterOf, jewelFilterOf, jewelFilterRecipes,
} from '../../src/net/marketJewelLaw.js';
import { goodFamily } from '../../src/net/marketLaw.js';
import { SPECIAL_GEMS, specialGemById } from '../../src/net/specialGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { GEM_GRADE_ROWS, mintImprintGem, mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';

const IMPRINT_POWER_IDS = imprintPowerIds();

test('the jewellery filter: a known piece and metal, either alone or both, and nothing else', () => {
  assert.deepEqual(JEWEL_PIECE_CHOICES.map(([id]) => id), ['ring', 'mark', 'bracelet', 'bracer', 'amulet', 'torc', 'clothamulet', 'wand']);
  assert.deepEqual(JEWEL_METAL_CHOICES, [['silver', 'Silver'], ['gold', 'Gold'], ['platinum', 'Platinum']]);
  assert.deepEqual(jewelFilterOf({ piece: 'ring', metal: 'gold' }), { piece: 'ring', metal: 'gold' });
  assert.deepEqual(jewelFilterOf({ metal: 'gold', piece: 'sword' }), { piece: null, metal: 'gold' });
  for (const nothing of [null, undefined, 'ring', {}, { piece: ['ring'] }, { piece: '', metal: 7 }]) assert.equal(jewelFilterOf(nothing), null);
  const rings = jewelFilterRecipes({ piece: 'ring', metal: 'gold' });
  assert.ok(rings.includes('ring:gold:set') && rings.includes('ring:gold') && rings.includes('ring:gold:flawless-ruby'));
  assert.ok(rings.every((id) => id.startsWith('ring:gold')));
  const gold = jewelFilterRecipes({ piece: null, metal: 'gold' });
  assert.deepEqual(gold, RECIPES_EVER.filter((recipe) => recipe.kind === 'jewel' && recipe.metal === 'metal:gold').map((recipe) => recipe.id));
  assert.equal(jewelFilterRecipes({ piece: 'wand', metal: null }).length, RECIPES_EVER.filter((recipe) => recipe.product === 'wand').length);
  assert.deepEqual(jewelFilterRecipes({ piece: 'wand', metal: 'gold' }), [], 'no wand is made of gold');
});

test('the gem filter: a kind and a grade name the graded gems\' own item rows', () => {
  assert.deepEqual(GEM_GRADE_CHOICES, [['chipped', 'Chipped'], ['flawed', 'Flawed'], ['flawless', 'Flawless'], ['perfect', 'Perfect']]);
  assert.equal(gemFilterOf({ kind: 'plain', grade: 'plain' }), null, 'a plain gem never sells from a pack');
  const named = (asked) => gemFilterOf(asked).templates.map((index) => GEM_GRADE_ROWS.find((row) => row.index === index)?.name);
  assert.deepEqual(named({ kind: 'ruby', grade: 'nope' }), named({ kind: 'ruby' }));
  assert.deepEqual(named({ kind: 'ruby', grade: 'flawless' }), ['Flawless Ruby']);
  assert.deepEqual(named({ kind: 'jade', grade: null }), ['Chipped Jade', 'Flawed Jade', 'Flawless Jade', 'Perfect Jade']);
  assert.equal(new Set(named({ kind: null, grade: 'perfect' })).size, 8);
  assert.deepEqual([gemFilterOf({ kind: 'ruby' }).group, gemFilterOf({ sort: 'plain' }).templates.length], ['Gems', GEM_GRADE_ROWS.length]);
});

test('the gems that are one of a kind: by type, by effect and rarity, and by the power an imprint gem holds', () => {
  assert.deepEqual(GEM_SORTS, ['plain', 'unknown', 'special', 'imprint']);
  assert.equal(gemFilterOf({ sort: 'stolen' }), null);
  const named = (asked) => gemFilterOf(asked).templates.map((index) => templateByIndex(index)?.name);
  assert.deepEqual(named({ sort: 'unknown', type: 'armour' }), ['Unknown Armour Gem']);
  assert.equal(named({ sort: 'unknown', type: 'ruby' }).length, UNKNOWN_GEM_TYPES.length, 'a type that is none asks for all');
  assert.deepEqual(named({ sort: 'special', stone: 'pyrite' }), ['Pyrite']);
  assert.deepEqual(named({ sort: 'special', stone: 'pyrite', rarity: 'common' }), [], 'both hold');
  assert.deepEqual(named({ sort: 'special', rarity: 'veryRare' }).sort(), SPECIAL_GEMS.filter((gem) => gem.rarity === 'veryRare').map((gem) => gem.name).sort());
  assert.equal(named({ sort: 'special' }).length, 76);
  assert.deepEqual([named({ sort: 'imprint' }), gemFilterOf({ sort: 'imprint', power: 'nothing' }).power], [['Imprint Gem'], null]);
  assert.equal(gemFilterOf({ sort: 'imprint', power: IMPRINT_POWER_IDS[3] }).power, IMPRINT_POWER_IDS[3]);
});

test('every gem is filed with jewellery and gems, and nothing else of its group is', () => {
  const id = '0123456789abcdef';
  const gems = [mintUnknownGem('weapon', id), mintSpecialGem('pyrite', id), mintImprintGem(IMPRINT_POWER_IDS[0])];
  assert.deepEqual(gems.map((gem) => [gem.group, goodFamily(gem)]), Array(3).fill(['UselessItems2', 'jewellery']));
  assert.equal(goodFamily({ group: 'UselessItems2', templateIndex: 91 }), 'other');
});

/** A market of six accessories, three auctioned ones and six goods, read as a buyer. */
async function jewelMarket() {
  const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
  const buyer = await service.registered('Buyer');
  const database = service.env.DB._raw;
  database.prepare('INSERT INTO players(id,handle,handle_lc,guest_name,created_at,last_seen) VALUES(?,?,?,?,?,?)').run('sell0', 'Seller', 'seller', 'Fixture', T0, T0);
  const product = database.prepare('INSERT INTO products(provenance,owner,char_id,maker,recipe,template,material,quality,seed,record,made_at,listed) VALUES(?,?,?,?,?,?,?,?,?,?,?,1)');
  let made = 0;
  const piece = (recipeId) => {
    const provenance = (++made).toString(16).padStart(16, '0');
    const recipe = recipeById(recipeId);
    product.run(provenance, 'sell0', 'csell0', 'Fixture', recipeId, recipe.templateIndex, recipe.material ?? 0, MASTERWORK, 4242, 'p1.x', T0);
    return provenance;
  };
  const listing = database.prepare("INSERT INTO market_listings(id,seller,char_id,region,kind,provenance,units,own,price,wear,fee,at,expires_at,rid,n) VALUES(?,'sell0','csell0',17,'piece',?,1,1,?,1000,1,?,?,?,'')");
  const auction = database.prepare("INSERT INTO market_auctions(id,seller,char_id,region,provenance,wear,opening,high,bids,fee,at,ends_at,rid,n) VALUES(?,'sell0','csell0',17,?,1000,?,NULL,0,1,?,?,?,'')");
  const good = database.prepare("INSERT INTO market_listings(id,seller,char_id,region,kind,item,units,own,price,fee,at,expires_at,rid,n,currency) VALUES(?,'sell0','csell0',17,'item',?,1,1,?,1,?,?,?,'','gold')");
  ['ring:silver', 'ring:gold', 'ring:gold:ruby', 'torc:gold', 'amulet:platinum:jade', 'longsword:mithril']
    .forEach((recipe, i) => listing.run(recipe, piece(recipe), i + 1, T0, T0 + 86400, `piece-${i}`));
  ['ring:gold:amber', 'mark:silver:ruby', 'dagger:mithril']
    .forEach((recipe, i) => auction.run(recipe, piece(recipe), 50, T0, T0 + 7200 + i, `auction-${i}`));
  const gems = { 'chipped-ruby': 1900, 'flawless-ruby': 1916, 'flawless-jade': 1920 };
  Object.entries(gems).forEach(([id, templateIndex], i) => good.run(id, JSON.stringify({ group: 'Gems', templateIndex, stackCount: 1 }), i + 1, T0, T0 + 86400, `gem-${i}`));
  good.run('sword', JSON.stringify({ group: 'Weapons', templateIndex: 1900, stackCount: 1 }), 4, T0, T0 + 86400, 'not-a-gem');
  good.run('ring', JSON.stringify({ group: 'Jewellery', templateIndex: 135, stackCount: 1 }), 5, T0, T0 + 86400, 'a-ring');
  const [gemId, otherId] = ['a1b2c3d4e5f60718', '18f6e5d4c3b2a101'];
  const recorded = { rough: mintUnknownGem('weapon', gemId), mirror: mintSpecialGem('pyrite', otherId), light: mintSpecialGem(specialGemById('selenite').id, gemId),
    power: mintImprintGem(IMPRINT_POWER_IDS[0]), other: mintImprintGem(IMPRINT_POWER_IDS[1]) };
  Object.entries(recorded).forEach(([name, item], i) => good.run(name, JSON.stringify(item), 10 + i, T0, T0 + 86400, `recorded-${i}`));
  good.run('torn', '{bad', 6, T0, T0 + 86400, 'torn-record');
  return async (view, asked = {}) => {
    const answer = await service.call('/v1/market/read', { character: buyer.character, region: 17, view, hubs: { 17: [207, 212] }, ...asked }, buyer.secret);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    return [answer.body.total, answer.body.rows.map((row) => row.id)];
  };
}

test('the service reads the filters into the page and its count', async () => {
  const realNow = Date.now;
  Date.now = () => T0 * 1000;
  try {
    const read = await jewelMarket();
    const family = 'jewellery';
    assert.deepEqual(await read('crafted', { family }), [5, ['ring:silver', 'ring:gold', 'ring:gold:ruby', 'torc:gold', 'amulet:platinum:jade']]);
    assert.deepEqual(await read('crafted', { family, jewel: { piece: 'ring' } }), [3, ['ring:silver', 'ring:gold', 'ring:gold:ruby']]);
    assert.deepEqual(await read('crafted', { family, jewel: { metal: 'gold' } }), [3, ['ring:gold', 'ring:gold:ruby', 'torc:gold']]);
    assert.deepEqual(await read('crafted', { family, jewel: { piece: 'ring', metal: 'gold' } }), [2, ['ring:gold', 'ring:gold:ruby']]);
    assert.deepEqual(await read('crafted', { family, jewel: { piece: 'ring' }, recipes: ['ring:gold:ruby', 'torc:gold'] }), [1, ['ring:gold:ruby']], 'with a search, both hold');
    assert.deepEqual(await read('crafted', { family, jewel: { piece: 'crown' } }), await read('crafted', { family }), 'an unknown piece asks nothing');
    assert.deepEqual(await read('auctions', { jewel: { piece: 'ring' } }), [1, ['ring:gold:amber']]);
    assert.deepEqual(await read('auctions', { family, jewel: { metal: 'silver' } }), [1, ['mark:silver:ruby']]);
    assert.deepEqual(await read('goods', { family, currency: 'gold' }), [9, ['chipped-ruby', 'flawless-ruby', 'flawless-jade', 'ring', 'rough', 'mirror', 'light', 'power', 'other']]);
    assert.deepEqual(await read('goods', { family: 'other' }), [0, []], 'no gem is among everything else');
    assert.deepEqual(await read('goods', { family, gem: { kind: 'ruby' } }), [2, ['chipped-ruby', 'flawless-ruby']]);
    assert.deepEqual(await read('goods', { family, gem: { grade: 'flawless' } }), [2, ['flawless-ruby', 'flawless-jade']]);
    assert.deepEqual(await read('goods', { gem: { kind: 'ruby', grade: 'chipped' } }), [1, ['chipped-ruby']], 'a sword on the same number is no gem');
    assert.deepEqual(await read('goods', { family, gem: { sort: 'plain' } }), [3, ['chipped-ruby', 'flawless-ruby', 'flawless-jade']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'unknown' } }), [1, ['rough']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'unknown', type: 'armour' } }), [0, []]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'special' } }), [2, ['mirror', 'light']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'special', stone: 'pyrite' } }), [1, ['mirror']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'special', rarity: 'common' } }), [1, ['light']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'imprint' } }), [2, ['power', 'other']]);
    assert.deepEqual(await read('goods', { family, gem: { sort: 'imprint', power: IMPRINT_POWER_IDS[1] } }), [1, ['other']]);
  } finally {
    Date.now = realNow;
  }
});
