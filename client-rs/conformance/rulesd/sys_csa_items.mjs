// comeSailAwayItems.js, comeSailAwayHulls.js and peaceWay.js against crates/dfo-rulesd systems::come_sail_away: the
// boat items' names, messages, the weight repair, the shelf's UIDs and variants; the variants' names; her peace way.
import {
  boatItemName, boatItemMessage, repairPartsWeights, mintShelfBoatUids, assignVariantsToShopItems,
} from '../../../src/systems/comeSailAway/comeSailAwayItems.js';
import { VARIANT_NAMES } from '../../../src/systems/comeSailAway/comeSailAwayHulls.js';
import { peaceWayOf } from '../../../src/systems/comeSailAway/peaceWay.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const tryName = (n, h, v) => { try { return boatItemName(n, h, v); } catch { return null; } };
for (const h of [0, 1, 4, 5, -1, 1.5, NaN]) for (const v of [0, 9, 10, 2]) c.add('boatItemName', ['Deed to', h, v], tryName('Deed to', h, v));
for (const [h, v] of [[0, 0], [3, 7], [-1, 2], [2.5, 1]]) c.add('boatItemMessage', [h, v], boatItemMessage(h, v));
c.add('variantNames', [], VARIANT_NAMES);
for (const e of [false, true]) for (const b of [false, true]) for (const a of [false, true]) c.add('peaceWayOf', [e, b, a], peaceWayOf({ enemies: e, boarding: b, aiming: a }));
const lists = [
  [{ templateIndex: 1320, message: 0, weightInKg: 30 }, { templateIndex: 1320, message: 31, weightInKg: 48000 }, { templateIndex: 1321, message: 20 }],
  [{ templateIndex: 1320, message: 41, weightInKg: 120 }, { templateIndex: 1320, message: 91 }, { templateIndex: 1320, message: -12 }, { templateIndex: 1320, message: '21' }],
  [],
];
for (const l of lists) { const w = structuredClone(l); const n = repairPartsWeights(w); c.add('repairPartsWeights', [structuredClone(l)], [n, w]); }
{
  const l = [{ templateIndex: 1320 }, { templateIndex: 1321, UID: 5 }, { templateIndex: 7 }, { templateIndex: 1321, UID: null }];
  let k = 100; const w = mintShelfBoatUids(structuredClone(l), () => k++);
  c.add('mintShelfBoatUids', [l], w);
}
for (let s = 1; s <= 8; s++) {
  const l = [{ templateIndex: 1321, name: 'Deed to' }, { templateIndex: 1320, name: 'Parts of' }, { templateIndex: 3, name: 'x' }, { templateIndex: 1321, name: 'Deed to' }];
  const r = mulberry32(s); const range = (lo, hi) => lo + Math.floor(r() * (hi - lo));
  const w = structuredClone(l); assignVariantsToShopItems(w, range);
  c.add('assignVariants', [l, s], w);
}
console.log(`sys_csa_items: ${c.write('sys_csa_items.json')} cases`);
