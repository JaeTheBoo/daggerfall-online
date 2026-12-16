// The skill acts on the page (src/systems/raiseAct.js, trainAct.js, realmActs.js): through a home the raise, a hall's
// session and a quest's lesson are asked of the judge, each once its checkpoint lands, and the page writes the answer
// before it shows anything. The raise is shown from what the answer moved, in the pass's own order, and a refusal is
// silent; an ask the realm did not keep is asked once more. A session waits on the realm's answer in its window, and
// a lesson the shared gate holds back is kept and asked again.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ACT_KINDS, SET_FIRST } from '../../src/net/realm/actKinds.js';
import { doAct, setActHome, ACT_REFUSALS } from '../../src/systems/realmActs.js';
import { raiseThroughHome, toldPass, passBefore } from '../../src/systems/raiseAct.js';
import { trainHeldShut, lessonThroughHome, askLessons, trainThroughHome } from '../../src/systems/trainAct.js';
import { tellHeldWaits, forgetHeldWaits } from '../../src/systems/heldWaits.js';
import { setOwnMinutes } from '../../src/systems/worldTick.js';
import { SKILLS } from '../../src/systems/skills.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { buildTrainingFlow } from '../../src/ui/guildServiceWindows.js';
import { TRAINING_TOO_SOON_ID, TRAIN_SKILL_ID, TRAINING_FATIGUE_LOSS } from '../../src/systems/guild/guildServiceActions.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';

const { LongBlade: LB, Archery: AR, Running: RUN } = SKILLS;
const flush = async (n = 12) => { for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r)); };

/** A home's session as realmHome.js's: each act answered in turn by `answers`, through the page's `settle`. */
function fakeHome(...answers) {
  /** @type {Array<{ k: string, a: any }>} */
  const asked = [];
  return {
    lost: null,
    asked,
    act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      asked.push({ k, a });
      const r = typeof answers[0] === 'function' ? answers[0](k, a) : answers.length > 1 ? answers.shift() : answers[0];
      return Promise.resolve(settle(r, false));
    },
  };
}
const sheet = () => ({
  chargenDone: true, level: 1, startingLevelUpSkillSum: 100, currentLevelUpSkillSum: 100,
  career: { primarySkills: [LB, AR, RUN], majorSkills: [], minorSkills: [] },
  skills: new Array(35).fill(30), skillUses: new Array(35).fill(7), masteredSkills: [], lastSkillCheckTime: 0,
  timeOfLastSkillTraining: 0, goldPieces: 5000, items: [], fatigue: 3200, activeEffects: [], stats: { personality: 50 },
});

test('skill acts: the raise, a session and a lesson wait for their checkpoint to land, the home seeds a session, and the page writes their answers first', () => {
  for (const k of ['raise', 'train', 'lesson']) {
    assert.equal(ACT_KINDS[k].landed, true, k);
    assert.ok(SET_FIRST.includes(k), k);
  }
  assert.deepEqual([...ACT_KINDS.raise.keys], ['skills', 'skillUses', 'skillProgress', 'lastSkillCheckTime', 'currentLevelUpSkillSum']);
  // a session is paid by its own id, and an intensive one raises the skill too
  assert.deepEqual([...ACT_KINDS.train.keys], ['skillUses', 'timeOfLastSkillTraining', 'skills']);
  assert.equal(ACT_KINDS.train.gold, true);
  assert.deepEqual([...ACT_KINDS.lesson.keys], ['skillUses']);
  const i = '0123456789abcdef';
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, i }), true);
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR }), false, 'no id, no paid act');
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, f: 0.9, x: 1, i }), true);
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, x: 2, i }), false);
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, f: 3, i }), false);
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, r: 'x', i }), false, 'a seed is the home\'s hash or none');
  assert.equal(ACT_KINDS.train.ok({ g: 'a b', k: AR, i }), false);
  assert.equal(ACT_KINDS.lesson.ok({ k: 35 }), false);
  // what only the home writes: a raise's owed uses, a session's mentor
  assert.equal(ACT_KINDS.raise.ok({ o: new Array(35).fill(3) }), true);
  assert.equal(ACT_KINDS.raise.ok({ o: new Array(35).fill(-1) }), false);
  assert.equal(ACT_KINDS.train.ok({ g: 'Akatosh', k: AR, u: 20, i }), true);
  assert.equal(ACT_KINDS.lesson.ok({ k: AR, u: 1.5 }), false);
  assert.deepEqual(
    [...ACT_KINDS.master.keys],
    ['masteredSkills', 'skillUses'],
    'a mastery drops the plain uses at 100',
  );
});

