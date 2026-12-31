// What the special gems of a weapon do as its hits land (src/systems/specialGems/strikeGems.js, blowGems.js, wisps.js,
// sharedFate.js, killGems.js), and what the hits leave for the next ones (attackNotes.js).
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { payWounds } from '../../../src/systems/loot/damageWounds.js';
import { takeOwed } from '../../../src/systems/playerDoor.js';
import { EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { foeAttackPace, foeHeldBy, foeMovePace, resistsControl } from '../../../src/systems/specialGems/foeHolds.js';
import { gemBlow, gemSpellTimes } from '../../../src/systems/specialGems/blowGems.js';
import { gemCastCost, noteCast, noteWeaponMiss, tempoPct } from '../../../src/systems/specialGems/attackNotes.js';
import { GEM_EFFECTS } from '../../../src/systems/specialGems/effectNumbers.js';
import { foeBlowMisses } from '../../../src/systems/specialGems/guardGems.js';
import { gemStateOf } from '../../../src/systems/specialGems/gemState.js';
import { killGems } from '../../../src/systems/specialGems/killGems.js';
import { strikeGems } from '../../../src/systems/specialGems/strikeGems.js';
import { ALWAYS, NEVER, endGemScene, gemAlly, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(endGemScene);

const HIT = 100;
/** One hit of the scene's weapon. */
const strike = (scene, foe, { hit = HIT, rolls = ALWAYS, info = null } = {}) =>
  strikeGems(scene.player, foe.entity, hit, scene.weapon, info, rolls);
const DAMAGE_SPELL = { effects: [{ type: 4, subType: 0 }] };

test('Frostbite slows walk and attack for its time, a boss by half as much, and a new hit starts the time again', () => {
  const [foe, boss] = [gemFoe(1), gemFoe(2, 0, { staffBoss: true })];
  const scene = gemScene(['frostbite'], { foes: [foe, boss] });
  strike(scene, foe);
  strike(scene, boss);
  assert.deepEqual([foeMovePace(foe.entity), foeAttackPace(foe.entity)], [0.8, 0.9]);
  assert.deepEqual([foeMovePace(boss.entity), foeAttackPace(boss.entity)], [0.9, 0.95]);
  scene.wait(2);
  strike(scene, foe);
  scene.wait(2);
  assert.equal(foeMovePace(foe.entity), 0.8);
  scene.wait(1.01);
  assert.equal(foeMovePace(foe.entity), 1);
});

test('a hit on another player sets off no gem', () => {
  const rival = gemFoe(1, 0, { isPlayer: true });
  const scene = gemScene(['frostbite', 'stormArc'], { foes: [rival, gemFoe(2)] });
  strike(scene, rival);
  assert.equal(foeMovePace(rival.entity), 1);
  assert.deepEqual([scene.told.harms, scene.told.shows], [[], []]);
});

test('Dazzle spoils the next blow of an enemy once, and never again', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['dazzle'], { foes: [foe] });
  const misses = () => foeBlowMisses(foe.entity, scene.player, { ranged: false, rolls: NEVER });
  assert.equal(misses(), false);
  strike(scene, foe);
  assert.deepEqual([misses(), misses()], [true, false]);
  strike(scene, foe);
  assert.equal(misses(), false);
});

test('Grasping Vines holds an enemy still when its chance comes up, and no boss', () => {
  const [foe, boss] = [gemFoe(1), gemFoe(2, 0, { raidLeader: true })];
  const scene = gemScene(['graspingVines'], { foes: [foe, boss] });
  strike(scene, foe, { rolls: NEVER });
  assert.equal(foeMovePace(foe.entity), 1);
  strike(scene, foe);
  strike(scene, boss);
  assert.deepEqual([foeMovePace(foe.entity), foeMovePace(boss.entity)], [0, 1]);
  assert.equal(foeAttackPace(foe.entity), 1, 'a rooted enemy still attacks');
  scene.wait(2.01);
  assert.equal(foeMovePace(foe.entity), 1);
});

