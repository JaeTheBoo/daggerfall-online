// The sea's storms and treasure fleets (systems/sea/seaEvents.js) against the Rust port.
import * as E from '../../../src/systems/sea/seaEvents.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();
const H = 36e5;
for (const n of [0, 1, 2, 17, 500, -4, 3.9, -0.5, NaN, 2 ** 33 + 1, 'x']) {
  add('stormOf', [typeof n === 'string' ? null : n], E.stormOf(n));
  add('fleetOf', [typeof n === 'string' ? null : n], E.fleetOf(n));
}
const MOMENTS = [0, 1, 25 * 6e4, 50 * 6e4, 2 * H - 1, 2 * H + 10 * 6e4, 3 * H + 61 * 6e4, 3 * H + 150 * 6e4, 3 * H + 151 * 6e4, 1.7e12, 1.7e12 + 45 * 6e4, -H, NaN, Infinity];
for (let i = 0; i < 40; i++) MOMENTS.push(1.7e12 + i * 37 * 6e4 + i * 1013);
for (const t of MOMENTS) {
  add('stormAt', [t], E.stormAt(t));
  if (Number.isFinite(t)) {
    const nx = E.nextStorm(t);
    add('nextStorm', [t], nx);
    add('stormEye', [t], E.stormEye(nx, t));
    add('stormWrackSlot', [t], E.stormWrackSlot(nx, t));
    const nf = E.nextFleet(t);
    add('nextFleet', [t], nf);
    add('fleetPlace', [t], [E.fleetPlace(nf, t), E.fleetBandAt(nf, nf.start + (t % E.FLEET_SAIL_MS))]);
  }
  add('fleetAt', [t], E.fleetAt(t));
  const s = E.stormAt(t);
  if (s) {
    const e = E.stormEye(s, t);
    for (const [dx, dy] of [[0, 0], [39, 0], [40, 0], [41, 0], [28, 29]]) add('stormHere', [e.x + dx, e.y + dy, t], E.stormHere(e.x + dx, e.y + dy, t));
  }
}
for (const [n, slot] of [[0, 0], [3, 7], [-2, 1], [1e6, 33]])
  for (const b of ['shallows', 'deep', 'abyss', 'nowhere']) {
    const w = E.wrackOf(n, slot, b, [1, 2, 3, 5]);
    add('wrackOf', [n, slot, b, [1, 2, 3, 5]], [w.good, w.n, w.rolls(), w.rolls()]);
  }
add('wrackOf', [5, 5, 'abyss', [7]], (({ good, n }) => [good, n])(E.wrackOf(5, 5, 'abyss', [7])));
for (let s = 1; s <= 30; s++) {
  const r = recorder(s);
  add('stormStrikeOf', [r.rolls], E.stormStrikeOf(r.roll));
}
for (const [mh, ms] of [[400, 80], [10, 0], [3, 3], [1000, -1]]) for (const fire of [false, true])
  add('stormHurt', [mh, ms, fire], E.stormHurt({ maxHull: mh, maxSail: ms }, { ...E.STORM_STRIKE, fire }));
console.log('b_sea_events', write('b_sea_events.json'));
