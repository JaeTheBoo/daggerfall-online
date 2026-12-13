// The rules for the pieces a character owns (src/net/realm/pieceBook.js), as tables: an arrival and what the home
// answers, a save and what the home keeps of it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE, goldStack } from '../../src/systems/inventory.js';
import { lawfulItem } from '../../src/systems/item/itemLaw.js';
import {
  arrivalVerdict,
  powerVerdict,
  packSettled,
  placePieces,
  piecesOf,
  printOf,
  onlyFell,
  stacks,
  packFrameOk,
  offerVerdict,
  giveVerdict,
  handedOut,
  stackKeyOf,
  pieceBookOf, boughtNoted, soldRoomOf, fieldsFilled } from '../../src/net/realm/pieceBook.js';
import { setItemFields } from '../../src/systems/item/itemTemplates.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {string | null} */ uid = null, more = {}) => ({
  group: 'Weapons',
  templateIndex: WEAPONS.Longsword,
  material: 6,
  currentCondition: 100,
  maxCondition: 100,
  stackCount: 1,
  ...(uid ? { uid } : {}),
  ...more,
});
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const K = stackKeyOf(arrows(1));
const saveOf = (/** @type {any[]} */ items, more = {}) => ({ items, wagonItems: [], ...more });
let minted = 0;
const mint = () => U(0xa000 + ++minted);
const at = (/** @type {any} */ held, more = {}) => ({ held: piecesOf(held), lawful: lawfulItem, mint, ...more });

test('piece book: what a piece is, and what its print reads', () => {
  assert.deepEqual([stacks(sword()), stacks(arrows(20)), stacks(arrows(1)), stacks({ ...arrows(5), equipSlot: 4 })], [false, true, true, true]);
  const p = printOf(sword(U(1)));
  // wear, where it is worn, the player's marks and its id are free
  assert.equal(printOf(sword(U(2), { currentCondition: 3, equipSlot: 7, locked: true, acquired: 1 })), p);
  // so are what the player knows of it and how it is worn: an item identified, a hood put up
  assert.equal(printOf(sword(U(1), { isIdentified: true })), p);
  assert.equal(printOf(sword(U(1), { variant: 3 })), printOf(sword(U(1), { variant: 0 })));
  // and the mark a quest's item carries off its foe's body: the piece is the one its take minted
  assert.equal(printOf(sword(U(1), { questClone: true })), p);
  // what it is and what it can do are not
  for (const more of [{ material: 9 }, { maxCondition: 200 }, { enchantments: [{ type: 1 }] }, { rarity: 'rare' }, { trappedSoulType: 5 }])
    assert.notEqual(printOf(sword(U(1), more)), p, JSON.stringify(more));
  // a soul spent and a poison used up are falls; a soul gained is not
  assert.equal(onlyFell(sword(U(1), { trappedSoulType: 5 }), sword(U(1), { trappedSoulType: null })), true);
  assert.equal(onlyFell(sword(U(1)), sword(U(1), { trappedSoulType: 5 })), false);
  assert.equal(onlyFell(sword(U(1), { poisonType: 3 }), sword(U(1), { poisonType: -1 })), true);
});

test('piece book: a piece held with no name or no worth, filled as its template fills it, is the same piece; any other name or worth is a change (mutants: the fill refused)', () => {
  // the shapes the home held: a quest's letter minted with no worth, a looted recipe minted with no name
  const letter = { uid: U(70), group: 'UselessItems2', templateIndex: 279, material: 0, flags: 0, variant: 0, message: 1040, stackCount: 1, name: 'Parchment', maxCondition: 1, currentCondition: 1 };
  const recipe = { uid: U(71), group: 'MiscItems', templateIndex: 278, potionRecipeKey: 4975678, value: 50, maxCondition: 1, currentCondition: 1 };
  for (const was of [letter, recipe]) {
    const now = setItemFields(structuredClone(was));
    assert.notEqual(printOf(was), printOf(now), 'the page\'s setter tells the piece whole (guard)');
    assert.equal(fieldsFilled(was, now), true);
    const v = powerVerdict(null, was, now, { lawful: lawfulItem });
    assert.deepEqual([v.ok, v.why], [true, undefined], `${was.name ?? 'the recipe'}: kept, and no word of a change`);
  }
  assert.equal(setItemFields(structuredClone(letter)).value, 0);
  assert.equal(setItemFields(structuredClone(recipe)).name, 'Potion Recipe');
  // a worth or a name that is not the template's own is still the page's word
  assert.equal(powerVerdict(null, letter, { ...letter, value: 5000 }, { lawful: lawfulItem }).ok, false, 'a letter priced by its page');
  assert.equal(powerVerdict(null, recipe, { ...recipe, name: 'Recipe of Kings' }, { lawful: lawfulItem }).ok, false, 'a recipe named by its page');
  // and a fill beside another change is that change
  assert.equal(powerVerdict(null, letter, { ...setItemFields(structuredClone(letter)), message: 9 }, { lawful: lawfulItem }).ok, false);
  // a piece that holds both is filled by nothing
  assert.equal(fieldsFilled({ ...letter, value: 0 }, { ...letter, value: 1 }), false);
});

