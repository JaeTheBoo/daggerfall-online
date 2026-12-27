// THE COMMISSION IN HAND AND ITS WRIT. A character born outside Privateer's Hold (a family's heir at its seat, the fixed
// city's bench, a dev boot) holds the commission from the first tick, and the same gate begins the main quest in the city
// of Daggerfall. The world's start host picks the Hold's quest or the commission in hand, once a character. The opened
// commission is the Crown's writ of passage to Daggerfall: a harbor master lists that port for nothing, and a booked
// voyage whose port lies past the Bay's table sails the sea lanes round the land.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

import { BAY_START_QUEST, HAND_START_QUEST } from '../../../src/systems/starts/starts.js';
import { gameStartQuests } from '../../../src/scenes/quest/questBridge.js';
import { createStartsHost, WRIT_PORT } from '../../../src/scenes/startsHost.js';
import { REGION_NAMES } from '../../../src/formats/mapsFile.js';
import { sheetFor } from '../../../src/systems/questlines/qlSheets.js';
import { planRoute, planSeaLanes, LANE_CELL, LANE_MARGIN } from '../../../src/systems/travel/travelRoute.js';
import { createPassageHost } from '../../../src/scenes/naval/passageHost.js';
import { PASSAGE_TEXT } from '../../../src/systems/naval/passage.js';
import { ROOT } from '../../qlSources.mjs';
import { bay, logOf } from '../../bayStart.mjs';
import { hostText } from '../../hostText.mjs';

const readSource = (path) => readFileSync(join(ROOT, path), 'utf8');

/** Opens the start's commission in the player's pack: held, then its seal broken. */
function openCommission(start, quest) {
  const commission = quest.getItem({ name: 'commission' });
  commission.setPlayerClicked();
  start.pack.add('commission');
  start.tick(1);
  commission.useClicked = true;
  start.tick(1);
}

test('the commission in hand (_STARTHD): given at the first tick, never by a reward window; opened, Daggerfall is revealed and nothing starts outside it; in its streets _BRISIEN begins and the start ends (mutants: given by `give pc`, the gate)', () => {
  const start = bay();
  start.at('wilds');
  const quest = start.m.startQuestByName(HAND_START_QUEST);
  start.tick(2);
  assert.equal(start.given.length, 1, 'in the pack');
  assert.match(start.said[0]?.text ?? '', /pressed an oilskin case into your hands/);
  assert.deepEqual(logOf(quest), [[0, 1010]]);
  assert.doesNotMatch(
    readSource('src/systems/starts/quests/_STARTHD.txt'),
    /give pc/,
    "given by `get item`: GivePc's plain form is a reward's window, its silent one waits for a town by day",
  );
  openCommission(start, quest);
  assert.deepEqual(start.discovered, ['Daggerfall']);
  start.tick(5);
  assert.equal(start.quest('_BRISIEN'), null, 'outside Daggerfall nothing starts');
  assert.ok(start.quest(HAND_START_QUEST), 'the start still runs');
  start.at('city');
  start.tick(5);
  assert.equal(start.quest(HAND_START_QUEST), null);
  assert.ok(start.quest('_BRISIEN'));
  assert.deepEqual(
    sheetFor(HAND_START_QUEST).objectives.map((objective) => objective.id),
    ['open', 'report'],
  );
});

test("the bridge's start list: the curse and the start it is handed, and a name no start has is the Hold's (mutants: any name started)", () => {
  assert.deepEqual([...gameStartQuests(HAND_START_QUEST)], ['S0000977', HAND_START_QUEST]);
  assert.deepEqual([...gameStartQuests('_NOSUCH')], ['S0000977', BAY_START_QUEST]);
  assert.deepEqual([...gameStartQuests()], ['S0000977', BAY_START_QUEST]);
});

/** The start host over the boot's address `params` and the quest machine `machine`. */
const startsHostOf = (params, machine = null) => createStartsHost({ params: new URLSearchParams(params), machine: () => machine });

