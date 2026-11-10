// A save's houses bought in a retired town layout, sold back: the stamp test, the town's house price, the sale of each
// deed with what stood in it, and the boot module that reads a town away from it and pays the bank.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { packStamped, townHousePrice, sellPackDeeds, bookWithoutSold } from '../../src/systems/packHomes.js';
import { packHomesHost, packSoldNote } from '../../src/scenes/packHomesHost.js';
import { createSceneCache, cacheScene, addPermanentScene, interiorSceneName } from '../../src/systems/sceneCache.js';
import { housePrice, createHouses, createBankAccounts, BANK_REGION_COUNT, regionDeeds } from '../../src/systems/banking.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { configureLayoutPins, _resetLayoutPins } from '../../src/systems/layoutPins.js';

const BV = 'beautiful-villages@1.4.2';
const BC = 'beautiful-cities@0.5.0';

test('PACK-HOMES the stamp: a record made in a retired pack\'s town layout, alone or both, is one; Daggerfall\'s own (no stamp, or "classic") is not (mutant: any stamp read as a pack\'s)', () => {
  assert.equal(packStamped(BV), true);
  assert.equal(packStamped(`${BC}+${BV}`), true);
  assert.equal(packStamped(undefined), false);
  assert.equal(packStamped('classic'), false);
  assert.equal(packStamped('some-other-mod@1'), false);
});

test('PACK-HOMES the town\'s price: the middle of its saleable houses\' bank prices (radius x 1280), the mean of the two middles for an even count; a shop, a house with no model and a town with none count nothing (mutants: the mean in place of the middle; a shop priced; no model priced at 0)', () => {
  const H = BUILDING_TYPES;
  const radii = new Map();
  const b = (type, r) => {
    const o = { buildingType: type };
    radii.set(o, r);
    return o;
  };
  const radiusOf = (o) => radii.get(o) ?? 0;
  const odd = [b(H.House1, 10), b(H.House2, 30), b(H.HouseForSale, 20), b(H.Tavern, 900), b(H.House1, 0)];
  assert.equal(townHousePrice(odd, radiusOf), housePrice(20), 'the middle of 10, 20 and 30');
  const even = [b(H.House1, 10), b(H.House2, 20), b(H.House1, 31), b(H.House2, 1000)];
  assert.equal(townHousePrice(even, radiusOf), Math.trunc((housePrice(20) + housePrice(31)) / 2));
  assert.equal(townHousePrice([b(H.Tavern, 50)], radiusOf), 0, 'no house to price');
  assert.equal(townHousePrice([], radiusOf), 0);
});

/** A pack house's scene: two catalogue pieces, an own sword, a chest, a shelf (the house's stock), a storage piece, a
 *  floor pile, a burning torch, and a visit of the same house in Daggerfall's layout. */
function packScene(cache, mapId, key) {
  const name = interiorSceneName(mapId, key);
  cacheScene(cache, name, {
    layout: BV,
    decor: [{ id: 'd1', model: 41000, paid: 300 }, { id: 'd2', model: 41001, paid: 200 }, { id: 'd3', item: { name: 'Longsword' } }],
    decorOwn: { d3: { name: 'Longsword', templateIndex: 115 } },
    lootContainers: [
      { key: 'container:0', items: [{ name: 'Gold Ring' }] },
      { key: 'shelf:0', items: [{ name: 'Shop Bread' }] },
    ],
    decorItems: { d1: [{ name: 'Potion of Healing' }] },
    droppedPiles: [{ pos: [0, 0, 0], items: [{ name: 'Bone' }] }],
    droppedTorches: [{ position: [0, 0, 0], time: 400, itemTemplateIndex: 247 }],
    hiddenBase: ['bed'],
  });
  addPermanentScene(cache, name);
  cacheScene(cache, `${name}|classic`, { lootContainers: [{ key: 'container:1', items: [{ name: 'Cup' }] }] });
  return name;
}