test('piece book: a stack held with no name, named by its page as its template names it, is no row risen; a name of the page\'s own still is (mutants: the template\'s name no name of the record)', () => {
  // the shape the home held for seven characters: empty bottles minted with no name
  const bottles = (/** @type {number} */ n, /** @type {any} */ more = {}) => ({ group: 'UselessItems1', templateIndex: 83, material: 0, flags: 0, variant: 0, message: 0, stackCount: n, value: 0, maxCondition: 1, currentCondition: 1, ...more });
  assert.equal(setItemFields(bottles(1)).name, 'Glass Bottle', 'the page\'s setter names them (guard)');
  const page = { items: [bottles(4, { name: 'Glass Bottle' })] };
  const kept = packSettled(page, { items: [bottles(4)] }, null, { on: true, mint: () => U(9) });
  assert.deepEqual([kept.said, kept.laid, page.items[0].name, page.items[0].stackCount], [{}, 0, 'Glass Bottle', 4], 'nothing said, nothing laid back, the name stands');
  const own = { items: [bottles(4, { name: 'Bottle of Kings' })] };
  const said = packSettled(own, { items: [bottles(4)] }, null, { on: true, mint: () => U(9) });
  assert.deepEqual([said.said['stack-row'], own.items[0].name], [1, undefined], 'a name of the page\'s own is the record\'s to refuse');
});

test('piece book: an arrival, as a table', () => {
  const held = saveOf([sword(U(1)), arrows(20)]);
  const away = { aw: [[U(7), printOf(sword())]] };
  const put = { of: [[U(8), printOf(sword())]] };
  /** @type {[string, any, any, any, any][]} name, book, arrival, at, the answer's fields */
  const rows = [
    ['a piece the page found is refused where the rules are held', null, { i: U(90), k: 'find', it: sword() }, {}, { no: 'source' }],
    ['and taken in under a new id where the home only watches', null, { i: U(90), k: 'find', it: sword() }, { log: true }, { uid: 'minted', why: 'find' }],
    ['a kind nobody listed is refused', null, { i: U(90), k: 'conjured', it: sword() }, {}, { no: 'kind' }],
    ['a piece the game server granted is accepted under its id', null, { i: U(90), k: 'gs', it: sword(U(5)) }, { granted: new Set([U(5)]) }, { uid: U(5) }],
    ['naming the game server proves nothing', null, { i: U(90), k: 'gs', it: sword(U(5)) }, {}, { no: 'source' }],
    ['a piece the home holds already', null, { i: U(90), k: 'find', it: sword(U(1)) }, {}, { has: true }],
    ['a piece that left with no word is gone', away, { i: U(90), k: 'back', it: sword(U(7)) }, {}, { no: 'gone' }],
    ['where the home only watches it is taken back in, and counted', away, { i: U(90), k: 'back', it: sword(U(7)) }, { log: true }, { uid: U(7), why: 'gone' }],
    ['and one that came back stronger says so', away, { i: U(90), k: 'back', it: sword(U(7), { material: 9 }) }, { log: true }, { uid: U(7), why: 'changed' }],
    ['unless its giver\'s home gave it up', away, { i: U(90), k: 'pile', it: sword(U(7)) }, { granted: new Set([U(7)]) }, { uid: U(7) }],
    ['a piece he put down and nobody took is his again', put, { i: U(90), k: 'pile', it: sword(U(8)) }, {}, { has: true }],
    ['but only as he put it down', put, { i: U(90), k: 'pile', it: sword(U(8), { material: 9 }) }, {}, { no: 'changed' }],
    ['a stack that fell with no word has no room to rise', { uk: { [K]: 30 } }, { i: U(90), k: 'find', it: arrows(1), n: 40 }, {}, { most: 20, no: 'gone' }],
    ['and a watched one says it came back', { uk: { [K]: 30 } }, { i: U(90), k: 'find', it: arrows(1), n: 40 }, { log: true }, { most: 40, why: 'gone' }],
    ['an item the game could not make is refused, watched or not', null, { i: U(90), k: 'find', it: sword(null, { templateIndex: 999_999 }) }, { log: true }, { no: 'law' }],
    ['a stack within the home\'s count', null, { i: U(90), k: 'find', it: arrows(1), n: 20 }, {}, { most: 20 }],
    ['a stack past it is held to it', null, { i: U(90), k: 'find', it: arrows(1), n: 500 }, {}, { most: 20, no: 'source' }],
    ['room the home gave covers a rise', { sk: {} }, { i: U(90), k: 'find', it: arrows(1), n: 20 }, {}, { most: 20 }],
    ['a watched stack is let rise', null, { i: U(90), k: 'find', it: arrows(1), n: 500 }, { log: true }, { most: 500, why: 'find' }],
  ];
  for (const [name, book, a, more, want] of rows) {
    const v = arrivalVerdict(book, a, at(held, more));
    const got = { ...v };
    delete got.book;
    if (want.uid === 'minted') {
      assert.match(String(got.uid), /^[0-9a-f]{16}$/, name);
      got.uid = 'minted';
    }
    assert.deepEqual(got, want, name);
  }
  // an accepted piece is in the book until the next save, and asked again it is held
  const first = arrivalVerdict(null, { i: U(90), k: 'gs', it: sword(U(5)) }, at(held, { granted: new Set([U(5)]) }));
  assert.deepEqual(first.book.ar, [[U(5), printOf(sword())]]);
  assert.equal(arrivalVerdict(first.book, { i: U(91), k: 'gs', it: sword(U(5)) }, at(held)).has, true);
});