test("the start host: the Hold's quest where the boot stood Privateer's Hold (?classic), the commission in hand anywhere else; begun once a character, and settled even when the start throws (mutants: the commission in hand)", async () => {
  const begun = [];
  const hold = startsHostOf('classic=1');
  hold.begin((questName) => begun.push(questName));
  hold.begin((questName) => begun.push(questName));
  assert.deepEqual(begun, [BAY_START_QUEST], 'once');
  await hold.settled;

  const seat = startsHostOf('legacyborn=1');
  seat.begin((questName) => begun.push(questName));
  assert.deepEqual(begun, [BAY_START_QUEST, HAND_START_QUEST], 'a character the boot stood elsewhere');

  const broken = startsHostOf('');
  assert.throws(() =>
    broken.begin(() => {
      throw new Error('no bridge');
    }),
  );
  await broken.settled;
});

test("the writ: the opened commission in hand is the Crown's writ of passage to the city of Daggerfall - that port alone, while the start runs, once its seal is broken; the Hold's letter is none (mutants: the port, the seal, the task's name, the ended start, the Hold's)", () => {
  const region = REGION_NAMES.indexOf(WRIT_PORT.region);
  const daggerfall = { name: 'Daggerfall', region };
  const wayrest = { name: 'Wayrest', region: REGION_NAMES.indexOf('Wayrest') };
  const start = bay();
  const host = startsHostOf('', start.m);
  assert.equal(host.writ(daggerfall), false, 'no start running');
  start.at('wilds');
  const quest = start.m.startQuestByName(HAND_START_QUEST);
  start.tick(2);
  assert.equal(host.writ(daggerfall), false, 'sealed');
  openCommission(start, quest);
  assert.equal(host.writ(daggerfall), true, "its seal broken: the Crown's writ");
  assert.equal(host.writ(wayrest), false, "Daggerfall's alone");
  assert.equal(host.writ({ name: 'Daggerfall', region: region + 1 }), false, 'the city, not a namesake');
  const master = harbor(host.writ);
  assert.ok(master.rows().some((row) => /^Daggerfall - .*, by writ$/.test(row)), master.rows().join(' | '));
  start.at('city');
  start.tick(5);
  assert.equal(start.quest(HAND_START_QUEST), null, 'the start has ended in Daggerfall');
  assert.ok(
    [...start.m.quests.values()].some((ended) => ended.questName === HAND_START_QUEST && ended.questTombstoned),
    'its tombstone kept a week, its seal still broken',
  );
  assert.equal(host.writ(daggerfall), false, "an ended start's writ is spent");

  const hold = bay();
  const holdHost = startsHostOf('classic=1', hold.m);
  const holdQuest = hold.m.startQuestByName(BAY_START_QUEST);
  hold.tick(2);
  openCommission(hold, holdQuest);
  assert.ok(holdQuest.getTask({ name: 'opened' })?.getTriggerValue?.(), "the Hold's commission opened");
  assert.equal(holdHost.writ(daggerfall), false, "the Hold's letter carries no writ");
});

