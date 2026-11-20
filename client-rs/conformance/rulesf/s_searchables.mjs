// searchables.js against the Rust (crates/dfo-rulesf systems::searchables): the reach, the kinds, the rolls (the
// dice recorded), the locks, the ledger and the message's rows.
import * as S from '../../../src/systems/searchables.js';
import { rulesfCases, mulberry32, recorder } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(9157);
const KINDS = ['coffin', 'sarcophagus', 'shelf', 'tombstone', 'chest', 'crate', 'nope'];

for (let i = 0; i < 80; i++) {
  const c = [rng() * 20 - 10, rng() * 4 - 2, rng() * 20 - 10];
  const h = [rng() * 2, rng() * 2, rng() * 2];
  const aabb = { min: c.map((v, k) => v - h[k]), max: c.map((v, k) => v + h[k]) };
  const feet = c.map((v) => v + (rng() * 6 - 3));
  const top = rng() < 0.1 ? NaN : feet[1] + (rng() < 0.2 ? -1.7 : 1.7);
  add('searchBodyDistance', [aabb, feet, Number.isFinite(top) ? top : feet[1]], S.searchBodyDistance(aabb, feet, Number.isFinite(top) ? top : feet[1]));
  const f2 = rng() < 0.1 ? [feet[0], NaN, feet[2]] : feet;
  const ab = rng() < 0.1 ? null : aabb;
  add('searchReachFor', [ab, f2, Number.isFinite(top) ? top : null], S.searchReachFor(ab, f2, top));
}
const models = [41315, 41319, 41327, 41010, 41811, 41834, 43011, 43082, 43083, 43145, 41120, 0, 41000, 41003, 41004, 41007,
  41008, 41027, 41037, 41050, 41051, 41052, 43101.5, -1, 99999];
for (const m of models) add('searchableKind', [m], [S.searchableKind(m), S.isTombstoneModel(m)]);
for (const k of KINDS) for (const l of [false, true]) add('searchName', [k, l], S.searchName(k, l));

for (let i = 0; i < 60; i++) {
  const graveyard = rng() < 0.4;
  const rec = recorder(i + 1);
  const o = S.rollSearchOutcome({ graveyard, rolls: rec.roll });
  add('rollSearchOutcome', [graveyard, rec.rolls], o);
}
for (const graveyard of [false, true])
  for (const o of ['loot', 'foe', 'nothing'])
    add('rollSearchOutcome served', [graveyard, { o }], S.rollSearchOutcome({ graveyard, served: { o }, rolls: () => 0.9 }));
for (const level of [1, 5, 8, 9, 12, 17, 18, 30, 0, -4, 2.7]) {
  for (let i = 0; i < 6; i++) {
    const rec = recorder(level * 31 + i);
    add('pickSearchUndead', [level, rec.rolls], [S.pickSearchUndead(level, rec.roll), rec.rolls.length]);
  }
}
const rosters = [[], null, [11, 41, 42], [3, 3, 7, 11], [5, -1, 2.5, '4', 9], [20, 21, 22, 23, 24, 25]];
for (const r of rosters) for (const level of [1, 15]) for (let i = 0; i < 4; i++) {
  const rec = recorder(i * 7 + level);
  add('pickRosterFoe', [r, level, rec.rolls], S.pickRosterFoe(r, level, rec.roll));
}
// rollSearchLoot over a stub minter that rolls too: a book mints nothing three times in ten
const stub = (good) => (lv, r) => { const x = r(); return good === 'book' && x < 0.3 ? null : { good, lv, x }; };
const mint = Object.fromEntries(['jewellery', 'religious', 'gem', 'weapon', 'armor', 'book', 'potion', 'clothing'].map((g) => [g, stub(g)]));
for (const k of KINDS) for (const level of [1, 7, 40, 0, 3.9]) for (let i = 0; i < 4; i++) {
  const rec = recorder(i * 13 + level * 3 + k.length);
  const items = S.rollSearchLoot(k, level, mint, rec.roll);
  add('rollSearchLoot', [k, level, rec.rolls], [{ stackCount: items[0].stackCount, group: items[0].group }, ...items.slice(1)]);
}
for (const k of KINDS) for (const loc of ['d:12:34', 'g:1:2', 'past:9001:77']) for (let o = 0; o < 12; o++)
  add('searchLockValue', [k, loc, `o${o}`], S.searchLockValue(k, loc, `o${o}`));

// the ledger: steps, each answered by what the ledger reads after it
S._resetSearchLedgerForTests();
const steps = [['mark', 'a', 100, null], ['left', 'a', 150], ['mark', 'a', 50, 'Ann'], ['mark', 'b', 200, 'Bartholomew-the-very-long-named-one'],
  ['pick', 'c'], ['pick', 'a'], ['left', 'a', 500], ['mark', 'a', 120, ''], ['text', 'b'], ['text', 'a'], ['rec', 300], ['rec', null],
  ['rec', 1000], ['mark', 'd', -5, 'Cy'], ['rec', null], ['restore', { rows: [['x', 10, 1, 'Dee'], ['y', null, 0], ['z', 'q', 1], [5, 1, 1], 'bad', ['w', 7, 2, '']] }],
  ['rec', null], ['text', 'x'], ['left', 'x', 20], ['picked', 'x'], ['picked', 'y'], ['restore', null], ['rec', null]];
const log = [];
for (const s of steps) {
  if (s[0] === 'mark') S.markSearched(s[1], s[2], s[3]);
  else if (s[0] === 'pick') S.markPicked(s[1]);
  else if (s[0] === 'restore') S.restoreSearchLedger(s[1]);
  log.push(s[0] === 'left' ? S.searchCooldownLeft(s[1], s[2]) : s[0] === 'text' ? [S.searchedText(s[1]), S.searchedBy(s[1])]
    : s[0] === 'rec' ? S.searchLedgerRecord(s[1] ?? undefined) : s[0] === 'picked' ? S.isPicked(s[1]) : null);
}
add('ledger', [steps], log);
add('searchKey', ['d:1', 'o:2'], S.searchKey('d:1', 'o:2'));

for (const k of KINDS) for (const outcome of ['foe', 'loot', 'nothing']) for (let i = 0; i < 4; i++) {
  const rec = recorder(i + k.length * 5);
  const opts = { foeName: i % 2 ? 'Lich' : 'Skeletal Warrior', elite: i > 1, count: i === 3 ? 2 : 1, rolls: rec.roll };
  add('searchMessage', [k, outcome, opts.foeName, opts.elite, opts.count, rec.rolls], S.searchMessage(k, outcome, opts));
}
// String.replace's $ patterns in the foe's name: $$, $&, $`, $' and a $ that names nothing
for (const foeName of ['$&', '$$x', "a$`b$'c", '$1$<n>$']) for (const k of ['coffin', 'chest']) {
  const rec = recorder(foeName.length * 7 + k.length);
  const opts = { foeName, elite: false, count: 1, rolls: rec.roll };
  add('searchMessage', [k, 'foe', foeName, false, 1, rec.rolls], S.searchMessage(k, 'foe', opts));
}
console.log(`rulesf s_searchables: ${write('s_searchables.json')} cases`);
