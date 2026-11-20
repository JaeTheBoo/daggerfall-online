// questlines/qlLadders.js against crates/dfo-rulesd/src/systems/questlines/ladders.rs: seeded membership books (the
// guilds, temples, orders, unknown names, expelled ranks, groups that do not match) over the shipped lists' rows,
// with finished quests, levels and the adult setting.
import { ladders, guildOfMembership } from '../../../src/systems/questlines/qlLadders.js';
import { QuestListsManager } from '../../../src/systems/quest/questLists.js';
import { DIVINES, ORDERS } from '../../../src/systems/guild/guildVariants.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { listTable, quiet } from './quest_kit.mjs';

const { add, write } = rulesdCases();
const lists = quiet(() => new QuestListsManager({ readListTable: (n) => listTable(n) }));
const NAMES = [
  'FightersGuild', 'MagesGuild', 'ThievesGuild', 'DarkBrotherhood', 'Bogus', '',
  ...Object.keys(DIVINES).map((d) => `Temple:${d}`), 'Temple:Bogus',
  ...Object.keys(ORDERS).map((o) => `Order:${o}`), 'Order:Bogus',
];
for (const n of NAMES) add('guildOf', [n], guildOfMembership({ guild: n })?.name ?? null);

const GROUPS = [11, 10, 3, 4, 17, 9, 22, 2];
const allNames = [...lists.guilds.values()].flat().map((r) => r.name.toUpperCase());
const rnd = mulberry32(5);
const pick = (a) => a[Math.floor(rnd() * a.length)];
for (let k = 0; k < 120; k++) {
  const book = {};
  const n = 1 + Math.floor(rnd() * 4);
  for (let i = 0; i < n; i++) {
    const guild = pick(NAMES);
    const g = guildOfMembership({ guild });
    const group = g && rnd() < 0.8 ? g.guildGroup : pick(GROUPS);
    book[group] = { guild, rank: Math.floor(rnd() * 12) - 1, lastRankChange: 0, probation: false };
  }
  const history = {};
  for (const nm of allNames) if (rnd() < 0.2) history[nm] = 'won';
  const level = Math.floor(rnd() * 20);
  const adult = rnd() < 0.5;
  const got = ladders({ memberships: book, pools: lists.guilds, history, level, adult });
  add('ladders', [book, Object.keys(history), level, adult], got);
}
console.log(`quest_ladders: ${write('quest_ladders.json')} cases`);
