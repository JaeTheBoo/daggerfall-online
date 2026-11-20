// travel/travelBands.js against crates/dfo-rulesc/src/systems/travel/bands.rs: fixtures/rulesc/a_travel_bands.json.
// The land's test both sides run: a pure function of the native point (water where a sine pattern dips).
import * as B from '../../../src/systems/travel/travelBands.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const land = (x, z) => Math.floor(x / 9000) % 7 !== 3 && Math.floor(z / 11000) % 5 !== 2;
const bandArr = (b) => (b ? [b.id, b.cx, b.cy, b.life, b.seed, b.night, b.born.x, b.born.z, b.bornMs] : null);
const r = mulberry32(7);

add('consts', [], [B.BAND_CELL_PX, B.BAND_LIFE_MS, B.BAND_CHANCE_DAY, B.BAND_CHANCE_NIGHT, B.BAND_WANDER_MPS, B.BAND_LEG_MS, [...B.BAND_SIZE_WEIGHTS], B.BAND_LEVEL_MAX, B.BAND_SIGHT_DAY_M, B.BAND_SIGHT_NIGHT_M, B.BAND_CHASE_MPS, B.BAND_LEASH_M, B.BAND_GIVE_UP_MS, B.BAND_CONTACT_M, B.BAND_STAND_M, B.BAND_STAND_MIN_M, B.BAND_STAND_RETRY_MS, B.BAND_STAND_TRIES, B.BAND_REACH_PX, B.BANDS_WIRE_MAX, B.BAND_WORD_MS]);
// Cells in the Bay and past it (TAMRIEL-WIDE: pixel 1400, 700 is cell 700, 350).
const cells = [[0, 0], [10, 20], [-3, 7], [499, 249], [700, 350], [-2048, 4000], [123, -45]];
for (const [cx, cy] of cells) for (const life of [0, 1, 2345, 3000000000]) for (const night of [false, true]) {
  const b = B.bandOf({ cx, cy, life, night, ok: land });
  add('bandOf', [cx, cy, life, night], bandArr(b));
  const any = B.bandOf({ cx, cy, life, night, ok: () => true });
  if (any) {
    add('bandFacts', [cx, cy, life, night], [B.bandMakeSeed(any), B.bandSizeOf(any), B.bandLevelOf(any)]);
    for (const ms of [any.bornMs - 5, any.bornMs, any.bornMs + 1234, any.bornMs + 50000, any.bornMs + 333333, any.bornMs + 2e6]) {
      const w = B.wanderAt(any, ms, land);
      add('wanderAt', [cx, cy, life, night, ms], [w.x, w.z, w.heading]);
    }
  }
}
for (const at of [{ x: 10, y: 10 }, { x: 1400, y: 700 }, { x: -300, y: 55 }]) for (const ms of [0, 9e8, 1.7e12]) for (const night of [false, true])
  for (const reach of [6, 2]) add('bandsNear', [at.x, at.y, ms, night, reach], B.bandsNear({ at, ms, night, ok: land, reach }).map(bandArr));
add('bandPixelOf', [3, 4], B.bandPixelOf({ x: 3, y: 4 }));
add('bandPixelOf', [1400, 700], B.bandPixelOf({ x: 1400, y: 700 }));
add('bandSight', [true], B.bandSight(true));
add('bandSight', [false], B.bandSight(false));
for (let i = 0; i < 80; i++) {
  const a = [r() * 7 - 3.5, r() * 7 - 3.5, [50, 70, 90][i % 3], i % 7 === 0, [1, 16 / 9, 32 / 9, 0, -1][i % 5], [Infinity, 20, 45, 5][i % 4], [0, 4, 8][i % 3], [0, 11.4, 3][i % 3]];
  const s = B.bandStandBearing(...a);
  add('bandStandBearing', a, [s.yawRad, s.bearingDegrees]);
}
for (let i = 0; i < 80; i++) {
  const pos = { x: r() * 40000, z: r() * 40000 }, feet = i % 9 === 0 ? { ...pos } : { x: pos.x + (r() - 0.5) * 60000, z: pos.z + (r() - 0.5) * 60000 };
  const q = { pos, feet, dt: r() * 0.5, scale: [1, 0.5, 30][i % 3], contact: [30, 45][i % 2], gainAt: r() * 1000, now: 1000 + r() * 200000, best: [Infinity, 100, 500, 2000][i % 4] };
  const s = B.bandChaseStep(q);
  add('bandChaseStep', [pos.x, pos.z, feet.x, feet.z, q.dt, q.scale, q.contact, q.gainAt, q.now, q.best], [s.pos.x, s.pos.z, s.dist, s.best, s.gainAt, s.what]);
}
for (const [k, n] of [['Orc', 4], [' Giant ', 1], ['', 1], [null, 3], [undefined, 1], ['Rat', 2.5]]) add('bandLabel', [k ?? null, n], B.bandLabel(k, n));
const chases = new Map([['b1.2.3', { pos: { x: 100.5, z: -0.4 } }], ['b4.5.6', { pos: { x: -2.5, z: 7.49 } }]]);
add('chaseWordOf', [[...chases].map(([id, c]) => [id, c.pos.x, c.pos.z]), ['b9.9.9', 'b8.8.8']], B.bandWordOf(chases, ['b9.9.9', 'b8.8.8']));
const many = new Map(Array.from({ length: 10 }, (_, i) => [`b${i}.0.1`, { pos: { x: i, z: i } }]));
add('chaseWordOf', [[...many].map(([id, c]) => [id, c.pos.x, c.pos.z]), ['b1.1.1']], B.bandWordOf(many, ['b1.1.1']));
const words = [
  null, 5, 'x', [], [['b1.2.3', 32768, 32768, 1]], [['b1.2.3', 32768, 16351232, 1], ['b1.2.3', 0, 0, 2]],
  [['b1.2.3', 1.5, 0, 1], ['b12345.2.3', 0, 0, 2], ['b-1.-22.333', 0, 0, 2], ['b1.2', 0, 0, 2], ['b1.2.3', 0, 0, 3], ['b1.2.3', 0, 0]],
  [['b1.2.3', 45875200, -229376, 1], ['b2.2.3', 268435456, 0, 1], ['b3.2.3', -268402688, 0, 1], ['b4.2.3', 5, 'x', 1], ['b5.2.3', 'q', 'r', 2]],
  Array.from({ length: 12 }, (_, i) => [`b${i}.1.1`, 0, 0, 2]),
  [['B1.2.3', 0, 0, 2], ['b1.2.3 ', 0, 0, 2], ['b1.2.1234567890', 0, 0, 2], ['b1.2.123456789', 0, 0, 2], [7, 0, 0, 2]],
];
for (const w of words) add('validBandWord', [w], B.validBandWord(w));
for (const id of ['b1.2.3', 'b1.2', 'x', '', 'b1.2.', 'b-5.6.77', '1.5']) add('bandLifeOf', [id], B.bandLifeOf(id));
for (const id of ['b1.2.3', 'b-1.2.3', 'b5.5.4', 'b6.5.3', 'b10.5.3', 'b700.350.3', 'bx.2.3', 'b1.2.-3', 'b-.2.3', 'b0005.2.3'])
  for (const at of [{ x: 4, y: 6 }, { x: 1400, y: 700 }]) for (const life of [3, 4, 5]) add('bandNearMe', [id, at.x, at.y, life], B.bandNearMe(id, at, life));
console.log(`a_travel_bands: ${write('a_travel_bands.json')} cases`);
