// Runs every vendored quest (vendor/dfu-quests), plus a probe quest that writes every action the registry knows,
// through the JS quest engine and writes what the Rust engine in crates/dfo-quest must reproduce:
//   fixtures/quest/shapes.json  each quest's parse: messages, resources, tasks and the action each line made
//   fixtures/quest/runs.json    a scripted run of each quest: the state after every tick, the popups, the effects
//   fixtures/quest/probe.json   the probe quest's lines (the vendored ones the test reads from vendor/ itself)
// To stay small, the bulky parts (message lines, a task's actions, a resource, a state block) are written as an FNV-1a
// digest of their canonical JSON (a string as itself), and empty or label-only tick fields are left out. Set
// QUEST_FIXTURE_FULL=1 to write them in full when a digest mismatch needs reading.
// The run has no world (the headless run every quest can take), but each Place is given a stand-in site with one
// spawn marker and one item marker, so `place npc`, `place item` and the rest run their course instead of ending the
// quest. The quest's dice are a seeded stream; each draw is tagged with the function that drew it, so the Rust engine
// reads the draws of the parts it ports and skips the draws of the parts it does not (the item mint, NPC names),
// whose results the server gives the client.
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine } from '../../src/systems/quest/machine.js';
import { loadQuestTables } from '../../src/systems/quest/tables.js';
import { resetUid } from '../../src/systems/quest/quest.js';

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const out = join(here, 'fixtures', 'quest');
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

// The engine logs loudly about the world it does not have; the fixture run is quiet.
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

/** mulberry32: the seeded uniform the Rust test reproduces (u32 arithmetic, / 2^32). */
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

/** The quest-engine function that asked for the draw: `file.function` of the first frame under systems/quest. */
function drawSite() {
  for (const line of new Error().stack.split('\n').slice(2)) {
    const m = /at (?:[A-Za-z0-9_$]+\.)?([A-Za-z0-9_$<>]+) .*systems\/quest\/([A-Za-z]+)\.js/.exec(line);
    if (m) return `${m[2]}.${m[1]}`;
  }
  return 'other';
}

const resourceKind = (r) =>
  r.isClock ? 'clock' : r.isItem ? 'item' : r.isPerson ? 'person' : r.isFoe ? 'foe' : r.isPlace ? 'place' : '?';

function resourceShape(r) {
  const base = { kind: resourceKind(r), symbol: r.symbol.original, info: r.infoMessageID, used: r.usedMessageID, rumors: r.rumorsMessageID };
  if (r.isClock) {
    return { ...base, flag: r.flag, minRange: r.minRange, maxRange: r.maxRange, starting: r.startingTimeInSeconds, atOnce: r.declaredAtOnce, travelArm: r.travelArm, travelPending: r.travelTimePending };
  }
  if (r.isPlace) return { ...base, scope: r.scope, name: r.name, p1: r.p1, p2: r.p2, p3: r.p3 };
  if (r.isFoe) return { ...base, foeName: r.foeName, foeType: r.foeType, spawnCount: r.spawnCount };
  if (r.isPerson) {
    return { ...base, individual: r.individualNPCName ?? '', faction: r.factionAllianceName ?? '', factionType: r.factionTypeName ?? '', group: r.careerAllianceName ?? '', gender: r.genderName ?? '', scopeName: r.locationScopeName ?? '', atHome: !!r.atHome, face: r.faceIndex ?? -1 };
  }
  if (r.isItem) {
    return { ...base, itemName: r.itemName, itemClass: r.itemClass, itemSubClass: r.itemSubClass, itemTemplate: r.itemTemplate, artifact: !!r.artifact, itemKey: r.itemKey, isGold: !!r.isGold, rangeLow: r.rangeLow, rangeHigh: r.rangeHigh, gold: r.isGold ? r.daggerfallUnityItem?.stackCount ?? null : null };
  }
  return base;
}

