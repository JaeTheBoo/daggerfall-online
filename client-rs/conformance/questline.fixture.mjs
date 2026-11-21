// The questlines layer (src/systems/questlines) over the JS quest engine, for crates/dfo-quest to reproduce:
//   fixtures/questline/run.json   a machine with the layer and the questlines' six actions, the switch on. Each quest
//                                 is started stamped, then driven round by round: a task its sheet binds set, an act
//                                 heard, a tick, the layer's look, each `ask` answered. A line is taken and run on.
//                                 Each round writes a digest of every quest's `ql` state, the look's news, the offers
//                                 and the layer's save; the rolls of gear are written by seed (the item system's).
import { mkdirSync, readFileSync, readdirSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../src/systems/quest/tables.js';
import { resetUid } from '../../src/systems/quest/quest.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { questlineActionTemplates } from '../../src/systems/questlines/qlActions.js';
import { questlineLines } from '../../src/systems/questlines/qlPatches.js';
import { createQuestlines } from '../../src/systems/questlines/qlLayer.js';
import { sheetFor } from '../../src/systems/questlines/qlSheets.js';
import { rewardSeed } from '../../src/systems/questlines/qlRewards.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(here, 'fixtures', 'questline');
mkdirSync(out, { recursive: true });
const read = (p) => readFileSync(join(root, p), 'utf8').replace(/^﻿/, '');
{
  const sources = {};
  for (const f of readdirSync(join(root, 'vendor/dfu-quests/Tables')))
    if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join('vendor/dfu-quests/Tables', f));
  loadQuestTables(sources);
}
const quiet = (fn) => {
  const { warn, log, error } = console;
  console.warn = console.log = console.error = () => {};
  try {
    return fn();
  } finally {
    Object.assign(console, { warn, log, error });
  }
};
function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function drawSite() {
  for (const line of new Error().stack.split('\n').slice(2)) {
    const m = /at (?:[A-Za-z0-9_$]+\.)?([A-Za-z0-9_$<>]+) .*systems\/quest\/([A-Za-z]+)\.js/.exec(line);
    if (m) return `${m[2]}.${m[1]}`;
  }
  return 'other';
}
const canonical = (v) =>
  Array.isArray(v)
    ? `[${v.map(canonical).join(',')}]`
    : v && typeof v === 'object'
      ? `{${Object.keys(v).sort().filter((k) => v[k] !== undefined).map((k) => `${JSON.stringify(k)}:${canonical(v[k])}`).join(',')}}`
      : JSON.stringify(v ?? null);
function digest(v) {
  if (process.env.QUEST_FIXTURE_FULL) return v;
  let h = 0xcbf29ce484222325n;
  for (const b of Buffer.from(canonical(v), 'utf8')) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return `fnv:${h.toString(16).padStart(16, '0')}`;
}
const rle = (sites) => sites.reduce((o, s) => (o.length && o[o.length - 1][0] === s ? o[o.length - 1][1]++ : o.push([s, 1]), o), []);

const SEED = 4242;
const QUESTS = ['QLIT01', 'QLIF01', 'QLBD01', 'QLBD02', 'QLOC01', 'QLTF02', 'N0B40Y07', 'M0B00Y06'];
const LINE = 'introRoad';
const ROUNDS = 14;
const ACTS = ['fish-caught', 'cards-won', 'star-taken', 'herb-gathered'];

const fileOf = (n) =>
  [`vendor/dfu-quests/Quests/${n}.txt`, `src/systems/questlines/quests/${n}.txt`].find((p) => existsSync(join(root, p)));
const sourceOf = (n, on = true) => {
  const f = fileOf(n);
  return f ? questlineLines(n, read(f).split(/\r?\n/), on) : null;
};
/** Every task a sheet binds, in a fixed order: what the rounds set. */
function boundTasks(sheet) {
  const out = new Set();
  const walk = (b) => {
    if (!b || typeof b !== 'object') return;
    for (const k of ['all', 'any']) if (Array.isArray(b[k])) b[k].forEach(walk);
    if (b.not) walk(b.not);
    if (typeof b.task === 'string') out.add(b.task.replace(/^_+|_+$/g, ''));
  };
  for (const o of sheet?.objectives ?? []) [o.open, o.done, o.fail].forEach(walk);
  for (const o of sheet?.outcomes ?? []) walk(o.on);
  return [...out].sort();
}

