// The page's door for the skills the server holds (src/systems/practiceDoor.js): through a home its tally of one
// counts in `practice`, which the save carries and never lowers; in a room the game server runs, the server counts
// the run, the swim, the jump and Stealth, so the page tallies none of them, and a Stealth check of its own goes to
// the server. The world tick's run stops on a climb, and a journey's swim counts its real minutes, as its run does.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS, tallySkill, tallyMovementSkill } from '../../src/systems/skills.js';
import {
  setPracticeHome,
  setPracticeServed,
  setPracticeFree,
  setPracticeRoom,
  practiceRoom,
  servedCounts,
  practiceSaved,
} from '../../src/systems/practiceDoor.js';
import { startGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { tickPlayerMinutes } from '../../src/systems/worldTick.js';
import { setTimeScale } from '../../src/systems/timeScale.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';

const { Running: RUN, Climbing: CLIMB, Stealth: STEALTH, Swimming: SWIM, LongBlade } = SKILLS;
const fresh = () => ({ skills: new Array(35).fill(30), skillUses: new Array(35).fill(0), masteredSkills: [] });
const tickEntity = () => ({
  chargenDone: true, skillUses: new Array(35).fill(0), stats: { strength: 50, endurance: 50 },
  skills: 30, activeEffects: [], lastSkillCheckTime: 0, fatigue: 3200, health: 50, maxHealth: 50,
});
const sinks = () => ({ drainFatigue() {}, hurt() {}, heal() {}, drainMagicka() {}, restoreFatigue() {}, restoreMagicka() {}, say() {} });

test('practice door: through a home every tally counts its practice, the page\'s own skills for the measure too, and only then (mutants: no count)', () => {
  const e = fresh();
  setPracticeHome(false);
  tallySkill(e, RUN, 1);
  assert.equal(e.practice, undefined, 'no home, no practice');
  setPracticeHome(true);
  try {
    tallyMovementSkill(e, RUN);
    tallySkill(e, CLIMB, 1);
    tallySkill(e, LongBlade, 1);
    assert.deepEqual(e.practice, { [RUN]: 1, [CLIMB]: 1, [LongBlade]: 1 }, 'the page\'s own skills count theirs for the measure');
    assert.equal(e.skillUses[RUN], 2);
    e.skillUses[STEALTH] = 20_000;
    tallySkill(e, STEALTH, 1);
    assert.equal(e.practice[STEALTH], undefined, 'a use the clamp took counts none');
  } finally {
    setPracticeHome(false);
  }
});

test('practice door: in a room the game server runs, the page tallies none of what it counts there (mutants: served tallied)', () => {
  const e = fresh();
  setPracticeHome(true);
  setPracticeServed(() => true);
  try {
    for (const id of [RUN, SWIM, SKILLS.Jumping, STEALTH]) {
      assert.equal(servedCounts(id), true);
      tallySkill(e, id, 1);
      assert.equal(e.skillUses[id], 0, `skill ${id}`);
    }
    tallySkill(e, CLIMB, 1);
    assert.equal(e.skillUses[CLIMB], 1, 'the game server counts no climb');
    assert.deepEqual(e.practice, { [CLIMB]: 1 });
    setPracticeHome(false);
    tallySkill(e, RUN, 1);
    assert.equal(e.skillUses[RUN], 1, 'a character with no home counts its own');
  } finally {
    setPracticeServed(null);
    setPracticeHome(false);
  }
});

test('practice door: in a served room a batch the page sends free is never stepped, so the page counts its run, swim and jump, and never Stealth (mutants: the free batch unread)', () => {
  const e = fresh();
  setPracticeHome(true);
  setPracticeServed(() => true);
  let free = true;
  setPracticeFree(() => free);
  try {
    for (const id of [RUN, SWIM, SKILLS.Jumping]) {
      assert.equal(servedCounts(id), false, `skill ${id}`);
      tallySkill(e, id, 1);
    }
    assert.equal(servedCounts(STEALTH), true, 'the server counts Stealth against its own foes, free or not');
    assert.deepEqual(e.practice, { [RUN]: 1, [SWIM]: 1, [SKILLS.Jumping]: 1 }, 'a buffed run is claimed');
    free = false;
    assert.equal(servedCounts(RUN), true, 'a batch the server steps is its own');
  } finally {
    setPracticeFree(null);
    setPracticeServed(null);
    setPracticeHome(false);
  }
});

test('practice door: in a served room a Stealth check the page makes goes to the server, one frame a check, and no motion does (mutants: sneak unsent)', () => {
  const e = fresh();
  const told = [];
  setPracticeHome(true);
  setPracticeServed(() => true, () => told.push('sneak'));
  try {
    for (const id of [RUN, SWIM, SKILLS.Jumping]) tallySkill(e, id, 1);
    assert.deepEqual(told, [], 'the server replays the motion itself');
    tallySkill(e, STEALTH, 1);
    tallySkill(e, STEALTH, 1);
    assert.deepEqual(told, ['sneak', 'sneak']);
    assert.deepEqual([e.skillUses[STEALTH], e.practice], [0, undefined], 'the page counts and claims none');
    setPracticeServed(() => false, () => told.push('sneak'));
    tallySkill(e, STEALTH, 1);
    assert.equal(told.length, 2, 'outside a served room nothing goes up');
    assert.ok(e.skillUses[STEALTH] > 0, 'and the page counts its own');
    setPracticeServed(() => true);
    tallySkill(e, STEALTH, 1);
    assert.equal(told.length, 2, 'a door with no server to tell drops it');
  } finally {
    setPracticeServed(null);
    setPracticeHome(false);
  }
});

test('practice door: the save carries the practice, whole counts of every slot', () => {
  assert.deepEqual(practiceSaved({ [RUN]: 4, [LongBlade]: 2, [CLIMB]: -1, 35: 1 }), { [RUN]: 4, [LongBlade]: 2 });
  const e = { ...tickEntity(), name: 'Pace', practice: { [RUN]: 7 } };
  const snap = snapshotPlayer(e);
  assert.deepEqual(snap.practice, { [RUN]: 7 });
  const back = { ...tickEntity() };
  restorePlayer(back, { ...snap, practice: { [RUN]: 9 } });
  assert.deepEqual(back.practice, { [RUN]: 9 });
});

test('practice door: a climb begun at a run counts the climb alone, and a journey swims its real minutes (mutants: the run on a climb; the journey swim)', () => {
  const climber = tickEntity();
  tickPlayerMinutes({ entity: climber, classicMinutes: 0, dt: 1.0, sinks: sinks(), activity: { runningTally: true, climbing: true }, rolls: () => 0.5 });
  assert.equal(climber.skillUses[RUN], 0);
  const swimmer = (scale) => {
    const e = tickEntity();
    setTimeScale(scale);
    try {
      let minutes = 0;
      for (let i = 0; i < 12; i++) {
        tickPlayerMinutes({ entity: e, classicMinutes: minutes, dt: 5.0, sinks: sinks(), activity: { swimming: true }, rolls: () => 0.99 });
        minutes += 1;
      }
    } finally {
      setTimeScale(1);
    }
    return e.skillUses[SWIM];
  };
  assert.equal(swimmer(1), 12, 'a use each game minute');
  assert.equal(swimmer(4), 3, 'a journey four times as fast: a use each four game minutes');
});

test("practice door: through a home the page names the cell or the place its open socket stands in, and its layer; nothing else (mutants: the home unread; the socket's state; the room's kind; the layer)", () => {
  const s = { status: 'open', room: 'world:10,20', layer: 0 };
  setPracticeRoom(() => s);
  try {
    setPracticeHome(false);
    assert.deepEqual(practiceRoom(), {}, 'no home, no room');
    setPracticeHome(true);
    assert.deepEqual(practiceRoom(), { wr: 'world:10,20' }, 'a cell, its own layer');
    s.layer = 2;
    assert.deepEqual(practiceRoom(), { wr: 'world:10,20', ly: 2 });
    s.room = 'interior:m5.3';
    assert.deepEqual(practiceRoom(), { wr: 'interior:m5.3', ly: 2 }, 'a place');
    s.status = 'connecting';
    assert.deepEqual(practiceRoom(), {}, 'a socket not open');
    s.status = 'open';
    s.room = 'town:x';
    assert.deepEqual(practiceRoom(), {}, 'a room no pupil stands in');
    setPracticeRoom(null);
    assert.deepEqual(practiceRoom(), {}, 'no session');
  } finally {
    setPracticeRoom(null);
    setPracticeHome(false);
  }
});

test('practice door: the world wires the online session as the page starts, with or without a game server (mutants: the session unwired)', () => {
  const s = { status: 'open', room: 'world:3,4', layer: 0 };
  setPracticeHome(true);
  try {
    startGsShadowHost({}, () => s, null, { url: null, log: () => {} });
    assert.deepEqual(practiceRoom(), { wr: 'world:3,4' });
  } finally {
    setPracticeRoom(null);
    setPracticeHome(false);
  }
});
