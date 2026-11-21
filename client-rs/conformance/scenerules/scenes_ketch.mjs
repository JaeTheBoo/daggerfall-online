// The ketch's scene rules (crates/dfo-scenerules/src/scenes/ketch.rs).
import { ketchPressSpot } from '../../../src/scenes/ketch/ketchClient.js';
import { ketchStationPixel, ketchStationNear } from '../../../src/scenes/ketch/ketchStations.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const cl = { lo: [[3, 1.5, 0, -2], [7, -4, 1, 9]] };
for (const pre of ['kt:cr:', 'kt:bc:', 'kt:sk:', 'kt:rs:', 'kt:lo:', 'kt:zz:', 'xx:']) for (const n of ['0', '1', '3', '6', '7', '', ' 2', '1.5', 'x', '-1', '0x1', '\uFEFF1', '\u00851', '1e0', '-0'])
  for (const w of [null, cl]) c.add('ketchPressSpot', [pre + n, w], ketchPressSpot(pre + n, w));
c.add('ketchPressSpot', ['kt:cr', null], ketchPressSpot('kt:cr', null));
// no arena places stand in this process: past the Bay a station answers none
for (const th of [-1, 0, 1, 2, 3, 5, 8, 9, 1.5]) {
  const s = ketchStationPixel(th);
  c.add('ketchStationPixel', [th], s);
  for (const [px, py] of [[207, 213], [224, 230], [225, 213], [397, 360], [NaN, 0], [190, 196]]) c.add('ketchStationNear', [s, px, py], ketchStationNear(th, px, py));
}
console.log(`scenerules scenes_ketch: ${c.write('scenes_ketch.json')} cases`);
