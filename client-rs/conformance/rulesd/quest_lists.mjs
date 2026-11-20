// quest/questLists.js against crates/dfo-rulesd/src/systems/quest/quest_lists.rs: the shipped lists plus registered
// mod lists (good, malformed, missing, unknown groups), the catalog lookup, the guild and social pools over a sweep of
// status, reputation, rank and level, the pool draw with loads that throw or answer nothing, and the one-time record.
import { QuestListsManager, registerQuestList, _resetQuestLists } from '../../../src/systems/quest/questLists.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { listTable, quiet } from './quest_kit.mjs';

const { add, write } = rulesdCases();

const SCHEMA = 'schema: *name, group, membership, minReq, flag, notes';
const MODS = {
  ModGood: [
    SCHEMA,
    'MODA, FightersGuild, M, 0, 1, one time',
    'MODB, FightersGuild, M, 2, X, adult',
    'MODC, Commoners, F, 3, 0, female only',
    'MODD, Commoners, M, 20, X, adult male',
    'MODE, HolyOrder, K, 0, 1, Kynareth',
    'MODF, InitAtGameStart, N, 0, 0, at start',
    'MODG, NoSuchGroup, N, 0, 0, dropped',
    'MODH, Bards, N, 0, 0, placeholder guild',
    'MODI, SGroup5, N, 1, 0, placeholder social',
    'MODJ, FightersGuild, M, x, 0, bad minReq skipped',
    'MODK, FightersGuild, M, 99999999999, 0, past int32 skipped',
    'MODL, Commoners, , 0, , empty columns',
  ].join('\r\n'),
  ModBadRow: [SCHEMA, 'BAD1, FightersGuild, M, 0, 0, fine', 'BAD2, FightersGuild, M, 0'].join('\n'),
  ModNoKey: ['schema: name, group, membership, minReq, flag, notes', 'NK1, FightersGuild, M, 0, 0, x'].join('\n'),
  ModNoFlag: ['schema: *name, group, membership, minReq', 'NF1, FightersGuild, M, 0'].join('\n'),
};
const REGISTERED = ['ModGood', 'ModBadRow', 'ModMissing', 'ModNoKey', 'ModNoFlag'];

function manager(nudity, registered = REGISTERED) {
  _resetQuestLists();
  for (const n of registered) registerQuestList(n);
  const readListTable = (name) => (name === 'Classic' || name === 'DFU' ? listTable(name) : (MODS[name] ?? null));
  return quiet(() => new QuestListsManager({ readListTable, playerNudity: nudity }));
}

const rowOf = (q) => [q.name, q.group, q.membership ?? null, q.minReq, q.oneTime, q.adult];
const dump = (m) => ({
  guilds: [...m.guilds].map(([g, l]) => [g, l.map(rowOf)]),
  social: [...m.social].map(([g, l]) => [g, l.map(rowOf)]),
  init: m.init.map(rowOf),
});

add('load', [[], {}], dump(manager(false, [])));
add('load', [REGISTERED, MODS], dump(manager(false)));

const m = manager(false);
const names = ['MODA', 'MODF', 'MODI', 'M0C00Y11', 'CUSTOM01', 'BAD1', 'NOSUCH', ''];
for (const g of m.guilds.values()) names.push(g[g.length - 1].name);
for (const g of m.social.values()) names.push(g[0].name);
for (const n of names) {
  const meta = m.findQuestMeta(n);
  add('meta', [n], meta && [meta.scope, meta.group ?? -1, meta.quest.name]);
}

// ---- the pools ----
const STATUSES = ['N', 'M', 'P', 'T', 'A', 'D', 'J', 'K', 'R', 'S', 'Z', 'Q'];
const GUILDS = [...m.guilds.keys(), 7, 99];
const REPS = [-5, 0, 9, 10, 15, 30, 40, 70];
const RANKS = [-1, 0, 1, 2, 5, 9];
for (const nudity of [false, true]) {
  const mm = manager(nudity);
  for (const g of GUILDS)
    for (const s of STATUSES) {
      const out = [];
      for (const rep of REPS)
        for (const rank of RANKS) {
          const pool = mm.getGuildQuestPool(g, s, 0, rep, rank);
          out.push(pool && pool.map((q) => q.name).join(' '));
        }
      add('guildPool', [nudity, g, s, REPS, RANKS], out);
    }
  const LEVELS = [0, 1, 3, 9, 20];
  for (const g of [...mm.social.keys(), 9, 42])
    for (const gender of ['male', 'female']) {
      const out = [];
      for (const rep of REPS)
        for (const level of LEVELS) {
          let pool = null;
          mm.selectQuest = (p) => p; // the pool itself, before the draw
          pool = mm.getSocialQuest(g, 0, gender, rep, level);
          out.push(pool && pool.map((q) => q.name).join(' '));
        }
      add('socialPool', [nudity, g, gender === 'female', REPS, LEVELS], out);
    }
}

// ---- the draw ----
const rnd = mulberry32(11);
for (let k = 0; k < 40; k++) {
  const size = k % 9;
  const pool = Array.from({ length: size }, (_, i) => ({ name: `Q${i}`, oneTime: i % 3 === 0 }));
  const fate = {};
  for (const q of pool) {
    const r = rnd();
    fate[q.name] = r < 0.35 ? 'throw' : r < 0.45 ? 'null' : 'ok';
  }
  const rolls = Array.from({ length: size + 1 }, () => rnd());
  let i = 0;
  const loads = [];
  const sm = quiet(() => new QuestListsManager({ readListTable: () => null, rolls: () => rolls[i++] }));
  sm.loadQuest = (q) => {
    loads.push(q.name);
    if (fate[q.name] === 'throw') throw new Error('no');
    return fate[q.name] === 'null' ? null : { name: q.name };
  };
  const got = quiet(() => sm.selectQuest(size === 8 ? null : pool, 0));
  add('select', [size === 8 ? null : pool.map((q) => q.name), fate, rolls], [got?.name ?? null, loads]);
}

// ---- the one-time record ----
const ops = [
  ['has', 'MODA'],
  ['note', 'MODA', true],
  ['has', 'MODA'],
  ['pool', 11, 'M', 0, 0],
  ['note', 'MODA', true],
  ['note', 'MODX', false],
  ['has', 'MODA'],
  ['pool', 11, 'M', 0, 0],
  ['mark', 'MODE'],
  ['mark', 'MODE'],
  ['pool', 17, 'K', 0, 0],
  ['has', 'MODE'],
  ['has', 'MODX'],
];
for (const fresh of [true, false]) {
  const om = manager(false);
  if (!fresh) om.markOneTimeAccepted('MODZ');
  const out = ops.map(([op, a, b, c, d]) => {
    if (op === 'has') return om.hasAcceptedOneTime(a);
    if (op === 'note') return om.noteQuestStarted({ questName: a, oneTime: b }) ?? null;
    if (op === 'mark') return om.markOneTimeAccepted(a) ?? null;
    return om.getGuildQuestPool(a, b, 0, c, d).map((q) => q.name).join(' ');
  });
  add('oneTime', [fresh, ops], [out, om.oneTimeQuestsAccepted]);
}
_resetQuestLists();

console.log(`quest_lists: ${write('quest_lists.json')} cases`);
