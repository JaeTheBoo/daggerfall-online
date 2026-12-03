// "Skills ready" under a character's home (src/systems/advancement.js countReadyToImprove): the tile counts a skill
// a rest now raises. The home's raise wait (src/systems/heldWaits.js) holds the raise, and the page's own clock opening
// its own gate is not enough: a loiter moves that clock and the home's wait stands. But online a rest that sleeps a
// night moves both clocks eight hours, past both waits, so an open night is enough (src/systems/restRaise.js). The
// Stats page's line reads the same answer. With no home no wait is told, and the page's gate alone decides. A
// loiter's hours are told to the home through its session (src/systems/loiterHome.js): whole hours, and nothing where
// there is no home.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { countReadyToImprove, skillAdvanceProgress } from '../../src/systems/advancement.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { tellHeldWaits, forgetHeldWaits, heldWaitMs } from '../../src/systems/heldWaits.js';
import { setLoiterHome, loiterLeft, loiterDone } from '../../src/systems/loiterHome.js';
import { skillsRestRaises, withRestRaise, homeRaiseWaitMinutes } from '../../src/systems/restRaise.js';
import { setSharedClock, setOwnMinutes } from '../../src/systems/worldTick.js';
import { skillTickText } from '../../src/ui/enhanced/enhancedMenu.js';

afterEach(() => {
  setSharedClock(null);
  forgetHeldWaits();
});

