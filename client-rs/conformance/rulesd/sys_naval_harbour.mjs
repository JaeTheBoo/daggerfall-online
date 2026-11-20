// harbourBook.js against crates/dfo-rulesd systems::naval::harbour_book: the ring's reach, the town order, and a
// town's readiness over a stand-in world (built where a hash says so; the frame hands the rect's corners straight).
import { portRingReach, HARBOUR_TOWN_ORDER, harbourOf } from '../../../src/systems/naval/harbourBook.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
c.add('order', [], HARBOUR_TOWN_ORDER.map((p) => [...p]));
const r = mulberry32(8);
const built = (x, z) => (Math.floor(x / 300) * 7 + Math.floor(z / 250) * 3) % 11 !== 0;
const loc = { exterior: { exteriorData: { width: 1, height: 1, blockNames: ['A'] } }, mapTableData: {}, name: 'x' };
for (let n = 0; n < 60; n++) {
  const x = r() * 8000 - 4000, z = r() * 8000 - 4000, w = r() * 1500, d = r() * 1500;
  const rect = { minX: x, maxX: x + w, minZ: z, maxZ: z + d };
  c.add('reach', [rect], portRingReach(rect));
  let call = 0;
  const state = { localFromWorld: () => (call++ % 2 ? [rect.maxX, rect.maxZ] : [rect.minX, rect.minZ]), compensation: [0, 0, 0], mapOrigin: { x: 0, y: 0 } };
  const h = harbourOf({ loc, x: 0, y: 0, id: n }, { state, built, woods: null });
  for (const reach of [0, 420, 1300.5, n === 3 ? -5000 : 10]) c.add('ready', [rect, reach], h.ready(reach));
}
console.log(`sys_naval_harbour: ${c.write('sys_naval_harbour.json')} cases`);
