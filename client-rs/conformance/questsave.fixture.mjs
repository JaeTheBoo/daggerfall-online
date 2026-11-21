// Quest saves and the machine's lifecycle, through the JS quest engine, for crates/dfo-quest to reproduce:
//   fixtures/questsave/runs.json      each vendored quest (and quest.fixture's probe): the machine's save envelope
//                                     (QuestMachine.getSaveData) at four points of quest.fixture's scripted run, then the
//                                     save taken after the clicks restored on a fresh machine (JSON in between, as a save
//                                     file is), saved again at once, and run on to its end in step with the JS
//   fixtures/questsave/items.json     each quest's minted items as the item system made them (the world's, given to Rust)
//   fixtures/questsave/full.json      a few saves in full, for the Rust side to restore the JS's own JSON
//   fixtures/questsave/machine.json   the machine's own lifecycle, tick by tick: owed starts and their backoff, the main
//                                     spine, shelve and reclaim, restart, a main story step taken up again
// Saves are FNV-1a digests of canonical JSON (QUEST_FIXTURE_FULL=1 writes them in full). Draws are written as their
// site names in order (run-length coded) with the seed: the Rust side regenerates the values with mulberry32.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../src/systems/quest/tables.js';
import { resetUid } from '../../src/systems/quest/quest.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(here, 'fixtures', 'questsave');
mkdirSync(out, { recursive: true });
const FULL = process.env.QUEST_FIXTURE_FULL === '1';
const read = (p) => readFileSync(join(root, p), 'utf8').replace(/^﻿/, '');

{
  const sources = {};
  for (const f of readdirSync(join(root, 'vendor/dfu-quests/Tables'))) {
    if (f.endsWith('.txt')) sources[f.replace('.txt', '')] = read(join('vendor/dfu-quests/Tables', f));
  }
  loadQuestTables(sources);
}

