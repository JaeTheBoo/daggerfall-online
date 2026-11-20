// quest/offerFlow.js against crates/dfo-rulesd/src/systems/quest/offer_flow.rs: seeded scenarios through all four
// doors (social, named, coven, guild) over the shipped quest lists, a stand-in machine and quests whose loads throw,
// fail, lack messages or label themselves; every step, the answer that follows it, and what the flow asked of the host.
import { QuestOfferFlow } from '../../../src/systems/quest/offerFlow.js';
import { QuestListsManager } from '../../../src/systems/quest/questLists.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { listTable, quiet } from './quest_kit.mjs';

const { add, write } = rulesdCases();
const FATES = ['ok', 'ok', 'ok', 'throw', 'null', 'nomsg', 'noaccept', 'norefuse', 'nosource', 'label', 'local'];
const GROUPS = [11, 10, 17, 9, 3, 23, 22, 2, 5, 99];
const SOCIAL = [0, 1, 3, 4, 7, 42];
const DEITIES = ['Akatosh', 'Arkay', 'Kynareth', 'Mara', 'Stendarr', 'Zenithar', 'Julianos', 'Dibella', 'Bogus'];

function scenario(rnd) {
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const fates = {};
  return {
    door: pick(['social', 'named', 'coven', 'guild', 'guild', 'guild']),
    castle: rnd() < 0.3,
    activeQuestor: rnd() < 0.15,
    activeQuest: rnd() < 0.5 ? 'OPENQ' : null,
    rep: Math.floor(rnd() * 80) - 10,
    level: Math.floor(rnd() * 12),
    guildFaction: Math.floor(rnd() * 400),
    listBox: rnd() < 0.4,
    online: rnd() < 0.4,
    rolls: Array.from({ length: 30 }, () => rnd()),
    fateSeed: Math.floor(rnd() * 1e6),
    fates,
    npc: [Math.floor(rnd() * 400), Math.floor(rnd() * 1e5), rnd() < 0.5],
    social: pick(SOCIAL),
    menu: rnd() < 0.5,
    named: pick(['M0B00Y00', 'CUSTOM01', 'NOSUCH', 'K0C00Y04', 'S0000999']),
    namedFaction: Math.floor(rnd() * 400),
    group: pick(GROUPS),
    guild: {
      isMember: rnd() < 0.6,
      rank: Math.floor(rnd() * 10),
      deity: pick(DEITIES),
      reputation: Math.floor(rnd() * 80) - 10,
      byLevel: rnd() < 0.4,
    },
    building: Math.floor(rnd() * 400),
    answer: rnd() < 0.6,
    pickIndex: Math.floor(rnd() * 6) - 1,
  };
}

// A quest's fate is a hash of its name and the scenario's seed, so both sides derive the same without a table.
export function fateOf(name, seed) {
  let h = seed >>> 0;
  for (const ch of name) h = (Math.imul(h ^ ch.charCodeAt(0), 2654435761) + 7) >>> 0;
  return FATES[h % FATES.length];
}

function stepOut(step) {
  if (step == null) return null;
  switch (step.kind) {
    case 'close':
      return ['close', step.reason ?? null, step.quest ? step.quest.questName : null];
    case 'pickQuest':
      return ['pickQuest', step.entries];
    case 'accepted':
    case 'refused':
      return [step.kind, step.popup != null];
    default:
      return [step.kind];
  }
}

