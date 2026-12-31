// The special gems that move the wearer's own body (src/systems/specialGems/bodyGems.js): Wayfinder's pace, which the
// motor reads through skills.js, and Sky Step's jump in mid-air, which the motor makes. And what a giant's body does
// besides its damage (giantForm.js): it reaches farther, and keeps its feet.
import '../../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { setPvpFight } from '../../../src/combat/pvpPotions.js';
import { WEAPON_REACH, playerMeleeCanHit } from '../../../src/combat/playerWeapon.js';
import { Collider } from '../../../src/player/collider.js';
import { PlayerMotor } from '../../../src/player/motor.js';
import {
  _resetBlowEffectsForTests,
  blowEffectOf,
  drainBlowEffects,
  queueBlowEffect,
} from '../../../src/systems/blowEffects.js';
import { setSpireRecovery } from '../../../src/systems/sigil/sigilSetPowers.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { airJumpsOf, fullStrideOf, runStrideOf, walkStrideOf } from '../../../src/systems/skills.js';
import { bodyGemsFold, isRoaming } from '../../../src/systems/specialGems/bodyGems.js';
import { noteWeaponHit } from '../../../src/systems/specialGems/attackNotes.js';
import { hurtGems } from '../../../src/systems/specialGems/guardGems.js';
import { NEVER, endGemScene, gemScene } from '../../gemScene.mjs';

afterEach(() => {
  endGemScene();
  _resetBlowEffectsForTests();
});
const near = (one, other) => assert.ok(Math.abs(one - other) < 1e-9, `${one} is not ${other}`);

test('Wayfinder raises the run by ten per cent, away from a fight, and never the walk', () => {
  const { player } = gemScene(['wayfinder']);
  computeEntityMods(player);
  const plain = { ...player, _mods: undefined };
  near(runStrideOf(player), runStrideOf(plain) + 0.1);
  near(fullStrideOf(player), fullStrideOf(plain) + 0.1);
  near(runStrideOf(player, false), runStrideOf(plain));
  assert.equal(walkStrideOf(player), walkStrideOf(plain));
});

test('a hit ends the pace for five seconds, the player’s own and an enemy’s', () => {
  const { player, wait } = gemScene(['wayfinder']);
  for (const hit of [() => noteWeaponHit(player, null), () => hurtGems(player, 5, 'melee', NEVER)]) {
    assert.equal(isRoaming(player), true);
    hit();
    wait(4.9);
    assert.equal(isRoaming(player), false);
    wait(0.2);
  }
  assert.equal(isRoaming(player), true);
});

test('both rest in a fight with a player and in an Elite Gate', (t) => {
  t.after(() => {
    setPvpFight(false);
    setSpireRecovery(null);
  });
  const { player } = gemScene(['wayfinder', 'skyStep']);
  assert.deepEqual(bodyGemsFold(player), { roamMore: 10, airJumps: 1 });
  setPvpFight(true);
  assert.equal(bodyGemsFold(player), null);
  setPvpFight(false);
  setSpireRecovery(() => 3);
  assert.equal(bodyGemsFold(player), null);
});

test('Sky Step gives one jump more, and a player without it none', () => {
  const { player } = gemScene(['skyStep']);
  assert.deepEqual(bodyGemsFold(player), { roamMore: 0, airJumps: 1 });
  computeEntityMods(player);
  assert.equal(airJumpsOf(player), 1);
  assert.equal(airJumpsOf({}), 0);
});

const STILL = { forward: 0, strafe: 0, run: false, jump: false, up: false, down: false };
const STEP_S = 1 / 60;
/** A motor at rest on ground at 0, whose body may jump `airJumps` times in mid-air. */
function standing(airJumps, ground = () => 0) {
  const motor = new PlayerMotor(new Collider(ground), { speed: 50, running: 30, swimming: 30, airJumps });
  motor.spawn(0, ground(0), 0);
  for (let i = 0; i < 30; i++) motor.update(STEP_S, STILL, 0);
  return motor;
}
/** Runs the motor on, with the jump key down on the given steps. Answers the highest point it came to. */
function highest(motor, jumpsAt, steps = 180) {
  let top = 0;
  for (let i = 0; i < steps; i++) {
    motor.update(STEP_S, { ...STILL, jump: jumpsAt.includes(i) }, 0);
    top = Math.max(top, motor.pos[1]);
  }
  return top;
}

test('a jump in mid-air rises once more, and a second one waits for the ground', () => {
  const plain = highest(standing(0), [0, 12]);
  const twice = highest(standing(1), [0, 12]);
  assert.ok(twice > plain + 0.3, `${twice} against ${plain}`);
  near(highest(standing(1), [0, 12, 24, 36]), twice);
  const motor = standing(1);
  highest(motor, [0, 12]);
  assert.equal(motor.grounded, true);
  near(highest(motor, [0, 12]), twice);
});

test('a jump in mid-air turns the way of the body to the keys, no faster than it went', () => {
  const motor = standing(1);
  for (let i = 0; i < 20; i++) motor.update(STEP_S, { ...STILL, forward: 1 }, 0);
  for (let i = 0; i < 8; i++) motor.update(STEP_S, { ...STILL, forward: 1, jump: i === 0 }, 0);
  const before = [...motor.pos];
  motor.update(STEP_S, { ...STILL, strafe: 1, jump: true }, 0);
  const turned = [motor.pos[0] - before[0], motor.pos[2] - before[2]];
  assert.ok(Math.abs(turned[0]) > Math.abs(turned[1]), 'it goes where the keys say now');
});

test('a fall counts from the top of a jump in mid-air', () => {
  const cliff = (x) => (x < 1 ? 12 : 0);
  const fall = (airJumps) => {
    const motor = standing(airJumps, cliff);
    motor.spawn(0.9, 12, 0);
    for (let i = 0; i < 30; i++) motor.update(STEP_S, STILL, 0);
    let billed = 0;
    for (let i = 0; i < 400; i++) {
      const low = !motor.grounded && motor.pos[1] < 2 && motor.pos[1] > 1;
      motor.update(STEP_S, { ...STILL, forward: 1, jump: low }, Math.PI / 2);
      billed = Math.max(billed, motor.landedFallDistance);
    }
    return billed;
  };
  assert.ok(fall(0) > 9);
  assert.ok(fall(1) < 5);
});

test('a longer reach lets a swing touch what stands past the weapon’s', () => {
  const at = WEAPON_REACH + 0.5;
  assert.equal(playerMeleeCanHit(at, true, true), false);
  assert.equal(playerMeleeCanHit(at, true, true, 1), true);
  assert.equal(playerMeleeCanHit(at, true, false, 1), false);
});

test('a heavy blow neither pushes, rattles nor fells a giant, and still makes it bleed', () => {
  const { player } = gemScene(['giantForm']);
  const felt = [];
  const motor = {
    blowPush: () => void felt.push('push'),
    blowRattle: () => void felt.push('rattle'),
    blowKnockDown: () => void felt.push('knockdown'),
  };
  const blow = { ...blowEffectOf('slam', true), push: 2, rattle: true, bleed: true };
  const land = () => {
    queueBlowEffect(blow, 20, [1, 0], {});
    drainBlowEffects({ motor, entity: player, now: 100 });
  };
  hurtGems(player, 100, 'melee', NEVER);
  land();
  assert.deepEqual(felt, []);
  _resetBlowEffectsForTests();
  gemScene([]);
  queueBlowEffect(blow, 20, [1, 0], {});
  drainBlowEffects({ motor, entity: { ...player }, now: 100 });
  assert.ok(felt.includes('rattle'));
});
