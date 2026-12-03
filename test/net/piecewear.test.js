// A piece's wear at its character's home (src/net/realm/pieceBook.js wearVerdict, wearLaid, wearFolded, packSettled;
// systems/item/possessedItems.js standingHolders): wear is told as it changes and kept until a fold lays it on the
// save; a fall is free and a rise is the page's word; a camp's gear and a light set down are the character's still.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import {
  wearVerdict,
  wearLaid,
  wearFolded,
  wearValid,
  packSettled,
  packFrameOk,
  piecesOf,
  pieceBookOf,
  WEARS_MAX,
} from '../../src/net/realm/pieceBook.js';
import { WORN_MAX, WEAR_MOST } from '../../src/net/realm/pieceBookShape.js';
import { possessedItemLists, standingHolders } from '../../src/systems/item/possessedItems.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {string} */ uid, more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, uid, ...more });
const torch = (/** @type {string} */ uid, left = 30) => ({ group: 'UselessItems2', templateIndex: 247, currentCondition: left, maxCondition: 30, uid });
const tent = (/** @type {string} */ uid, left = 20) => ({ group: 'UselessItems2', templateIndex: 530, currentCondition: left, maxCondition: 20, uid });
let minted = 0;
const mint = () => U(0xf000 + ++minted);

test('wear: a fall is taken with no question, the last word of a piece stands, and a piece the home does not hold tells nothing', () => {
  const mine = sword(U(1));
  let v = wearVerdict(null, mine, [U(1), 60], 3, {});
  assert.deepEqual([v.ok, v.why, v.book?.wr], [true, undefined, [[U(1), 60, 3]]]);
  v = wearVerdict(v.book, mine, [U(1), 41], 4, {});
  assert.deepEqual([v.ok, v.book?.wr], [true, [[U(1), 41, 4]]], 'one entry a piece');
  v = wearVerdict(v.book, mine, [U(1), 41], 4, {});
  assert.deepEqual([v.ok, v.why], [true, undefined], 'the same again is no rise');
  const none = wearVerdict(v.book, null, [U(9), 5], 4, {});
  assert.deepEqual([none.ok, none.have, none.book?.wr], [false, undefined, [[U(1), 41, 4]]]);
});

test('wear: a rise is the page\'s word - taken and counted where the home only watches, refused with the home\'s wear where it holds the rules', () => {
  const mine = sword(U(1), { currentCondition: 40 });
  const log = wearVerdict(null, mine, [U(1), 90], 0, { log: true });
  assert.deepEqual([log.ok, log.why, log.book?.wr], [true, 'wear', [[U(1), 90, 0]]]);
  const on = wearVerdict(null, mine, [U(1), 90], 0, {});
  assert.deepEqual([on.ok, on.have, on.book], [false, 40, null]);
  // the rise is judged against the last wear told, not the save's older one
  const fell = wearVerdict(null, mine, [U(1), 10], 0, {}).book;
  assert.deepEqual([wearVerdict(fell, mine, [U(1), 40], 0, {}).ok, wearVerdict(fell, mine, [U(1), 40], 0, {}).have], [false, 10], 'back up to the save\'s wear is a rise too');
  // a piece that carries no wear at the home has none to rise past
  assert.equal(wearVerdict(null, { ...mine, currentCondition: undefined }, [U(1), 90], 0, {}).ok, true);
});

