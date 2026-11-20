// net/realm/spoilBook.js against the Rust (crates/dfo-rulese files::spoil_book): the receipt's id and frame, a pool's
// terms, the roll's level and slots, the book's tidy, kills, tribute, take, show and claims.
import * as S from '../../../src/net/realm/spoilBook.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const clone = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));
const NOW = 1_800_000_000;

for (const [p, r] of [['gate', 'aa.bbb.cc'], ['raid', 'x'], ['staff', 'a.b'], ['gate', ''], ['star', '.z'], ['tithe', 'a.é漢.c']])
  add('spoilIdOf', [p, r], S.spoilIdOf(p, r));

const frame = { q: 3, p: 'bounty', r: 'abc.def.ghi', hd: 1, w: { a: 1, b: 2 } };
const frames = [frame, null, 5, [], {}, { ...frame, q: -1 }, { ...frame, q: 1.5 }, { ...frame, p: 'nope' }, { ...frame, p: 'gate', w: undefined },
  { ...frame, p: 'gate' }, { ...frame, r: '' }, { ...frame, r: 'x'.repeat(1024) }, { ...frame, r: 'x'.repeat(1025) }, { ...frame, r: 'é'.repeat(1024) },
  { ...frame, r: 5 }, { ...frame, hd: 2 }, { ...frame, hd: 0 }, { ...frame, hd: null }, { ...frame, w: { a: 1, b: 2, c: 3, d: 4, e: 5 } },
  { ...frame, w: { a: 1_000_001 } }, { ...frame, w: { a: -1 } }, { ...frame, w: [] }, { ...frame, w: null }, { ...frame, p: 'mark' },
  { q: 0, p: 'hideout', r: 'z', tm: { rb: [[1, 2]] } }, { q: 0, p: 'hideout', r: 'z', tm: { rb: [] } },
  { q: 0, p: 'remains', r: 'z', tm: { c: 130, x: 1, n: 'Bob', w: 4, i: 'k' } }, { q: 0, p: 'gate', r: 'z', tm: {} }, { q: 0, p: 'gate', r: 'z' }];
for (const m of frames) add('spoilFrameOk', [m ?? null], S.spoilFrameOk(m));

const claims = [{ c: 5, l: 30, x: 2, r: 1, p: 3, y: 7, sf: [4, 9], td: 2, w: 'dung', t: 1 }, { c: -1, l: 0, x: 'a', r: 0, p: 1.5, sf: [], w: 3 },
  { c: 2 ** 40 + 7, l: 5000, p: -2 }, { c: 1.5 }, { l: 3 }, null, [], { c: 9, sf: 'x', td: 1.5, t: 0 }, { c: 0, x: null, y: null }];
for (const pool of ['gate', 'raid', 'staff', 'dragon', 'serpent', 'star', 'ketch', 'sd', 'tithe', 'delve', 'bounty', 'nope'])
  for (const c of claims) for (const page of [{}, { hd: 1 }, { hd: 2 }]) add('spoilTermsOf', [pool, c, page], S.spoilTermsOf(pool, c, page));

for (const held of [1, 5, 7.9, 0, -3, NaN, 2000, '12', null]) for (const cap of [null, 3, 2000, 1, NaN])
  add('spoilLevelOf', [held, cap], S.spoilLevelOf(held, cap));

const items = [{ templateIndex: 1, group: 'Weapons', name: 'Sword', material: 2 }, { templateIndex: 3, group: 'Ingredients', stackCount: 4 },
  { templateIndex: 101, group: 'Gems', stackCount: 1 }, { templateIndex: 9, group: 'Armor', equipSlot: 3, uid: 'abc' }];
const rolled = [{ kind: 'gold', gold: 25 }, { kind: 'gold', gold: 0 }, { kind: 'gold', gold: 1.5 }, { kind: 'item', item: items[0] },
  { kind: 'item', item: items[1] }, { kind: 'item', item: items[2] }, { kind: 'item', item: items[3] }, { kind: 'item', item: null },
  { kind: 'fate', id: 'x' }, { kind: 'unit', n: 3 }, null, 5];
add('spoilSlotsOf', [rolled], S.spoilSlotsOf(rolled));
add('spoilSlotsOf', [Array.from({ length: 70 }, (_, i) => ({ kind: 'gold', gold: i + 1 }))], S.spoilSlotsOf(Array.from({ length: 70 }, (_, i) => ({ kind: 'gold', gold: i + 1 }))));

