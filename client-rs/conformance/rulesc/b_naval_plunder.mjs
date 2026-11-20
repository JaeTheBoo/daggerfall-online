// What a taken ship gives (systems/naval/navalPlunder.js) against the Rust port.
import * as P from '../../../src/systems/naval/navalPlunder.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
add('LOT_KEYS', [], P.LOT_KEYS);
const CLASSES = [
  { faction: 'pirate', cargo: 3, hullHp: 900, hull: 2 }, { faction: 'merchant', cargo: 4, hullHp: 400, hull: 1, flagship: true },
  { faction: 'navy', cargo: 2, hullHp: 2600, hull: 3, legend: true }, { faction: 'navy', cargo: 9, hullHp: 30, hull: 0 },
  { faction: 'fisher', cargo: 0, fisher: true, hullHp: 50, hull: 4 }, { cargo: 1.7, hull: 'x' }, { faction: 'pirate', cargo: 2, legend: 1, hullHp: 1e5, hull: 7 }, {},
];
for (const cls of CLASSES) {
  add('strongboxesOf', [cls], P.strongboxesOf(cls));
  for (const sb of [false, true]) add('holdTier', [cls, sb], P.holdTier(cls, sb));
  add('salvageOf', [cls], P.salvageOf(cls));
  for (const seed of [0, 1, 99, 16413, -7, 4294967295, 123456789, 2.5]) {
    add('holdKeys', [cls, seed], P.holdKeys(cls, seed));
    add('flotsamKeys', [cls, seed], P.flotsamKeys(cls, seed));
    add('drawHold', [cls, seed], P.drawHold(cls, seed, (k, t) => (k === 'Q' ? [] : [`${k}${t}`, k])));
  }
}
add('salvageOf', [null], P.salvageOf(null));
for (const h of [0, 1, 2, 3, 4, 5]) add('prizeDeedValue', [h], P.prizeDeedValue(h) ?? null);
const MINES = [
  { hull: 100, maxHull: 400, sail: 50, maxSail: 50, crew: 3, maxCrew: 12 }, { hull: 400, maxHull: 400, sail: 10, maxSail: 77, crew: 12, maxCrew: 12 },
  { hull: 399.6, maxHull: 400, sail: 77, maxSail: 77, crew: 0, maxCrew: 0 }, { hull: 0, maxHull: 33, sail: 0, maxSail: 21, crew: 11, maxCrew: 12 },
];
const GUNS = [{}, { guns: false }, { loaded: true }, { loaded: true, barrelGuns: true, barrels: 1, barrelStock: 3 }, { loaded: true, barrelGuns: true, barrels: 3, barrelStock: 3 }, { barrelGuns: true, barrelStock: 2 }];
for (const choice of [...P.CHOICES, 'flee'])
  for (const mine of MINES)
    for (const notoriety of [0, 5, 40, -3]) {
      add('choiceEffect', [choice, mine, 4, notoriety], P.choiceEffect(choice, mine, { barrelStock: 4, notoriety }));
      for (const g of GUNS) for (const [lawful, crown] of [[true, 'Wayrest'], [false, '']])
        add('choiceOffer', [choice, mine, g, notoriety, lawful, crown], P.choiceOffer(choice, mine, g, { notoriety, lawful, crown }));
    }
// seaSpoils.js: a sea place's band and the source its pile rolls as.
const S = await import('../../../src/systems/sea/seaSpoils.js');
const LOCS = [null, { ether: true }, { ether: false, mapTableData: { longitude: 128 * 100, latitude: 128 * 5000 } }];
for (const px of [64, 2000, 7000, 7900, 8100, 8200, 1400]) for (const py of [-5185, -2700, 700])
  for (const wildRing of [0, 2]) LOCS.push({ ether: true, wildRing, mapTableData: { longitude: px * 128 + 37, latitude: (499 - py) * 128 + 5 } });
for (const loc of LOCS) add('seaPlace', [loc], [S.seaPlaceBand(loc), S.seaPileSource(loc)]);
const A = await import('../../../src/systems/aetheric.js');
for (const src of ['legend', 'vault', 'ruin', 'fleet', 'storm', 'x', 'toString']) for (const b of ['shallows', 'reaches', 'deep', 'abyss', 'hasOwnProperty'])
  add('elthericChance', [src, b], A.elthericChance(src, b));
console.log('b_naval_plunder', write('b_naval_plunder.json'));