test('wear: a word is an id and a number within bounds, a frame of wear alone is a frame, and the book keeps the last WORN_MAX', () => {
  assert.ok(wearValid([U(1), 0]) && wearValid([U(1), 12.5]) && wearValid([U(1), WEAR_MOST]));
  for (const bad of [[U(1)], [U(1), -1], [U(1), WEAR_MOST + 1], [U(1), NaN], [U(1), '5'], ['nope', 5], [U(1), 5, 1], null]) assert.equal(wearValid(bad), false, JSON.stringify(bad));
  assert.ok(packFrameOk({ t: 'pack', q: 1, n: 0, ws: [[U(1), 5]] }));
  assert.equal(packFrameOk({ t: 'pack', q: 1, ws: [] }), false, 'nothing asked');
  assert.equal(packFrameOk({ t: 'pack', q: 1, ws: [[U(1), 5], [U(1), 4]] }), false, 'an id twice');
  assert.equal(packFrameOk({ t: 'pack', q: 1, n: -1, ws: [[U(1), 5]] }), false);
  assert.equal(packFrameOk({ t: 'pack', q: 1, ws: Array.from({ length: WEARS_MAX + 1 }, (_, i) => [U(i + 1), 5]) }), false);
  const many = pieceBookOf({ wr: Array.from({ length: WORN_MAX + 10 }, (_, i) => [U(i + 1), 5, 0]) });
  assert.equal(many?.wr?.length, WORN_MAX);
  assert.equal(pieceBookOf({ wr: [[U(1), 5], [U(1), -1, 0], ['x', 5, 0]] }), null, 'a malformed entry is no entry');
});

test('wear: a fold lays the told wear on the save\'s pieces, wherever the character holds them, and lets it go', () => {
  const save = { items: [sword(U(1)), torch(U(2))], wagonItems: [sword(U(3))], world: { camps: [{ id: 'me:1', kind: 'tent', wear: 20, gear: tent(U(4)) }] } };
  const book = pieceBookOf({ wr: [[U(1), 77, 0], [U(2), 3, 1], [U(3), 50, 2], [U(4), 18, 2], [U(9), 1, 2]] });
  const after = wearFolded(save, book);
  assert.equal(after, null, 'the book holds no wear after');
  assert.deepEqual([save.items[0].currentCondition, save.items[1].currentCondition, save.wagonItems[0].currentCondition, save.world.camps[0].gear.currentCondition], [77, 3, 50, 18]);
  // only what was told after a save was taken is laid over that save
  const page = { items: [sword(U(1)), torch(U(2))] };
  assert.equal(wearLaid(page, book, 1), 1);
  assert.deepEqual(page.items.map((it) => it.currentCondition), [100, 3], 'the word told before save 1 is older than it');
});

test('wear: a checkpoint lays wear told after the page took the save over it, so a fall the home heard first is no rise', () => {
  const held = { items: [sword(U(1))] };
  const book = wearVerdict(null, held.items[0], [U(1), 40], 5, {}).book;
  // the page took save 5 before the blade wore from 100 to 40, and the save lands after the word
  const paged = { items: [sword(U(1))] };
  const s = packSettled(paged, structuredClone(held), book, { on: true, mint, since: 5 });
  assert.deepEqual([s.said, paged.items[0].currentCondition, s.laid, s.book], [{}, 40, 1, null]);
  // a save taken after the word carries its own wear, lower still
  const later = { items: [sword(U(1), { currentCondition: 31 })] };
  const t = packSettled(later, structuredClone(held), book, { on: true, mint, since: 6 });
  assert.deepEqual([t.said, later.items[0].currentCondition, t.laid], [{}, 31, 0]);
});

test('wear: a save whose piece has more wear left than the home holds is counted, and put back where the rules are held', () => {
  const held = { items: [sword(U(1), { currentCondition: 40 })] };
  const risen = () => ({ items: [sword(U(1), { currentCondition: 100, equipSlot: 3 })] });
  const log = risen();
  const watched = packSettled(log, structuredClone(held), null, { on: false, mint });
  assert.deepEqual([watched.said, log.items[0].currentCondition, watched.back], [{ wear: 1 }, 100, []]);
  const on = risen();
  const kept = packSettled(on, structuredClone(held), null, { on: true, mint });
  assert.deepEqual([kept.said, on.items[0].currentCondition, on.items[0].equipSlot], [{ wear: 1 }, 40, 3]);
  assert.deepEqual(kept.back.map((it) => [it.uid, it.currentCondition]), [[U(1), 40]], 'the page is told the wear to set');
  // the home's own wear is the told one where a word waits
  const told = wearVerdict(null, held.items[0], [U(1), 12], 0, {}).book;
  const back = { items: [sword(U(1), { currentCondition: 40 })] };
  assert.deepEqual(packSettled(back, structuredClone(held), told, { on: true, mint, since: 1 }).said, { wear: 1 }, 'the save says 40 where the home was told 12');
  assert.equal(back.items[0].currentCondition, 12);
});

