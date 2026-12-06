// The main story's faults and their mending: one backbone (the curse beside a start quest is no trace of the opener,
// and a second copy is never started), the record of a failed main-quest start kept in the save and the start owed,
// Prince Helseth's Blackmail and Princess Elysana's Robe offered one at a time, a Blackmail the robe overtook ended with
// its consolation, and a save the faults doubled or stalled mended as it loads. The real scripts, parsed headless.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { QuestMachine, START_FAILURES_MAX, startFailuresOf } from '../../../src/systems/quest/machine.js';
import { loadQuestTables, globalVarsTable } from '../../../src/systems/quest/tables.js';
import { spineOwed, SPINE_CHECK_TICKS } from '../../../src/systems/quest/mainSpine.js';
import { repairMainStory, mendedAnything } from '../../../src/systems/quest/storyRepair.js';
import { BLACKMAIL, ELYSANAS_ROBE, HELD_WORDS_GAP_TICKS, heldWords } from '../../../src/systems/quest/rivalSteps.js';
import { createQuestBridge } from '../../../src/scenes/quest/questBridge.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const VENDOR = join(ROOT, 'vendor', 'dfu-quests');
const STARTS = join(ROOT, 'src', 'systems', 'starts', 'quests');
const readText = (path) => readFileSync(path, 'utf8').replace(/^﻿/, '');
{
  const tables = {};
  for (const file of readdirSync(join(VENDOR, 'Tables'))) if (file.endsWith('.txt')) tables[file.replace('.txt', '')] = readText(join(VENDOR, 'Tables', file));
  loadQuestTables(tables);
}

/** A stand-in backbone: `_goblackmail_` asks for Blackmail and `_gorobe_` for the Robe, as S0000999's `_S.39_`/`_S.38_`. */
const RIVAL_DRIVER = ['Quest: __RIVAL', 'QRC:', 'Message:  1011', ' x', '', 'QBN:', 'variable _goblackmail_', 'variable _gorobe_', '',
  '_S.39_ task:', '\twhen _goblackmail_', '\tstart quest 2 2', '', '_S.38_ task:', '\twhen _gorobe_', '\tstart quest 6 6', ''];
/** A script that will not parse. */
const BROKEN = ['Quest: S0000007', 'QRC:', 'QBN:', 'this is not a line signature at all'];

/** The game's scripts by name - the vendored quests, the starts' own - and any `extra` beside them. */
const sourcesWith = (extra = {}) => (name) => {
  if (extra[name]) return extra[name];
  const file = [join(VENDOR, 'Quests', `${name}.txt`), join(STARTS, `${name}.txt`)].find(existsSync);
  return file ? readText(file).split(/\r?\n/) : null;
};
/** A machine over the game's scripts, headless, its HUD lines kept in `said`. */
function machineWith(extra = {}, deps = {}) {
  const said = [];
  const machine = new QuestMachine({ nowSeconds: () => 0, getQuestSourceLines: sourcesWith(extra), addHUDText: (text) => said.push(text), ...deps });
  return { machine, said };
}
/** Starts `name` as an old save holds it: parsed headless and put on the table directly, past the start doors. */
const standUp = (machine, name) => {
  const quest = machine.parseQuestForLists(machine.deps.getQuestSourceLines(name), 0, { headless: true });
  machine.startQuestImmediate(quest);
  return quest;
};
const copiesOf = (machine, name) => [...machine.quests.values()].filter((quest) => quest.questName === name && !quest.questTombstoned);
const quietly = (work) => {
  const warn = console.warn, log = console.log;
  console.warn = () => {};
  console.log = () => {};
  try { return work(); } finally { console.warn = warn; console.log = log; }
};
/** The `start quest` action of task `taskName` on a backbone. */
const startAction = (quest, taskName) => quest.tasks.get(taskName).actions.find((action) => action.constructor.typeName === 'StartQuest');
const globalId = (name) => parseInt(globalVarsTable().getValue('id', name), 10);