test('piece book: a held piece the item law refuses, sent again by its page as the home holds it, is kept; changed, new or given away, it is refused', () => {
  const beyondLaw = sword(U(3), { templateIndex: 999_999 });
  assert.equal(lawfulItem(beyondLaw), false, 'a piece the game could not make (guard)');
  const held = saveOf([beyondLaw]);
  const sentAgain = (/** @type {any} */ book, /** @type {any} */ item, more = {}) =>
    arrivalVerdict(book, { i: U(90), k: 'find', it: item }, at(held, more));
  for (const log of [false, true]) {
    const worn = sentAgain(null, { ...beyondLaw, equipSlot: 4 }, { log });
    assert.deepEqual([worn.has, worn.no], [true, undefined], `held and worn, log ${log}: the home's own`);
    assert.equal(sentAgain(null, { ...beyondLaw, material: 9 }, { log }).no, 'law', `held but stronger, log ${log}`);
    assert.equal(sentAgain(null, sword(null, { templateIndex: 999_999 }), { log }).no, 'law', `no id, log ${log}`);
    assert.equal(sentAgain(null, { ...beyondLaw, uid: U(4) }, { log }).no, 'law', `another id, log ${log}`);
  }
  assert.equal(sentAgain({ gv: [U(3)] }, beyondLaw).no, 'law', 'a piece given away is no longer held');
  // a piece taken in since the last save is held by its print in the book
  const takenSince = { ar: [/** @type {[string, string]} */ ([U(4), printOf(beyondLaw)])] };
  assert.equal(sentAgain(takenSince, { ...beyondLaw, uid: U(4) }).has, true, 'taken in since the save');
  assert.equal(sentAgain(takenSince, { ...beyondLaw, uid: U(4), material: 9 }).no, 'law', 'taken in, then changed');
});

test('piece book: a change of power', () => {
  const was = sword(U(1), { trappedSoulType: 5 });
  const spentSoul = powerVerdict(null, was, sword(U(1), { trappedSoulType: null }), { lawful: lawfulItem });
  assert.deepEqual([spentSoul.ok, spentSoul.why], [true, undefined], 'a fall is free');
  const better = sword(U(1), { maxCondition: 180, currentCondition: 180 });
  assert.deepEqual(powerVerdict(null, sword(U(1)), better, { lawful: lawfulItem }).ok, false, 'a rise is the page\'s word');
  const watched = powerVerdict(null, sword(U(1)), better, { lawful: lawfulItem, log: true });
  assert.deepEqual([watched.ok, watched.why, watched.book.up], [true, 'power', [[U(1), printOf(better)]]]);
});