test('standing pieces: a camp\'s gear and a light set down are the character\'s still - in the save\'s world, its outer camps and every scene it keeps', () => {
  const save = {
    items: [sword(U(1))],
    world: {
      camps: [{ id: 'me:1', kind: 'tent', wear: 19, gear: tent(U(2), 19) }, { id: 'me:2', kind: 'fire', wear: 3 }],
      outerCamps: [{ id: 'me:3', kind: 'fire', wear: 5, gear: tent(U(3), 5) }],
      droppedTorches: [{ position: [0, 0, 0], time: 400, itemTemplateIndex: 247, piece: torch(U(4), 20) }, { position: [1, 0, 0], time: 100, itemTemplateIndex: 247 }],
    },
    sceneCache: { scenes: [{ sceneName: 'x', camps: [{ id: 'me:4', kind: 'tent', wear: 2, gear: tent(U(5), 2) }], droppedTorches: [{ position: [0, 0, 0], time: 60, itemTemplateIndex: 247, piece: torch(U(6), 3) }] }] },
  };
  assert.deepEqual(standingHolders(save).map(([rec, k]) => rec[k].uid), [U(2), U(3), U(4), U(5), U(6)]);
  assert.deepEqual([...piecesOf(save).by.keys()].sort(), [U(1), U(2), U(3), U(4), U(5), U(6)]);
  assert.ok(possessedItemLists({}).length >= 0 && standingHolders({}).length === 0 && standingHolders(null).length === 0);
});

test('standing pieces: a kit pitched and a torch set down stay known across a save, wear with their camp and light, and come back as themselves', () => {
  const held = { items: [sword(U(1)), tent(U(2)), torch(U(3))] };
  // the kit pitched and the torch set down: both left the pack, both stand in the world
  const out = { items: [sword(U(1))], world: { camps: [{ id: 'me:1', kind: 'tent', wear: 20, gear: tent(U(2)) }], droppedTorches: [{ position: [0, 0, 0], time: 600, itemTemplateIndex: 247, piece: torch(U(3)) }] } };
  const a = packSettled(out, structuredClone(held), null, { on: true, mint });
  assert.deepEqual([a.said, a.dropped, a.book], [{}, [], null], 'nothing left with no word');
  // two nights and some burning later, both come back to the pack with the wear they have
  const back = { items: [sword(U(1)), tent(U(2), 18), torch(U(3), 11)] };
  const b = packSettled(back, structuredClone(out), a.book, { on: true, mint });
  assert.deepEqual([b.said, b.dropped, back.items.map((it) => it.currentCondition)], [{}, [], [100, 18, 11]]);
});

test('standing pieces: where the rules are held, gear the home never held leaves the camp, and gear changed is put back as the home holds it', () => {
  const held = { items: [], world: { camps: [{ id: 'me:1', kind: 'tent', wear: 20, gear: tent(U(2)) }] } };
  const forged = { items: [], world: { camps: [{ id: 'me:1', kind: 'tent', wear: 20, gear: { ...tent(U(2)), maxCondition: 999 } }, { id: 'me:2', kind: 'fire', wear: 8, gear: tent(U(7), 8) }] } };
  const s = packSettled(forged, structuredClone(held), null, { on: true, mint });
  assert.deepEqual(s.said, { power: 1, piece: 1 });
  assert.equal(forged.world.camps[0].gear.maxCondition, 20, 'put back');
  assert.equal(forged.world.camps[1].gear, undefined, 'the camp stands with no gear to give back');
  assert.deepEqual(s.dropped, [U(7)]);
  // where the home only watches both stand, counted
  const seen = structuredClone({ items: [], world: { camps: [{ id: 'me:2', kind: 'fire', wear: 8, gear: tent(U(7), 8) }] } });
  assert.deepEqual(packSettled(seen, structuredClone(held), null, { on: false, mint }).said, { piece: 1 });
  assert.ok(seen.world.camps[0].gear);
});
