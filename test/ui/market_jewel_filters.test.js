// The Market tab's jewellery, gem and Socket Kit filters: which view shows which, what each read asks, and a new family or view
// starting with nothing picked.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createMarketTab } from '../../src/ui/marketTab.js';
import { createMarketBook } from '../../src/net/marketBook.js';
import { imprintPowerIds } from '../../src/net/marketJewelLaw.js';

/** A market tab over an empty market, with every read it asks. */
function emptyMarket() {
  const asked = /** @type {any[]} */ ([]);
  const book = {
    state: { open: true, balance: 0, road: [], counts: {}, goldHeld: 0 }, pending: 0, cached: () => null, goldOk: false, purse: () => 0,
    read: async (view, query) => { asked.push({ view, ...query }); return { ok: true, data: { rows: [], medians: {}, total: 0 } }; },
    settle: async () => ({ ok: true, settled: 0 }),
  };
  const market = { book, stores: () => new Map(), region: 17, regionName: 'Daggerfall', regionNameOf: () => 'Daggerfall', hubs: { 17: [207, 212] },
    name: (key) => key, countName: (key) => key, pieces: () => [], take: () => true, putBack: () => {}, mint: () => {}, pieceName: () => '', weavers: [], stock: async () => ({ ok: true }) };
  const tab = createMarketTab(market, { busy: () => false, run: async (start) => start(), rerender: () => {}, nowS: () => 0, alive: () => true });
  const field = (label) => tab.body().querySelectorAll('select').find((node) => node.getAttribute('aria-label') === label) ?? null;
  /** Pick a choice in a named list, and answer the read it asked. */
  const pick = async (label, value) => { const list = field(label); list.value = value; list.onchange(); await new Promise((done) => setTimeout(done, 0)); return asked.at(-1); };
  const open = async (view) => { tab.state.view = view; await tab.load(true); };
  return { tab, field, pick, open };
}
const optionsOf = (list) => [...list.children].map((option) => option.textContent);

test('Crafted and Auctions offer the accessory and metal lists for Jewellery alone', async () => {
  const market = emptyMarket();
  for (const view of ['crafted', 'auctions']) {
    await market.open(view);
    await market.pick('Family', '');
    assert.equal(market.field('Accessory'), null);
    assert.equal('jewel' in await market.pick('Family', 'jewellery'), false, 'nothing picked asks nothing');
    assert.deepEqual(optionsOf(market.field('Metal')), ['Any metal', 'Silver', 'Gold', 'Platinum']);
    assert.equal(optionsOf(market.field('Accessory')).length, 9);
    assert.deepEqual((await market.pick('Accessory', 'ring')).jewel, { piece: 'ring', metal: null });
    assert.deepEqual((await market.pick('Metal', 'gold')).jewel, { piece: 'ring', metal: 'gold' });
    assert.equal('jewel' in await market.pick('Family', 'weapons'), false, 'another family starts clean');
    assert.equal(market.tab.state.jewelPiece, null);
  }
});

test('Goods offer the gem and grade lists, Materials the gem list, each beside the gem icon', async () => {
  const market = emptyMarket();
  await market.open('goods');
  await market.pick('Family', 'jewellery');
  assert.equal(market.tab.body().querySelectorAll('.market-gems')[0].getAttribute('data-dficon'), 'gem');
  assert.deepEqual(optionsOf(market.field('Gem grade')), ['Any grade', 'Chipped', 'Flawed', 'Flawless', 'Perfect']);
  await market.pick('Gem', 'ruby');
  assert.deepEqual((await market.pick('Gem grade', 'flawless')).gem, { kind: 'ruby', grade: 'flawless' });

  assert.deepEqual((await market.pick('Kind of gem', 'special')).gem, { sort: 'special' }, 'another sort starts clean');
  assert.equal(market.field('Gem grade'), null);
  assert.equal(optionsOf(market.field('Effect')).length, 77);
  assert.ok(optionsOf(market.field('Effect')).includes('Reflect (Pyrite)'));
  assert.deepEqual(optionsOf(market.field('Rarity')), ['Any rarity', 'Common', 'Uncommon', 'Rare', 'Very rare']);
  await market.pick('Rarity', 'rare');
  assert.deepEqual((await market.pick('Effect', 'pyrite')).gem, { sort: 'special', stone: 'pyrite', rarity: 'rare' });
  await market.pick('Kind of gem', 'unknown');
  assert.deepEqual(optionsOf(market.field('Type of Unknown Gem')), ['Any type', 'Weapon', 'Technique', 'Armor', 'Accessory']);
  assert.deepEqual((await market.pick('Type of Unknown Gem', 'armour')).gem, { sort: 'unknown', type: 'armour' });
  await market.pick('Kind of gem', 'imprint');
  const powers = optionsOf(market.field('Power'));
  assert.ok(powers.length === imprintPowerIds().length + 1 && powers.slice(1).every((name, at, all) => name && (at === 0 || all[at - 1].localeCompare(name) <= 0)));
  assert.equal('gem' in (await market.pick('Kind of gem', '')), false);

  await market.open('materials');
  await market.pick('Family', 'gems');
  assert.equal(market.field('Gem grade'), null, 'the Stores hold plain gems alone');
  const read = await market.pick('Gem', 'gem:ruby');
  assert.deepEqual(read.materials, ['gem:ruby']);
  assert.equal('gem' in read, false);
  market.tab.state.query = 'jade';
  assert.deepEqual((await market.pick('Gem', 'gem:ruby')).materials, [], 'with a search, both hold');
});

test('Crafted offers the gear list for Socket Kits alone, by the words of the bench', async () => {
  const market = emptyMarket();
  await market.open('crafted');
  assert.equal('kit' in await market.pick('Family', 'socket-kits'), false, 'nothing picked asks nothing');
  assert.equal(market.field('Accessory'), null);
  assert.deepEqual(optionsOf(market.field('Gear the kit is for')), ['Any gear', 'Weapon', 'Armor or shield', 'Accessory']);
  assert.deepEqual((await market.pick('Gear the kit is for', 'armour')).kit, { gear: 'armour', nth: null });
  assert.deepEqual(optionsOf(market.field('Socket the kit is for')), ['Any socket', 'First socket', 'Second socket', 'Third socket']);
  assert.deepEqual((await market.pick('Socket the kit is for', '2')).kit, { gear: 'armour', nth: 2 });
  assert.equal('kit' in await market.pick('Family', 'kits'), false, 'another family starts clean');
  assert.equal(market.field('Gear the kit is for'), null);
});

test('the market book keeps each filter\'s answer apart', async () => {
  const reads = [];
  const door = { account: () => 'account-1', read: async (query) => { reads.push(query); return { ok: true, data: { rows: [] } }; } };
  const storage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
  const book = createMarketBook({ door, storage, character: () => 'c1' });
  const query = { region: 17, family: 'jewellery' };
  await book.read('crafted', query);
  await book.read('crafted', { ...query, jewel: { piece: 'ring', metal: null } });
  await book.read('crafted', { ...query, jewel: { piece: null, metal: 'gold' } });
  await book.read('goods', { ...query, gem: { kind: 'ruby', grade: null } });
  await book.read('goods', { ...query, gem: { kind: 'jade', grade: null } });
  await book.read('crafted', { ...query, kit: { gear: 'weapon' } });
  await book.read('crafted', { ...query, kit: { gear: 'armour' } });
  assert.equal(reads.length, 7);
});
