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
  pieceBookOf, boughtNoted, soldRoomOf } from '../../src/net/realm/pieceBook.js';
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
const saveOf = (/** @type {any[]} */ items, more = {}) => ({ items, wagonItems: [], ...more });
let minted = 0;
const mint = () => U(0xa000 + ++minted);
const at = (/** @type {any} */ held, more = {}) => ({ held: piecesOf(held), lawful: lawfulItem, mint, ...more });

test('piece book: what a piece is, and what its print reads', () => {
  assert.deepEqual([stacks(sword()), stacks(arrows(20)), stacks(arrows(1)), stacks({ ...arrows(5), equipSlot: 4 })], [false, true, true, true]);
  const p = printOf(sword(U(1)));
  // wear, where it is worn, the player's marks and its id are free
  assert.equal(printOf(sword(U(2), { currentCondition: 3, equipSlot: 7, locked: true, acquired: 1 })), p);
  // what it is and what it can do are not
  for (const more of [{ material: 9 }, { maxCondition: 200 }, { enchantments: [{ type: 1 }] }, { rarity: 'rare' }, { trappedSoulType: 5 }])
    assert.notEqual(printOf(sword(U(1), more)), p, JSON.stringify(more));
  // a soul spent and a poison used up are falls; a soul gained is not
  assert.equal(onlyFell(sword(U(1), { trappedSoulType: 5 }), sword(U(1), { trappedSoulType: null })), true);
  assert.equal(onlyFell(sword(U(1)), sword(U(1), { trappedSoulType: 5 })), false);
  assert.equal(onlyFell(sword(U(1), { poisonType: 3 }), sword(U(1), { poisonType: -1 })), true);
});

test('piece book: an arrival, as a table', () => {
  const held = saveOf([sword(U(1)), arrows(20)]);
  const away = { aw: [[U(7), printOf(sword())]] };
  /** @type {[string, any, any, any, any][]} name, book, arrival, at, the answer's fields */
  const rows = [
    ['a piece the page found is refused where the rules are held', null, { i: U(90), k: 'find', it: sword() }, {}, { no: 'source' }],
    ['and taken in under a new id where the home only watches', null, { i: U(90), k: 'find', it: sword() }, { log: true }, { uid: 'minted', why: 'find' }],
    ['a kind nobody listed is refused', null, { i: U(90), k: 'conjured', it: sword() }, {}, { no: 'kind' }],
    ['a piece the game server granted is accepted under its id', null, { i: U(90), k: 'gs', it: sword(U(5)) }, { granted: new Set([U(5)]) }, { uid: U(5) }],
    ['naming the game server proves nothing', null, { i: U(90), k: 'gs', it: sword(U(5)) }, {}, { no: 'source' }],
    ['a piece the home holds already', null, { i: U(90), k: 'find', it: sword(U(1)) }, {}, { has: true }],
    ['its own piece comes back', away, { i: U(90), k: 'back', it: sword(U(7)) }, {}, { uid: U(7) }],
    ['but not stronger than it left', away, { i: U(90), k: 'back', it: sword(U(7), { material: 9 }) }, {}, { no: 'changed' }],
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

test('piece book: what is accepted reaches the save, and what leaves may come back', () => {
  const held = saveOf([sword(U(1)), arrows(20)]);
  let book = arrivalVerdict(null, { i: U(90), k: 'gs', it: sword(U(5)) }, at(held, { granted: new Set([U(5)]) })).book;
  book = arrivalVerdict(book, { i: U(91), k: 'find', it: arrows(1), n: 50 }, at(held, { log: true })).book;
  const next = saveOf([sword(U(5)), arrows(50)]);
  const s = packSettled(next, held, book, { on: true, mint });
  assert.deepEqual([s.said, s.dropped, next.items.length], [{}, [], 2], 'the accepted piece and the risen stack stand');
  assert.deepEqual(s.book, { aw: [[U(1), printOf(sword())]] }, 'the piece put down is away, and the arrivals are in the save now');
  // put down longer still, then picked up: it is known by its id; arrows spent give room to rise again
  const later = saveOf([sword(U(5)), arrows(10)]);
  const fell = packSettled(later, next, s.book, { on: true, mint });
  assert.equal(Object.values(fell.book.sk)[0], 40);
  const back = saveOf([sword(U(5)), sword(U(1)), arrows(50)]);
  const again = packSettled(back, later, fell.book, { on: true, mint });
  assert.deepEqual([again.said, back.items.length, again.book], [{}, 3, null]);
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
