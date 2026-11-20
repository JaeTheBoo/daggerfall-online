// ui/oreMapTip.js oreMapTip against the Rust (its facts here, its lines dfo-ui-marks'), over every climate and region.
import { oreMapTip, oreWord } from '../../../src/ui/oreMapTip.js';
import { VEIN_TABLES, DUNGEON_VEINS, regionSignature, veinTable } from '../../../src/net/nodeLaw.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rnd = mulberry32(41);
const keys = new Set([...Object.values(VEIN_TABLES).flat(), ...DUNGEON_VEINS, 'ore:moonstone']);
for (let r = 0; r <= 70; r++) for (const k of regionSignature(r)?.ores ?? []) keys.add(k);
add('oreWords', [], [...keys].map((k) => [k, oreWord(k)]));
const CLIMATES = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 0, 2.5];
const FACTS = [null, { state: 'confirmed' }, { state: 'disputed' }, { state: 'pending' }];
for (const c of CLIMATES) for (let r = 0; r <= 70; r++) add('veinTable', [c, r], veinTable({ climate: c, region: r, confirmed: true }));
for (const c of CLIMATES)
  for (const region of [...Array.from({ length: 71 }, (_, i) => i), null, 71, 2.5, -1])
    for (const fact of FACTS)
      for (const surveyed of [false, true]) {
        if (rnd() > 0.35 && region !== 70 && region !== 17) continue;
        add('oreMapTip', [c, region, fact?.state ?? null, surveyed], oreMapTip({ climate: c, region, fact, surveyed }));
      }
console.log(`rulese scenes_ore_tip: ${write('scenes_ore_tip.json')} cases`);