test('skill acts: through a home a raise writes the answer and runs no rule of the page\'s (mutants: the rule run over the answer)', async () => {
  // uses enough for the page's own pass to raise, on a clock that lets it
  const e = { ...sheet(), lastGameMinutes: 100_000 };
  e.skillUses[LB] = 20_000;
  const skills = [...e.skills];
  skills[LB] = 31;
  setOwnMinutes(100_000);
  setActHome(fakeHome({ ok: true, set: { skills, lastSkillCheckTime: 4321 } }));
  try {
    const out = await doAct(e, 'raise', {});
    assert.equal(out.ok, true);
    assert.equal(e.skills[LB], 31);
    assert.equal(e.lastSkillCheckTime, 4321, 'the answer\'s stamp, not the page\'s clock');
    assert.equal(e.skillUses[LB], 20_000, 'the page\'s pass never ran');
  } finally {
    setActHome(null);
  }
});

test('skill acts: the told pass shows each raise in skill order, a milestone past 100, a primary\'s mastery on 100, then the level owed (mutants: the mastery; the milestone; the level-up)', () => {
  const e = sheet();
  e.skills[LB] = 99;
  e.skills[AR] = 124;
  e.skills[RUN] = 40;
  const before = passBefore(e);
  e.skills[LB] = 100;
  e.skills[AR] = 125;
  e.currentLevelUpSkillSum = 400;
  /** @type {string[]} */
  const said = [];
  const raised = toldPass(before)(e, 0, () => 0, () => said.push('level'), (i) => said.push(`master ${i}`), (i) => said.push(`raise ${i}`), (i, ms) => said.push(`milestone ${i} ${ms.at}`));
  assert.deepEqual(raised, [LB, AR].sort((a, b) => a - b));
  assert.deepEqual(said, [`raise ${LB}`, `master ${LB}`, `raise ${AR}`, `milestone ${AR} 125`, 'level']);
  assert.equal(e.readyToLevelUp, true);
  assert.deepEqual(toldPass(passBefore(e))(e, 0, () => 0, null), [], 'nothing moved, nothing said, and no level spent with no door');
});

test('skill acts: a raise through a home is shown once kept, silent when refused, and asked once more when the realm did not keep it (mutants: no second ask; asked again on words)', async () => {
  setOwnMinutes(100_000);
  const e = sheet();
  const skills = [...e.skills];
  skills[RUN] = 31;
  let shown = 0;
  const present = (/** @type {any} */ pass) => { shown++; assert.deepEqual(pass(e), [RUN]); };
  const busy = fakeHome({ ok: false, why: 'busy' }, { ok: true, set: { skills } });
  setActHome(busy);
  try {
    assert.equal(raiseThroughHome(e, present), true);
    await flush();
    assert.deepEqual(busy.asked.map((x) => x.k), ['raise', 'raise']);
    assert.equal(shown, 1);
    const twice = fakeHome({ ok: false, why: 'busy' });
    setActHome(twice);
    raiseThroughHome(e, present);
    await flush();
    assert.equal(twice.asked.length, 2, 'once more, and no more');
    const words = fakeHome({ ok: false, why: 'The realm refused this change. Try again later.' });
    setActHome(words);
    raiseThroughHome(e, present);
    await flush();
    assert.equal(words.asked.length, 1, 'the judge\'s own refusal is final');
    assert.equal(shown, 1);
  } finally {
    setActHome(null);
  }
  assert.equal(raiseThroughHome(e, present), false, 'with no home the page runs its own pass');
});

test('skill acts: the page asks no session the held clock holds shut, by the wait the home told, and asks a raise at any time (mutants: the told wait unread; a raise held to a wait)', () => {
  setOwnMinutes(100_000);
  const e = sheet();
  forgetHeldWaits();
  assert.equal(ACT_REFUSALS.raise(e, {}), null);
  assert.equal(ACT_REFUSALS.train(e, { g: 'Akatosh', k: AR }), null);
  assert.equal(ACT_REFUSALS.lesson(e, { k: AR }), null);
  tellHeldWaits({ train: 100 });
  try {
    assert.equal(ACT_REFUSALS.raise(e, {}), null, 'training\'s wait holds no raise');
    assert.notEqual(ACT_REFUSALS.train(e, { g: 'Akatosh', k: AR }), null);
    assert.notEqual(ACT_REFUSALS.lesson(e, { k: AR }), null);
  } finally {
    forgetHeldWaits();
  }
  assert.notEqual(ACT_REFUSALS.train(e, { g: 'FightersGuild', k: AR }), null, 'a guild trains no stranger');
  assert.equal(ACT_REFUSALS.raise({ ...e, lastSkillCheckTime: 100_000 - 1 }, {}), null, 'a minute after the last check');
  assert.notEqual(ACT_REFUSALS.raise({ ...e, chargenDone: false }, {}), null, 'no character yet');
});

const rows = (/** @type {number} */ id) => [{ text: `rsc:${id}`, center: true }];
const idOf = (/** @type {any} */ box) => Number(/rsc:(\d+)/.exec(box?.rows?.[0]?.text ?? '')?.[1] ?? NaN);