const quiet = (fn) => {
  const { warn, log } = console;
  console.warn = () => {};
  console.log = () => {};
  try {
    return fn();
  } finally {
    console.warn = warn;
    console.log = log;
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
      ? `{${Object.keys(v)
          .sort()
          .filter((k) => v[k] !== undefined)
          .map((k) => `${JSON.stringify(k)}:${canonical(v[k])}`)
          .join(',')}}`
      : JSON.stringify(v ?? null);

function digest(v) {
  if (FULL) return v;
  let h = 0xcbf29ce484222325n;
  for (const b of Buffer.from(typeof v === 'string' ? v : canonical(v), 'utf8')) {
    h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return `fnv:${h.toString(16).padStart(16, '0')}`;
}

/** A dice stream whose draws are recorded by site. */
function diceOf(seed) {
  const sites = [];
  const next = mulberry32(seed);
  const rolls = () => {
    sites.push(drawSite());
    return next();
  };
  return { rolls, sites };
}

/** Sites run-length coded: [site, count] pairs. */
function rle(sites) {
  const outRle = [];
  for (const s of sites) {
    const last = outRle[outRle.length - 1];
    if (last && last[0] === s) last[1]++;
    else outRle.push([s, 1]);
  }
  return outRle;
}

/** The task flags, clocks, resources, journal and questors (quest.fixture.mjs's stateOf). */
function stateOf(q) {
  const tasks = [...q.tasks.values()].map(
    (t) => `${t.symbol.name}=${t.dropped ? 'D' : t.triggered ? '1' : '0'}${t.actions.map((a) => (a.isComplete ? '+' : '.')).join('')}`,
  );
  const clocks = [...q.resources.values()]
    .filter((r) => r.isClock)
    .map((r) => `${r.symbol.name}:${r.clockEnabled ? 'on' : 'off'}${r.clockFinished ? '!' : ''}${r.remainingTimeInSeconds}`);
  const res = [...q.resources.values()]
    .filter((r) => !r.isClock)
    .map(
      (r) =>
        `${r.symbol.name}:${r.isHidden ? 'h' : ''}${r.isQuestor ? 'q' : ''}${r.isMuted ? 'm' : ''}${r.isDestroyed ? 'x' : ''}${r.isRestrained ? 'r' : ''}${r.madePermanent ? 'p' : ''}${r.actionWatching ? 'w' : ''}${r.killCount ? `k${r.killCount}` : ''}`,
    );
  const log = [...q.activeLogMessages.values()].map((e) => `${e.stepID}:${e.messageID}@${e.time}`);
  return [
    `q ${q.questComplete ? 'C' : ''}${q.questSuccess ? 'S' : ''}${q.questTombstoned ? 'T' : ''} end${q.ticksToEnd}`,
    `t ${tasks.join(' ')}`,
    `c ${clocks.join(' ')}`,
    `r ${res.join(' ')}`,
    `l ${log.join(' ')}`,
    `qs ${[...q.questors.keys()].join(' ')}`,
  ].join('\n');
}

const save = (m) => JSON.parse(JSON.stringify(m.getSaveData()));

function machineFor(clock, sourceOf) {
  return new QuestMachine({
    nowSeconds: () => clock.now,
    showPrompt: () => false,
    getQuestSourceLines: sourceOf,
  });
}

const STEP = 3600;
const SCRIPT_TICKS = 4;

/** The rest of quest.fixture.mjs's script from the clicks on, over `quest` in `machine`: each tick calls `tick`. */
function useAndRun(quest, clock, tick) {
  for (const r of quest.resources.values()) {
    if (r.isItem) r.useClicked = true;
    else if (r.isFoe) {
      r.setInjured();
      tick();
      r.incrementKills();
    } else continue;
    tick();
  }
  for (let i = 0; i < 40 && !quest.questTombstoned; i++) {
    clock.now += STEP * (i < 10 ? 1 : 24);
    tick();
  }
}

function runQuest(name, lines, seed) {
  resetUid();
  const a = diceOf(seed);
  const clock = { now: 0 };
  const sourceOf = (n) => (n === name ? lines : null);
  const machine = machineFor(clock, sourceOf);
  const quest = quiet(() => machine.parseQuestForLists(lines, 0, { rolls: a.rolls, headless: true }));
  if (!quest) return null;
  const items = {};
  for (const r of quest.resources.values()) if (r.isItem && r.daggerfallUnityItem) items[r.symbol.name] = structuredClone(r.daggerfallUnityItem);
  let mapId = 1;
  for (const r of quest.resources.values()) {
    if (!r.isPlace) continue;
    r.siteDetails = {
      siteType: 2,
      mapId: mapId++,
      buildingKey: 0,
      magicNumberIndex: 0,
      questSpawnMarkers: [{ targetResources: null }],
      questItemMarkers: [{ targetResources: null }],
      selectedMarker: { targetResources: null },
    };
  }
  const saves = {};
  // each clock's isDeadline, at the start and after the clicks (a success there turns some closings off)
  const deadlines = {};
  const readDeadlines = () =>
    [...quest.resources.values()]
      .filter((r) => r.isClock)
      .map((r) => `${r.symbol.name}:${r.isDeadline ? 1 : 0}`)
      .join(',');
  quiet(() => machine.startQuestImmediate(quest));
  saves.start = save(machine);
  deadlines.start = readDeadlines();
  const tick = () => quiet(() => machine.tick());
  for (let i = 0; i < SCRIPT_TICKS; i++) tick();
  saves.ticked = save(machine);
  for (const r of quest.resources.values()) {
    if (r.isClock || r.isPlace) continue;
    quiet(() => r.setPlayerClicked());
    tick();
    tick();
  }
  saves.clicked = save(machine);
  deadlines.clicked = readDeadlines();
  const restoreAt = clock.now;
  useAndRun(quest, clock, tick);
  saves.end = save(machine);

  // The save after the clicks, restored on a fresh machine and run on with dice of its own.
  const b = diceOf(seed + 100000);
  const clockB = { now: restoreAt };
  const restored = machineFor(clockB, sourceOf);
  quiet(() => restored.restoreSaveData(JSON.parse(JSON.stringify(saves.clicked))));
  const again = restored.getQuest(quest.uid);
  const resaved = save(restored);
  const states = [];
  let prev = '';
  const record = () => {
    const s = again ? stateOf(again) : 'gone';
    states.push(s !== prev ? digest(s) : 0);
    prev = s;
  };
  if (again) {
    again.rolls = b.rolls;
    record();
    useAndRun(again, clockB, () => {
      quiet(() => restored.tick());
      record();
    });
  }
  const after = save(restored);
  const run = {
    name,
    seed,
    draws: rle(a.sites),
    deadlines,
    saves: Object.fromEntries(Object.entries(saves).map(([k, v]) => [k, digest(v)])),
    restored: { draws: rle(b.sites), resaved: digest(resaved), states, end: digest(after) },
  };
  return { run, items, saves };
}

// The probe quest is quest.fixture.mjs's: read from its fixture, which run-all writes first.
const probeLines = JSON.parse(readFileSync(join(here, 'fixtures', 'quest', 'probe.json'), 'utf8'));
const names = readdirSync(join(root, 'vendor/dfu-quests/Quests'))
  .filter((f) => f.endsWith('.txt'))
  .map((f) => f.slice(0, -4))
  .sort();
const sources = names.map((name) => [name, read(`vendor/dfu-quests/Quests/${name}.txt`).split(/\r?\n/)]);
sources.push(['PROBE01', probeLines]);
// A clock whose task reaches `end quest` only through `start task`: a deadline only if the reading follows it.
const DEADL01 = `Quest: DEADL01
DisplayName: Deadline
QRC:
QuestorOffer:  [1000]
<ce>Offer.

QBN:
Clock _t_ 00:30

--	Quest start-up:
	start timer _t_

_t_ task:
	start task _lose_

_lose_ task:
	end quest`.split('\n');
sources.push(['DEADL01', DEADL01]);
const LINES_KEPT = new Set(['DEADL01']);
const FULL_SAVES = new Set(['PROBE01', 'S0000001', 'A0C00Y06', 'M0B00Y16']);
const runs = [];
const items = {};
const full = {};
let seed = 1;
for (const [name, lines] of sources) {
  const r = runQuest(name, lines, seed++);
  if (!r) continue;
  runs.push(LINES_KEPT.has(name) ? { ...r.run, lines } : r.run);
  if (Object.keys(r.items).length) items[name] = r.items;
  if (FULL_SAVES.has(name)) full[name] = r.saves.clicked;
}
writeFileSync(join(out, 'runs.json'), JSON.stringify(runs));
writeFileSync(join(out, 'items.json'), JSON.stringify(items));
writeFileSync(join(out, 'full.json'), JSON.stringify(full));

// ---- the machine's lifecycle ----

/** The scenario's own scripts: CHILD01 and S0000999 will not parse (a repeated message id) until the scenario fixes them. */
const SCRIPTS = {
  PARENT01: `Quest: PARENT01
DisplayName: Parent
QRC:
QuestorOffer:  [1000]
<ce>Offer.

QBN:
--	Quest start-up:
	start quest CHILD01
	run quest SAVE02 then _won_ or _lost_

_won_ task:
	end quest

_lost_ task:
	end quest`,
  CHILD01_BAD: `Quest: CHILD01
QRC:
Message:  1011
a
Message:  1011
b

QBN:`,
  CHILD01: `Quest: CHILD01
DisplayName: Child
QRC:
Message:  1011
a

QBN:
Clock _c_ 1.00:00
--	Quest start-up:
	start timer _c_

_c_ task:
	end quest`,
  SAVE02: `Quest: SAVE02
QRC:
QuestorOffer:  [1000]
<ce>Offer.

QBN:
Clock _t_ 3.00:00
--	Quest start-up:
	start timer _t_

_t_ task:
	end quest`,
  SAVE01: `Quest: SAVE01
DisplayName: Shelf
QRC:
Message:  1011
Step.

QBN:
Item _gold_ gold range 10 to 20
Item _letter_ letter
Clock _wait_ 2.00:00
--	Quest start-up:
	start timer _wait_
	log 1011 step 0
	get item _letter_

_wait_ task:
	give pc _gold_
	end quest`,
  _BRISIEN: `Quest: _BRISIEN
QRC:
QuestorOffer:  [1000]
<ce>Offer.

QBN:
--	Quest start-up:
	start quest 999 999`,
  S0000999_BAD: `Quest: S0000999
QRC:
Message:  1011
a
Message:  1011
b

QBN:`,
  S0000999: `Quest: S0000999
QRC:
QuestorOffer:  [1000]
<ce>Offer.

QBN:
Clock _x_ 10.00:00
--	Quest start-up:
	start timer _x_`,
};

/** The steps, each read the same way by the Rust test. A quest is named; the step acts on the first of that name not
 *  tombstoned (running, else set aside), else one scheduled. */
const STEPS = [
  ['startByName', '_BRISIEN'],
  ['tick', 3],
  ['tick', 60],
  ['fix', 'S0000999'],
  ['tick', 40],
  ['startByName', 'PARENT01'],
  ['tick', 3],
  ['restart', 'SAVE02'],
  ['shelve', '_BRISIEN'],
  ['startByName', 'SAVE01'],
  ['tick', 2],
  ['advance', 3600],
  ['tick', 1],
  ['carries', 'letter'],
  ['shelve', 'SAVE01'],
  ['shelve', 'SAVE01'],
  ['restart', 'SAVE01'],
  ['drops', 'letter'],
  ['advance', 86400],
  ['tick', 2],
  ['saveRestore'],
  ['reclaim', 'SAVE01'],
  ['reclaim', 'SAVE01'],
  ['restart', 'SAVE01'],
  ['tick', 2],
  ['tick', 300],
  ['fix', 'CHILD01'],
  ['tick', 700],
  ['owe', 'CHILD01_GONE'],
  ['owe', 'SAVE02'],
  ['saveRestore'],
  ['tick', 1],
  ['advance', 4 * 86400],
  ['tick', 3],
  ['startByName', 'S0000012'],
  ['tick', 4],
  ['storyAgain', 'S0000012'],
  ['end', 'S0000012'],
  ['tick', 1],
  ['storyAgainList'],
  ['storyAgain', 'S0000012'],
  ['tick', 2],
  ['storyAgain', 'S0000012'],
  ['legacyRestore', 'S0000012'],
  ['tick', 1],
  ['advance', 8 * 86400],
  ['tick', 2],
];

function machineScenario() {
  resetUid();
  const fixed = new Set();
  const sourceOf = (n) => {
    if (n === 'CHILD01' || n === 'S0000999') return (SCRIPTS[fixed.has(n) ? n : `${n}_BAD`] ?? '').split('\n');
    if (SCRIPTS[n]) return SCRIPTS[n].split('\n');
    if (/^S00000\d\d$/.test(n)) return read(`vendor/dfu-quests/Quests/${n}.txt`).split(/\r?\n/);
    return null;
  };
  const clock = { now: 0 };
  const carried = new Set();
  // Every quest the machine reads draws from one seeded stream (a quest it schedules itself has no dice of its own).
  const { rolls, sites } = diceOf(424242);
  const random = Math.random;
  Math.random = rolls;
  const items = {};
  const deps = {
    nowSeconds: () => clock.now,
    showPrompt: () => false,
    getQuestSourceLines: sourceOf,
    carriesQuestItem: (r) => carried.has(r.symbol.name),
  };
  let machine = new QuestMachine(deps);
  const watch = (m) => {
    const parse = m.parser.parse.bind(m.parser);
    m.parser.parse = (...args) => {
      const q = parse(...args);
      for (const r of q.resources.values())
        if (r.isItem && r.daggerfallUnityItem) items[`${q.uid}:${r.symbol.name}`] = structuredClone(r.daggerfallUnityItem);
      return q;
    };
  };
  watch(machine);
  const named = (n) =>
    [...machine.quests.values()].find((q) => q.questName === n && !q.questTombstoned && q.shelvedAt == null) ??
    [...machine.quests.values()].find((q) => q.questName === n && !q.questTombstoned) ??
    machine.questsToInvoke.find((q) => q.questName === n) ??
    null;
  const trace = [];
  const note = (label, result) => trace.push([label, result ?? null, digest(save(machine))]);
  try {
    for (const [op, arg] of STEPS) {
      const q = typeof arg === 'string' ? named(arg) : null;
      const uid = q?.uid ?? -1;
      let result = null;
      quiet(() => {
        switch (op) {
          case 'startByName':
            result = machine.startQuestByName(arg)?.uid ?? null;
            break;
          case 'tick':
            for (let i = 0; i < arg; i++) {
              machine.tick();
              trace.push(['t', null, digest(save(machine))]);
            }
            break;
          case 'advance':
            clock.now += arg;
            break;
          case 'fix':
            fixed.add(arg);
            break;
          case 'carries':
            carried.add(arg);
            break;
          case 'drops':
            carried.delete(arg);
            break;
          case 'end':
            machine.tombstoneQuest(q, { ended: true });
            break;
          case 'owe':
            result = machine.startQuestOwed(arg)?.uid ?? null;
            break;
          case 'shelve': {
            const r = machine.shelveQuest(uid);
            result = r.ok ? 'ok' : r.reason;
            break;
          }
          case 'reclaim': {
            const r = machine.reclaimQuest(uid);
            result = r.ok ? r.returned : r.reason;
            break;
          }
          case 'restart': {
            const r = machine.restartQuest(uid);
            result = r.ok ? r.quest.uid : r.reason;
            break;
          }
          case 'storyAgain': {
            const r = machine.startStoryAgain(arg);
            result = r.ok ? r.quest.uid : r.reason;
            break;
          }
          case 'storyAgainList':
            result = machine.storyAgainQuests();
            break;
          case 'saveRestore': {
            const data = save(machine);
            machine.clearState(); // a load in the same page: the machine, its beat and its uid count go on
            machine.restoreSaveData(data);
            break;
          }
          case 'legacyRestore': {
            const data = save(machine);
            delete data.storyStarted;
            delete data.storyEnded;
            machine.clearState();
            machine.restoreSaveData(data);
            machine.seedStory([{ quest: arg }]);
            result = [...machine.storyEnded];
            break;
          }
          default:
            throw new Error(op);
        }
      });
      if (op !== 'tick') note(op, result);
    }
  } finally {
    Math.random = random;
  }
  return { scripts: SCRIPTS, steps: STEPS, draws: rle(sites), items, trace };
}

writeFileSync(join(out, 'machine.json'), JSON.stringify(machineScenario()));