test('PACK-HOMES the sale: every deed stamped with a retired layout goes from its region - two in one region, the slot\'s own first - with its scene and every visit of it; what it held answered (own things, chests, storage, floor and lights, never the shelves\' stock; the pieces paid back whole); a classic deed and one whose town cannot be placed stand (mutants: the slot read once; the shelves given; the pieces at half; the visits kept; the unplaced deed sold)', () => {
  const houses = createHouses(BANK_REGION_COUNT);
  houses[5] = { regionIndex: 5, location: 'Ykalon', mapId: 501, buildingKey: 0x10203, layout: BV, more: [{ location: 'Ykalon', mapId: 501, buildingKey: 0x10204, layout: BV }] };
  houses[17] = { regionIndex: 17, location: 'Daggerfall', mapId: 1701, buildingKey: 0x20301, more: [{ location: 'Gothway Garden', mapId: 1702, buildingKey: 0x101, layout: BC }, { location: 'Nowhere', mapId: 1799, buildingKey: 0x102, layout: BC }] };
  const scenes = createSceneCache();
  const name = packScene(scenes, 501, 0x10203);
  const prices = { 501: 25600, 1702: 40000 };
  const sales = sellPackDeeds(houses, { scenes, priceOf: (d) => prices[d.mapId] ?? null });
  assert.deepEqual(sales.map((s) => [s.regionIndex, s.mapId, s.buildingKey, s.town, s.price]), [
    [5, 501, 0x10203, 'Ykalon', 25600],
    [5, 501, 0x10204, 'Ykalon', 25600],
    [17, 1702, 0x101, 'Gothway Garden', 40000],
  ]);
  assert.deepEqual(regionDeeds(houses, 5), [], 'both of the region\'s pack deeds are gone');
  assert.deepEqual(regionDeeds(houses, 17).map((d) => d.buildingKey), [0x20301, 0x102], 'the classic deed and the unplaced one stand');
  const [first] = sales;
  assert.equal(first.refund, 500, 'the two catalogue pieces, whole');
  assert.deepEqual(first.own.map((i) => i.name), ['Longsword']);
  assert.deepEqual(first.goods.map((i) => i.name ?? i.templateIndex).sort(), ['Bone', 'Cup', 'Gold Ring', 'Potion of Healing', 247].sort(), 'chests, storage, floor and the torch - the shelf\'s bread stays out');
  assert.equal(scenes.scenes.has(name), false);
  assert.equal(scenes.scenes.has(`${name}|classic`), false, 'and its visit in Daggerfall\'s layout');
  assert.equal(scenes.permanent.has(name), false);
});

test('PACK-HOMES the Portal Book: a sold house\'s home door goes, its landing is the old town\'s; another home, a hall and a friend\'s stand (mutant: every home door dropped)', () => {
  const book = [
    { k: 'home', n: '', m: 501, b: 0x10203 },
    { k: 'home', n: '', m: 501, b: 0x999 },
    { k: 'hall', n: 'Iron', m: 501, b: 0x10203 },
    { k: 'friend', n: 'Ada', m: 501, b: 0x10203 },
  ];
  const kept = bookWithoutSold(book, [{ mapId: 501, buildingKey: 0x10203 }]);
  assert.deepEqual(kept.map((s) => [s.k, s.b]), [['home', 0x999], ['hall', 0x10203], ['friend', 0x10203]]);
});

/** A one-block town: a House1 on model 7001 (radius 20), a House2 on model 7002 (radius 40), a tavern on 7003. */
function fakeTown() {
  const sub = (modelIdNum) => ({ exterior: { block3dObjectRecords: [{ modelIdNum }] } });
  const dfBlock = {
    rmbBlock: {
      fldHeader: {
        numBlockDataRecords: 3,
        buildingDataList: [
          { buildingType: BUILDING_TYPES.House1, nameSeed: 1, factionId: 0, quality: 1 },
          { buildingType: BUILDING_TYPES.House2, nameSeed: 2, factionId: 0, quality: 1 },
          { buildingType: BUILDING_TYPES.Tavern, nameSeed: 3, factionId: 0, quality: 1 },
        ],
      },
      subRecords: [sub(7001), sub(7002), sub(7003)],
    },
  };
  const loc = { locationIndex: 42, exterior: { buildings: [], exteriorData: { width: 1, height: 1 } } };
  const radius = { 7001: 20, 7002: 40, 7003: 900 };
  return {
    maps: { getLocation: (region, index) => (region === 5 && index === 42 ? loc : null), getRmbBlockName: () => 'HOUSAA01.RMB' },
    blocks: { getBlockByName: (n) => (n === 'HOUSAA01.RMB' ? dfBlock : null) },
    arch: { getRecordIndex: (id) => (radius[id] ? id : -1), getMesh: (rec) => ({ radius: radius[rec] }) },
  };
}

