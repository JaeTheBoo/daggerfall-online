// The stock classes as DFO revises them (crates/dfo-sysb/src/sw/stock_classes.rs): stockClasses.js. The revisions
// are data, written from the JS (data/stock-classes.json); the cases revise careers and TEXT.RSC-shaped rows.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import * as sc from '../../../src/systems/stockClasses.js';
import { ARMOR_BITS, ARMOR_BITS_SHIFT } from '../../../src/systems/specialAdvantages.js';
import { sysbCases } from './cases.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const data = {
  shift: ARMOR_BITS_SHIFT,
  revisions: sc.STOCK_CLASS_REVISIONS.map((r) => [r.name, r.primary, r.major, r.minor, r.forbiddenArmor ? r.forbiddenArmor.reduce((m, k) => m | ARMOR_BITS[k], 0) : null]),
};
writeFileSync(join(here, '../../crates/dfo-sysb/data/stock-classes.json'), JSON.stringify(data));

const c = sysbCases();
const career = { name: 'X', primarySkills: [1, 2, 3], majorSkills: [4, 5, 6], minorSkills: [7], weaponArmorShieldsBitfield: 0xffff, hp: 9 };
for (const i of [-1, 0, 1, 5, 13, 17, 18, 2.5]) {
  c.add('reviseStockCareer', [i, career], sc.reviseStockCareer(i, career));
  c.add('reviseStockCareer', [i, null], sc.reviseStockCareer(i, null));
  c.add('reviseStockCareer', [i, { weaponArmorShieldsBitfield: 0 }], sc.reviseStockCareer(i, { weaponArmorShieldsBitfield: 0 }));
}
const rowsets = [
  [{ text: 'The Mage is a scholar.' }, { text: 'The skills most important to a Mage are:' }, { text: 'Destruction, X,' }, { text: 'Do you wish to be a Mage?' }],
  [{ text: 'A long first row that is the widest of all the rows here, so wide.' }, { text: 'heavily:' }, { text: 'old' }, { text: 'old2' }, { text: 'Do you wish?', f: 1 }],
  [{ text: 'no anchor' }, { text: 'Do you wish: yes' }],
  [{ text: 'a' }],
  [],
  null,
  [{ text: 5 }, { text: 'x: y' }, { text: 'q' }],
];
for (const i of [0, 4, 11, 17, 18])
  for (const rows of rowsets) {
    const quiet = console.warn;
    console.warn = () => {};
    c.add('reviseClassDescription', [i, rows], sc.reviseClassDescription(i, rows));
    console.warn = quiet;
  }
for (const r of sc.STOCK_CLASS_REVISIONS) c.add('isWholeRevision', [r.name], [sc.isWholeRevision(r), sc.revisionSkills(r)]);
console.log(`sysb sw_stockcls: ${c.write('sw_stockcls.json')} cases`);
