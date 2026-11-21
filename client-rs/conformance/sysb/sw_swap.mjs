// Changing a class skill (crates/dfo-sysb/src/sw/skill_swap.rs): skillSwap.js on classes with mastered skills, sums
// and purses, online and off, every out/in pair of a few skills.
import * as sw from '../../../src/systems/skillSwap.js';
import { resetGold } from '../../../src/systems/specReset.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const skills = (base) => Array.from({ length: 35 }, (_, i) => base + ((i * 7) % 23));
const career = { name: 'Spellsword', primarySkills: [22, 29, 25], majorSkills: [26, 9, 34], minorSkills: [14, 24, 1, 2, 6, 5] };
const ents = [
  { isPlayer: true, _online: true, level: 12, career, skills: skills(40), masteredSkills: [29], startingLevelUpSkillSum: 200, currentLevelUpSkillSum: 330, goldPieces: 250000 },
  { isPlayer: true, level: 30, career, skills: skills(90), masteredSkills: [22, 26], startingLevelUpSkillSum: 300, currentLevelUpSkillSum: 560, goldPieces: 150000 },
  { isPlayer: true, _online: true, level: 5, career, skills: skills(20), startingLevelUpSkillSum: 100, currentLevelUpSkillSum: 120, goldPieces: 5000 },
  { isPlayer: true, _online: true, level: 60, career, skills: skills(150), masteredSkills: [29, 25, 34], startingLevelUpSkillSum: 250, currentLevelUpSkillSum: 900, goldPieces: 100000 },
  { isPlayer: true, level: 3, skills: skills(30), goldPieces: 999999 },
  { isPlayer: true, _online: true, level: 8, career, skills: skills(35), startingLevelUpSkillSum: 'x', currentLevelUpSkillSum: 150, goldPieces: 300000 },
];
const lists = (cr) => (cr ? [cr.primarySkills, cr.majorSkills, cr.minorSkills, cr.swapped === true] : null);
const PICK = [22, 29, 26, 34, 14, 1, 0, 3, 18, 30];
ents.forEach((e, n) => {
  c.add('choices', [e], [sw.swapOutChoices(e), sw.swapInChoices(e), PICK.map((o) => sw.swapTradeChoices(e, o))]);
  for (const out of PICK)
    for (const inn of PICK) {
      const have = resetGold(e);
      const copy = structuredClone(e);
      const done = sw.swapSkill(copy, out, inn);
      c.add('swap', [n, e, out, inn, have], [
        sw.skillSwapRefusal(e, out, inn),
        e.career && n !== 5 ? sw.swapShortfall(e, out, inn) : null,
        lists(sw.swappedCareer(e, out, inn)),
        done.ok,
        done.text,
        done.ok ? [lists(copy.career), copy.startingLevelUpSkillSum, copy.currentLevelUpSkillSum] : null,
      ]);
    }
});
for (const [online, start, held, now] of [[true, 200, 330, 400], [true, 0, 100, 140], [false, 200, 330, 400], [true, 200, 330, 330], [true, 600, 700, 900], [true, 200, 330, 1e6], [true, NaN, 1, 2]])
  c.add('startAfterRise', [online, start, held, now], sw.startAfterRise({ _online: online, startingLevelUpSkillSum: start }, held, now));
console.log(`sysb sw_swap: ${c.write('sw_swap.json')} cases`);