/** A friendly master at a harbor (scenes/naval/passageHost.js), `writ` the start host's: her list's rows, and the log. */
function harbor(writ) {
  const log = { shown: [], said: [], paid: [], charter: null };
  const ports = [
    { key: '207,213', name: 'Daggerfall', px: 207, py: 213, region: REGION_NAMES.indexOf('Daggerfall') },
    { key: '600,200', name: 'Sentinel', px: 600, py: 200, region: 0 },
  ];
  const runtime = {
    AllBoats: [],
    state: { CurrentBoat: null },
    sailing: false,
    isSailing() {
      return this.sailing;
    },
    StartSailing(boat) {
      this.sailing = true;
      this.state.CurrentBoat = boat;
    },
  };
  const naval = {
    charter: (_id, record) => {
      log.charter = record;
      const boat = { uid: 1, hull: 2, charter: record, GameObject: { position: [0, 0, 0] }, Cargo: { Items: [] } };
      runtime.AllBoats.push(boat);
      return boat;
    },
    charterSailed: () => true,
  };
  const passage = createPassageHost({
    naval: () => naval,
    csa: () => runtime,
    ports: () => ports,
    here: () => null,
    pixel: () => ({ x: 1564, y: -435 }),
    ether: () => false,
    place: (port) => ({ name: port.name, pixel: { x: port.px, y: port.py } }),
    canGo: () => true,
    route: () => true,
    travel: () => null,
    journeyTo: () => null,
    busy: () => false,
    standsOn: () => false,
    remount: () => {},
    player: { transportMode: 'foot', feetAt: () => [0, 0, 0], spawn: () => {} },
    gold: () => 3,
    pay: (amount) => log.paid.push(amount),
    pack: () => [],
    talk: { say: (text) => log.said.push(text), showOverlay: (window) => log.shown.push(window) },
    writ,
  });
  assert.equal(passage.offer({ id: 's', name: 'The Fair Silk', captain: null, hull: 2 }), true);
  return { log, rows: () => log.shown[0].items };
}