test('Storm Arc jumps to the three nearest within reach, never to the one struck', () => {
  const struck = gemFoe(1);
  const near = [gemFoe(2), gemFoe(3), gemFoe(4)];
  const [fourth, far] = [gemFoe(5), gemFoe(9)];
  const scene = gemScene(['stormArc'], { foes: [struck, far, fourth, ...near] });
  strike(scene, struck);
  assert.deepEqual(near.map(scene.harmTo), [40, 40, 40]);
  assert.deepEqual([struck, fourth, far].map(scene.harmTo), [0, 0, 0]);
});

test('Skystone lands a second later, where its enemy stands by then', () => {
  const [struck, beside] = [gemFoe(1), gemFoe(9)];
  const scene = gemScene(['skystone'], { foes: [struck, beside] });
  strike(scene, struck);
  scene.pass(0.9);
  assert.equal(scene.harmTo(struck), 0);
  struck.ai.feet = [8, 0, 0];
  scene.pass(0.2);
  assert.deepEqual([scene.harmTo(struck), scene.harmTo(beside)], [60, 60]);
});

test('Phantom Blades hang around an enemy once at a time, then land as one blow with a bleed', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['phantomBlades'], { foes: [foe] });
  strike(scene, foe);
  strike(scene, foe);
  scene.pass(0.6);
  assert.equal(scene.harmTo(foe), 60);
  for (let second = 0; second < 5; second++) {
    scene.wait(1);
    payWounds();
  }
  assert.equal(scene.harmTo(foe), 90, 'thirty per cent more over the bleed');
  strike(scene, foe);
  scene.pass(0.6);
  assert.equal(scene.harmTo(foe), 150);
});

test('Phantom Blades make no bleed on an enemy without blood', () => {
  const foe = gemFoe(1, 0, { basics: { bloodIndex: 2 } });
  const scene = gemScene(['phantomBlades'], { foes: [foe] });
  strike(scene, foe);
  scene.pass(0.6);
  scene.wait(4);
  payWounds();
  assert.equal(scene.harmTo(foe), 60);
});

test('Hailstorm stays where it began and burns with cold for five seconds', () => {
  const [struck, walker] = [gemFoe(1), gemFoe(20)];
  const scene = gemScene(['hailstorm'], { foes: [struck, walker] });
  strike(scene, struck);
  scene.pass(2.05);
  assert.equal(scene.harmTo(struck), 50);
  struck.ai.feet = [30, 0, 0];
  walker.ai.feet = [2, 0, 0];
  scene.pass(5);
  assert.deepEqual([scene.harmTo(struck), scene.harmTo(walker)], [50, 75]);
});

test('Maelstrom pulls the others to the one struck, waits its turn, and spends none on nobody', () => {
  const [struck, other, boss] = [gemFoe(1), gemFoe(5), gemFoe(3, 0, { colossus: true })];
  const scene = gemScene(['maelstrom'], { foes: [struck, boss] });
  strike(scene, struck);
  assert.equal(scene.told.shoves.length, 0, 'a boss alone is no reason to go off');
  scene.foes.push(other);
  strike(scene, struck);
  assert.deepEqual(scene.told.shoves, [{ foe: other, x: -3, z: 0 }]);
  strike(scene, struck);
  assert.equal(scene.told.shoves.length, 1);
  scene.wait(10);
  strike(scene, struck);
  assert.equal(scene.told.shoves.length, 2);
});

test('Seeking Wisps hang a second, fly to the nearest enemy, take another when it dies, and never pass six', () => {
  const [struck, next] = [gemFoe(1), gemFoe(6)];
  const scene = gemScene(['seekingWisps'], { foes: [struck, next] });
  strike(scene, struck);
  scene.pass(0.9);
  assert.equal(scene.told.harms.length, 0);
  scene.pass(0.3);
  assert.equal(scene.harmTo(struck), 60);
  strike(scene, struck);
  struck.dead = true;
  scene.pass(2);
  assert.equal(scene.harmTo(next), 60);
  for (let i = 0; i < 4; i++) strike(scene, next);
  assert.equal(gemStateOf(scene.player).wisps.length, GEM_EFFECTS.seekingWisps.most);
});