/** A character with two skills that have earned a rise. */
function readyCharacter() {
  const career = {
    name: 'W', hitPointsPerLevel: 12, advancementMultiplier: 1.5,
    strength: 60, intelligence: 40, willpower: 45, agility: 55, endurance: 60, personality: 40, speed: 50, luck: 50,
    primarySkills: [SKILLS.LongBlade, SKILLS.Axe, SKILLS.CriticalStrike],
    majorSkills: [SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping],
    minorSkills: [SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
  };
  /** @type {any} */
  const entity = { isPlayer: true, reflexes: 2, items: [] };
  createCharacter(entity, career, 16, { rolls: () => 0 });
  entity.level = 7;
  entity.skillUses[SKILLS.ShortBlade] = 20_000;
  entity.skillUses[SKILLS.Backstabbing] = 20_000;
  return entity;
}

test('skills ready online: an open night passes the home\'s raise wait and the character\'s gate, and the Stats page says what the tile counts (mutants: the night unread; the home\'s wait unread; the page\'s night or wait line dropped)', () => {
  const entity = readyCharacter();
  const lastCheck = entity.lastSkillCheckTime;
  setSharedClock(() => 5_000_000);
  const lineFor = (/** @type {number} */ ownNow) => skillTickText(withRestRaise(skillAdvanceProgress(entity, SKILLS.ShortBlade, { now: ownNow }), entity, ownNow));

  // the character's gate open, the home's raise wait running, a night open: the rest sleeps the night and raises them
  const gateOpen = lastCheck + 400;
  setOwnMinutes(gateOpen);
  tellHeldWaits({ raise: 600 });
  assert.equal(skillsRestRaises(entity, gateOpen), 2, 'the night passes the home\'s wait');
  assert.equal(lineFor(gateOpen), 'Ready - rest to raise it', 'a trip moves no wait the home keeps');

  // the same, but the home will not take a night yet: nothing raises them until the sooner of the two waits ends
  tellHeldWaits({ raise: 600, night: 300 });
  assert.equal(skillsRestRaises(entity, gateOpen), 0);
  assert.equal(homeRaiseWaitMinutes(entity, gateOpen), 5, 'the night\'s five minutes, sooner than the raise\'s ten');
  assert.equal(lineFor(gateOpen), 'Ready - a rest can raise it in 5 minutes');
  tellHeldWaits({ raise: 120, night: 300 });
  assert.equal(lineFor(gateOpen), 'Ready - a rest can raise it in 2 minutes', 'the raise\'s two, sooner than the night\'s');

  // no wait told: any rest or trip raises them
  forgetHeldWaits();
  assert.equal(skillsRestRaises(entity, gateOpen), 2);
  assert.equal(lineFor(gateOpen), 'Ready - rest or travel to raise it');

  // the character's gate shut: a night passes it too, and without one the page says the gate's hours
  const gateShut = lastCheck + 60;
  setOwnMinutes(gateShut);
  assert.equal(skillsRestRaises(entity, gateShut), 2, 'the night moves the character\'s clock past its gate');
  assert.equal(lineFor(gateShut), 'Ready - rest to raise it');
  entity.restNightAt = gateShut - 10;
  assert.equal(skillsRestRaises(entity, gateShut), 0, 'a short rest moves no clock');
  assert.equal(lineFor(gateShut), 'Ready - a rest or a trip raises it once 6 more hours have passed');
});

test('skills ready offline: no night is asked, and the character\'s gate alone decides', () => {
  const entity = readyCharacter();
  const lastCheck = entity.lastSkillCheckTime;
  assert.equal(skillsRestRaises(entity, lastCheck + 60), 0, 'the gate shut: a rest of too few hours raises nothing');
  assert.equal(skillsRestRaises(entity, lastCheck + 400), 2);
  const reading = withRestRaise(skillAdvanceProgress(entity, SKILLS.ShortBlade, { now: lastCheck + 60 }), entity, lastCheck + 60);
  assert.deepEqual([reading.byNight, reading.homeWait], [false, 0]);
});

test('skills ready: counted only once the home\'s raise wait is over; with no wait told, as the page\'s own gate has it (mutants: the home\'s wait not read)', () => {
  const career = {
    name: 'W', hitPointsPerLevel: 12, advancementMultiplier: 1.5,
    strength: 60, intelligence: 40, willpower: 45, agility: 55, endurance: 60, personality: 40, speed: 50, luck: 50,
    primarySkills: [SKILLS.LongBlade, SKILLS.Axe, SKILLS.CriticalStrike],
    majorSkills: [SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping],
    minorSkills: [SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
  };
  /** @type {any} */
  const entity = { isPlayer: true, reflexes: 2, items: [] };
  createCharacter(entity, career, 16, { rolls: () => 0 });
  entity.level = 7;
  entity.skillUses[SKILLS.LongBlade] = 20_000;
  entity.skillUses[SKILLS.Dodging] = 20_000;
  forgetHeldWaits();
  const open = countReadyToImprove(entity);
  assert.ok(open > 0, 'skills have earned a rise (guard)');
  tellHeldWaits({ raise: 600 }, 1_000);
  assert.ok(heldWaitMs('raise', 1_000) > 0);
  assert.equal(countReadyToImprove(entity), 0, 'the home\'s wait runs: none is ready');
  tellHeldWaits({ night: 300 }, 1_000);
  assert.equal(countReadyToImprove(entity), open, 'the home told no raise wait: ready, whatever the night\'s is');
  forgetHeldWaits();
  assert.equal(countReadyToImprove(entity), open);
});

test('a loiter told: whole hours through the home\'s session, none with no home or no whole hour', async () => {
  /** @type {number[]} */
  const told = [];
  const session = { loiter: async (/** @type {number} */ h) => (told.push(h), { ok: true }) };
  assert.equal(await loiterDone(3), null, 'no home: nothing told');
  setLoiterHome(session);
  assert.deepEqual(await loiterDone(3), { ok: true });
  assert.equal(await loiterDone(0), null);
  assert.deepEqual(await loiterDone(2.9), { ok: true });
  assert.deepEqual(told, [3, 2]);
  loiterLeft({});
  assert.deepEqual(await loiterDone(1), { ok: true }, 'another session leaving is not this one');
  loiterLeft(session);
  assert.equal(await loiterDone(1), null);
});
