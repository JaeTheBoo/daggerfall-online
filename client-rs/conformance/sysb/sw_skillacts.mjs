// The hall's training as the window asks it (crates/dfo-sysb/src/sw/skill_acts.rs): skillActs.js hallKey,
// hallKeyOf and trainWhy on members and strangers, skills past the cap and sessions too soon; serviceAsk.js paidOf.
import * as sa from '../../../src/systems/skillActs.js';
import { paidOf, lineBox } from '../../../src/systems/serviceAsk.js';
import { GUILDS, activeMemberships, joinGuild, membershipOf, isMember } from '../../../src/systems/guild/guilds.js';
import { permanentSkillValue } from '../../../src/systems/skills.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const v of ['MagesGuild', 'Akatosh', 'Zenithar', 'toString', 'mages', '', 5, null, ['MagesGuild']]) c.add('hallKey', [v], sa.hallKey(v));
for (const g of [{ divine: 'Mara', name: 'Temple' }, { name: 'MagesGuild' }, { divine: '', name: 7 }, {}, null, { divine: 3 }]) c.add('hallKeyOf', [g], sa.hallKeyOf(g));

const skills = Array.from({ length: 35 }, (_, i) => (i * 13) % 80);
const ents = [
  { skills, timeOfLastSkillTraining: 0 },
  { skills, timeOfLastSkillTraining: 1000 },
  { skills: skills.map((v) => v + 30) },
];
const joined = (e, key) => {
  const x = structuredClone(e);
  joinGuild(activeMemberships(x), GUILDS[key], 0);
  return x;
};
const variants = [];
for (const e of ents) {
  variants.push(e);
  for (const key of ['MagesGuild', 'FightersGuild', 'DarkBrotherhood']) variants.push(joined(e, key));
}
for (const e of variants)
  for (const g of ['MagesGuild', 'FightersGuild', 'ThievesGuild', 'DarkBrotherhood', 'Arkay', 'Zenithar', 'nope', 3])
    for (const k of [9, 25, 33, 17, 0, 2.5])
      for (const minutes of [0, 719, 1719, 5000]) {
        const guild = typeof g === 'string' ? GUILDS[g] : null;
        const member = !!guild && isMember(membershipOf(activeMemberships(e), guild));
        const last = e.timeOfLastSkillTraining ?? null;
        c.add('trainWhy', [g, k, member, Number.isInteger(k) ? permanentSkillValue(e, k) : 0, last, minutes], sa.trainWhy(e, g, k, minutes));
      }
for (const out of [{ half: { gold: { c: -50, p: -100 } } }, { half: { gold: { c: -5 } } }, {}, null, { half: { gold: { c: '7', p: null } } }]) c.add('paidOf', [out], paidOf(out));
for (const t of ['Asking...', '']) c.add('lineBox', [t], lineBox(t));
console.log(`sysb sw_skillacts: ${c.write('sw_skillacts.json')} cases`);
