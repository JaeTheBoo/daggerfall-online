// A town's building set past the Bay (world/urban/townLook.js) against the Rust port:
// conformance/fixtures/wrules/town_look.json. `townClimateAt` reads the land under a pixel; the case records the
// province and the zone the land answered, which the Rust takes as given.
import * as T from '../../../src/world/urban/townLook.js';
import { provinceKeyBeyondBay } from '../../../src/world/tamriel/tamrielLand.js';
import { tamrielBiomeAt } from '../../../src/world/tamriel/tamrielBiomes.js';
import { wrulesCases } from './cases.mjs';

const { add, write } = wrulesCases();

add('tables', [], [
  Object.entries(T.TOWN_LOOK).map(([k, v]) => [k, v.base, v.why]),
  Object.entries(T.TOWN_LOOK_ZONES).map(([k, v]) => [k, v.base, v.why]),
]);
const PROVINCES = [...Object.keys(T.TOWN_LOOK), 'Iliac', '', null];
const ZONES = [...Object.keys(T.TOWN_LOOK_ZONES), 'skyrimPinewood', 'hammerfellCoast', '', null];
for (const p of PROVINCES) for (const z of ZONES) add('townLookBase', [p, z], T.townLookBase(p, z));
const SETTINGS = [
  null,
  { climateType: 300, sky: 5 },
  { climateType: 100 },
  { sky: 5, climateType: 0, zoneClimateType: 9 },
  { sky: 1 },
  { climateType: '300' },
];
for (const s of SETTINGS) for (const b of [0, 100, 300, 400, null]) add('withTownLook', [s, b], T.withTownLook(s, b) ?? null);
// The land past the Bay: negative pixels, x past 999, y past 499, and the Bay's own (no province).
for (const [x, y] of [[-50, 600], [1200, 300], [1500, 800], [2000, 100], [300, 200], [2600, 1400], [-400, -300], [999, 499], [3000, 50], [1800, 1200]])
  for (const s of [{ climateType: 300, sky: 2 }, { climateType: 100 }]) {
    const province = provinceKeyBeyondBay(x, y);
    const zone = tamrielBiomeAt(x, y)?.key ?? null;
    add('townClimateAt', [x, y, s, province, zone], T.townClimateAt(x, y, s));
  }

console.log('town_look.json', write('town_look.json'));
