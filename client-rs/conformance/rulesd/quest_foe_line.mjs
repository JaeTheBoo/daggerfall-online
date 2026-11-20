// quest/questFoeLine.js against crates/dfo-rulesd/src/systems/quest/foe_line.rs: questTitleOf over made labels, and
// questFoeLine over every vendored quest's resources with no journal, a journal, and once ended.
import { questFoeLine, QUEST_FOE_PREFIX } from '../../../src/systems/quest/questFoeLine.js';
import { questTitleOf } from '../../../src/ui/quest/questRail.js';
import { rulesdCases } from './cases.mjs';
import { parseQuest, questNames } from './quest_kit.mjs';

const { add, write } = rulesdCases();
add('prefix', [], QUEST_FOE_PREFIX);

const TITLES = [
  null, '', '   ', 'The Assassin', 'Main Quest: The Wayrest Court', 'main quest:', '  The Side Quest - Rats ',
  'Guild Quests | Stolen Ring', 'Daedric questline — Azura', 'MISC-QUEST•Lost', 'Miscellaneous Storyline: x',
  'Holiday story :  Festival', 'Class quest Fighter', 'Racial  –  Quest – Khajiit', 'Thequest: x', 'The  Faction Story: y',
  'the faction quests:z', 'Main Questline - Q', 'Main Quest - Story: s', 'mainquest:t', 'Misc Quest: ', 'Side:Quest',
  'Main - - Quest:  ', ' main\tquest\t:\tTabs', 'Guild Quest; no', 'Main Quest:Main Quest: twice',
];
for (const t of TITLES) add('title', [t], questTitleOf(t));

for (const name of questNames()) {
  const p = parseQuest(name);
  if (!p) continue;
  const { quest } = p;
  const syms = [...quest.resources.keys(), 'nosuch'];
  const out = [];
  for (const stage of ['none', 'log', 'ended']) {
    if (stage === 'log') quest.addLogStep(0, 1010);
    if (stage === 'ended') quest.questComplete = true;
    const behaviour = (s) => ({ machine: { getQuest: () => quest }, questUID: quest.uid, targetSymbol: { name: s } });
    out.push(syms.map((s) => questFoeLine(behaviour(s))));
  }
  add('line', [name, syms], out);
}
add('line', ['', ['x']], [[questFoeLine(null)], [questFoeLine({ machine: { getQuest: () => null } })]]);

console.log(`quest_foe_line: ${write('quest_foe_line.json')} cases`);
