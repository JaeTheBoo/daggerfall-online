// quest/noAsksAgain.js against crates/dfo-rulesd/src/systems/quest/no_asks_again.rs: every vendored quest's action
// names (namesOf), its prompts' verdicts unstamped and stamped (the sheet's tasks), and askAgain over seeded task and
// action states - the clears it makes and the prompts it re-arms.
import { namesOf, promptsThatAskAgain, askAgain, sheetReadTasks } from '../../../src/systems/quest/noAsksAgain.js';
import { QL_STAMP } from '../../../src/systems/questlines/qlState.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { parseQuest, questNames } from './quest_kit.mjs';

const { add, write } = rulesdCases();
const rnd = mulberry32(99);

for (const name of questNames()) {
  for (const stamped of [false, true]) {
    const p = parseQuest(name);
    if (!p) continue;
    const { quest } = p;
    if (stamped) quest.ql = { stamp: QL_STAMP };
    if (!stamped) {
      const names = [...quest.tasks.values()].map((t) => t.actions.map((a) => namesOf(a)));
      add('names', [name], names);
    }
    add('sheet', [name, stamped], [...sheetReadTasks(quest)].sort());
    const verdicts = promptsThatAskAgain(quest).map((v) => [v.task.symbol.name, v.task.actions.indexOf(v.prompt), v.no.symbol.name, v.clears]);
    add('verdicts', [name, stamped], verdicts);
    const hasPrompt = [...quest.tasks.values()].some((t) => t.actions.some((a) => a.typeName === 'Prompt'));
    if (!hasPrompt) continue;
    const tries = verdicts.length ? 40 : 2;
    for (let k = 0; k < tries; k++) {
      const pq = parseQuest(name).quest;
      if (stamped) pq.ql = { stamp: QL_STAMP };
      const state = { set: [], done: [] };
      for (const t of pq.tasks.values()) {
        if (rnd() < 0.5) {
          t.triggered = true;
          state.set.push(t.symbol.name);
        }
        t.actions.forEach((a, i) => {
          a.isComplete = rnd() < 0.6;
          if (a.isComplete) state.done.push([t.symbol.name, i]);
        });
      }
      const log = [];
      for (const t of pq.tasks.values()) {
        const orig = t.clear.bind(t);
        t.clear = () => {
          log.push(t.symbol.name);
          orig();
        };
      }
      const before = [...pq.tasks.values()].flatMap((t) => t.actions.map((a, i) => [t.symbol.name, i, a.isComplete]));
      const n = askAgain(pq);
      const flipped = [];
      let j = 0;
      for (const t of pq.tasks.values())
        t.actions.forEach((a, i) => {
          // a task's clear rearms its other actions itself (the host's); a Prompt never rearms, so only the law flips one
          if (before[j++][2] && !a.isComplete && a.typeName === 'Prompt') flipped.push([t.symbol.name, i]);
        });
      add('ask', [name, stamped, state], [n, log, flipped]);
    }
  }
}
console.log(`quest_no_asks_again: ${write('quest_no_asks_again.json')} cases`);
