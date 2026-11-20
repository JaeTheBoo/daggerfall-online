// questBook.js's reads (questBookOf, the keys, questStepsDone, questGoldLeft) and questKept.js against the Rust.
import * as Q from '../../../src/net/realm/questBook.js';
import { questClaimKept, questClaimsDue } from '../../../src/net/realm/questKept.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rng = mulberry32(5);
const pick = (l) => l[Math.floor(rng() * l.length)];
const HEX = '0123456789abcdef';
const ROOMS = ['dun.12.34', 'bld.5.6.7', 'bld.5.6.7.i0123456789abcdef.89abcdef', 'tamriel.900.1200', 'x'];
const ATOMS = ['k16', 'k3', 'q', 'b', 'r', 'd', 'i:_letter_', 'i:gem', 'h:1.2.3', 'k123456', 'z', 'i:', 'h:1.2'];
const take = (i) => ({
  s: pick(['S0000001', 'O0A0AL00', 'bad name', 123, undefined, '$x-y']),
  n: pick([0, 1, 2, -1, -2, 1.5, '3']),
  at: pick([0, 100, -1, 1e3]),
  g: [['_gold_', pick([10, 0, 2e6]), pick([0, 3, 10])], ['_g2_', 50, 0], ['x', 1], 'bad'],
  p: [['_letter_', 'abc', 1], ['_gem_', 'x'.repeat(25), 1], ['gem', 'p', 70000]],
  f: pick([0, 5, 1e7, undefined]),
  fo: [3, 3, 16, -1, 70000, 9, 10, 11, 12, 13, 14, 15],
  st: rng() < 0.2 ? undefined : { _gold_: [[pick(ATOMS), pick(ATOMS)], [pick(ATOMS)]], _g2_: [[pick(ATOMS)]], 'bad sym': [['q']], '*': [['q']], _e_: [] },
  kt: rng() < 0.5 ? [16, 3] : [],
  tr: pick(['bld.5.6.7', 'dun.12.34', '', undefined, 'y'.repeat(161)]),
  sb: pick([1, 0, undefined]), so: pick([1, true]), sd: pick([1, undefined]),
  r: [['p.1', 5, 1], ['p', 0, 1], ['p', 101, 1]],
  kc: [[HEX, '_gold_', 5], ['0000000000000000', '*', 3], [HEX, 'bad name', 1], [123, '_g2_', 2]],
  kq: [['_gem_', { uid: HEX, questKey: 'a|1|b' }], ['_gem_', { uid: 'x', questKey: 'k' }]],
  ks: [['_gem_', { questKey: 'k' }, 2], ['_gem_', { questKey: 'k' }, 0]],
  lg: [[5, 1], [0, 1]], lk: [[3, 'room'], [-3, 'room']],
  pk: [['_gem_', 1, -1], ['_gem_', 2, 0]],
  lv: pick([0, 1, 5, 1001]),
  w: i % 3 === 0 ? 1 : undefined, nq: pick(['S0000001', undefined, 'bad name']),
});
const books = [null, 5, [], {}, { sd: HEX, n: 3, ad: 1 }, { sd: 'XYZ', n: -1 }, { dn: ['a', 'b'.repeat(65), 3], nm: ['a', 'a', 'b c', 'c'], eg: ['S1|won', 'S1|won', 'bad', 'S1|w$'] }];
for (let b = 0; b < 32; b++) books.push({ sd: HEX, n: b, t: Array.from({ length: 1 + Math.floor(rng() * (b % 20 === 0 ? 24 : 3)) }, (_, i) => take(i)) });
const clean = (v) => JSON.parse(JSON.stringify(v ?? null));
for (const b of books) {
  const bk = clean(b);
  add('questBookOf', [bk], Q.questBookOf(bk));
  const qb = Q.questBookOf(bk);
  for (const t of qb?.t ?? []) {
    for (const sym of ['_gold_', '_g2_', '*', 'nope']) for (const rooms of [['bld.5.6.7.i0123456789abcdef.89abcdef'], ['dun.12.34', 'x']])
      add('questStepsDone', [t, sym, rooms], Q.questStepsDone(t, sym, rooms));
    if ((qb.t.length > 4) || t !== qb.t[0]) continue;
    for (const sym of ['_gold_', '_g2_', '*', 'x']) {
      const key = Q.questKeyOf(t.s, t.n, sym);
      add('questGoldLeft', [bk, key], Q.questGoldLeft(bk, key));
      for (const [i, c] of [[HEX, 4], ['fedcba9876543210', 7]]) {
        const claim = { i, key, c };
        const r = questClaimKept(bk, claim);
        add('questClaimKept', [bk, claim], r);
        for (const rooms of [i === HEX ? [] : ['bld.5.6.7']]) add('questClaimsDue', [r.book, rooms], questClaimsDue(r.book, rooms));
      }
    }
  }
}
for (const k of ['a|1|b', 'a|-1|*', 'a$-|123456789|b$*-', 'a|1234567890|b', 'a b|1|c', 'a|1', 'a|1|b|c', 5, null, '|1|b', 'a|x|b'])
  add('questKeyParts', [k], Q.questKeyParts(k));
add('questStepsDone', [null, '*', []], Q.questStepsDone(null, '*', []));
for (const r of ['a.i0123456789abcdef.89abcdef', 'a.i0123456789abcdeF.89abcdef', '.i0123456789abcdef.89abcdef', 'a', 5]) add('publicRoom', [r], Q.publicRoom(r));
for (const v of [[['q']], [], [['q', 'b', 'r', 'd', 'k1', 'k2', 'k3']], Array(9).fill(['q']), [['x']], [[5]], 'q']) add('stepsOf', [v], Q.stepsOf(v));
console.log(`rulesd net_quest_kept: ${write('net_quest_kept.json')} cases`);