const slots = S.spoilSlotsOf(rolled);
const book = {
  o: [['ab1', NOW + 50, 30, slots], ['old', NOW - 5, 2, [['g', 9]]], ['spent', NOW + 9, 2, [0, 0]], ['two', NOW + 99, 4, [['s:' + slots[4][0].slice(2), 1], slots[4], slots[3]]]],
  d: [['d1', NOW + 1], ['d0', NOW - 1]],
  k: [[12, 1, 0, 2], [5, 0, 1e9, 1], [7, 0, 1e9, 3]],
  tp: 7,
  st: [['ab1', 77, 'hideout', { rb: [[1, 2]] }], ['old', 3, 'hideout', { rb: [[1, 2]] }]],
};
const books = [book, null, {}, { tp: 3 }, { o: [['ab1', NOW + 50, 30, [0, ['g', 5]]]] }];
for (const b of books) for (const n of [NOW, NOW + 60, 0]) add('spoilsTidied', [clone(b), n], S.spoilsTidied(clone(b), n));
for (const b of books) for (const id of ['ab1', 'd1', 'zz', 'spent'])
  add('spoilOpenDone', [clone(b), id], [S.spoilOpen(clone(b), id), S.spoilDone(clone(b), id)]);

const kills = [{ t: 12, l: 3, tg: 4 }, { t: 12, l: 3, hm: 1 }, { t: 5, l: 1, tg: 1.5 }, { t: -1, l: 2, tg: 9 }, { t: 7 }, null, { t: 1023, l: 0, tg: 2 }];
for (const b of books) for (const tr of [false, true]) add('spoilKillsHeard', [clone(b), kills, NOW, tr], S.spoilKillsHeard(clone(b), clone(kills), NOW, tr));
for (const b of books) for (const c of [0, 3, 2.7, 100, -4, NaN]) add('spoilTributeAsked', [clone(b), c], S.spoilTributeAsked(clone(b), c));
for (const b of books) for (const sp of [[[0, 1]], [[0, 5], [1, 1], [9, 1]], 'x', [[1.5, 1], ['a', 1], [2, -1]], null])
  add('spoilKillsSpent', [clone(b), sp], S.spoilKillsSpent(clone(b), clone(sp)));

for (const b of books) for (const r of [{ id: 'new1', until: NOW + 500, level: 9, slots: [['g', 3], 0] }, { id: 'new2', until: NOW - 1, level: 9, slots: [] }])
  add('spoilTaken', [clone(b), r, NOW], S.spoilTaken(clone(b), clone(r), NOW));
let big = null;
for (let i = 0; i < 40; i++) big = S.spoilTaken(big, { id: `r${i}`, until: NOW + 1000 + i, level: 1 + i, slots: [['g', i + 1]] }, NOW);
add('spoilTakenMany', [40, NOW], big);

const entry = book.o[0];
add('spoilShown', [rolled, entry], S.spoilShown(clone(rolled), clone(entry)));
add('spoilShown', [rolled, ['zz', 1, 1, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]], S.spoilShown(clone(rolled), ['zz', 1, 1, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]));
add('spoilShown', [rolled, ['zz', 1, 1, []]], S.spoilShown(clone(rolled), ['zz', 1, 1, []]));
add('consts', [], [S.SPOIL_TOLD, S.spoilGoldKey('ab1', 3)]);

for (const b of books) for (const key of ['ab1.0', 'ab1.1', 'ab1.3', 'ab1.00', 'ab1.99', 'old.0', 'zz.0', 'ab1', 5, null, 'AB1.0', 'ab1.123'])
  add('spoilGoldAsked', [clone(b), key], S.spoilGoldAsked(clone(b), key));

const rnd = mulberry32(7);
for (const b of books) for (const it of [items[0], items[1], items[2], items[3], null, 'x'])
  for (const need of [1, 2, 4, 0, -1, NaN]) for (const only of [null, 'two', 'ab1'])
    if (rnd() < 0.5 || it === items[1]) add('spoilPieceAsked', [clone(b), it, need, only], S.spoilPieceAsked(clone(b), clone(it), need, only ?? undefined));
add('spoilPieceAsked', [clone(book), items[1], null, null], S.spoilPieceAsked(clone(book), clone(items[1]), undefined, undefined));
console.log(`rulese files_spoil_book: ${write('files_spoil_book.json')} cases`);
