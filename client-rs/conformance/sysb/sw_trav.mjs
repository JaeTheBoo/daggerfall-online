// The travellers' marks (crates/dfo-sysb/src/sw/traveller_marks.rs): travellerMarks.js, with pixels past the Bay
// (x past 1000, y past 500, and the world's bound) as well as on it.
import * as tm from '../../../src/systems/travellerMarks.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const P = 32768;
const spots = [
  [109 * P + 5000, (499 - 158) * P + 77], [0, 0], [-1, -1], [1500 * P + 32767, -700 * P], [8192 * P + 99, (499 + 8192) * P],
  [-8192 * P * 2, 9e12], [2000.5 * P, 900.25 * P], [-0, 3], [P - 1, P - 0.5],
];
const yaws = [0, Math.PI / 2, -Math.PI / 4, 7 * Math.PI, -0.001, 1e6, Math.PI * 2 - 1e-12];
const modes = ['Foot', 'Horse', 'cart', 'SHIP', 'boat', '', null];
for (const [x, z] of spots)
  for (const yaw of yaws) {
    const m = tm.travellerMarkOf({ x, z, yaw, mode: modes[Math.abs(Math.round(x + yaw)) % modes.length], journey: yaw > 1 });
    c.add('travellerMarkOf', [x, z, yaw, modes[Math.abs(Math.round(x + yaw)) % modes.length], yaw > 1], [m, tm.travellerWorldOf(m), tm.isShipMark(m)]);
  }
for (const mo of modes) c.add('travelModeIndex', [mo], tm.travelModeIndex(mo));
for (const h of [0, 1, 128, 255, 64.5]) c.add('yawOfHeading', [h], tm.yawOfHeading(h));
const words = [undefined, [], [[1, 0, 0, 1]], [[1, 5, 5, 0], ['b', 0, 0, 1]]];
for (const bd of words) for (const sr of words) c.add('chaseWordKey', [bd ?? null, sr ?? null], tm.chaseWordKey(bd, sr));

const base = { px: 1, py: 2, fx: 3, fy: 4, h: 5, m: 0, tv: 0 };
const marks = [null, base, { ...base, fx: 9 }, { ...base, px: 1501 }, { ...base, m: 3 }, { ...base, tv: 1 }, { ...base, bd: [[1, 0, 0, 1]] }, { ...base, sr: [[2, 0, 0, 0]] }];
for (const last of [null, base, { ...base, bd: [[1, 0, 0, 1]] }])
  for (const mark of marks)
    for (const at of [0, 5000])
      for (const now of [5000, 15000, 125000])
        for (const alone of [false, true])
          for (const shown of [true, false])
            for (const chasing of [undefined, false, true])
              c.add('travellerDue', [last, at, now, mark, alone, shown, chasing ?? null], tm.travellerDue({ last, at }, { now, mark, alone, shown, chasing }));

// the book: a script
{
  const book = tm.createTravellerBook();
  const steps = [
    ['put', { id: 'a', p: base, name: 'A', glyphs: [1] }, 1000], ['put', { id: 'b', p: base, ag: 30 }, 1000], ['put', { id: '', p: base }, 1000],
    ['put', { id: 2, p: base, ag: -5, lv: 3 }, 2000], ['live', 200000], ['put', { id: 'a', p: null }, 2000], ['live', 200000], ['live', 302000],
    ['reset', [{ id: 'x', p: base }, { id: 'y', p: base, ag: 400 }, null, { id: 'x', p: { ...base, px: 9 } }], 500000], ['live', 500000],
    ['drop', 'x'], ['live', 500001], ['put', { id: 'z', p: base, sub: 's', title: 't', gt: 'g' }, 600000], ['clear'], ['live', 600000],
  ];
  const out = [];
  for (const [k, a, b] of steps) {
    if (k === 'put') book.put(a, b);
    else if (k === 'live') out.push(book.live(a));
    else if (k === 'reset') book.reset(a, b);
    else if (k === 'drop') book.drop(a);
    else book.clear();
    out.push(book.size);
  }
  c.add('travellerBook', [steps], out);
}
console.log(`sysb sw_trav: ${c.write('sw_trav.json')} cases`);