test('Wisps with no enemy near fade', () => {
  const struck = gemFoe(1);
  const scene = gemScene(['seekingWisps'], { foes: [struck] });
  strike(scene, struck);
  struck.dead = true;
  scene.pass(5.9);
  assert.equal(gemStateOf(scene.player).wisps.length, 3);
  scene.pass(0.3);
  assert.equal(gemStateOf(scene.player).wisps.length, 0);
});

test('Carry Through gives the spare damage of a kill to the nearest, up to half of the hit', () => {
  const [dead, next] = [gemFoe(1, 0, { health: 30 }), gemFoe(4)];
  const scene = gemScene(['carryThrough'], { foes: [dead, next] });
  strike(scene, dead);
  dead.dead = true;
  killGems(scene.player, dead, dead.ai.feet, NEVER);
  assert.equal(scene.harmTo(next), 50, 'seventy to spare, but half of the hit at most');
  const tough = gemFoe(1, 0, { health: 80 });
  scene.foes.push(tough);
  strike(scene, tough);
  tough.dead = true;
  killGems(scene.player, tough, tough.ai.feet, NEVER);
  assert.equal(scene.harmTo(next), 70);
});

test('Ember Burst burns those near a kill of the weapon, but not a kill that came long after its hit', () => {
  const [dead, near, late] = [gemFoe(1), gemFoe(4), gemFoe(2)];
  const scene = gemScene(['emberBurst'], { foes: [dead, near, late] });
  strike(scene, dead);
  dead.dead = true;
  killGems(scene.player, dead, dead.ai.feet, NEVER);
  assert.deepEqual([scene.harmTo(near), scene.harmTo(late)], [40, 40]);
  strike(scene, late);
  scene.wait(1);
  late.dead = true;
  killGems(scene.player, late, late.ai.feet, NEVER);
  assert.equal(scene.harmTo(near), 40);
});

test('Ember Burst burns the nearest five and no more, however many stand near', () => {
  const dead = gemFoe(1);
  const crowd = [3, 2.5, 2, 1.5, 0.5, 4, 4.5].map((x) => gemFoe(x));
  const scene = gemScene(['emberBurst'], { foes: [dead, ...crowd] });
  strike(scene, dead);
  dead.dead = true;
  killGems(scene.player, dead, dead.ai.feet, NEVER);
  assert.deepEqual(
    crowd.map((foe) => scene.harmTo(foe)),
    [40, 40, 40, 40, 40, 0, 0],
  );
});

test('a kill by a gem’s own damage sets no other gem off', () => {
  const [struck, weak, third] = [gemFoe(1), gemFoe(3, 0, { health: 10 }), gemFoe(5)];
  const scene = gemScene(['stormArc', 'emberBurst'], { foes: [struck, weak, third] });
  strike(scene, weak, { rolls: NEVER });
  strike(scene, struck);
  assert.equal(weak.dead, true);
  const before = scene.harmTo(third);
  killGems(scene.player, weak, weak.ai.feet, NEVER);
  assert.equal(scene.harmTo(third), before);
});

test('a Brand makes half of a hit an element that armour did not weaken, and one resisted leaves the hit as it was', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['firebrand'], { foes: [foe] });
  const blow = (entity, times) => gemBlow(scene.weapon, HIT, scene.player, entity, { times });
  assert.equal(blow(foe.entity, 1), 100);
  assert.equal(blow(foe.entity, 2), 150, 'half of it came through armour that halved the rest');
  assert.equal(blow({ ...foe.entity, career: { resistanceFlags: EFFECT_FLAGS.Fire } }, 2), 100);
});

test('a Mind adds one per cent of the hit for each ten Intelligence, and nothing on an immune enemy', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['mindOfFrost'], { foes: [foe], player: {} });
  scene.player.stats.intelligence = 80;
  assert.equal(gemBlow(scene.weapon, HIT, scene.player, foe.entity), 108);
  const immune = { ...foe.entity, career: { immunityFlags: EFFECT_FLAGS.Frost } };
  assert.equal(gemBlow(scene.weapon, HIT, scene.player, immune), 100);
  assert.equal(gemBlow(null, HIT, scene.player, foe.entity), 100, 'a bare fist holds no gem');
});

