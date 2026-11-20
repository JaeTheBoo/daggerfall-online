// The kit a new character sets out with (crates/dfo-sysb/src/sw/starting_gear.rs): assignStartingGear's DFU part on
// every class, custom, male and female, torches on and off, on seeded rolls (the Rust draws the same mulberry32).
import * as sg from '../../../src/systems/startingGear.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
let seed = 1;
for (const classIndex of [0, 1, 4, 7, 11, 12, 13, 14, 17, 18, -3, 13.7, NaN])
  for (const female of [false, true])
    for (const isCustom of [false, true])
      for (const torches of [false, true]) {
        if (isCustom && classIndex !== 0) continue;
        const s = seed++;
        const entity = { gender: female ? 'female' : 'male', items: [] };
        const added = sg.assignStartingGear(entity, { classIndex, isCustom, rolls: mulberry32(s), torchesFromItems: torches });
        const i = Math.max(0, Math.min(17, classIndex | 0));
        const kit = 3 + (isCustom ? 1 : i === sg.ARCHER_CLASS_INDEX ? 3 : 1) + (torches ? 7 : 0);
        c.add('kit', [s, classIndex, female, isCustom, torches], added.slice(0, kit).map((it) => ({ ...it, equipSlot: undefined })));
      }
console.log(`sysb sw_gear: ${c.write('sw_gear.json')} cases`);
