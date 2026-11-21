// The custom class's picks onto its career (specialAdvantages.js parseCareerData) and a class document loaded into
// the open builder (chargen.js ChargenFlow.customImport over customClass.js parseCustomClassDoc).
import { rulessCases, mulberry32 } from './cases.mjs';

const { parseCareerData, ADVANTAGE_KEYS, DISADVANTAGE_KEYS, secondaryListFor } = await import('../../../src/systems/specialAdvantages.js');
const { buildCustomCareer, customClassDoc } = await import('../../../src/systems/customClass.js');
const { ChargenFlow } = await import('../../../src/ui/chargen.js');

const { add, write } = rulessCases();
const r = mulberry32(31);
const pick = (a) => a[Math.floor(r() * a.length)];
const KEYS = [...ADVANTAGE_KEYS, ...DISADVANTAGE_KEYS, 'notAPick'];
const STATS = { strength: 50, intelligence: 60, willpower: 40, agility: 55, endurance: 45, personality: 50, speed: 50, luck: 50 };

for (let i = 0; i < 160; i++) {
  const list = Array.from({ length: Math.floor(r() * 6) }, () => {
    const primary = pick(KEYS);
    const sec = secondaryListFor(primary);
    return { primary, secondary: sec && r() < 0.9 ? pick(sec) : pick(['', 'nonsense']) };
  });
  const base = buildCustomCareer({ name: 'Made', hp: 12, skills: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], stats: STATS, points: 3 });
  if (i % 5 === 0) delete base.attackModifierFlags;
  if (i % 7 === 0) base.abilityFlagsAndSpellPointsBitfield = -1;
  const before = JSON.parse(JSON.stringify(base));
  parseCareerData(base, list);
  add('parseCareerData', [before, list], base);
}

// a document into the builder: its fields, the pool it leaves and the reputation points
const flow = new ChargenFlow([], () => 0.5);
add('customImport', [null], flow.customImport({}));
for (let i = 0; i < 30; i++) {
  flow._enterCustomClass();
  const adv = Array.from({ length: Math.floor(r() * 3) }, () => ({ primary: 'acuteHearing', secondary: '', difficulty: 2 }));
  const doc = customClassDoc({
    className: `${'Long'.repeat(i % 12)}Name${i}`, hp: 4 + (i % 27), skills: Array.from({ length: 12 }, (_, k) => (k * 3 + i) % 35),
    stats: Object.fromEntries(Object.keys(STATS).map((k, j) => [k, 10 + ((i * 7 + j * 11) % 66)])),
    reps: { merchants: i % 3, peasants: -(i % 4) || 0, scholars: 0, nobility: i % 2, underworld: 0 }, advantages: adv, disadvantages: [],
  });
  const input = i % 6 === 5 ? { ...doc, format: 'other' } : doc;
  const res = flow.customImport(input);
  const c = flow.custom;
  add('customImport', [input], [res, { className: c.className, hp: c.hp, skills: c.skills, stats: c.stats, statPool: c.statPool, reps: c.reps, repPoints: c.repPoints ?? null, advantages: c.advantages, advantageAdjust: c.advantageAdjust, disadvantageAdjust: c.disadvantageAdjust }]);
}
console.log(`dfo-ruless d_career: ${write('d_career.json')} cases`);