function shapeOf(q) {
  return {
    name: q.questName,
    displayName: q.displayName,
    messages: [...q.messages.values()].map((m) => ({ id: m.id, lines: digest(m.getSaveData().lines) })),
    resources: [...q.resources.values()].map((r) => digest(resourceShape(r))),
    tasks: [...q.tasks.values()].map((t) => ({
      symbol: t.symbol.original,
      target: t.targetSymbol?.original ?? null,
      type: t.type,
      triggered: t.triggered,
      globalVarName: t.globalVarName,
      globalVarLink: t.globalVarLink,
      actions: digest(t.actions.map((a) => [a.typeName, a.getSaveData() ?? null, a.isTriggerCondition, a.isAlwaysOnTriggerCondition])),
      pending: digest(t.pendingActionLines),
    })),
  };
}

/** Object keys sorted, as serde_json writes a `Value`. */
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

/** The FNV-1a 64 digest the Rust test recomputes; the value itself in full mode. */
function digest(v) {
  if (FULL) return v;
  let h = 0xcbf29ce484222325n;
  for (const b of Buffer.from(typeof v === 'string' ? v : canonical(v), 'utf8')) {
    h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return `fnv:${h.toString(16).padStart(16, '0')}`;
}

/** One block of state: what a journal, a marker or a task flag can show. */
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

const STEP = 3600; // one game hour a tick once the clock runs
const SCRIPT_TICKS = 4;

function runQuest(name, lines, seed) {
  resetUid();
  const draws = [];
  const dice = mulberry32(seed);
  const rolls = () => {
    const v = dice();
    draws.push([drawSite(), v]);
    return v;
  };
  let now = 0;
  const events = [];
  const ev = (...e) => events.push(e);
  let quest = null;
  const symbolOf = (dfItem) => [...(quest?.resources.values() ?? [])].find((r) => r.isItem && r.daggerfallUnityItem === dfItem)?.symbol.name ?? null;
  const machine = new QuestMachine({
    nowSeconds: () => now,
    showPopup: (_q, tokens) => ev('popup', tokens.length),
    showPrompt: (_q, message) => {
      ev('prompt', message.id);
      return false; // no box: the prompt is spent at once
    },
    changeReputation: (fid, amount, propagate) => ev('rep', fid, amount, !!propagate),
    changeLegalRep: (amount) => ev('legal', amount),
    addGold: (amount) => ev('addGold', amount),
    deductGold: (amount) => ev('deductGold', amount),
    deductGoldPieces: (amount) => ev('deductGoldPieces', amount),
    playSound: (id) => (ev('sound', id), true),
    playVideo: (n) => ev('video', n),
    playSong: (n) => ev('song', n),
    setPlayerCrime: (c) => ev('crime', c),
    raiseTime: (s) => ev('raiseTime', s),
    addHUDText: (t) => ev('hud', t),
    giveItemToPlayer: (it, front) => ev('giveItem', symbolOf(it), !!front),
    releaseQuestItem: (_uid, item) => ev('releaseItem', item.symbol.name),
    offerReward: (_q, it) => ev('offerReward', symbolOf(it)),
    makeHeldQuestItemsPermanent: (_uid, s) => ev('permanent', s.name),
    makePcDiseased: (d) => ev('disease', d),
    cureDisease: (d) => ev('cure', d),
    endVampirism: () => ev('endVampirism'),
    endLycanthropy: () => ev('endLycanthropy'),
    spawnCityGuards: (i) => ev('guards', !!i),
    makeEnemiesHostile: () => ev('hostile'),
    clearEnemies: () => ev('clearEnemies'),
    addQuestRumor: (_uid, m) => ev('rumor', m?.id ?? null),
    dialogLink: (_uid, a, ta, b, tb) => ev('dialogLink', a, ta, b ?? null, tb ?? null),
    addDialog: (_uid, a, t) => ev('addDialog', a, t),
    addFace: (r) => ev('addFace', r.symbol.name),
    dropFace: (r) => ev('dropFace', r.symbol.name),
    // Only the quest under test has a source: a child quest (`start quest`) is asked for and none is made.
    getQuestSourceLines: (n) => (n === name ? lines : null),
  });
  const startOwed = machine.startQuestOwed.bind(machine);
  machine.startQuestOwed = (n) => {
    ev('startQuest', n);
    return startOwed(n);
  };
  quest = quiet(() => machine.parseQuestForLists(lines, 0, { rolls, headless: true }));
  if (!quest) return { shape: null, run: null };
  const shape = shapeOf(quest);
  shape.draws = draws.splice(0);

  // The stand-in sites: each Place stands somewhere with one spawn and one item marker.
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
  // Which message, and which of its variants, each popup asks for: the text the Rust engine picks.
  const showMessagePopup = quest.showMessagePopup.bind(quest);
  quest.showMessagePopup = (id, immediate = false, once = false) => {
    ev('message', id, immediate, once);
    return showMessagePopup(id, immediate, once);
  };
  for (const m of quest.messages.values()) {
    const getTextTokens = m.getTextTokens.bind(m);
    m.getTextTokens = (variant = -1, roll = Math.random, ...rest) =>
      getTextTokens(
        variant,
        () => {
          const v = roll();
          ev('variant', m.id, Math.floor(v * m.variants.length));
          return v;
        },
        ...rest,
      );
  }

  const ticks = [];
  let prev = '';
  const record = (label) => {
    const s = stateOf(quest);
    const tick = { at: label, now, events: events.splice(0), draws: draws.splice(0), ...(s !== prev ? { state: digest(s) } : {}) };
    if (!FULL) {
      delete tick.at;
      delete tick.now;
      if (!tick.events.length) delete tick.events;
      if (!tick.draws.length) delete tick.draws;
    }
    ticks.push(tick);
    prev = s;
  };
  quiet(() => machine.startQuestImmediate(quest));
  record('start');
  const tick = (label) => {
    quiet(() => machine.tick());
    record(label);
  };
  for (let i = 0; i < SCRIPT_TICKS; i++) tick('tick');
  // Click every Person, Item and Foe once, in declaration order, and give each a few ticks.
  for (const r of quest.resources.values()) {
    if (r.isClock || r.isPlace) continue;
    quiet(() => r.setPlayerClicked());
    events.push(['click', r.symbol.name]);
    for (let i = 0; i < 2; i++) tick('tick');
  }
  // Every Item is used, every Foe is hurt and falls.
  for (const r of quest.resources.values()) {
    if (r.isItem) {
      r.useClicked = true;
      events.push(['use', r.symbol.name]);
    } else if (r.isFoe) {
      r.setInjured();
      events.push(['injure', r.symbol.name]);
      tick('tick');
      r.incrementKills();
      events.push(['kill', r.symbol.name]);
    } else continue;
    tick('tick');
  }
  // Time runs: the clocks end.
  for (let i = 0; i < 40 && !quest.questTombstoned; i++) {
    now += STEP * (i < 10 ? 1 : 24);
    tick('tick');
  }
  return { shape, run: { name, seed, ticks } };
}

/** The probe: one line of every form the registry reads, the corpus's or not. */
const PROBE = `Quest: PROBE01
DisplayName: Every action

QRC:

QuestorOffer:  [1000]
<ce>Probe offer.

Message:  1011
First variant.
<--->
Second variant.

Message:  1012
Third.

QBN:
Item _gold_ gold range 10 to 20
Item _letter_ letter used 1011
Person _npc_ group Questor male
Person _queen_ named Queen_Barenziah anyInfo 1011
Place _town_ remote city
Place _dung_ permanent DaggerfallCastle
Clock _wait_ 1.00:00 2.00:00 flag 1 range 0 2
Clock _2town_
Foe _rat_ is 3 Giant_rat
Foe _thug_ is Thief

--	Quest start-up:
	start timer _wait_
	log 1011 step 0
	say 1012
	place npc _npc_ at _town_
	place item _letter_ at _dung_ anymarker
	place foe _rat_ at _dung_ marker 2
	reveal _dung_ readmap
	pick one of _a_ _b_
	create foe _rat_ every 5 minutes 3 times with 50% success msg 1012
	cast Fireball spell on _rat_
	cast Paralyze custom spell on _thug_
	add _npc_ as questor
	dialog link for location _town_ person _npc_ item _letter_
	add dialog for person _npc_
	rumor mill 1011
	play sound spell_ball_lightning every 1 minutes 2 times
	play video 13
	play song song_02
	journal note 1011
	setplayercrime Theft
	spawncityguards immediate
	enemies makehostile
	change foe _rat_ infighting true
	change foe _thug_ team PlayerAlly
	change foe _rat_ team 3
	worldupdate building GENRAA01.RMB 3 at 12 in region 17 variant -
	start quest 1 2
	run quest S0000999 then _a_ or _b_
	promptmulti 1011 1:yes _a_ 2:no _b_ 3 _c_
	prompt 1011 yes _a_ no _b_
	legal repute -5
	change repute with _queen_ by +3
	make _letter_ permanent
	hide npc _npc_
	restore npc _npc_
	mute npc _npc_
	add _npc_ face saying 1012
	drop _npc_ face
	add foe _thug_ face

_a_ task:
	when skill Archery is at least 20
	give pc _gold_
	get item _gold_ saying 1011
	end quest saying 1012

_b_ task:
	when attribute Strength is at least 50
	train pc Archery
	pay 100 gold do _a_ otherwise do _c_
	kill foe _thug_
	unrestrain foe _thug_
	restrain foe _rat_
	remove foe _thug_

_c_ task:
	clicked npc _npc_ say 1011
	clicked _npc_ and at least 10 gold otherwise do _b_
	clicked item _letter_ say QuestorOffer
	clicked foe _rat_
	toting _letter_ and _npc_ clicked saying 1012
	killed 2 _rat_ saying 1011
	injured _rat_ saying 1012
	level 3 completed
	daily from 06:00 to 18:00
	dropped _letter_ at _dung_ saying 1011
	season winter
	weather rain
	climate desert2
	climate base swamp
	when pc enters city
	when Queen_Barenziah is available
	when repute with Queen_Barenziah is at least 10
	cast Levitate effect do _a_
	cast Fireball spell do _b_
	pc at _town_ set _a_ saying 1011
	pc at any tavern do _b_
	have _letter_ set _a_
	_letter_ used saying 1012 do _b_
	repute with _queen_ exceeds 5 do _a_
	take _letter_ from pc saying 1011
	give item _letter_ to _rat_
	give pc _letter_ notify 1011
	give pc nothing
	teleport pc to _dung_
	transfer pc inside _dung_ marker 1
	make pc ill with Plague saying 1012
	cure vampirism
	cure Plague
	create npc _npc_
	create npc at _town_
	destroy npc _npc_
	drop _npc_ as questor
	unset _b_
	clear _a_ _b_
	remove log step 0
	start task _a_
	setvar _b_
	stop timer _wait_
	when _a_ and not _b_ or _c_

variable _flag_
until _a_ performed:
	say 1011
_wait_ task:
	start timer _2town_
_2town_ task:
	end quest
`;

const names = readdirSync(join(root, 'vendor/dfu-quests/Quests'))
  .filter((f) => f.endsWith('.txt'))
  .map((f) => f.slice(0, -4))
  .sort();
const sources = names.map((name) => [name, read(`vendor/dfu-quests/Quests/${name}.txt`).split(/\r?\n/)]);
sources.push(['PROBE01', PROBE.split('\n')]);
const shapes = [];
const runs = [];
let seed = 1;
for (const [name, lines] of sources) {
  const { shape, run } = runQuest(name, lines, seed++);
  shapes.push(shape ? { file: name, ...shape } : { file: name, failed: true });
  if (run) runs.push(run);
}
writeFileSync(join(out, 'probe.json'), JSON.stringify(PROBE.split('\n')));
writeFileSync(join(out, 'shapes.json'), JSON.stringify(shapes));
writeFileSync(join(out, 'runs.json'), JSON.stringify(runs));
