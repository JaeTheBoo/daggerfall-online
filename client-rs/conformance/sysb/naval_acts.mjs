// The sea acts' readers (crates/dfo-sysb/src/naval/sea_acts.rs, sea_tasks.rs, sea_fight.rs).
import { jobParts, yardChartsOf, yardJobsOf } from '../../../src/systems/naval/seaActs.js';
import { seaTasksOf, seaTaskOf } from '../../../src/systems/naval/seaTasks.js';
import { seaFightsOf, fightRowOf, seaStarHeld, HARM_MOST, HARM_LEAST } from '../../../src/systems/naval/seaFight.js';
import { CAPTAIN_STATS } from '../../../src/systems/naval/captainTree.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const id of ['207,213:523:1', '1500,-300:9000:12', 'x', '', ':', 'a:b', '5,5:: ', '1,1:0x10:2', '1,2:3:4:5']) c.add('jobParts', [id], jobParts(id));
for (const k of [...CAPTAIN_STATS, 'nope']) for (const v of [-1, -0.1, 0, 0.05, 0.5, 2, 9, NaN, Infinity, '0.2'])
  c.add('seaStarHeld', [k, typeof v === 'string' ? Number(v) : v], seaStarHeld(k, v));
c.add('harm', [], [HARM_MOST, HARM_LEAST]);
const ents = [null, {}, { yardCharts: [[5, 0], [9, 1, 'x']], yardJobs: [['a:1:0', '1,1', 50, 0], ['b']] },
  { seaFights: { f: [[11, 2, 300, 50, 10, 0, 4, 5, 0, 1, 0, 3], [12, 0]], g: [[0, 1, 2, 3]], l: [[1, 400]], c: [['t1', 0, 100, 1, 0, 0, 2, 999, 4, 1, -1, 3, [11]], ['t2', 1, 50, 2, 1, 2, 0, 5, 0, 0, 0, 0, []]] } }];
for (const e of ents) {
  c.add('yardChartsOf', [e], yardChartsOf(e));
  c.add('yardJobsOf', [e], yardJobsOf(e));
  c.add('seaTasksOf', [e], seaTasksOf(e));
  c.add('seaTaskOf', [e, 't2'], seaTaskOf(e, 't2'));
  c.add('seaFightsOf', [e], seaFightsOf(e));
  c.add('fightRowOf', [e, 12], fightRowOf(e, 12));
}
console.log(`sysb naval_acts: ${c.write('naval_acts.json')} cases`);
