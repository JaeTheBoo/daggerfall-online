// quest/questStamps.js against crates/dfo-rulesd/src/systems/quest/stamps.rs: the 'legacy' shift, markOwnClock and
// questBlockOnOwnClock over real quest envelopes (getSaveData of vendored quests) with seeded stamps, some marked.
import { shiftQuestStamps, markOwnClock, questBlockOnOwnClock } from '../../../src/systems/quest/questStamps.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { parseQuest, questNames } from './quest_kit.mjs';

const { add, write } = rulesdCases();
const rnd = mulberry32(31);
const KEYS = ['lastWorldTimeSample', 'lastTimePlayed', 'lastSpawnTime', 'guardAnchor', 'questTombstoneTime', 'shelvedAt'];

// Seeded stamps on every own key anywhere in the tree, a start time and journal times.
function seed(n) {
  if (Array.isArray(n)) return n.forEach(seed);
  if (!n || typeof n !== 'object') return;
  for (const k of Object.keys(n)) {
    if (KEYS.includes(k) || k === 'questStartTime') n[k] = rnd() < 0.2 ? 0 : Math.floor(rnd() * 1e8) + (rnd() < 0.1 ? 0.5 : 0);
    else seed(n[k]);
  }
  if (rnd() < 0.15) n.lastTimePlayed = Math.floor(rnd() * 1e7);
}

const envelopes = [];
for (const name of questNames().filter((_, i) => i % 45 === 0)) {
  const p = parseQuest(name);
  if (!p) continue;
  const env = p.quest.getSaveData();
  delete env.messages; // the stamps live elsewhere; the texts only weigh
  seed(env);
  env.activeLogMessages = [{ stepID: 0, messageID: 1010, time: Math.floor(rnd() * 1e6) }, null, 3];
  if (rnd() < 0.3) env.ownSecondsAt = Math.floor(rnd() * 1e8);
  else delete env.ownSecondsAt;
  envelopes.push(env);
}

const deltas = [0, -3600, 0.5, NaN, 86400 * 3];
for (let i = 0; i < envelopes.length; i += 3) {
  const tree = { quests: envelopes.slice(i, i + 3), other: [{ guardAnchor: 5, inner: { ownSecondsAt: 9, shelvedAt: 7 } }] };
  for (const d of deltas) {
    const c = structuredClone(tree);
    add('legacy', [structuredClone(tree), d], shiftQuestStamps(c, d, { own: 'legacy' }));
  }
  const m = structuredClone(tree);
  add('mark', [structuredClone(tree), 7200], markOwnClock(m, 7200));
  const own = Math.floor(rnd() * 1e6) + 0.75,
    world = Math.floor(rnd() * 1e6);
  add('block', [{ quest: tree, classicMinutes: own, worldMinutes: world }], questBlockOnOwnClock({ quest: tree, classicMinutes: own, worldMinutes: world }));
}
const t = { questName: 'X', questStartTime: 5, lastSpawnTime: 9 };
for (const snap of [null, {}, { quest: 5, classicMinutes: 1, worldMinutes: 2 }, { quest: t, classicMinutes: '9', worldMinutes: 2 },
  { quest: [t], classicMinutes: 10, worldMinutes: 2 }, { quest: t, worldMinutes: 2 }, { quest: null, classicMinutes: 1, worldMinutes: 1 }])
  add('block', [snap], questBlockOnOwnClock(snap) ?? null);
add('mark', [t, NaN], markOwnClock(structuredClone(t), NaN));

console.log(`quest_stamps: ${write('quest_stamps.json')} cases`);