test('piece book: a save kept to what the home holds', () => {
  const held = saveOf([sword(U(1)), sword(U(2)), arrows(20)]);
  const forged = saveOf([
    sword(U(1), { currentCondition: 40, equipSlot: 3 }),
    sword(U(2), { material: 9 }),
    sword(U(1)),
    sword(U(66)),
    sword(),
    arrows(20),
    arrows(1980),
  ]);
  const on = packSettled(structuredClone(forged), held, null, { on: true, mint });
  assert.deepEqual(on.said, { power: 1, copy: 1, piece: 2, stack: 1 });
  assert.deepEqual(on.dropped, [U(66)], 'the forged id is named; the copy and the piece with no id have none to name');
  assert.deepEqual(on.back.map((it) => [it.uid, it.material]), [[U(2), 6]], 'the edited piece is put back');
  const kept = structuredClone(forged);
  packSettled(kept, held, null, { on: true, mint });
  assert.deepEqual(kept.items.map((it) => [it.uid ?? it.stackCount, it.material ?? 0, it.currentCondition ?? 0]), [[U(1), 6, 40], [U(2), 6, 100], [20, 0, 0]]);
  // where the home only watches, nothing is taken, and each is counted
  const watched = structuredClone(forged);
  const log = packSettled(watched, held, null, { on: false, mint });
  assert.deepEqual(log.said, on.said);
  assert.equal(watched.items.length, forged.items.length);
  assert.ok(watched.items.every((it) => stacks(it) || /^[0-9a-f]{16}$/.test(it.uid)), 'and each piece is taken in under an id');
});

test('piece book: what is accepted reaches the save, and what leaves with no word is gone for good', () => {
  const held = saveOf([sword(U(1)), arrows(20)]);
  let book = arrivalVerdict(null, { i: U(90), k: 'gs', it: sword(U(5)) }, at(held, { granted: new Set([U(5)]) })).book;
  book = arrivalVerdict(book, { i: U(91), k: 'find', it: arrows(1), n: 50 }, at(held, { log: true })).book;
  // where the rules are held, room no record stands for is no power: the rise is cut to what the save holds
  const blind = packSettled(saveOf([sword(U(5)), arrows(50)]), held, book, { on: true, mint });
  assert.deepEqual(blind.said, { 'stack-power': 1 }, 'room with no record');
  const next = saveOf([sword(U(5)), arrows(50)]);
  const s = packSettled(next, held, book, { on: true, mint, served: new Map([[stackKeyOf(arrows(1)), [{ it: arrows(1), n: 30 }]]]) });
  assert.deepEqual([s.said, s.dropped, next.items.length], [{}, [], 2], 'the accepted piece and the risen stack stand');
  // the arrows the watching let in stay marked as the page's word (handOverLaw.js)
  assert.deepEqual(s.book, { aw: [[U(1), printOf(sword())]], uc: { [stackKeyOf(arrows(1))]: 30 } }, 'the piece that left is gone, and the arrivals are in the save now');
  // arrows spent give no room to rise again
  const later = saveOf([sword(U(5)), arrows(10)]);
  const fell = packSettled(later, next, s.book, { on: true, mint });
  assert.deepEqual([fell.book.sk, fell.book.uk], [undefined, { [K]: 40 }]);
  // the piece and the arrows back with no word: dropped and cut where the rules are held
  const back = saveOf([sword(U(5)), sword(U(1)), arrows(50)]);
  const held2 = structuredClone(back);
  const again = packSettled(held2, later, fell.book, { on: true, mint });
  assert.deepEqual([again.said, again.dropped, held2.items.map((it) => it.uid ?? it.stackCount)], [{ gone: 1, stack: 1 }, [U(1)], [U(5), 10]]);
  assert.deepEqual([again.book.aw.length, again.book.uk], [1, { [K]: 40 }], 'and they are gone still');
  // counted and kept where the home only watches
  const watched = structuredClone(back);
  const log = packSettled(watched, later, fell.book, { on: false, mint });
  // and marked as the page's word: the piece, and the arrows past the home's count with the ten marked before
  assert.deepEqual([log.said, watched.items.length, log.book], [{ gone: 1, stack: 1 }, 3, { un: [U(1)], uc: { [K]: 50 } }]);
  // room the home gave and the save has not used yet stands: a grant taken after the save was made
  const granted = packSettled(saveOf([arrows(20)]), saveOf([arrows(20)]), { sk: { [K]: 15 } }, { on: true, mint });
  assert.deepEqual(granted.book, { sk: { [K]: 15 } });
});