function run(s) {
  const log = [];
  const fate = (n) => fateOf(n, s.fateSeed);
  let i = 0;
  const lists = quiet(
    () =>
      new QuestListsManager({
        readListTable: (n) => (n === 'Classic' || n === 'DFU' ? listTable(n) : null),
        rolls: () => s.rolls[i++],
        getQuestSourceLines: (n) => (fate(n) === 'nosource' ? null : ['x']),
        parseQuest: () => null, // replaced below
      }),
  );
  const loadQuest = (qd, factionId, partial = false) => {
    log.push(`load:${qd.name}:${factionId}:${partial}`);
    const f = fate(qd.name);
    if (f === 'nosource') throw new Error(`Quest file ${qd.name} not found.`);
    if (f === 'throw') throw new Error('compile');
    if (f === 'null') return null;
    const msgs = new Set([1000, 1001, 1002]);
    if (f === 'nomsg') msgs.delete(1000);
    if (f === 'noaccept') msgs.delete(1002);
    if (f === 'norefuse') msgs.delete(1001);
    return {
      questName: qd.name,
      uid: qd.name,
      displayName: f === 'label' ? `The ${qd.name}` : null,
      getMessage: (id) => (msgs.has(id) ? { getTextTokens: () => [] } : null),
    };
  };
  lists.loadQuest = loadQuest;
  const machine = {
    deps: {
      getReputation: () => s.rep,
      playerLevel: () => s.level,
      removeQuestInfoTopics: (u) => log.push(`scrub:${u}`),
      removeQuestRumors: () => {},
      removeProgressRumors: () => {},
    },
    isLastNPCClickedAnActiveQuestor: (mcp = null) => {
      if (s.activeQuestor) log.push(`questor:${mcp != null}`);
      return s.activeQuestor;
    },
    lastNPCClickedQuestorOf: () => (s.activeQuest ? { quest: { questName: s.activeQuest } } : null),
    createMessagePrompt: (q, id) => (q.getMessage(id) ? { id } : null),
    startQuestImmediate: (q) => log.push(`start:${q.questName}`),
  };
  const flow = new QuestOfferFlow(machine, lists, {
    isPlayerInsideCastle: () => s.castle,
    removeNpcQuestor: (seed) => log.push(`remove:${seed}`),
    getGuildFactionId: (g) => s.guildFaction + g,
    guildQuestListBox: s.listBox,
    getLocalizedQuestDisplayName: (n) => (fate(n) === 'local' ? `L-${n}` : null),
    sharedClock: s.online ? () => ({}) : undefined,
  });
  const steps = [];
  const guild = {
    isMember: () => s.guild.isMember,
    rank: s.guild.rank,
    deity: s.guild.deity,
    getReputation: () => s.guild.reputation,
    isSatisfyQuestReqByLevel: () => s.guild.byLevel,
  };
  try {
    let step;
    if (s.door === 'social')
      step = flow.offerSocialQuest({ factionID: s.npc[0], nameSeed: s.npc[1], gender: s.npc[2] ? 1 : 0 }, s.social, s.menu);
    else if (s.door === 'named') step = flow.offerNamedQuest(s.named, s.namedFaction);
    else if (s.door === 'coven') step = flow.offerCovenQuest(s.namedFaction, s.rep);
    else step = flow.offerGuildQuest({ guildGroup: s.group, guild, buildingFactionId: s.building });
    steps.push(stepOut(step));
    if (step?.kind === 'gettingQuests') {
      step = step.onClose();
      steps.push(stepOut(step));
      if (step?.kind === 'pickQuest') {
        step = step.onPick(s.pickIndex < 0 ? 99 : s.pickIndex);
        steps.push(stepOut(step));
      }
    }
    if (step?.kind === 'offer') {
      if (flow.offeredQuest?.externalMCP) log.push(`provider:${flow.offeredQuest.questName}`);
      steps.push(stepOut(step.respond(s.answer)));
    }
  } catch (e) {
    steps.push(['throw', String(e?.message ?? e)]);
  }
  return [steps, log, flow.questPool?.length ?? null];
}

const rnd = mulberry32(2024);
for (let k = 0; k < 600; k++) {
  const s = scenario(rnd);
  add('flow', [s], quiet(() => run(s)));
}
for (const n of ['M0B00Y00', 'Q1', '', 'CUSTOM01']) for (const seed of [1, 99, 4242]) add('fate', [n, seed], fateOf(n, seed));
add('prune', [[0, 1, 2, 3, 4], [1, 3]], [0, 2, 3]);

console.log(`quest_offer_flow: ${write('quest_offer_flow.json')} cases`);