test('Rising Tempo adds 4% a hit up to 20%, counts one swing once, and a miss or four seconds end it', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['risingTempo'], { foes: [foe] });
  strike(scene, foe);
  strike(scene, foe);
  assert.equal(tempoPct(scene.player), 4, 'one swing through two enemies is one hit');
  for (let i = 0; i < 7; i++) {
    scene.wait(0.5);
    strike(scene, foe);
  }
  assert.equal(tempoPct(scene.player), 20);
  scene.wait(4);
  assert.equal(tempoPct(scene.player), 0);
  strike(scene, foe);
  assert.equal(tempoPct(scene.player), 4);
  scene.wait(1);
  noteWeaponMiss(scene.player);
  scene.wait(0.3);
  assert.equal(tempoPct(scene.player), 0);
});

test('Pounce pays the first attack after three quiet seconds, and a miss keeps it for the next', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['pounce'], { foes: [foe] });
  const next = () => gemBlow(null, HIT, scene.player, foe.entity);
  assert.equal(next(), 140);
  strike(scene, foe);
  scene.wait(1);
  assert.equal(next(), 100);
  scene.wait(2.1);
  noteWeaponMiss(scene.player);
  scene.wait(0.5);
  assert.equal(next(), 140);
  strike(scene, foe);
  scene.wait(0.5);
  assert.equal(next(), 100);
});

test('Twin Arts: a damage spell raises the next hit, and a hit makes the next damage spell cheaper', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['twinArts'], { foes: [foe] });
  assert.equal(gemCastCost(scene.player, 50, DAMAGE_SPELL), 50);
  strike(scene, foe);
  assert.equal(gemCastCost(scene.player, 50, DAMAGE_SPELL), 45);
  assert.equal(gemCastCost(scene.player, 50, { effects: [{ type: 10, subType: 8 }] }), 50, 'a heal costs what it did');
  noteCast(scene.player, { effects: [{ type: 10, subType: 8 }] });
  assert.equal(gemBlow(null, HIT, scene.player, foe.entity), 100, 'and raises no hit');
  noteCast(scene.player, DAMAGE_SPELL);
  assert.equal(gemCastCost(scene.player, 50, DAMAGE_SPELL), 50);
  assert.equal(gemBlow(null, HIT, scene.player, foe.entity), 120);
  strike(scene, foe);
  assert.equal(gemBlow(null, HIT, scene.player, foe.entity), 100);
  noteCast(scene.player, DAMAGE_SPELL);
  scene.wait(5.01);
  assert.equal(gemBlow(null, HIT, scene.player, foe.entity), 100);
});

test('Two Moons gives spells what it does not give weapons, twelve per cent between them', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['twoMoons'], { foes: [foe] });
  const spell = gemSpellTimes(scene.player, foe.entity) - 1;
  const blow = gemBlow(null, 1e6, scene.player, foe.entity) / 1e6 - 1;
  assert.ok(Math.abs(spell + blow - 0.12) < 1e-6);
});

test('Shared Fate ties an enemy to three near it, and the next hit on one reaches the others', () => {
  const [struck, a, b, c, d] = [1, 2, 3, 4, 5].map((x) => gemFoe(x));
  const scene = gemScene(['sharedFate'], { foes: [struck, a, b, c, d] });
  strike(scene, struck);
  assert.equal(scene.told.harms.length, 0);
  strike(scene, struck);
  assert.deepEqual([struck, a, b, c, d].map(scene.harmTo), [0, 15, 15, 15, 0]);
  scene.wait(5.01);
  strike(scene, struck);
  assert.equal(scene.harmTo(a), 15);
});

test('a quiet hit of a fast series counts for the average alone', () => {
  const foe = gemFoe(1);
  const scene = gemScene(['frostbite', 'stormArc'], { foes: [foe, gemFoe(2)] });
  strike(scene, foe, { info: { landing: { quiet: true, times: 2 } } });
  assert.equal(gemStateOf(scene.player).average, 200);
  assert.deepEqual([scene.told.harms.length, foeMovePace(foe.entity)], [0, 1]);
});

