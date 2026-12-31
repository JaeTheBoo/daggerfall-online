// What the special gems do as enemies fight the player (src/systems/specialGems/guardGems.js, giantForm.js, foeHolds.js).
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import {
  _resetFoeHoldsForTests,
  foeHeldBy,
  foeHeldStill,
  foeLure,
  foeMovePace,
  HOLD,
  holdsWord,
  setServedHolds,
  shoveFoe,
  stoneFoe,
  takeShove,
} from '../../../src/systems/specialGems/foeHolds.js';
import { gemStateOf, noteAverage } from '../../../src/systems/specialGems/gemState.js';
import { giantReach, giantTimes } from '../../../src/systems/specialGems/giantForm.js';
import {
  blockedGems,
  foeBlowMisses,
  guardedByGems,
  hurtGems,
  landedGems,
  missedGems,
  perfectDodgeGems,
  shieldBroke,
  watchHealth,
} from '../../../src/systems/specialGems/guardGems.js';
import { workingEffects } from '../../../src/systems/specialGems/workingGems.js';
import { ALWAYS, NEVER, endGemScene, gemAlly, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(endGemScene);

/** The player's average hit in these tests. */
const AVERAGE = 100;
const fight = (effects, setting) => {
  const scene = gemScene(effects, setting);
  noteAverage(gemStateOf(scene.player), AVERAGE);
  return scene;
};
const watch = ({ player }, share) => watchHealth(player, workingEffects(player), share);

test('Circling Stones: a stone rises each eight seconds up to three, and takes part of a blow before it flies', () => {
  const foe = gemFoe(2);
  const scene = fight(['circlingStones'], { foes: [foe] });
  const { stones } = gemStateOf(scene.player);
  scene.pass(8.2);
  assert.equal(gemStateOf(scene.player).stones.count, 1);
  scene.pass(30);
  assert.equal(gemStateOf(scene.player).stones.count, 3);
  assert.equal(guardedByGems(scene.player, foe.entity, 50, 'melee'), 35);
  assert.equal(scene.harmTo(foe), 20);
  assert.equal(guardedByGems(scene.player, foe.entity, 50, 'spell'), 50, 'no stone stops a spell');
  assert.equal(stones.count, 2);
});

test('Arcane Skin pays a quarter of a hit at two magicka a point, as far as the magicka goes', () => {
  const scene = fight(['arcaneSkin']);
  assert.equal(guardedByGems(scene.player, null, 40, 'spell'), 30);
  assert.equal(scene.told.paid, 20);
  scene.player.magicka = 6;
  assert.equal(guardedByGems(scene.player, null, 40, 'melee'), 37);
  assert.equal(scene.player.magicka, 0);
  assert.equal(guardedByGems(scene.player, null, 40, 'melee'), 40);
});

test('Bodyguard: the sworn Revenant takes one blow whole, near enough, once in thirty seconds, and never a spell', () => {
  const [sworn, mate] = [gemAlly(5, { isSworn: true }), gemAlly(1)];
  const scene = fight(['bodyguard'], { allies: [mate, sworn] });
  assert.equal(guardedByGems(scene.player, null, 40, 'spell'), 40);
  assert.equal(guardedByGems(scene.player, null, 40, 'melee'), 0);
  assert.deepEqual([sworn.hurtBy, mate.hurtBy], [40, 0]);
  assert.equal(guardedByGems(scene.player, null, 40, 'arrow'), 40);
  scene.wait(30);
  sworn.feet = [11, 0, 0];
  assert.equal(guardedByGems(scene.player, null, 40, 'melee'), 40, 'too far to step in');
  sworn.feet = [9, 0, 0];
  assert.equal(guardedByGems(scene.player, null, 40, 'melee'), 0);
});

test('Static Charge lets go at the fifth hit, by the average hit, and a spell charges nothing', () => {
  const [near, far] = [gemFoe(3), gemFoe(6)];
  const scene = fight(['staticCharge'], { foes: [near, far] });
  hurtGems(scene.player, 5, 'spell', NEVER);
  for (let blow = 0; blow < 4; blow++) hurtGems(scene.player, 5, 'melee', NEVER);
  assert.equal(scene.harmTo(near), 0);
  hurtGems(scene.player, 5, 'arrow', NEVER);
  assert.deepEqual([scene.harmTo(near), scene.harmTo(far)], [60, 0]);
  assert.equal(gemStateOf(scene.player).charges, 0);
});

test('Static Charge strikes the nearest five and no more, however many stand near', () => {
  const crowd = [3.5, 1, 3, 1.5, 2, 2.5, 3.8].map((x) => gemFoe(x));
  const scene = fight(['staticCharge'], { foes: crowd });
  for (let blow = 0; blow < 5; blow++) hurtGems(scene.player, 5, 'melee', NEVER);
  assert.deepEqual(
    crowd.map((foe) => scene.harmTo(foe)),
    [0, 60, 60, 60, 60, 60, 0],
  );
});

test('Giant Form comes when the lost health sums to the player’s most, for eight seconds, once in ninety', () => {
  const scene = fight(['giantForm']);
  hurtGems(scene.player, 60, 'melee', NEVER);
  assert.deepEqual([giantTimes(scene.player), giantReach(scene.player)], [1, 0]);
  hurtGems(scene.player, 40, 'spell', NEVER);
  assert.deepEqual([giantTimes(scene.player), giantReach(scene.player)], [1.4, 1]);
  scene.wait(8.01);
  assert.equal(giantTimes(scene.player), 1);
  hurtGems(scene.player, 100, 'melee', NEVER);
  assert.equal(giantTimes(scene.player), 1, 'nothing counts while it rests');
  scene.wait(82);
  hurtGems(scene.player, 99, 'melee', NEVER);
  assert.equal(giantTimes(scene.player), 1);
  hurtGems(scene.player, 1, 'melee', NEVER);
  assert.equal(giantTimes(scene.player), 1.4);
});

test('Dust Veil hangs for three seconds after a hit, and one blow in five near it misses', () => {
  const foe = gemFoe(1);
  const scene = fight(['dustVeil'], { foes: [foe] });
  const misses = (rolls, ranged = false) => foeBlowMisses(foe.entity, scene.player, { ranged, rolls });
  assert.equal(misses(ALWAYS), false);
  hurtGems(scene.player, 5, 'melee', NEVER);
  assert.equal(misses(ALWAYS), false);
  hurtGems(scene.player, 5, 'melee', ALWAYS);
  assert.deepEqual([misses(() => 0.19), misses(() => 0.21), misses(ALWAYS, true)], [true, false, false]);
  scene.wait(3.01);
  assert.equal(misses(ALWAYS), false);
});

test('Lucky Break pays fatigue for a blow that did nothing', () => {
  const scene = fight(['luckyBreak']);
  missedGems(scene.player, gemFoe(1).entity, false);
  assert.deepEqual(scene.told.gifts, [{ fatigue: 6, effect: 'luckyBreak' }]);
});

test('Afterimage has one enemy fight a copy for four seconds, a boss for two, and its blows meet nothing', () => {
  const [foe, boss] = [gemFoe(1), gemFoe(2, 0, { staffBoss: true })];
  const scene = fight(['afterimage'], { foes: [foe, boss] });
  missedGems(scene.player, foe.entity, false);
  assert.equal(foeLure(foe.entity), null, 'a miss that was no dodge leaves no copy');
  missedGems(scene.player, foe.entity, true);
  assert.deepEqual(foeLure(foe.entity), [0, 0, 0]);
  assert.equal(foeBlowMisses(foe.entity, scene.player, { ranged: true, rolls: NEVER }), true);
  scene.wait(4.01);
  assert.equal(foeLure(foe.entity), null);
  scene.wait(16);
  perfectDodgeGems(scene.player, boss.entity);
  assert.deepEqual(foeLure(boss.entity), [0, 0, 0]);
  scene.wait(2.01);
  assert.equal(foeLure(boss.entity), null);
});

test('Slipped Moment slows those near a perfect dodge by half, and waits its turn only if someone was near', () => {
  const foe = gemFoe(12);
  const scene = fight(['slippedMoment'], { foes: [foe] });
  perfectDodgeGems(scene.player, foe.entity);
  foe.ai.feet = [7, 0, 0];
  perfectDodgeGems(scene.player, foe.entity);
  assert.equal(foeMovePace(foe.entity), 0.5);
  scene.wait(2.01);
  perfectDodgeGems(scene.player, foe.entity);
  assert.equal(foeMovePace(foe.entity), 1);
});

test('Frost Nova answers health that falls under half, once a fall, and freezes no boss', () => {
  const [foe, boss] = [gemFoe(2), gemFoe(3, 0, { revenant: {} })];
  const scene = fight(['frostNova'], { foes: [foe, boss] });
  watch(scene, 0.5);
  assert.equal(foeHeldStill(foe.entity), false);
  watch(scene, 0.49);
  assert.deepEqual([foeHeldStill(foe.entity), foeHeldStill(boss.entity)], [true, false]);
  scene.wait(31);
  watch(scene, 0.4);
  assert.equal(foeHeldStill(foe.entity), false, 'the health never rose again');
  watch(scene, 0.6);
  watch(scene, 0.3);
  assert.equal(foeHeldStill(foe.entity), true);
});

test('Decoy draws every enemy near to one place, and with Frost Nova each answers its own line', () => {
  const foes = [gemFoe(2), gemFoe(15), gemFoe(25)];
  const scene = fight(['decoy', 'frostNova'], { foes });
  watch(scene, 0.29);
  assert.deepEqual(
    foes.map((foe) => foeLure(foe.entity) !== null),
    [true, true, false],
  );
  assert.deepEqual(
    foes.map((foe) => foeHeldStill(foe.entity)),
    [true, false, false],
  );
  scene.body.feet = [9, 0, 9];
  assert.deepEqual(foeLure(foes[1].entity), [0, 0, 0], 'the copy stays where it was made');
});

test('one copy of the player stands at a time, whichever gem made it', () => {
  const foe = gemFoe(2);
  const scene = fight(['afterimage', 'decoy'], { foes: [foe] });
  missedGems(scene.player, foe.entity, true);
  scene.body.feet = [9, 0, 9];
  watch(scene, 0.2);
  assert.deepEqual(foeLure(foe.entity), [0, 0, 0], 'the Decoy waits for the Afterimage to go');
  watch(scene, 0.9);
  scene.wait(4.01);
  watch(scene, 0.2);
  assert.deepEqual(foeLure(foe.entity), [9, 0, 9]);
});

test('Ringing Shield and Aftershock stagger those near, each on its own turn', () => {
  const [near, far] = [gemFoe(2), gemFoe(5)];
  const scene = fight(['ringingShield', 'aftershock'], { foes: [near, far] });
  blockedGems(scene.player);
  assert.deepEqual(scene.told.staggers, [near]);
  blockedGems(scene.player);
  landedGems(scene.player);
  assert.deepEqual(scene.told.staggers, [near, near]);
  scene.wait(8);
  blockedGems(scene.player);
  landedGems(scene.player);
  assert.equal(scene.told.staggers.length, 3);
});

test('Shatterward strikes as a shield of magic breaks, Overflow’s among them', () => {
  const foe = gemFoe(3);
  const scene = fight(['shatterward', 'dustVeil'], { foes: [foe] });
  shieldBroke(scene.player);
  assert.equal(scene.harmTo(foe), 80);
  shieldBroke(scene.player);
  assert.equal(scene.harmTo(foe), 80);
  scene.wait(8);
  gemStateOf(scene.player).overflow = 10;
  assert.equal(guardedByGems(scene.player, foe.entity, 6, 'melee'), 0);
  assert.equal(guardedByGems(scene.player, foe.entity, 6, 'melee'), 2);
  assert.equal(scene.harmTo(foe), 160);
});

test('a player with no gem at work, and another player’s stand-in, are left alone', () => {
  const foe = gemFoe(1);
  const scene = fight([], { foes: [foe] });
  assert.equal(guardedByGems(scene.player, foe.entity, 50, 'melee'), 50);
  hurtGems(scene.player, 50, 'melee', ALWAYS);
  missedGems(scene.player, foe.entity, true);
  shieldBroke(scene.player);
  assert.deepEqual([scene.told.shows, scene.told.harms, scene.told.gifts], [[], [], []]);
  assert.equal(foeBlowMisses(foe.entity, { isPlayer: true, peer: true }, { ranged: false, rolls: ALWAYS }), false);
});

test('stone lasts its time and cannot come again for ten seconds after', () => {
  let now = 0;
  _resetFoeHoldsForTests(() => now);
  const entity = {};
  assert.equal(stoneFoe({ staffBoss: true }, 4), false);
  assert.equal(stoneFoe(entity, 4), true);
  assert.equal(foeHeldStill(entity), true);
  now = 13.9;
  assert.deepEqual([foeHeldStill(entity), stoneFoe(entity, 4)], [false, false]);
  now = 14;
  assert.equal(stoneFoe(entity, 4), true);
});

test('a shove slides an enemy at one pace until its metres are gone, and moves no boss', () => {
  const entity = {};
  assert.equal(shoveFoe({ invasionBoss: true }, 3, 0), false);
  assert.equal(shoveFoe(entity, 0, 0), false);
  assert.equal(shoveFoe(entity, 3, 4), true);
  let [east, north] = [0, 0];
  for (let step = 0; step < 100; step++) {
    const slid = takeShove(entity, 0.1);
    if (!slid) break;
    east += slid.x;
    north += slid.z;
  }
  assert.ok(Math.abs(east - 3) < 1e-9 && Math.abs(north - 4) < 1e-9);
  assert.equal(takeShove(entity, 0.1), null);
});

test('the holds as one word: what a game server tells stands on the page’s enemy until it tells others', () => {
  const scene = fight(['decoy'], { foes: [gemFoe(2)] });
  watch(scene, 0.2);
  const { entity } = scene.foes[0];
  assert.equal(holdsWord(entity), HOLD.fooled);
  const seen = {};
  setServedHolds(seen, HOLD.fooled + HOLD.frozen, [1, 2, 3]);
  assert.deepEqual([foeHeldBy(seen, 'fooled'), foeHeldStill(seen), foeLure(seen)], [true, true, [1, 2, 3]]);
  setServedHolds(seen, 0);
  assert.deepEqual([holdsWord(seen), foeLure(seen)], [0, null]);
  assert.equal(holdsWord({}), 0);
});
