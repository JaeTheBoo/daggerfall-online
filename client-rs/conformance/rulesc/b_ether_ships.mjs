// The Eltheric Ocean's ships and legends (systems/naval/etherShips.js) against the Rust port.
import * as S from '../../../src/systems/naval/etherShips.js';
import { compassPoint } from '../../../src/world/ethericSea.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const CLASSES = [null, { id: 'sloop', faction: 'merchant' }, { id: 'brig', faction: 'pirate' }, { id: 'legendQueen', faction: 'pirate' }, { id: 'x' }];
for (const cls of CLASSES) {
  for (const seed of [0, 1, 7, 12345, 948798, 4294967295, -5, 2 ** 33 + 9]) {
    let got;
    try {
      got = S.etherShipNames(cls, seed);
    } catch {
      continue;
    }
    add('etherShipNames', [cls?.id ?? null, cls?.faction ?? null, seed, got.captain], [got.name, got.captain]);
  }
  add('etherFlagOf', [cls?.faction ?? null], S.etherFlagOf(cls));
}
for (const band of [null, { pirate: 1.6 }, { pirate: 3.4 }, {}]) for (const nearPort of [false, true]) {
  const w = S.etherFactionWeights(band, { nearPort });
  add('etherFactionWeights', [band?.pirate ?? null, nearPort], [w.pirate, w.merchant]);
}
for (const l of S.LEGENDS) {
  const h = S.hauntOf(l);
  add('hauntOf', [l.id], [h.px, h.py]);
  add('legendByIdOfClass', [l.id, l.classId], [S.legendById(l.id)?.id ?? null, S.legendOfClass(l.classId)?.id ?? null]);
  for (const [dx, dy] of [[0, 0], [3, 2], [-20, 30], [36, 0], [37, 0], [-36, -36]]) add('legendAt', [h.px + dx, h.py + dy], S.legendAt(h.px + dx, h.py + dy)?.id ?? null);
  for (const night of [false, true]) add('legendAbroad', [l.id, night], S.legendAbroad(l, { night }));
  for (const [ended, day] of [[null, 0], [100, 100], [100, 101], [100, 105], [100, 130], [100, 129], [NaN, 3]])
    for (const from of [{ px: h.px, py: h.py }, { px: h.px + 2, py: h.py }, { px: 8000, py: -5185 }, { px: 1400, py: 700 }, { px: h.px - 6, py: h.py + 1 }])
      add('rumourOf', [l.id, [from.px, from.py], ended, day], S.rumourOf(l, from, { endedDay: ended, day }));
}
for (const [e, d] of [[null, 0], [undefined, 5], [3, 33], [3, 32], [Infinity, 0], [2.7, 32.9], [-1, 29]]) add('legendSails', [e ?? null, d], S.legendSails(e, d));
add('legendAt', [1400, 700], S.legendAt(1400, 700));
for (let i = 0; i < 64; i++) {
  const dx = Math.round(Math.cos(i) * 100 * (i % 5)), dy = Math.round(Math.sin(i * 1.3) * 80 * (i % 3));
  add('compassPoint', [dx, dy], compassPoint(dx, dy));
}
for (const [dx, dy] of [[0, -0], [-0, 0], [1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-5, -2]]) add('compassPoint', [dx, dy], compassPoint(dx, dy));
console.log('b_ether_ships', write('b_ether_ships.json'));
