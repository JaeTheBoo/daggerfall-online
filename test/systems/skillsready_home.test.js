// "Skills ready" under a character's home (src/systems/advancement.js countReadyToImprove): the tile counts a skill
// only when the home's raise wait is over, as the home last told it (src/systems/heldWaits.js). The page's own clock
// opening its own gate is not enough: a loiter moves that clock and the home's wait stands. With no home no wait is
// told, and the page's gate alone decides. A loiter's hours are told to the home through its session
// (src/systems/loiterHome.js): whole hours, and nothing where there is no home.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { countReadyToImprove } from '../../src/systems/advancement.js';
import { SKILLS } from '../../src/systems/skills.js';
import { createCharacter } from '../../src/systems/chargen.js';
import { tellHeldWaits, forgetHeldWaits, heldWaitMs } from '../../src/systems/heldWaits.js';
import { setLoiterHome, loiterLeft, loiterDone } from '../../src/systems/loiterHome.js';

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