test('Constellation lights a star a kill, and the fifth drops them all from the nearest on', () => {
  const [near, far] = [gemFoe(2), gemFoe(6)];
  const scene = gemScene(['constellation'], { foes: [near, far] });
  strike(scene, near, { rolls: NEVER });
  for (let kill = 0; kill < 4; kill++) killGems(scene.player, gemFoe(0), [0, 0, 0], NEVER);
  scene.pass(0.2);
  assert.equal(scene.told.harms.length, 0);
  killGems(scene.player, gemFoe(0), [0, 0, 0], NEVER);
  scene.pass(0.2);
  assert.deepEqual([scene.harmTo(near), scene.harmTo(far)], [180, 120]);
  killGems(scene.player, gemFoe(0), [0, 0, 0], NEVER);
  scene.wait(30);
  scene.pass(0.2);
  assert.equal(gemStateOf(scene.player).stars.count, 0);
});

test('Soul Lantern leaves an orb that heals the first who comes, the player or an ally', () => {
  const mate = gemAlly(20);
  const scene = gemScene(['soulLantern'], { allies: [mate] });
  killGems(scene.player, gemFoe(5), [5, 0, 0], NEVER);
  scene.pass(0.2);
  assert.equal(scene.told.gifts.length, 0);
  scene.body.feet = [4, 0, 0];
  scene.pass(0.2);
  assert.deepEqual(scene.told.gifts, [{ health: 3, effect: 'soulLantern' }]);
  killGems(scene.player, gemFoe(20), [20, 0, 0], NEVER);
  scene.pass(0.2);
  assert.equal(mate.healed, 6);
  assert.equal(scene.told.gifts.length, 1);
});

test('Restless Dead raises a plain enemy’s ghost, one at a time, and no elite’s', () => {
  const foe = gemFoe(3);
  const scene = gemScene(['restlessDead'], { foes: [foe] });
  strike(scene, foe, { rolls: NEVER });
  killGems(scene.player, gemFoe(0, 0, { eliteFoe: true }), [0, 0, 0], ALWAYS);
  assert.equal(scene.shown('restlessDead'), 0);
  killGems(scene.player, gemFoe(0), [0, 0, 0], NEVER);
  assert.equal(scene.shown('restlessDead'), 0);
  killGems(scene.player, gemFoe(0), [0, 0, 0], ALWAYS);
  killGems(scene.player, gemFoe(0), [0, 0, 0], ALWAYS);
  assert.equal(scene.shown('restlessDead'), 1);
  scene.pass(8.1);
  assert.equal(scene.harmTo(foe), 300, 'one blow at the average hit every three seconds');
});

test('a kill that never pays sets nothing off', () => {
  const scene = gemScene(['constellation', 'soulLantern']);
  killGems(scene.player, { entity: { team: 'PlayerAlly', health: 0 } }, [0, 0, 0], ALWAYS);
  assert.deepEqual(scene.told.shows, []);
});

test('an enemy that another end runs takes nothing here', () => {
  const [struck, elsewhere] = [gemFoe(1), Object.assign(gemFoe(2), { elsewhere: true })];
  const scene = gemScene(['stormArc'], { foes: [struck, elsewhere] });
  strike(scene, struck);
  assert.equal(scene.told.harms.length, 0);
});

test('a body that no scene holds, whom the relay runs, takes a gem’s damage whole with the hit', () => {
  const boss = gemFoe(1);
  const scene = gemScene(['skystone', 'seekingWisps', 'hailstorm']);
  strike(scene, boss);
  assert.equal(takeOwed(boss.entity), 60 + 60 + 125);
  assert.deepEqual(scene.told.shows, []);
});

test('who shrugs off control: bosses of every kind and Revenants, never an elite or a champion', () => {
  for (const entity of [
    { staffBoss: 1 },
    { invasionBoss: 1 },
    { colossus: 1 },
    { raidLeader: 1 },
    { revenant: {} },
    { bossTraits: ['x'] },
  ])
    assert.equal(resistsControl(entity), true);
  for (const entity of [{ eliteFoe: true }, { champion: 0 }, {}, null]) assert.equal(resistsControl(entity), false);
  assert.equal(foeHeldBy({}, 'frozen'), false);
});
