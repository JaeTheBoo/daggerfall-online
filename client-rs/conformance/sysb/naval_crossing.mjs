// The Veil crossing's cases (crates/dfo-sysb/src/naval/ether_crossing.rs).
import * as X from '../../../src/systems/naval/etherCrossing.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const seaA = (x, y) => !((x - 100) ** 2 + (y - 300) ** 2 < 400) && !(x > 150 && x < 160);
const land = X.createCrossLand(seaA);
for (const [x, y] of [[100, 300], [125, 300], [130, 330], [170, 300], [50, 50], [10, 300], [155, 0], [-50, -200]]) {
  c.add('crossLand', [x, y, 20], land(x, y));
  c.add('crossLand', [x, y, 20], land(x, y));
}
const land5 = X.createCrossLand(seaA, 5);
for (const [x, y] of [[130, 300], [140, 300]]) c.add('crossLand', [x, y, 5], land5(x, y));
// the sea: one lane's way, every lane settled and near
const way = { pts: [{ x: 50 * 32768, z: (500 - 290) * 32768 }, { x: 120 * 32768, z: (500 - 260) * 32768 }, { x: 120 * 32768, z: (500 - 260) * 32768 }] };
const lane = {};
const book = { settled: () => true, all: () => [lane], near: () => true, way: () => way };
for (const ring of [null, { cx: 40, cy: 400, r: 10 }]) {
  const sea = X.createCrossSea(() => book, () => (ring ? { ring } : null));
  for (const [x, y] of [[50, 290], [80, 300], [80, 330], [200, 100], [40, 395], [10, 10]]) c.add('crossSea', [x, y, ring, 20], sea(x, y));
}
for (const [x, y] of [[100, 300], [10, 300], [8113, -3000], [8120, -3000], [229, 100], [230, 100], [100, -2600], [100, -2700], [5000, 3000]])
  for (const landPx of [null, 5, 20, 40, Infinity]) for (const seaPx of [null, 10, 20, Infinity])
    c.add('crossingWayAt', [x, y, landPx, seaPx], ((r) => (r === undefined ? '#undef' : r))(X.crossingWayAt(x, y, landPx, seaPx)));
// the gate: a script of calls
const g = X.createCrossingGate();
const script = [['offer', 'out', null], ['offer', 'out', null], ['asked', 'out'], ['offer', 'out', null], ['offer', null, null], ['offer', 'out', null],
  ['offer', undefined, null], ['refused', 'out'], ['refused', 'out'], ['offer', 'home', null], ['refused', 'out'], ['refused', null], ['refused', null],
  ['offer', 'out', { isTravelActive: true, arrived: 0 }], ['offer', 'out', { isTravelActive: true, arrived: 0 }], ['offer', 'out', { isTravelActive: false, arrived: 1 }],
  ['offer', 'out', { isTravelActive: false, arrived: 1 }], ['pending'], ['asked', null], ['pending'], ['offer', 'home', { isTravelActive: true, arrived: 4 }], ['pending']];
c.add('gate', [script.map((s) => s.map((v) => (v === undefined ? '#undef' : v)))], script.map(([op, w, j]) => (op === 'pending' ? g.pending : op === 'offer' ? g.offer(w, j) : op === 'asked' ? (g.asked(w), null) : g.refused(w))));
for (const way of ['out', 'home', null]) for (const from of [null, { px: 300, py: 200 }, { px: 100, py: -3000 }, { px: NaN, py: 1 }, { px: 2000, py: 900 }])
  c.add('crossingTarget', [way, from], way === 'out' ? null : X.crossingTarget(way, from));
for (const [text, w] of [['', 56], ['one', 56], ['  a  b\tc\n d ', 3], ['Past Veilhaven\'s peace the open sea is an open PvP zone. Other players may attack you there.', 56], ['supercalifragilistic x', 5]])
  c.add('questionRows', [text, w], X.questionRows(text, w));
for (const way of ['out', 'home']) for (const days of [3, 1]) for (const pvp of [false, true]) for (const at of [null, { px: 100, py: 100 }, { px: 2000, py: 100 }])
  c.add('crossingRows', [way, days, pvp, at && [at.px, at.py]], X.crossingRows(way, { days, pvp }, at));
for (const way of ['out', 'home']) for (const at of [null, { px: 100, py: 100 }, { x: 3000, y: 100 }]) c.add('crossingWords', [way, at && [at.px ?? at.x, at.py ?? at.y]], X.crossingWords(way, at));
c.add('passengers', [], X.CROSS_REFUSED.passengers);
console.log(`sysb naval_crossing: ${c.write('naval_crossing.json')} cases`);