test("the writ at a harbor: her master lists the writ's port for nothing, asks nothing of the purse, and the booking pays nothing (passageHost.js `writ`) (mutants: the fare kept, the writ unread, the row's words)", () => {
  const { log, rows } = harbor((port) => port.name === 'Daggerfall');
  const listed = rows();
  assert.ok(listed.some((row) => /^Daggerfall - .*, by writ$/.test(row)), listed.join(' | '));
  assert.ok(listed.some((row) => /^Sentinel - .*, \d+ gold$/.test(row)), 'the others at their fares');
  log.shown[0]._pick(listed.findIndex((row) => row.startsWith('Daggerfall')));
  assert.deepEqual(log.shown[1].rows, PASSAGE_TEXT.askWrit('The Fair Silk', 'Daggerfall'), 'nothing asked of a purse of three gold');
  assert.match(log.shown[1].rows[1], /The Emperor's writ of passage pays your fare\./);
  log.shown[1].answer(true);
  assert.deepEqual(log.paid, [0], 'the Crown pays: nothing from the purse');
  assert.equal(log.charter?.fare, 0, 'her record says so');
  assert.equal(log.said.at(-1), PASSAGE_TEXT.bookedWrit('The Fair Silk', 'Daggerfall'));
});

/** Is every pixel of a sailed step's line water, and never a corner of the land cut? (a Bresenham walk) */
function sailsOpenWater(stepStart, stepEnd, isWater) {
  let { x, y } = stepStart;
  const dx = Math.abs(stepEnd.x - stepStart.x),
    dy = Math.abs(stepEnd.y - stepStart.y);
  const sx = stepStart.x < stepEnd.x ? 1 : -1,
    sy = stepStart.y < stepEnd.y ? 1 : -1;
  for (let err = dx - dy; x !== stepEnd.x || y !== stepEnd.y; ) {
    const lastX = x,
      lastY = y,
      doubled = 2 * err;
    if (doubled > -dy) {
      err -= dy;
      x += sx;
    }
    if (doubled < dx) {
      err += dx;
      y += sy;
    }
    if (!isWater(x, y)) return false;
    if (lastX !== x && lastY !== y && !isWater(x, lastY) && !isWater(lastX, y)) return false;
  }
  return true;
}

test("LONG-VOYAGE (travelRoute.js planSeaLanes): a booked voyage whose port lies past the Bay's table sails round the land the box planner cannot leave its bounds to pass - every step a boat's, ashore only at her port; another boat's crossing takes the lanes only where the box found none; a traveller ashore never (mutants: the lanes unasked, a step through a corner, the landfall anywhere)", () => {
  // a sea with one wall of land from y -250 south past the table's foot, a harbor isle at the port, the ship north-east
  const wall = (x, y) => x >= 600 && x <= 640 && y >= -250 && y <= 2000;
  const isle = (x, y) => Math.abs(x - 200) <= 1 && Math.abs(y - 200) <= 1;
  const isWater = (x, y) => !wall(x, y) && !isle(x, y);
  const from = { x: 1500, y: -100 },
    to = { x: 200, y: 200 };
  const voyage = { start: 'sea', goal: 'land', voyage: true, again: false };
  assert.equal(planRoute(from, to, { isWater, sea: voyage, lanes: false, margins: [6, 20, 60] }), null, "the box's own rungs find none");
  const plan = planRoute(from, to, { isWater, sea: voyage });
  assert.ok(plan, 'the lanes do');
  assert.deepEqual(plan.pixels[0], from);
  assert.deepEqual(plan.pixels.at(-1), to);
  assert.equal(plan.kinds.length, plan.pixels.length - 1);
  assert.ok(Math.min(...plan.pixels.map((pixel) => pixel.y)) < -250, "round the wall's north end, past the box's bounds");
  // a sailed step is a straight run over open water, and every other step one pixel
  for (let i = 1; i < plan.pixels.length; i++) {
    const stepStart = plan.pixels[i - 1],
      stepEnd = plan.pixels[i];
    if (plan.kinds[i - 1] === 'sea') assert.ok(sailsOpenWater(stepStart, stepEnd, isWater), 'sailed on water, never through a corner of the land');
    else assert.equal(Math.max(Math.abs(stepStart.x - stepEnd.x), Math.abs(stepStart.y - stepEnd.y)), 1, 'one pixel a step');
  }
  const landfall = plan.kinds.indexOf('landfall');
  assert.ok(landfall > 0 && plan.kinds.slice(0, landfall).every((kind) => kind === 'sea'), 'sailed all the way');
  assert.ok(plan.kinds.slice(landfall + 1).every((kind) => ['road', 'track', 'open'].includes(kind)), 'ashore once, then walked');
  const ashoreAt = plan.pixels[landfall];
  assert.ok(Math.max(Math.abs(ashoreAt.x - to.x), Math.abs(ashoreAt.y - to.y)) <= 3);
  // a boat of the player's own at her helm: the box first, the lanes when it finds none
  const ownBoat = planRoute(from, to, { isWater, sea: { start: 'sea', goal: 'land', again: false }, margins: [6, 20, 60] });
  assert.ok(ownBoat && ownBoat.kinds.includes('landfall'));
  assert.equal(planSeaLanes(from, to, { isWater, sea: { start: 'land', goal: 'land' } }), null, 'ashore with a boat to hand: never the lanes');
  assert.equal(planSeaLanes(from, { x: 620, y: 0 }, { isWater, sea: voyage }), null, 'a port with no water about it');
  assert.ok(LANE_MARGIN > 250 && LANE_CELL === 8);
});

test("the hosts' wiring: the world host makes the start host and begins the story through it once the bridge stands, a birth online after it, the save's start on a load, and the writ at the passage; the fixed city's bench hands the commission (mutants: each line)", () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /const starts = createStartsHost\(\{ params, machine: \(\) => questBridge\?\.machine \}\);/);
  assert.match(world, /starts\.begin\(\(start\) => \{ questBridge\.initAtGameStart\(start\); startTutorialTour\(\); \}\);/);
  assert.match(world, /if \(!questBridge\) \{ _questStartPending = true; return; \}/, 'the start kept while the bridge is still to come');
  assert.match(world, /if \(_questStartPending\) questInitAtGameStart\(\);/, 'and begun when it comes');
  assert.match(world, /if \(realmNew\) starts\.settled\.then\(realmBirth\)\.catch\(/);
  assert.match(world, /onQuestRestored: \(\) => \{ _questStarted = starts\.restored\(\); \}/);
  assert.match(world, /writ: starts\.writ \}\);/);
  assert.match(readSource('src/scenes/exterior.js'), /questBridge\.initAtGameStart\(HAND_START_QUEST\);/);
});