test('PACK-HOMES the boot module: a pack deed\'s town read where it stands (its houses only, by their models), its middle price and its pieces paid into the region\'s bank, own things and goods handed over, a notebook line a house and one line said, the sold door out of the Portal Book; a save with none is left as it is (mutants: the tavern priced; the price unpaid; the bank of another region; the line said for none)', () => {
  _resetLayoutPins();
  try {
    configureLayoutPins({ locationKeyOfMapId: (id) => (id === 501 ? 42 * 100 + 5 : null) });
    const town = fakeTown();
    const p = { houses: createHouses(BANK_REGION_COUNT), bankAccounts: createBankAccounts(BANK_REGION_COUNT), sceneCache: createSceneCache(), portalBook: [{ k: 'home', n: '', m: 501, b: 0x10203 }] };
    p.houses[5] = { regionIndex: 5, location: 'Ykalon', mapId: 501, buildingKey: 0x10203, layout: BV };
    packScene(p.sceneCache, 501, 0x10203);
    const given = [], notes = [], said = [];
    const host = packHomesHost({ player: () => p, ...town, giveOwn: (items) => given.push(...items), note: (l) => notes.push(l), say: (l) => said.push(l) });
    const price = Math.trunc((housePrice(20) + housePrice(40)) / 2);
    const sales = host.sellBack();
    assert.equal(sales.length, 1);
    assert.equal(sales[0].price, price, 'the two houses\' middle, never the tavern');
    assert.equal(p.bankAccounts[5].accountGold, price + 500, 'the price and the pieces, into the house\'s own region');
    assert.ok(given.some((i) => i.name === 'Longsword') && given.some((i) => i.name === 'Gold Ring'));
    assert.deepEqual(notes, [packSoldNote(sales[0])]);
    assert.match(notes[0], /Ykalon/);
    assert.equal(said.length, 1);
    assert.deepEqual(p.portalBook, []);
    assert.deepEqual(host.sellBack(), [], 'a second load finds none');
    assert.equal(said.length, 1, 'and says nothing');
  } finally {
    _resetLayoutPins();
  }
});

test('PACK-HOMES online, the boot\'s sweep: a home the account holds no more whose scene stood in a retired layout gives back everything - own things, chests, storage, floor - and is named as such; one sold the usual way gives back its owner\'s own things alone; a home still held stands (mutants: the stamp unread; every gone home emptied whole; a held home swept)', async () => {
  const { homesGoneFrom } = await import('../../src/systems/online/onlineHomes.js');
  const { homeSceneName } = await import('../../src/net/homeScene.js');
  const cache = createSceneCache();
  const pack = homeSceneName(501, 0x10203), plain = homeSceneName(501, 0x10204), held = homeSceneName(501, 0x10205);
  const scene = (layout) => ({
    ...(layout ? { layout } : {}),
    decorOwn: { d1: { name: 'Longsword' } },
    decor: [{ id: 'd1', model: 41000, item: { name: 'Longsword' } }],
    lootContainers: [{ key: 'container:0', items: [{ name: 'Gold Ring' }] }],
  });
  for (const [n, l] of [[pack, BV], [plain, null], [held, BV]]) {
    cacheScene(cache, n, scene(l));
    addPermanentScene(cache, n);
  }
  const swept = homesGoneFrom(cache, [{ mapId: 501, buildingKey: 0x10205 }]);
  assert.deepEqual(swept.packGone, [pack]);
  assert.deepEqual(swept.own.map((i) => i.name), ['Longsword', 'Longsword'], 'both homes\' own things');
  assert.deepEqual(swept.goods.map((i) => i.name), ['Gold Ring'], 'the pack home\'s chest alone');
  assert.deepEqual(swept.gone.sort(), [pack, plain].sort());
  assert.equal(cache.scenes.has(held), true, 'the held home stands');
});