test('skill acts: online a hall\'s session waits on the realm, pays and spends its hours on the yes with the uses its answer brings, and a held wait answers "too soon" before the price (mutants: the page\'s own roll; the held wait unread)', async () => {
  setOwnMinutes(100_000);
  const e = { ...sheet(), guildMemberships: { mortal: { [GUILDS.FightersGuild.guildGroup]: { guild: 'FightersGuild', rank: 0, lastRankChange: 0 } }, vampire: {} } };
  const member = e.guildMemberships.mortal[GUILDS.FightersGuild.guildGroup];
  const uses = [...e.skillUses];
  uses[AR] += 40;
  const home = fakeHome({ ok: true, set: { skillUses: uses, timeOfLastSkillTraining: 100_000 } });
  setActHome(home);
  try {
    /** @type {any[]} */
    const applied = [];
    const f = buildTrainingFlow(e, GUILDS.FightersGuild, member, {
      rows, now: () => 100_000, rolls: () => 0.99, applyTraining: (r, price) => applied.push([r.skill, r.tally, r.advanceMinutes, r.fatigueLoss, price]),
    });
    f.input('KeyY');
    f.input('Enter');
    assert.equal(f.top.waiting, true, 'the window asks the realm');
    await flush();
    const { i, ...asked } = home.asked[0].a;
    assert.match(i, /^[0-9a-f]{16}$/, 'a paid act, by its own id');
    assert.deepEqual([home.asked.length, home.asked[0].k, asked], [1, 'train', { g: 'FightersGuild', k: AR, f: 1 }], "the hall's first skill, at its band");
    assert.equal(idOf(f.top), TRAIN_SKILL_ID);
    assert.equal(applied.length, 1);
    assert.deepEqual(applied[0].slice(1, 4), [0, 180, TRAINING_FATIGUE_LOSS], 'no tally of the page\'s: the uses came in the answer');
    assert.equal(applied[0][4], 0, "the home's change paid: the page pays nothing of its own");
    assert.equal(e.timeOfLastSkillTraining, 100_000);
    tellHeldWaits({ train: 600 });
    assert.equal(trainHeldShut(), true);
    const shut = buildTrainingFlow(e, GUILDS.FightersGuild, member, { rows, now: () => 200_000 });
    assert.equal(idOf(shut.top), TRAINING_TOO_SOON_ID, 'told before the price');
  } finally {
    forgetHeldWaits();
    setActHome(null);
  }
});

test("skill acts: online an intensive session asks the realm with its mark, and on the yes the page's own clock spends its four days and the mod's lines stand first (mutants: the intensive mark; the page's days)", async () => {
  setOwnMinutes(100_000);
  const e = sheet();
  const home = fakeHome({ ok: true, set: { timeOfLastSkillTraining: 100_000 } });
  setActHome(home);
  try {
    /** @type {any[]} */
    const applied = [];
    /** @type {any[]} */
    let said = [];
    const intense = [{ rows: [{ text: 'intense', center: true }] }];
    trainThroughHome(e, {
      g: 'Akatosh', k: AR, minutes: 100_000, f: 0.9, x: true, intense, rows,
      apply: (r, price) => applied.push([r.advanceMinutes, price]),
      answer: (b) => ((said = b), true),
    });
    await flush();
    assert.deepEqual({ ...home.asked[0].a, i: 'id' }, { g: 'Akatosh', k: AR, f: 0.9, x: 1, i: 'id' });
    assert.deepEqual(applied, [[180 + 4 * 24 * 60, 0]], "the session's hours and the four days, on the page's own clock");
    assert.deepEqual([said[0], idOf(said[1])], [intense[0], TRAIN_SKILL_ID]);
  } finally {
    setActHome(null);
  }
});

test('skill acts: online a quest\'s lesson is owed in the save and asked of the home; one the shared gate holds back waits (mutants: the lesson tallied on the page)', async () => {
  const e = sheet();
  setActHome(null);
  assert.equal(lessonThroughHome(e, AR), false, 'with no home the quest tallies it itself');
  const home = fakeHome({ ok: true, set: {} });
  setActHome(home);
  try {
    tellHeldWaits({ train: 600 });
    assert.equal(lessonThroughHome(e, AR), true);
    await flush();
    assert.deepEqual(e.lessons, [AR], 'owed while the gate is shut');
    assert.equal(home.asked.length, 0);
    const back = sheet();
    restorePlayer(back, snapshotPlayer(e));
    assert.deepEqual(back.lessons, [AR], 'the save keeps it');
    forgetHeldWaits();
    askLessons(e, true);
    await flush();
    assert.deepEqual(home.asked, [{ k: 'lesson', a: { k: AR } }], 'asked once the gate opens');
    assert.deepEqual(e.lessons, [], 'and owed no more');
  } finally {
    forgetHeldWaits();
    setActHome(null);
  }
});
