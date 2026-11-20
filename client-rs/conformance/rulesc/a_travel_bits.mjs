// travel/regionChase.js, freePull.js, pastBayTravel.js, journeyLine.js and seaAsk.js against crates/dfo-rulesc/src/
// systems/travel/{region_chase,free_pull,journey_bits}.rs: fixtures/rulesc/a_travel_bits.json.
import * as RC from '../../../src/systems/travel/regionChase.js';
import { freePull } from '../../../src/systems/travel/freePull.js';
import * as PB from '../../../src/systems/travel/pastBayTravel.js';
import * as JL from '../../../src/systems/travel/journeyLine.js';
import * as SA from '../../../src/systems/travel/seaAsk.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const r = mulberry32(31);
add('consts', [], [RC.TRAV_BAND_HOLD_MS, RC.REGION_BANDS_NEAR_PX, RC.REGION_RAIDERS_NEAR_PX]);
const words = [
  [], [['b1.1.5', 3, 4, 1], ['b1.1.5', 0, 0, 2], ['b1.1.3', 0, 0, 2], ['b1.1.4', 0, 0, 2], ['bx', 0, 0, 2], ['b2.2.9', 1, 1, 1]],
  Array.from({ length: 12 }, (_, i) => [`b${i}.0.${i % 7}`, 0, 0, i % 3 ? 2 : 1]),
];
for (const w of words) for (const life of [5, 6, 3]) add('regionChaseWords', [w, w.slice(1), life, life + 1], RC.regionChaseWords(w, w.slice(1), life, life + 1));
add('regionChaseWords', [null, null, 1, 1], RC.regionChaseWords(null, undefined, 1, 1));
for (const f of [null, {}, { p: null }, { p: { px: 10, py: 10 }, bd: [[1]], sr: [[2]] }, { p: { px: 19, py: 10 }, bd: [[1]], sr: [[2]] }, { p: { px: 10, py: 28 }, bd: 'x', sr: [[2]] }, { p: { px: 10, py: 30 }, bd: [[1]], sr: [[2]] }])
  for (const me of [null, { x: 10, y: 10 }]) add('regionChaseHeard', [f, me], RC.regionChaseHeard(f, me));
const peers0 = [['a', { from: 'p1', hold: RC.TRAV_BAND_HOLD_MS }], ['b', { from: 'p1', hold: 3000 }], ['c', { from: 'p2', hold: RC.TRAV_BAND_HOLD_MS }], ['d', { from: 'p1', hold: RC.TRAV_BAND_HOLD_MS }]];
for (const keep of [null, ['d'], ['a', 'd']]) {
  const peers = new Map(peers0.map(([k, v]) => [k, { ...v }]));
  RC.regionChaseWithdraw(peers, 'p1', keep ? new Set(keep) : null);
  add('regionChaseWithdraw', [peers0, 'p1', keep], [...peers.keys()]);
}

// freePull: water and blocked steps as pure functions of the pixel.
const ground = { isWater: (x, y) => (x * 7 + y * 3) % 17 === 0, openBlocked: (ax, ay, bx, by, peak) => ((ax + by) % 13 === 0) !== peak, peakAt: (x, y) => (x + y) % 5 === 0 };
for (let i = 0; i < 40; i++) {
  const n = 2 + Math.floor(r() * 12);
  let x = Math.floor(r() * 50), y = Math.floor(r() * 50);
  const pixels = [{ x, y }];
  for (let k = 1; k < n; k++) { x += Math.floor(r() * 3) - 1; y += Math.floor(r() * 3) - 1 || 1; pixels.push({ x, y }); }
  const kinds = pixels.slice(1).map(() => (i % 9 === 0 ? 'road' : 'open'));
  const plan = { pixels, kinds, extra: 5 };
  const got = freePull(plan, () => ground);
  add('freePull', [pixels, kinds], got === plan ? null : got.pixels);
}
add('pastBay', [], [PB.pastBayJourney(null, null, null, { ok: false, text: 'no' }), PB.teleportJourney()]);
const aps = [null, {}, { path: [[1, 2], [3, 4], [5, 6], [7, 8]], seg: 1 }, { path: [[1, 2], [3, 4]], seg: 1 }, { path: [[1, 2], [3, 4], [5, 6]] },
  { path: [[1, 2]], destinationCentre: { x: 5, z: 6 } }, { destinationCentre: { x: 5, z: NaN } }, { destinationCentre: { x: 5 } }, { path: [[1, 2, 9], [3, 4, 9], [5, 6, 9]], seg: 0 }];
for (const ap of aps) for (const max of [1, 2, 10]) {
  JL.setJourneyAutopilot(() => ap);
  add('journeyLineNow', [ap, max], JL.journeyLineNow(max));
}
JL.setJourneyAutopilot(() => { throw new Error('x'); });
add('journeyLineNowThrows', [], JL.journeyLineNow(3));
const meansList = [null, { voyage: true }, { how: 'moored' }, { how: 'moored', again: true }, { how: 'carried', again: true, voyage: true }, { how: 'moored', again: 0, voyage: false }];
for (const m of meansList) {
  for (const kinds of [null, ['open', 'sea'], ['open', 'road']]) {
    const got = SA.tvMooredDry(m, kinds && { kinds }, () => 'REPLAN');
    add('tvMooredDry', [m, kinds], got === 'REPLAN' ? 'replan' : got === null ? null : 'other');
  }
  add('tvSeaAsk', [m, { x: 1, y: 2 }], SA.tvSeaAsk(m, { x: 1, y: 2 }));
}
console.log(`a_travel_bits: ${write('a_travel_bits.json')} cases`);
