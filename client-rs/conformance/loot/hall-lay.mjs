// The Elite hall's laying (crates/dfo-loot left::eg_hall::lay and ascent): the hero fragments' law halves as the hall
// reads them, and halls laid by egHallOf at the laws before the ascent (hall-specs.json holds the ascent's own).
import { egHallOf, egLawSeam } from '../../../src/net/eliteGates/egLaw.js';
import { EG_HERO_FRAGS } from '../../../src/net/eliteGates/egHeroFrags.js';
import { lootCases } from './cases.mjs';

const out = lootCases();
out.add('heroFrags', [], Object.values(EG_HERO_FRAGS));
let st = 0x51ed2701;
const rnd = () => { st = (st + 0x6d2b79f5) >>> 0; let t = st; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
for (const lw of [6, 7, 8]) {
  for (let k = 0; k < 40; k++) {
    const seed = 1 + Math.floor(rnd() * 0x7ffffffe), h = 1 + Math.floor(rnd() * 100), geo = rnd() < 0.4 ? 0 : Math.floor(rnd() * 9);
    egLawSeam(lw);
    const spec = egHallOf(seed, h, geo, lw);
    egLawSeam();
    out.add('spec', [seed, h, geo, lw], JSON.parse(JSON.stringify(spec)));
  }
}
console.log(`loot hall-lay: ${out.write('hall-lay.json')} cases`);