test('piece book: a piece the home holds no copy of must be as the home recorded it', () => {
  const held = saveOf([sword(U(1))]);
  // a plain piece accepted, then saved as a strong one
  const book = arrivalVerdict(null, { i: U(90), k: 'gs', it: sword(U(5)) }, at(held, { granted: new Set([U(5)]) })).book;
  const forged = () => saveOf([sword(U(1)), sword(U(5), { material: 9 })]);
  /** @type {[string, any, any, any][]} name, the book, what arrived, [said, dropped, materials kept] */
  const rows = [
    ['with no copy it is dropped', book, undefined, [{ power: 1 }, [U(5)], [6]]],
    ['with the piece as it arrived it is put back', book, new Map([[U(5), sword(U(5))]]), [{ power: 1 }, [], [6, 6]]],
    ['an offered piece taken back stronger is dropped too', { of: [[U(5), printOf(sword())]] }, undefined, [{ power: 1 }, [U(5)], [6]]],
  ];
  for (const [name, b, arrived, want] of rows) {
    const save = forged();
    const s = packSettled(save, held, b, { on: true, mint, ...(arrived ? { arrived } : {}) });
    assert.deepEqual([s.said, s.dropped, save.items.map((it) => it.material)], want, name);
  }
  // as it arrived, or fallen since: it stands
  const spent = saveOf([sword(U(1)), sword(U(5), { poisonType: -1 })]);
  const poisoned = new Map([[U(5), sword(U(5), { poisonType: 3 })]]);
  const ok = packSettled(spent, held, { ar: [[U(5), printOf(sword(null, { poisonType: 3 }))]] }, { on: true, mint, arrived: poisoned });
  assert.deepEqual([ok.said, spent.items.length], [{}, 2]);
  // where the home only watches, the forged piece is counted and kept
  const watched = forged();
  assert.deepEqual([packSettled(watched, held, book, { on: false, mint }).said, watched.items.length], [{ power: 1 }, 2]);
  // a forged piece set out in a room leaves the room: it is no list's entry
  const room = () => ({ sceneName: 'OnlineHome [1]', decorOwn: { a: sword(U(66)), b: sword(U(1), { material: 9 }) } });
  const decor = saveOf([], { sceneCache: { scenes: [room()] } });
  const d = packSettled(decor, held, null, { on: true, mint });
  assert.deepEqual([d.said, Object.keys(decor.sceneCache.scenes[0].decorOwn), decor.sceneCache.scenes[0].decorOwn.b.material], [{ piece: 1, power: 1 }, ['b'], 6]);
});

test('piece book: an offer is as the piece was put down, a late word still counts, and a fold takes it out of the save', () => {
  const held = saveOf([sword(U(1), { poisonType: 3 }), sword(U(2)), arrows(20)]);
  const hands = piecesOf(held);
  // its poison spent since the last save: offered as it lies; a stronger piece is offered as the home holds it
  let book = offerVerdict(null, hands, { uid: U(1), it: sword(U(1), { poisonType: -1 }) }).book;
  book = offerVerdict(book, hands, { uid: U(2), it: sword(U(2), { material: 9 }) }).book;
  assert.deepEqual(book.of, [[U(1), printOf(sword())], [U(2), printOf(sword())]]);
  book = offerVerdict(book, hands, { key: K, n: 5 }).book;
  assert.deepEqual([book.os, book.on], [{ [K]: 5 }, { [K]: 5 }]);
  // one is given: the fold takes all three out of the save, and the offered count is in the save no more
  book = giveVerdict(book, { uid: U(2), print: printOf(sword()) }).book;
  const save = structuredClone(held);
  const out = handedOut(save, book);
  assert.deepEqual([save.items.map((it) => it.uid ?? it.stackCount), out.n], [[15], 3]);
  assert.deepEqual(out.book, { of: [[U(1), printOf(sword())]], gv: [U(2)], os: { [K]: 5 } });
  assert.equal(handedOut(save, out.book).n, 0, 'once');
  // a save left them out before their word came: they are offered out of what is gone, and no more than that
  const gone = { aw: [[U(7), printOf(sword())]], uk: { [K]: 8 } };
  const late = offerVerdict(offerVerdict(gone, hands, { uid: U(7) }).book, hands, { key: K, n: 25 });
  assert.deepEqual([late.ok, late.book], [true, { of: [[U(7), printOf(sword())]], uk: { [K]: 3 }, os: { [K]: 25 }, on: { [K]: 20 } }]);
  // past what the home can account for: a count sold or put down whole is refused; a bare count gone (a round loosed)
  // is taken for what it can account for, and no more
  assert.equal(offerVerdict(gone, hands, { key: K, n: 29, sold: 1 }).ok, false);
  const bare = offerVerdict(gone, hands, { key: K, n: 29 });
  assert.deepEqual([bare.ok, bare.book.os, bare.book.on, bare.book.uk ?? null], [true, { [K]: 28 }, { [K]: 20 }, null]);
  assert.equal(offerVerdict(null, { by: new Map(), counts: new Map() }, { key: K, n: 3 }).ok, false, 'none of them the home can account for');
  assert.equal(offerVerdict(null, hands, { uid: U(7) }).ok, false);
});