function scenario() {
  resetUid();
  const clock = { now: 1000 };
  const sites = [];
  const next = mulberry32(SEED);
  const random = Math.random;
  Math.random = () => {
    sites.push(drawSite());
    return next();
  };
  setPref('questlines', true);
  const said = [];
  const asks = [];
  const rolls = {};
  let layer = null;
  const m = new QuestMachine({
    nowSeconds: () => clock.now,
    getQuestSourceLines: sourceOf,
    getReputation: () => 0,
    playerLevel: () => 8,
    showChoice: (q, message, choices, respond) => asks.push({ uid: q.uid, respond }),
    changeReputation: (f, a, p) => said.push(['rep', f, a, !!p]),
    changeLegalRep: (a) => said.push(['legal', a]),
    addGold: (a) => said.push(['gold', a]),
    addHUDText: (t) => said.push(['hud', t]),
    questlinesStamp: (q) => layer.stamp(q),
    questReward: (q, item, resource) => layer.reward(q, item, resource),
    questEnding: (q) => layer.ending(q),
  });
  for (const t of questlineActionTemplates()) m.registerAction(t);
  const skills = new Array(35).fill(10);
  skills[29] = 60;
  layer = createQuestlines({
    machine: m,
    ctx: {
      playerEntity: { level: 8, career: { weaponArmorShieldsBitfield: 0, forbiddenMaterialsFlags: 0 }, skills },
      offerReward: () => {},
      nowSeconds: () => clock.now,
      onQuestlineOffer: (o) => {
        const q = [...m.quests.values()].find((x) => x.questName === o.questName);
        rolls[rewardSeed(q)] = { level: 8, tier: o.tier, pieces: structuredClone(o.pieces) };
      },
    },
  });
  const rounds = [];
  const record = (label, news) =>
    rounds.push({
      label,
      ql: digest([...m.quests.values()].map((q) => [q.uid, q.questName, q.ql ?? null, !!q.questComplete, !!q.questSuccess])),
      news: news.map((n) => ({ uid: n.quest.uid, done: n.done, failed: n.failed, chose: n.chose.map((c) => [c.branch, c.choice]), outcome: n.outcome })),
      offers: digest(layer.offers()),
      layer: digest({ ...layer.snapshot(), offers: undefined }),
      said: digest(said.splice(0)),
    });
  for (const name of QUESTS) {
    const lines = sourceOf(name);
    const q = lines ? quiet(() => m.parseQuestForLists(lines, 0)) : null;
    if (q) quiet(() => m.startQuestImmediate(q));
  }
  record('started', []);
  const take = quiet(() => layer.takeLine(LINE));
  rounds.push({ label: 'take', take: { ok: take.ok, reason: take.reason ?? null } });
  for (let r = 0; r < ROUNDS; r++) {
    quiet(() => {
      let i = 0;
      for (const q of [...m.quests.values()]) {
        if (q.questComplete || q.questTombstoned) continue;
        const tasks = boundTasks(sheetFor(q.questName)).filter((t) => q.tasks.has(t));
        if (tasks.length && (r + i) % 2 === 0) q.startTask({ name: tasks[(r * 3 + i) % tasks.length] });
        i++;
      }
      layer.act(ACTS[r % ACTS.length], 1 + (r % 2));
      m.tick();
    });
    const news = quiet(() => layer.look());
    for (const a of asks.splice(0)) quiet(() => a.respond(r % 2));
    clock.now += 2000;
    record(`round ${r}`, news);
  }
  quiet(() => {
    for (const q of [...m.quests.values()]) if (!q.questComplete && !q.questTombstoned) m.tombstoneQuest(q, { ended: true });
  });
  record('ended', []);
  Math.random = random;
  return { seed: SEED, quests: QUESTS, line: LINE, rounds: ROUNDS, acts: ACTS, draws: rle(sites), rolls, steps: rounds };
}

writeFileSync(join(out, 'run.json'), JSON.stringify(scenario()));
console.log(`questline: ${QUESTS.length} quests, ${ROUNDS} rounds`);