test('the curse beside a start quest is no trace of the opener: a game whose commission is unopened is owed no backbone, whatever its record says; a game with no start on its table still is', () => {
  const curse = { questName: 'S0000977', questTombstoned: false };
  const start = { questName: '_STARTIB', questTombstoned: false };
  const game = (quests) => ({ quests: new Map(quests.map((quest, index) => [index + 1, quest])), questsToInvoke: [], storyStarted: new Set(), spine: { opened: true, ran: false } });
  assert.equal(spineOwed(game([curse, start])), false, 'its commission starts the opener, and the opener the backbone');
  assert.equal(spineOwed(game([curse, { ...start, questName: '_STARTSK' }])), false, 'a start past the Bay, in Skyrim, the same');
  assert.equal(spineOwed(game([curse, { ...start, questTombstoned: true }])), false, 'a start ended this week still stands on the table');
  assert.equal(spineOwed(game([curse])), true, 'an older game, its opener lost: the curse is its trace');
});

test('a game holds one backbone, one curse and one opener: a `start quest` or a start by name of one that stands answers the one standing, starts nothing and owes nothing', () => {
  const { machine } = machineWith();
  const backbone = standUp(machine, 'S0000999');
  quietly(() => {
    assert.equal(machine.startQuestOwed('S0000999'), backbone);
    assert.equal(machine.startQuestByName('S0000999'), backbone);
    machine.tick();
  });
  assert.equal(copiesOf(machine, 'S0000999').length, 1);
  assert.deepEqual(machine.startsOwed, []);
  const curse = quietly(() => machine.startQuestByName('S0000977'));
  assert.equal(quietly(() => machine.startQuestByName('S0000977')), curse);
  assert.equal(copiesOf(machine, 'S0000977').length, 1);
  assert.equal(machine.standingSingle('S0000004'), null, 'a court step is not one of the three');
});

test('a main-quest start that fails is kept in the save - its stage, its error, where the player stood - and owed: a parse that fails, a start that throws, the same failure again counted on the last; a quest not of the main story is not kept', () => {
  let topicsThrow = true;
  const { machine } = machineWith({ S0000007: BROKEN }, {
    world: { currentRegionName: () => 'Daggerfall', currentLocation: () => ({ name: 'Daggerfall' }), playerInside: () => ({ dungeon: { name: 'Castle Daggerfall' } }) },
  });
  quietly(() => machine.startQuestOwed('S0000007'));
  assert.deepEqual(machine.startsOwed.map((start) => start.name), ['S0000007']);
  assert.equal(machine.startFailures.length, 1);
  assert.deepEqual({ ...machine.startFailures[0], message: '', at: '' }, { name: 'S0000007', stage: 'parse', message: '', at: '', place: 'Daggerfall / Daggerfall in Castle Daggerfall', minute: 0, count: 1 });
  assert.notEqual(machine.startFailures[0].message, '');
  quietly(() => machine.scheduleQuestByName('S0000007'));
  assert.equal(machine.startFailures.length, 1);
  assert.equal(machine.startFailures[0].count, 2, 'the same failure counts on the last');
  quietly(() => machine.scheduleQuestByName('__NOT_STORY'));
  assert.equal(machine.startFailures.length, 1, 'a name with no script fails nothing; a side quest is never kept');

  // a start that throws after its parse: kept, owed, and started by a later try once it can be
  const throwing = machineWith({}, { addQuestTopics: (quest) => { if (topicsThrow && quest.questName === 'S0000007') throw new Error('the talk is not ready'); } }).machine;
  quietly(() => { throwing.startQuestOwed('S0000007'); throwing.tick(); });
  assert.equal(copiesOf(throwing, 'S0000007').length, 0);
  assert.deepEqual(throwing.startsOwed.map((start) => start.name), ['S0000007']);
  assert.deepEqual(throwing.startFailures.map((failure) => [failure.name, failure.stage, failure.message]), [['S0000007', 'start', 'the talk is not ready']]);
  topicsThrow = false;
  quietly(() => { for (let tick = 0; tick < SPINE_CHECK_TICKS * 4; tick++) throwing.tick(); });
  assert.equal(copiesOf(throwing, 'S0000007').length, 1, 'the owed start lands');
  assert.deepEqual(throwing.startsOwed, []);
  assert.equal(throwing.storyStarted.has('S0000007'), true);

  // it rides the save, read back as written and bounded; a save with none is the shape it was
  const saved = JSON.parse(JSON.stringify(throwing.getSaveData()));
  const loaded = machineWith().machine;
  loaded.restoreSaveData(saved);
  assert.deepEqual(loaded.startFailures, throwing.startFailures);
  assert.equal('startFailures' in machineWith().machine.getSaveData(), false);
  const many = Array.from({ length: START_FAILURES_MAX + 3 }, (_, index) => ({ name: `S000000${index % 7 + 1}`, stage: 'parse', message: 'x'.repeat(500), count: 'two' }));
  const read = startFailuresOf([...many, null, { stage: 'no name' }]);
  assert.equal(read.length, START_FAILURES_MAX);
  assert.equal(read[0].message.length < 500, true);
  assert.equal(read[0].count, 1);
});