test('piece book: a page gives up what the home tells it to, the purse is no piece, and the shapes hold', () => {
  const entity = { items: [sword(U(1)), sword(U(2), { material: 9, forged: true, equipSlot: 4 }), goldStack(50)], wagonItems: [sword(U(3))] };
  const n = placePieces(entity, { x: [U(1), U(3)], b: [sword(U(2))] });
  assert.equal(n, 3);
  assert.deepEqual(entity.items.map((it) => [it.uid ?? 'gold', it.material ?? 0, it.forged, it.equipSlot]), [[U(2), 6, undefined, 4], ['gold', 0, undefined, undefined]]);
  assert.equal(entity.wagonItems.length, 0);
  assert.equal(piecesOf(saveOf([goldStack(50)])).counts.size, 0);
  const ok = { i: U(1), k: 'find', it: sword() };
  assert.equal(packFrameOk({ q: 1, as: [ok] }), true);
  assert.equal(packFrameOk({ q: 1, us: [{ i: U(2), it: sword(U(9)) }] }), true);
  for (const m of [{ q: 1 }, { q: 1, as: [] }, { q: 1, as: [ok, ok] }, { q: 1, as: [{ ...ok, it: goldStack(5) }] }, { q: 1, us: [{ i: U(2), it: sword() }] }, { q: -1, as: [ok] }])
    assert.equal(packFrameOk(m), false, JSON.stringify(m).slice(0, 60));
  assert.deepEqual(pieceBookOf({ ar: [[U(1), 'abc'], ['bad', 'x']], sk: { abc: 3, BAD: 1, zero: 0 }, aw: 'junk' }), { ar: [[U(1), 'abc']], sk: { abc: 3 } });
  // the held clock carries the book
  assert.deepEqual(heldOf({ ...newHeld(), pb: { aw: [[U(1), 'abc']] } }).pb, { aw: [[U(1), 'abc']] });
});

test('piece book: what a piece cost at a counter is kept beside it, and its sale has no more room than that', () => {
  const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
  let book = boughtNoted(null, { uid: U(1) }, 300);
  book = boughtNoted(book, { key: 'abc', n: 10 }, 50);
  book = boughtNoted(book, { key: 'abc', n: 10 }, 150);
  assert.deepEqual([book.bt, book.bk], [[[U(1), 300]], { abc: [20, 200] }]);
  // a piece never bought has its whole worth as room; a bought one what it cost, once
  assert.equal(soldRoomOf(book, { uid: U(2) }, 900).room, 900);
  const sold = soldRoomOf(book, { uid: U(1) }, 900);
  assert.deepEqual([sold.room, sold.book.bt, soldRoomOf(sold.book, { uid: U(1) }, 900).room], [300, undefined, 900]);
  assert.equal(soldRoomOf(book, { uid: U(1) }, 120).room, 120, 'never more than it is worth');
  // a stack: the bought ones at what they cost, the rest at their worth
  const five = soldRoomOf(book, { key: 'abc', n: 5 }, 500);
  assert.deepEqual([five.room, five.book.bk], [50, { abc: [15, 150] }]);
  const all = soldRoomOf(book, { key: 'abc', n: 30 }, 3000);
  assert.deepEqual([all.room, all.book.bk], [200 + 1000, undefined]);
  assert.equal(soldRoomOf(book, { key: 'zzz', n: 3 }, 30).room, 30);
});
