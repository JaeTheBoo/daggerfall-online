// travel/travelPaths.js against crates/dfo-rulesc/src/systems/travel/paths.rs: fixtures/rulesc/a_travel_paths.json.
import * as P from '../../../src/systems/travel/travelPaths.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const r = mulberry32(3);
add('consts', [], [P.N, P.NE, P.E, P.SE, P.S, P.SW, P.W, P.NW, P.MP_WORLD_UNITS, P.HALF_MP_WORLD_UNITS, P.T_SIZE, P.P_SIZE, P.MID_LO, P.MID_HI, P.ANG_UNIT, P.LOC_PAUSE_OFF, P.LOC_PAUSE_NEAR, P.LOC_PAUSE_ENTER, P.MAX_CIRCUMNAVIGATION_ACCEL, P.sameCompass()]);
for (const [x, y] of [[0, 0], [10, 20], [1400, 700], [-5, -9], [999, 499]]) add('mapPixelWorldOrigin', [x, y], P.mapPixelWorldOrigin(x, y));
const yaws = [0, -0, 22.5, 22.6, 67.5, 67.4, 45, 90, 112.5, 112.6, 135, 157.5, 180, 202.5, 225, 247.5, 270, 292.5, 315, 337.5, 337.4, 359.9, 360, 400, -10, -370, NaN];
for (const y of yaws) for (const inv of [false, true]) add('normalisedYaw', [y, inv], P.normalisedYaw(y, inv));
for (const y of yaws) add('directionOfYaw', [y], P.directionOfYaw(y));
for (const d of [0, 1, 2, 4, 8, 16, 32, 64, 128, 3, 256, -1, 1.5]) add('targetPixel', [d, 1400, 700], P.targetPixel(d, 1400, 700));
for (const n of [0, 1, 255, 256, 257, -1, 170, 3.9]) add('countSetBits', [n], P.countSetBits(n));
for (let i = 0; i < 300; i++) {
  const data = i < 10 ? [0, 255, 256, 128, 1, 3, 0x81, 0x18, 0x42, 0x24][i] : Math.floor(r() * 256);
  const x = [16128, 16640, 16384, 0, 32768][i % 5] + (i % 3 === 0 ? 0 : (r() - 0.5) * 2000), z = i % 7 === 0 ? x : r() * 32768;
  add('playerOnPath', [data, x, z], P.playerOnPath(data, x, z));
  add('playerOnPathAt', [data, x + 32768 * 3, z + 32768 * 490, 3, 9], P.playerOnPathAt(data, x + 32768 * 3, z + 32768 * 490, 3, 9));
  const pd = [0, 1, 2, 4, 8, 16, 32, 64, 128][i % 9], fd = [0, 1, 2, 4, 8, 16, 32, 64, 128, 3][Math.floor(r() * 10)];
  add('nextPathDirection', [data, pd, fd], P.nextPathDirection(data, pd, fd));
}
console.log(`a_travel_paths: ${write('a_travel_paths.json')} cases`);
