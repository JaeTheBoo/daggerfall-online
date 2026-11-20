// The Elite hall's laying (crates/dfo-loot left::eg_hall::lay, ascent and hall_of): the hero fragments' law halves as the
// hall reads them, halls laid by egHallOf at the laws before the ascent and at the ascent's own (seeds and halls past
// hall-specs.json's, the Brink among them), and whole circles laid by egCircleSpecs.
import { egHallOf, egCircleSpecs, egCirclePlan, egCircleOfHall, egSlotOfHall, egLawSeam } from '../../../src/net/eliteGates/egLaw.js';
import { EG_HERO_FRAGS } from '../../../src/net/eliteGates/egHeroFrags.js';
import { lootCases } from './cases.mjs';

const out = lootCases();
out.add('heroFrags', [], Object.values(EG_HERO_FRAGS));
let st = 0x51ed2701;
const rnd = () => { st = (st + 0x6d2b79f5) >>> 0; let t = st; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const said = (v) => JSON.parse(JSON.stringify(v));
const hall = (seed, h, geo, lw) => {
  egLawSeam(lw);
  const spec = egHallOf(seed, h, geo, lw);
  egLawSeam();
  out.add('spec', [seed, h, geo, lw], said(spec));
};
for (const lw of [6, 7, 8]) {
  for (let k = 0; k < 40; k++) hall(1 + Math.floor(rnd() * 0x7ffffffe), 1 + Math.floor(rnd() * 100), rnd() < 0.4 ? 0 : Math.floor(rnd() * 9), lw);
}
for (const lw of [9, 10]) {
  for (let k = 0; k < 25; k++) hall(1 + Math.floor(rnd() * 0x7ffffffe), 1 + Math.floor(rnd() * 100), rnd() < 0.4 ? 0 : Math.floor(rnd() * 9), lw);
}
// the Brink: the halls whose plan draws it, wherever the seeds hold them
let brinks = 0;
for (let seed = 1; brinks < 12 && seed < 4000; seed++) {
  const h = 1 + ((seed * 37) % 100), lw = brinks % 3 === 0 ? 9 : 10;
  if (egCirclePlan(seed, egCircleOfHall(h), lw)[egSlotOfHall(h) - 1].kind !== 'brink') continue;
  hall(seed, h, Math.floor(rnd() * 9), lw);
  brinks++;
}
for (const [seed, c, geo, lw] of [[5, 2, 0, 10], [77, 9, 4, 10], [4242, 15, 7, 9]]) {
  egLawSeam(lw);
  out.add('circle', [seed, c, geo, lw], said(egCircleSpecs(seed, c, geo, lw)));
  egLawSeam();
}
console.log(`loot hall-lay: ${out.write('hall-lay.json')} cases (${brinks} brinks)`);
