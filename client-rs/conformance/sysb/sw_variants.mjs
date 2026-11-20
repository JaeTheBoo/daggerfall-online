// The world-data variants (crates/dfo-sysb/src/sw/world_data_variants.rs): one script over the module's registry,
// regions past the Bay (61, 70) as well as the Bay's.
import * as w from '../../../src/systems/worldDataVariants.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
w.setNewLocationIndexResolver((region, name) => (name === 'Newtown' ? 42 : name === 'Far' ? 7 : -1));
const steps = [
  ['loc', 17, 5, 'v1'], ['loc', 17, 5, 'v2'], ['loc', 61, 300, 'tes'], ['loc', 17, 5, ''], ['loc', 17, 5, ''], ['newloc', 70, 'Newtown', 'n1'],
  ['newloc', 70, 'Newtown', 'n2'], ['newloc', 3, 'Nowhere', 'x'], ['newloc', 3, 'Far', ''], ['block', 'B1.RMB', 'b', -8], ['block', 'B1.RMB', 'c', 517],
  ['block', 'B2.RMB', '', -8], ['bld', 'B1.RMB', 3, 'h', -8], ['bld', 'B1.RMB', 3, 'k', 517], ['getloc', 517], ['getloc', 4270], ['getloc', 30061],
  ['here', 'B1.RMB'], ['bhere', 'B1.RMB', 3, ''], ['bhere', 'B1.RMB', 3, 'x'], ['getloc', 999], ['here', 'B1.RMB'], ['bhere', 'B1.RMB', 3, ''],
  ['getloc', -3], ['here', 'B1.RMB'], ['last', 17, 5], ['read', 61, 300], ['keys'], ['last', 0, 0], ['keys'], ['any'],
  ['gb', 17, 5, 'B1.RMB'], ['gb', 0, 0, 'B1.RMB'], ['gbl', 17, 5, 'B1.RMB', 3], ['gbl', 1, 1, 'B1.RMB', 3], ['save'],
  ['restore', { newLocationVariants: [517], locationVariants: { 517: 'r', 12: 'q' }, blockVariants: { '-8|Z.RMB': 'z' } }], ['save'], ['getloc', 517],
  ['restore', null], ['restore', { buildingVariants: { '517|Z.RMB|1': 'y' } }], ['bhere', 'Z.RMB', 1, ''], ['clear'], ['save'], ['any'], ['keys'],
];
const out = [];
for (const [k, a, b, d, e] of steps) {
  let r = null;
  if (k === 'loc') r = w.setLocationVariant(a, b, d);
  else if (k === 'newloc') r = w.setNewLocationVariant(a, b, d);
  else if (k === 'block') r = w.setBlockVariant(a, b, d);
  else if (k === 'bld') r = w.setBuildingVariant(a, b, d, e);
  else if (k === 'getloc') r = w.getLocationVariant(a);
  else if (k === 'here') r = w.getBlockVariantHere(a);
  else if (k === 'bhere') r = w.getBuildingVariantHere(a, b, d);
  else if (k === 'last') w.setLastLocationKeyTo(a, b);
  else if (k === 'read') w.noteReadingLocation(a, b);
  else if (k === 'keys') r = [w.lastLocationKeyOf(), w.readingLocationKeyOf()];
  else if (k === 'any') r = w.anyBlockVariant();
  else if (k === 'gb') r = w.getBlockVariant(a, b, d);
  else if (k === 'gbl') r = w.getBuildingVariant(a, b, d, e);
  else if (k === 'save') r = w.getWorldVariationSaveData();
  else if (k === 'restore') w.restoreWorldVariationData(a);
  else if (k === 'clear') w.clearWorldDataVariants();
  out.push(r);
}
c.add('variants', [steps], out);
console.log(`sysb sw_variants: ${c.write('sw_variants.json')} cases`);
