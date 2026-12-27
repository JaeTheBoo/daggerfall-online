// C8 E3d: back-facing wheel (Unity rounding preserved), the backstab's flat add,
// FP pose composition.
import '../modsOff.js';   // MO1: this suite pins Daggerfall Unity's own numbers - the game without its mods
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { calculateAttackDamage, backstabDamage } from '../../src/combat/formulas.js';
import { PlayerWeapon } from '../../src/combat/playerWeapon.js';
import { POSES } from '../../src/characters/poses.js';
import { combinePose } from '../../src/characters/animate.js';
import { WEAPONS } from '../../src/characters/weapons.js';

const seq = (...vals) => { let i = 0; return () => vals[i++ % vals.length]; };
const at = (deg) => {   // foe at origin facing +z (yaw 0); viewer placed at `deg` off the foe's forward
  const r = deg * Math.PI / 180;
  return isBackFacing(0, [0, 0, 0], [Math.sin(r) * 5, 0, Math.cos(r) * 5]);
};

test('isBackFacing: the 8-orientation wheel, records 3/4 = back, banker boundary', () => {
  assert.equal(at(0), false);       // dead ahead of the foe = front
  assert.equal(at(90), false);      // side (record 2)
  assert.equal(at(112.4), false);
  assert.equal(at(112.5), false);   // 2.5 rounds to EVEN 2 (Unity Mathf.RoundToInt)
  assert.equal(at(113), true);      // orientation 3 = back arc
  assert.equal(at(157.5), true);    // 3.5 rounds to EVEN 4
  assert.equal(at(180), true);      // dead behind
  assert.equal(at(-135), true);     // sign-symmetric
  assert.equal(at(-90), false);
});

test('backstab: a flat add on every back hit, never the chance to hit', () => {
  const A = { isPlayer: true, level: 1, skills: 30, stats: { strength: 50, agility: 50, luck: 50 } };
  const T = { isPlayer: false, isClass: false, careerIndex: 0, armor: 0, skills: 0, minMetalToHit: -1, stats: { strength: 50, agility: 50, luck: 50 } };
  const dagger = { templateIndex: WEAPONS.Dagger, material: 0, flags: 0x10 };
  // rolls: [struck, crit(fail .99), hitRoll, damageRoll] - the backstab draws none
  // MEASURED chain (F1/F3): skill 30 + weaponToHit(iron -1 x10 = -10)
  // + adjustments(+40 monster - 50 = -10) = 10
  assert.equal(calculateAttackDamage(A, T, { weapon: dagger, rolls: seq(0, 0.99, 0.09, 0.999) }), 5);   // 9 < 10 hits: 6 -1 iron
  assert.equal(calculateAttackDamage(A, T, { weapon: dagger, rolls: seq(0, 0.99, 0.10, 0) }), 0);       // 10 misses
  // Backstabbing 30 adds nothing to the chance to hit: .10 still misses, and a miss takes no bonus
  assert.equal(calculateAttackDamage(A, T, { weapon: dagger, backstabSkill: 30, rolls: seq(0, 0.99, 0.10, 0.999) }), 0);
  // a hit takes the whole bonus every time: 5 + round(30 x 0.8) = 29
  const told = [];
  const d = calculateAttackDamage(A, T, { weapon: dagger, backstabSkill: 30, rolls: seq(0, 0.99, 0.09, 0.999), say: (line) => told.push(line) });
  assert.equal(d, 29);
  assert.deepEqual(told, ['Successful backstab!']);
  // a player's blow alone backstabs
  assert.equal(calculateAttackDamage({ ...A, isPlayer: false }, T, { weapon: dagger, backstabSkill: 30, rolls: seq(0, 0.99, 0.09, 0.999) }), 5);
  assert.equal(backstabDamage(7, 0), 7);    // no skill, no bonus
  assert.equal(backstabDamage(0, 30), 0);   // a blow that rolled nothing takes none
  assert.equal(backstabDamage(7, 30), 31);
});

test('backstab: the log names it as a step between the roll and what follows', () => {
  const notes = { backstab: false };
  assert.equal(backstabDamage(10, 100, null, notes), 90);
  assert.equal(notes.backstab, true);
  assert.deepEqual(notes.steps, [['backstab', 80]]);
  const none = { backstab: false };
  backstabDamage(0, 100, null, none);
  assert.equal(none.backstab, false);
  assert.equal(none.steps, undefined);
});

test('FP pose: fpMelee1H base composited with the FP sweep on the machine clock', () => {
  const w = new PlayerWeapon({});
  assert.deepEqual(w.pose(), POSES.fpMelee1H);          // idle = the base
  w.gesture(0, 60, true, 0.016, 1000);                  // StrikeDown starts
  const p = w.pose();
  assert.notDeepEqual(p, POSES.fpMelee1H);              // clip deltas applied
  assert.equal(p.gaitArm, 0);                           // clips own the arms (couplings zeroed)
  // combinePose: deltas are additive and zero-safe
  const c = combinePose({ lean: 0.1, armL: { sw: 1, bd: 0 } }, { lean: 0.05, armL: { sw: -0.2 } });
  assert.ok(Math.abs(c.lean - 0.15) < 1e-9);
  assert.ok(Math.abs(c.armL.sw - 0.8) < 1e-9);
});
