// The imprint gem's law (src/systems/loot/lootImprint.js): a Legendary, shards, gold and one fine gem make a gem of its
// power, and the gem goes in a socket of a Rare piece of the power's own kind, once and for good. The gem as an item: its
// name, its card, its page in the pack, its picture, and what the item law, the ledger and the shops make of it.
import '../modsOff.js';
import { test, beforeEach, after } from 'node:test';
import assert from 'node:assert/strict';
import * as LR from '../../src/systems/loot/lootRarity.js';
import {
  IMPRINT_PRICE,
  imprintGemsFor,
  imprintHomesFor,
  imprintMakeRefusal,
  imprintPieceRefusal,
  imprintSetRefusal,
  imprintStonesHeld,
  makeImprintGem,
  setImprintGem,
} from '../../src/systems/loot/lootImprint.js';
import { imprintGemLines, imprintPieceWord } from '../../src/systems/loot/imprintGemWords.js';
import { IMPRINT_GEM_ROW, IMPRINT_GEM_TEMPLATE, isImprintGem } from '../../src/systems/loot/imprintGem.js';
import { IMPRINT_GEM_TINTS, imprintGemPictureRecord } from '../../src/systems/loot/gemPicture.js';
import { mintGem, mintImprintGem } from '../../src/systems/gems.js';
import { BAG_TEMPLATE } from '../../src/net/bagLaw.js';
import { setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { setLocked } from '../../src/systems/item/itemLock.js';
import { isBoundByNature, setRealmLocked } from '../../src/systems/item/itemBound.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { valuablePiece } from '../../src/systems/item/itemIds.js';
import { SEAT_OF, actValid } from '../../src/net/realm/actKinds.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { inventoryItemImage, registerCustomTemplates, templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { validLootItem } from '../../src/systems/loot/loot.js';
import { socketMost } from '../../src/systems/loot/socketGear.js';
import { addEquipChangeListener } from '../../src/systems/equip.js';
import { shopBuysItem } from '../../src/systems/shopStock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { salvageRefusal, shardsHeld } from '../../src/systems/reforge.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { pageOf } from '../../src/ui/packPages.js';
import { craftedLines } from '../../src/ui/item/craftedLines.js';
import {
  MASTER_RECIPES,
  freshImprints,
  imprintGem,
  legendary,
  makings,
  masterWork,
  rareGarment,
  rareWeapon,
} from '../imprintPieces.mjs';

const realLocation = globalThis.location;
/** Play online or offline, as the page's address says it. @param {boolean} isOnline */
const playOnline = (isOnline) => {
  globalThis.location = /** @type {any} */ ({ search: isOnline ? '?online=1' : '' });
};
beforeEach(() => {
  freshImprints();
  playOnline(true);
});
after(() => {
  freshImprints();
  globalThis.location = realLocation;
});

/** A player with `items`, and gold for one gem unless told. @param {any[]} items */
const holding = (items, goldPieces = 6_000) => ({ isPlayer: true, items, goldPieces });

test('a Legendary, 20 shards, 5,000 gold and one fine gem make an imprint gem of its power, and nothing else is taken', () => {
  const blade = legendary();
  const other = rareWeapon();
  const me = holding([blade, other, ...makings(25), mintGem('ruby')]);
  const made = makeImprintGem(blade, 'flawless-ruby', me);
  assert.equal(made.ok, true);
  assert.ok(isImprintGem(made.gem) && made.gem.imprint === 'nightwhisper' && !made.gem.bound);
  assert.ok(!me.items.includes(blade) && me.items.includes(other) && me.items.includes(made.gem));
  assert.deepEqual(IMPRINT_PRICE, { shards: 20, gold: 5_000 });
  assert.deepEqual(
    [shardsHeld(me.items), me.goldPieces, me.items.map(LR.gemKindOf).filter(Boolean)],
    [5, 1_000, ['ruby']],
  );
  assert.deepEqual(makeImprintGem(blade, 'flawless-ruby', me), { ok: false, reason: 'gone' }, 'it is made of once');
});

test('any Flawless or Perfect gem will do, out of the Materials Bag too; a poorer one will not', () => {
  const me = holding([legendary(), ...makings(20, 'perfect-jade'), mintGem('ruby'), mintGem('chipped-amber')]);
  assert.deepEqual(imprintStonesHeld(me), [{ id: 'perfect-jade', count: 1 }]);
  assert.equal(imprintMakeRefusal(me.items[0], 'ruby', me), 'stone', 'a plain gem');
  assert.equal(imprintMakeRefusal(me.items[0], 'flawless-ruby', me), 'stone', 'a kind it does not hold');
  const bag = holding([legendary(), makings(20)[0], { group: 'UselessItems2', templateIndex: BAG_TEMPLATE }]);
  bag.bagItems = [mintGem('flawless-ruby')];
  assert.deepEqual(imprintStonesHeld(bag), [{ id: 'flawless-ruby', count: 1 }]);
  assert.equal(makeImprintGem(bag.items[0], 'flawless-ruby', bag).ok, true);
  assert.deepEqual(bag.bagItems, [], 'the gem left the bag');
  const noBag = holding([legendary(), makings(20)[0]]);
  noBag.bagItems = [mintGem('flawless-ruby')];
  assert.deepEqual(imprintStonesHeld(noBag), [], 'a bag the pack does not hold is not read');
});

test('each reason a Legendary makes no gem, with nothing taken', () => {
  /** @type {Array<[string, any, any[]?, number?]>} */
  const cases = [
    ['not', rareWeapon()],
    ['not', Object.assign(legendary(), { legendary: 'no-such-record' })],
    ['unknown', Object.assign(legendary(), { isIdentified: false })],
    ['quest', Object.assign(legendary(), { questItem: true })],
    ['gems', Object.assign(legendary(), { sockets: ['ruby'] })],
    ['worn', Object.assign(legendary(), { equipSlot: 'RightHand' })],
    ['locked', legendary()],
    ['stone', legendary(), [makings(25)[0]]],
    ['shards', legendary(), makings(19)],
    ['gold', legendary(), makings(25), 4_999],
  ];
  for (const [why, piece, goods = makings(25), gold = 6_000] of cases) {
    if (why === 'locked') setLocked(piece, true);
    const me = holding([piece, ...goods], gold);
    assert.equal(imprintMakeRefusal(piece, 'flawless-ruby', me), why);
    assert.deepEqual(makeImprintGem(piece, 'flawless-ruby', me), { ok: false, reason: why });
    assert.deepEqual([me.items.length, me.goldPieces], [1 + goods.length, gold], `${why}: nothing taken`);
  }
  const held = legendary();
  setRealmLocked([held.uid]);
  assert.equal(imprintMakeRefusal(held, 'flawless-ruby', holding([held, ...makings()])), 'held');
  setImprintGemSwitch(() => false);
  assert.equal(imprintMakeRefusal(legendary(), 'flawless-ruby', holding(makings())), 'shut', 'an Admin closed it');
  playOnline(false);
  setPref('lootRarity', false);
  assert.equal(
    imprintMakeRefusal(legendary(), 'flawless-ruby', holding(makings())),
    'off',
    'offline, with the tiers off',
  );
});

test('a bound Legendary makes a bound gem, and a bound gem binds the piece it is set in', () => {
  const blade = Object.assign(legendary(), { bound: true });
  const sword = rareWeapon();
  const me = holding([blade, sword, ...makings()]);
  const { gem } = makeImprintGem(blade, 'flawless-ruby', me);
  assert.equal(gem.bound, true);
  assert.equal(setImprintGem(sword, gem, me).ok, true);
  assert.ok(isBoundByNature(sword), 'or a bound power could be sold in a Rare');
  const free = rareWeapon('free');
  const mine = holding([free, imprintGem()]);
  assert.equal(setImprintGem(free, mine.items[1], mine).ok, true);
  assert.ok(!isBoundByNature(free), 'a gem that is not bound binds nothing');
});

test('set, the gem is gone, the piece has its power in one of its sockets, and it takes no other', () => {
  const sword = rareWeapon('1', { sockets: ['empty', 'empty'] });
  const [gem, second] = [imprintGem(), imprintGem('graveward')];
  const me = holding([sword, gem, second], 0);
  assert.deepEqual(setImprintGem(sword, gem, me), { ok: true, recordId: 'nightwhisper' });
  assert.deepEqual([me.items, me.goldPieces], [[sword, second], 0], 'the gem is gone and nothing is paid');
  assert.deepEqual([sword.imprint, LR.socketsOf(sword), LR.socketCount(sword)], ['nightwhisper', ['empty'], 2]);
  assert.equal(LR.imprintLine(sword), 'Imprint: Silent Death (of Nightwhisper) - +100% vs unaware foes');
  assert.ok(LR.rarityLines(sword).includes(LR.imprintLine(sword)));
  assert.equal(imprintSetRefusal(sword, second), 'imprinted');
  assert.deepEqual(setImprintGem(sword, second, me), { ok: false, reason: 'imprinted' });
  assert.deepEqual(itemFindings(sword), [], 'the item law knows it');
  assert.equal(salvageRefusal(sword), null, 'it still breaks, and the gem goes with it');
});

test('a worn Rare takes a gem where it is, and its wearer gets the power at once', () => {
  /** @type {any[]} */
  const refolded = [];
  addEquipChangeListener((/** @type {any} */ entity) => refolded.push(entity));
  const worn = Object.assign(rareWeapon('worn'), { equipSlot: 'RightHand' });
  const packed = rareWeapon('packed');
  const me = holding([worn, packed, imprintGem(), imprintGem('graveward')]);
  assert.equal(setImprintGem(worn, me.items[2], me).ok, true);
  assert.deepEqual(refolded, [me]);
  assert.equal(setImprintGem(packed, me.items[2], me).ok, true);
  assert.equal(refolded.length, 1, 'a piece in the pack changes nothing worn');
});

test('a gem that is not in the pack is not set', () => {
  const sword = rareWeapon();
  assert.deepEqual(setImprintGem(sword, imprintGem(), holding([sword])), { ok: false, reason: 'gone' });
  assert.equal(sword.imprint, undefined);
});

test('a gem fills the last empty socket, and the marks of the gems beside it move with them', () => {
  const after = (/** @type {string[]} */ sockets, /** @type {number[][]} */ socketBought) => {
    const sword = Object.assign(rareWeapon('marked', { sockets }), { socketBought });
    const gem = imprintGem();
    assert.equal(setImprintGem(sword, gem, holding([sword, gem])).ok, true);
    return [sword.sockets, sword.socketBought];
  };
  assert.deepEqual(after(['empty', 'ruby'], [[1, 40]]), [['ruby'], [[0, 40]]]);
  assert.deepEqual(after(['ruby', 'empty'], [[0, 40]]), [['ruby'], [[0, 40]]]);
  assert.deepEqual(after(['empty', 'empty'], []), [['empty'], []]);
});

test('each reason a gem is not set, with nothing changed', () => {
  const magic = Object.assign(
    LR.applyRarity(rareWeapon(), 'magic', () => 0.5),
    { isIdentified: true },
  );
  /** @type {Array<[string, any, any?]>} */
  const cases = [
    ['not', magic],
    ['not', legendary()],
    ['unknown', Object.assign(rareWeapon(), { isIdentified: false })],
    ['fit', rareWeapon('2', { sockets: [] }), imprintGem('wayrest-treads')],
    ['fit', rareWeapon(), imprintGem('stormcaller')],
    ['gem', rareWeapon(), mintGem('ruby')],
    ['socket', rareWeapon('3', { sockets: [] })],
    ['socket', rareWeapon('4', { sockets: ['ruby'] })],
    ['locked', rareWeapon(), imprintGem()],
  ];
  for (const [why, piece, gem = imprintGem()] of cases) {
    if (why === 'locked') setLocked(gem, true);
    const me = holding([piece, gem]);
    assert.equal(imprintSetRefusal(piece, gem), why);
    assert.deepEqual(setImprintGem(piece, gem, me), { ok: false, reason: why });
    assert.deepEqual([me.items.length, piece.imprint], [2, undefined], `${why}: nothing changed`);
  }
  assert.deepEqual(setImprintGem(rareWeapon(), imprintGem(), holding([])), { ok: false, reason: 'gone' });
  for (const { uid } of [rareWeapon(), imprintGem()]) {
    setRealmLocked([uid]);
    assert.equal(imprintSetRefusal(rareWeapon(), imprintGem()), 'held');
  }
  setRealmLocked(null);
  setImprintGemSwitch(() => false);
  assert.equal(imprintSetRefusal(rareWeapon(), imprintGem()), 'shut');
  assert.equal(imprintPieceRefusal(rareWeapon()), 'shut');
});

test('offline, where nobody makes sockets, the gem brings its own', () => {
  playOnline(false);
  const bare = rareWeapon('bare', { sockets: [] });
  const gem = imprintGem();
  assert.equal(setImprintGem(bare, gem, holding([bare, gem])).ok, true);
  assert.deepEqual([LR.socketsOf(bare), LR.socketCount(bare), itemFindings(bare)], [[], 1, []]);
});

test('Rare clothing has one socket, for an imprint gem alone', () => {
  const gown = rareGarment(182 + 9);
  assert.equal(LR.hasOpenClothSocket(gown), true);
  assert.equal(LR.socketLine(gown), 'Socket for an Imprint Gem: empty');
  assert.equal(LR.hasSocket(gown), false, 'no other gem goes in it');
  const gem = imprintGem('pilgrims-sandals');
  assert.equal(setImprintGem(gown, gem, holding([gown, gem])).ok, true);
  assert.equal(LR.hasOpenClothSocket(gown), false);
  assert.deepEqual([LR.socketCount(gown), LR.socketLine(gown), itemFindings(gown)], [0, null, []]);
  assert.ok(validLootItem(JSON.parse(JSON.stringify(gown))), 'and it crosses the wire');
  const magic = LR.applyRarity(rareGarment(182 + 9), 'magic', () => 0.5);
  assert.equal(LR.hasOpenClothSocket(magic), false, 'a Magic garment has none');
});

test("a Master's work takes an imprint gem as a Rare does, and so does an older one, which is a Legendary with no power of its own", () => {
  const POWERS = {
    'longsword:daedric': 'nightwhisper',
    'cuirass:ebony': 'titanheart',
    'ring:platinum:set': 'foxglove',
    'garment-141:standard': 'pilgrims-sandals',
  };
  for (const recipe of MASTER_RECIPES) {
    for (const isOlder of [false, true]) {
      const isGarment = recipe.startsWith('garment');
      const work = masterWork(recipe, { isOlder, sockets: isGarment ? [] : ['empty'] });
      const name = `${isOlder ? 'an older' : 'a new'} ${recipe}`;
      assert.equal(work.rarity, isOlder ? 'legendary' : 'rare', name);
      assert.deepEqual([LR.powerIdsOf(work).filter(Boolean), itemFindings(work)], [[], []], `${name} has no power`);
      assert.equal(LR.hasOpenClothSocket(work), isGarment, `${name}: only a garment has a socket of its own for one`);
      const affixes = structuredClone(work.affixes);
      const [gem, second] = [imprintGem(POWERS[recipe]), imprintGem(POWERS[recipe], 'another')];
      const me = holding([work, gem, second], 0);
      assert.deepEqual([imprintGemsFor(work, me.items), imprintHomesFor(gem, me.items)], [[gem, second], [work]], name);
      assert.deepEqual(setImprintGem(work, gem, me), { ok: true, recordId: POWERS[recipe] }, name);
      assert.deepEqual([me.items, work.affixes], [[work, second], affixes], `${name} keeps its affixes`);
      assert.deepEqual(LR.powerIdsOf(work).filter(Boolean), [POWERS[recipe]], `${name} has the power`);
      assert.match(LR.rarityLines(work).join('\n'), /Imprint: /, `${name} says it`);
      assert.deepEqual(itemFindings(work), [], `${name} is lawful`);
      assert.equal(validLootItem(JSON.parse(JSON.stringify(work)))?.imprint, POWERS[recipe], `${name} crosses the wire`);
      assert.equal(imprintSetRefusal(work, second), 'imprinted', `${name} takes one`);
    }
  }
});

test("a Master's work is refused a gem where a Rare is, and a Legendary of a record has its own power and takes none", () => {
  for (const isOlder of [false, true]) {
    const bare = masterWork('longsword:daedric', { isOlder });
    assert.equal(imprintSetRefusal(bare, imprintGem()), 'socket', 'a Jeweler opens one first');
    const open = masterWork('longsword:daedric', { isOlder, sockets: ['empty'] });
    assert.equal(imprintSetRefusal(open, imprintGem('wayrest-treads')), 'fit');
    assert.deepEqual(itemFindings({ ...open, imprint: 'wayrest-treads' }), ['imprint'], 'nor is a forged one lawful');
    assert.equal(imprintMakeRefusal(open, 'flawless-ruby', holding([open, ...makings()])), 'not', 'it makes no gem');
  }
  const found = Object.assign(legendary(), { provenance: 'a1b2c3d4e5f60718', sockets: ['empty'] });
  assert.equal(imprintPieceRefusal(found), 'not');
  assert.deepEqual(LR.powerIdsOf({ ...found, imprint: 'graveward' }).filter(Boolean), ['nightwhisper'], 'one power a piece');
  assert.equal(imprintPieceRefusal({ ...found, legendary: undefined, provenance: undefined }), 'not', 'made by nobody');
});

test('a piece imprinted before imprints were gems keeps its power in a socket, with no socket too many', () => {
  const most = socketMost(rareWeapon());
  const old = (/** @type {string[]} */ sockets) =>
    Object.assign(rareWeapon('old', { sockets }), { imprint: 'nightwhisper' });
  const full = old([...Array(most - 1).fill('empty'), 'ruby']);
  full.affixes = [...full.affixes, LR.gemLine(full, 'ruby')];
  assert.equal(LR.socketsOf(full).length, most - 1, 'an empty one it has too many is the one its imprint fills');
  assert.deepEqual([LR.socketsOf(full).includes('ruby'), LR.socketCount(full)], [true, most]);
  const some = old(Array(most - 1).fill('empty'));
  assert.equal(LR.socketsOf(some).length, most - 1, 'with room for its gem it loses none');
  const bare = old([]);
  assert.equal(LR.socketCount(bare), 1, 'and a piece that had none has the one its gem is in');
  for (const piece of [full, some, bare]) assert.deepEqual(itemFindings(piece), []);
});

test('the lists: the gems a piece can take, and the pieces a gem can go in', () => {
  const [sword, bow] = [rareWeapon('s'), rareWeapon('b', { template: 129 })];
  const bare = rareWeapon('n', { sockets: [] });
  const [death, chain, treads] = [imprintGem(), imprintGem('stormcaller'), imprintGem('wayrest-treads')];
  const items = [sword, bow, bare, death, chain, treads];
  assert.deepEqual(imprintGemsFor(sword, items), [death]);
  assert.deepEqual(imprintGemsFor(bow, items), [death, chain]);
  assert.deepEqual(imprintHomesFor(death, items), [sword, bow]);
  assert.deepEqual(imprintHomesFor(chain, items), [bow]);
});

test('the gem as an item: named for its power, on the Gems page, worth nothing to a shop, and a piece the ledger keeps', () => {
  const gem = imprintGem('stormcaller');
  assert.equal(itemLongName(gem), 'Imprint Gem: Chain Lightning');
  assert.deepEqual(craftedLines(gem), imprintGemLines(gem));
  assert.match(
    imprintGemLines(gem).join('\n'),
    /^Chain Lightning, the power of Stormcaller's Bow\n.+\.\nGoes in a socket of a Rare bow or gun\. /,
  );
  assert.deepEqual(imprintGemLines(mintGem('ruby')), []);
  assert.equal(pageOf(gem), 'gems');
  assert.equal(IMPRINT_GEM_ROW.baseWeight, 0);
  for (const type of Object.values(BUILDING_TYPES)) assert.equal(shopBuysItem(type, gem), false, `shop ${type}`);
  assert.equal(valuablePiece(gem), true);
  assert.equal(valuablePiece({ ...gem, bound: true }), false, 'a bound one never leaves its owner');
  assert.deepEqual(itemFindings(gem), []);
  assert.ok(validLootItem(JSON.parse(JSON.stringify(gem))));
});

test('a forged gem is no item: a power that is not, none at all, or a mark of the tiers', () => {
  for (const imprint of ['no-such-record', undefined, 'yffres-leave'])
    assert.deepEqual(itemFindings({ ...imprintGem(), imprint }), ['imprint'], imprint);
  assert.deepEqual(itemFindings({ ...imprintGem(), imprint: 7 }), ['imprint', 'shape']);
  assert.ok(itemFindings({ ...imprintGem(), rarity: 'legendary' }).includes('rarity'));
  assert.deepEqual(itemFindings({ ...imprintGem(), sockets: ['empty'] }), ['socket']);
  assert.deepEqual(itemFindings({ ...imprintGem(), exalted: true }), ['rarity']);
  assert.equal(validLootItem({ ...imprintGem(), imprint: 'no-such-record' }), null);
  assert.equal(mintImprintGem('no-such-record'), null);
  assert.equal(mintImprintGem('yffres-leave'), null, 'a tool has no power');
});

test('each piece word names what the power needs', () => {
  const words = {
    wyrmbane: 'a Rare weapon',
    stormcaller: 'a Rare bow or gun',
    'orsiniums-anvil': 'a Rare melee weapon',
    'the-warden': 'a Rare piece of armor or a shield',
    foxglove: 'a Rare accessory',
    'pilgrims-sandals': 'a Rare piece of clothing',
    'shades-cowl': 'a Rare cloak or robe with a hood',
  };
  for (const [id, word] of Object.entries(words)) assert.equal(imprintPieceWord(id), word, id);
});

test('every Legendary with a power has a gem with a picture of its own colour', () => {
  const records = LR.allLegendaries().filter(({ id }) => LR.powerOf(id));
  const drawn = records.map(({ id }) => inventoryItemImage(mintImprintGem(id)).record);
  assert.deepEqual(
    drawn,
    records.map(({ id }) => imprintGemPictureRecord(id)),
  );
  assert.equal(new Set(drawn).size, records.length, 'no two alike');
  assert.ok(
    records.every(({ id }) => IMPRINT_GEM_TINTS[id]),
    'and none left with the plain stone',
  );
  assert.equal(imprintGemPictureRecord('no-such-record'), imprintGemPictureRecord(null));
  assert.equal(templateByIndex(IMPRINT_GEM_TEMPLATE).name, 'Imprint Gem');
});

test('the acts the realm is asked: a gem is made in a building and set anywhere, and names a kind of gem or a second piece', () => {
  assert.deepEqual([SEAT_OF.imprintMake, SEAT_OF.imprintSet, SEAT_OF.imprintTurn], ['building', undefined, undefined]);
  const [piece, gem] = ['0123456789abcdef', 'fedcba9876543210'];
  // each of them is a money act, asked once by its id `i`
  const isAct = (/** @type {string} */ k, /** @type {any} */ a) => actValid({ k, a: { ...a, i: piece } });
  assert.equal(isAct('imprintMake', { u: piece, g: 'flawless-ruby' }), true);
  assert.equal(isAct('imprintMake', { u: piece, g: 'a-ruby' }), false, 'no such gem');
  assert.equal(isAct('imprintSet', { u: piece, g: gem }), true);
  assert.equal(isAct('imprintSet', { u: piece, g: piece }), false, 'a piece set in itself');
  assert.equal(isAct('imprintTurn', {}), true);
});

test('two items never share one template number', () => {
  assert.throws(
    () => registerCustomTemplates([{ index: IMPRINT_GEM_TEMPLATE, name: 'Another Item' }]),
    /template 1946 is Imprint Gem's/,
  );
  assert.doesNotThrow(() => registerCustomTemplates([IMPRINT_GEM_ROW]), 'the same row again is the same item');
});