test('Blackmail waits while the Robe runs, and the Robe while Blackmail runs: the backbone\'s start stays unspent, the royal says why once a click, and the step starts when its rival has ended; the journal does not start one again over its rival', () => {
  const { machine, said } = machineWith({ __RIVAL: RIVAL_DRIVER });
  const robe = standUp(machine, ELYSANAS_ROBE);
  const driver = standUp(machine, '__RIVAL');
  driver.startTask({ name: 'goblackmail' });
  quietly(() => { for (let tick = 0; tick < 5; tick++) machine.tick(); });
  assert.equal(copiesOf(machine, BLACKMAIL).length, 0, 'held while the Robe runs');
  assert.equal(startAction(driver, 'S.39').isComplete, false, 'unspent: the next click asks again');
  assert.deepEqual(said, [heldWords(BLACKMAIL)], 'Prince Helseth says why, once');
  quietly(() => { for (let tick = 0; tick < HELD_WORDS_GAP_TICKS; tick++) machine.tick(); });
  assert.equal(said.length, 2, 'and again at a later click');

  robe.questComplete = true;
  quietly(() => { for (let tick = 0; tick < 3; tick++) machine.tick(); });
  assert.equal(copiesOf(machine, BLACKMAIL).length, 1, 'the Robe over, Blackmail starts');
  assert.equal(startAction(driver, 'S.39').isComplete, true);

  driver.startTask({ name: 'gorobe' });
  quietly(() => { for (let tick = 0; tick < 3; tick++) machine.tick(); });
  assert.equal(copiesOf(machine, ELYSANAS_ROBE).length, 0, 'the Robe waits while Blackmail runs');
  assert.equal(said.at(-1), heldWords(ELYSANAS_ROBE), 'Princess Elysana says why');
  machine.storyEnded.add(ELYSANAS_ROBE);
  assert.equal(machine.storyAgainRefusal(ELYSANAS_ROBE), 'rival');
  assert.equal(machine.storyAgainQuests().includes(ELYSANAS_ROBE), false);
});

test('a Blackmail the robe overtook ends at once with its own consolation - the robe delivered, or Elysana satisfied - and one the robe has not touched runs on', () => {
  const overtaken = (setUp) => {
    const { machine } = machineWith();
    const blackmail = standUp(machine, BLACKMAIL);
    setUp(machine);
    quietly(() => { for (let tick = 0; tick < 6; tick++) machine.tick(); });
    return blackmail;
  };
  const delivered = overtaken((machine) => {
    const robe = standUp(machine, ELYSANAS_ROBE);
    const delivery = robe.tasks.get('S.03');
    for (const action of delivery.actions) if (!action.isTriggerCondition) action.setComplete();
    delivery.setTriggerValue(true);
  });
  assert.equal(delivered.tasks.get('S.15').getTriggerValue(), true, 'the courier comes now');
  assert.equal(delivered.questComplete, true, 'and Blackmail ends');
  const satisfied = overtaken((machine) => machine.globalVars.set(globalId('ElysannaSatisfied'), true));
  assert.equal(satisfied.questComplete, true, 'Elysana satisfied, the Robe long gone: the same');
  const untouched = overtaken((machine) => standUp(machine, ELYSANAS_ROBE));
  assert.equal(untouched.tasks.get('S.15').getTriggerValue(), false);
  assert.equal(untouched.questComplete, false);
});

/** A save the faults left: two backbones (the younger has spent Morgiah's start, given Morgiah's letter and spent
 *  Cyndassa's start while Werebeast never began), a story step twice, and a second curse handed with a commission. */
