// "Skills ready" (src/systems/advancement.js countReadyToImprove): the tile counts a skill a rest now raises. Online a
// raise has no wait, so a rest raises whatever the uses have earned, whatever the character's clock or the home's
// training wait says, and the Stats page's line says so. Offline DFU's six-hour gate on the character's clock decides.
// A loiter's hours are told to the home through its session (src/systems/loiterHome.js): whole hours, and nothing where
// there is no home.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { countReadyToImprove, skillAdvanceProgress, skillCheckWait } from '../../src/systems/advancement.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { tellHeldWaits, forgetHeldWaits } from '../../src/systems/heldWaits.js';
import { setLoiterHome, loiterLeft, loiterDone } from '../../src/systems/loiterHome.js';
import { skillTickText } from '../../src/ui/enhanced/enhancedMenu.js';

afterEach(() => {
  forgetHeldWaits();
});

/** A character with two skills that have earned a rise, online or not. @param {boolean} online */
function readyCharacter(online) {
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
  entity._online = online;
  return entity;
}

test('skills ready online: a rest raises them a minute after the last check, with a training wait told, and the Stats page says so (mutants: a raise held to a wait online)', () => {
  const entity = readyCharacter(true);
  const justChecked = entity.lastSkillCheckTime + 1;
  const lineFor = (/** @type {number} */ ownNow) => skillTickText(skillAdvanceProgress(entity, SKILLS.ShortBlade, { now: ownNow }));
  assert.equal(skillCheckWait(entity, justChecked), 0, 'no gate on the character\'s clock');
  assert.equal(countReadyToImprove(entity, { now: justChecked }), 2);
  assert.equal(lineFor(justChecked), 'Ready - rest or travel to raise it');
  tellHeldWaits({ night: 300, train: 600 });
  assert.equal(countReadyToImprove(entity, { now: justChecked }), 2, 'the night\'s and training\'s waits hold no raise');
  assert.equal(lineFor(justChecked), 'Ready - rest or travel to raise it');
});

test('skills ready offline: the character\'s gate alone decides', () => {
  const entity = readyCharacter(false);
  const lastCheck = entity.lastSkillCheckTime;
  assert.equal(countReadyToImprove(entity, { now: lastCheck + 60 }), 0, 'the gate shut: a rest of too few hours raises nothing');
  assert.equal(countReadyToImprove(entity, { now: lastCheck + 400 }), 2);
  assert.equal(
    skillTickText(skillAdvanceProgress(entity, SKILLS.ShortBlade, { now: lastCheck + 60 })),
    'Ready - a rest or a trip raises it once 6 more hours have passed',
  );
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
