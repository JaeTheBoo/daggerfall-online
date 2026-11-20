// A character's home, the page's half (net/realm/charHome.js) against crates/dfo-rulesc/src/net/realm/char_home.rs:
// fixtures/rulesc/net_char_home.json. A frame's part is said by its length and ends, so a long save stays small here.
import * as CH from '../../../src/net/realm/charHome.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [CH.CHAR_HOME_PREFIX, CH.HOME_LEND_MS, CH.HOME_STAMP_FIELD, CH.HOME_LAW_V, CH.HOME_CLOSE, CH.HOME_PART_CHARS]);
const said = (fr) => fr.map(({ d, ...rest }) => ({ ...rest, n: d.length, a: d.slice(0, 8), z: d.slice(-8) }));
const P = CH.HOME_PART_CHARS;
for (const [len, ch] of [[0, 'a'], [5, 'a'], [P, 'b'], [P + 1, 'c'], [2 * P + 7, 'é'], [3 * P - 1, 'x']]) {
  const text = ch.repeat(len - Math.min(len, 3)) + 'end'.slice(0, Math.min(len, 3));
  add('framesOf', [{ t: 'save', v: 2 }, len, ch], said(CH.framesOf({ t: 'save', v: 2 }, text)));
}
for (let seed = 1; seed <= 60; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const max = pick([10, 20, 1000]);
  const r = CH.partsReader(max);
  const frames = [];
  const outs = [];
  for (let k = 0; k < 14; k++) {
    const f = rnd() < 0.08 ? pick([{}, { i: 0, of: 2 }, { i: '0', of: 1, d: 'x' }, { i: 0, of: 1, d: 5 }]) : { i: pick([0, 0, 1, 1, 2, 3]), of: pick([1, 2, 2, 3, 0]), d: 'abcdefg'.slice(0, Math.floor(rnd() * 8)) };
    frames.push(f);
    outs.push([r.take(f), r.why]);
  }
  add('partsReader', [max, frames], outs);
}
console.log(`net_char_home: ${write('net_char_home.json')} cases`);