function faultySave({ werebeastBegan = false, courierBegan = false } = {}) {
  const { machine } = machineWith();
  const older = standUp(machine, 'S0000999');
  const younger = standUp(machine, 'S0000999');
  startAction(younger, 'S.42').setComplete();
  machine.storyStarted.add('S0000004');
  younger.tasks.get('S.46').actions.find((action) => action.constructor.typeName === 'GivePc').setComplete();
  startAction(older, 'S.37').setComplete();
  startAction(younger, 'S.37').setComplete();
  if (werebeastBegan) machine.storyStarted.add('S0000007');
  if (courierBegan) machine.storyStarted.add('S0000012');
  const firstLetters = standUp(machine, 'S0000013');
  const secondLetters = standUp(machine, 'S0000013');
  [...secondLetters.tasks.values()].find((task) => !task.getTriggerValue()).setTriggerValue(true);
  const curse = standUp(machine, 'S0000977');
  const ownStart = standUp(machine, '_STARTIB');
  const handedCurse = standUp(machine, 'S0000977');
  const handedStart = standUp(machine, '_STARTHD');
  curse.questStartTime = ownStart.questStartTime = 100;
  handedCurse.questStartTime = handedStart.questStartTime = 5000;
  return { save: JSON.parse(JSON.stringify(machine.getSaveData())), older, younger, firstLetters, secondLetters, curse, ownStart, handedStart };
}

test('a save the faults left is mended at load: one backbone (the oldest, holding every start and letter either spent), the further copy of a doubled step, one curse with the commission handed beside the second dropped, and a court step whose start was spent with nothing begun asked again', () => {
  const fault = faultySave();
  const { machine } = machineWith();
  quietly(() => machine.restoreSaveData(fault.save));
  const mended = repairMainStory(machine);
  assert.deepEqual(mended, { singles: 2, starts: 1, steps: 1, rearmed: ['S0000007'] });
  assert.equal(mendedAnything(mended), true);
  const [backbone] = copiesOf(machine, 'S0000999');
  assert.equal(copiesOf(machine, 'S0000999').length, 1);
  assert.equal(backbone.uid, fault.older.uid, 'the oldest stays');
  assert.equal(startAction(backbone, 'S.42').isComplete, true, 'Morgiah\'s start, spent by the copy, stays spent');
  assert.equal(backbone.tasks.get('S.46').actions.find((action) => action.constructor.typeName === 'GivePc').isComplete, true, 'her letter is not given twice');
  assert.equal(startAction(backbone, 'S.37').isComplete, false, 'Cyndassa asks again');
  assert.deepEqual(copiesOf(machine, 'S0000013').map((quest) => quest.uid), [fault.secondLetters.uid], 'the copy that went further');
  assert.deepEqual(copiesOf(machine, 'S0000977').map((quest) => quest.uid), [fault.curse.uid]);
  assert.deepEqual(copiesOf(machine, '_STARTHD'), [], 'the commission handed with the second curse');
  assert.equal(copiesOf(machine, '_STARTIB').length, 1, 'the game\'s own start stays');
  assert.deepEqual(repairMainStory(machine), { singles: 0, starts: 0, steps: 0, rearmed: [] }, 'a mended save needs nothing more');
});

test('a spent court start is asked again only where its step never began, does not run and the story did not go on past it', () => {
  for (const [options, why] of [[{ werebeastBegan: true }, 'Werebeast began'], [{ courierBegan: true }, 'the Emperor\'s Courier began after it']]) {
    const { machine } = machineWith();
    quietly(() => machine.restoreSaveData(faultySave(options).save));
    assert.deepEqual(repairMainStory(machine).rearmed, [], why);
    assert.equal(startAction(copiesOf(machine, 'S0000999')[0], 'S.37').isComplete, true, why);
  }
});

test('the bridge mends the main story as a save loads', () => {
  const page = () => createQuestBridge({
    data: { readListTable: () => '', getQuestSourceLines: sourcesWith() },
    world: { getFactionData: (id) => ({ id, type: 4, rep: 0, name: 'Royal', parent: 0, flags: 0 }) },
    classicSeconds: () => 0, skySeconds: () => 0, worldSeconds: () => 0, raisedSeconds: () => 0,
    playerEntity: { level: 1, name: 'Tester', gender: 'male' }, addHUDText: () => {},
  }, { label: 'mainstory' });
  quietly(() => {
    const first = page();
    standUp(first.machine, 'S0000999');
    standUp(first.machine, 'S0000999');
    const second = page();
    second.restore(JSON.parse(JSON.stringify(first.snapshot())));
    assert.equal(copiesOf(second.machine, 'S0000999').length, 1);
  });
});
