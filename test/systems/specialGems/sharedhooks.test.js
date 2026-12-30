// The doors that the special gems hang on, which other parts share (src/systems/playerHeal.js, shieldBroke.js,
// foeFalls.js, playerKills.js, loot/attackSpeed.js, characters/enemy): each tells what happened, once, to whoever asked.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { blowCooldown } from '../../../src/ai/tells.js';
import { EnemyAttack } from '../../../src/characters/enemy/enemyAttack.js';
import { mendPlayer } from '../../../src/characters/playerEntity.js';
import { foeFelled, foeKilledForGood } from '../../../src/scenes/foeKill.js';
import { registerFoeFellListener } from '../../../src/systems/foeFalls.js';
import { attackSpeedPct } from '../../../src/systems/loot/attackSpeed.js';
import { healWhole, registerHealPastFull } from '../../../src/systems/playerHeal.js';
import { registerPlayerKillListener } from '../../../src/systems/playerKills.js';
import { registerShieldBrokeListener, tellShieldBroke } from '../../../src/systems/shieldBroke.js';
import { noteWeaponHit } from '../../../src/systems/specialGems/attackNotes.js';
import { GEM_EFFECTS } from '../../../src/systems/specialGems/effectNumbers.js';
import { slowFoe } from '../../../src/systems/specialGems/foeHolds.js';
import { endGemScene, gemFoe, gemScene } from '../../gemScene.mjs';

const NAME = 'test';
afterEach(() => {
  registerHealPastFull(NAME, null);
  registerShieldBrokeListener(NAME, null);
  registerFoeFellListener(NAME, null);
  registerPlayerKillListener(NAME, null);
  endGemScene();
});

test('a heal tells the points past full health alone, by either of its doors', () => {
  const told = [];
  registerHealPastFull(NAME, (_entity, points) => told.push(points));
  const entity = { health: 90, maxHealth: 100 };
  assert.deepEqual([healWhole(entity, 6), told], [6, []]);
  assert.deepEqual([healWhole(entity, 10), entity.health, told], [4, 100, [6]]);
  mendPlayer(entity, 7);
  assert.deepEqual([entity.health, told], [100, [6, 7]]);
  for (const points of [0, -4, NaN]) healWhole(entity, points);
  assert.equal(told.length, 2);
  registerHealPastFull(NAME, null);
  healWhole(entity, 5);
  assert.equal(told.length, 2, 'and nobody once it is taken off');
});

test('a broken shield and a fall reach their listeners until they are taken off', () => {
  const told = [];
  registerShieldBrokeListener(NAME, (entity) => told.push(entity));
  tellShieldBroke('the wearer');
  registerShieldBrokeListener(NAME, null);
  tellShieldBroke('nobody');
  assert.deepEqual(told, ['the wearer']);
});

test('a kill hands its enemy’s record on, and a fall is told whoever struck last', () => {
  const [kills, falls] = [[], []];
  registerPlayerKillListener(NAME, (_entity, { foe }) => kills.push(foe));
  registerFoeFellListener(NAME, (foe) => falls.push(foe));
  const [mine, others] = [gemFoe(1), gemFoe(2)];
  foeFelled(mine, { kind: 'melee', fx: null }, false, 1);
  foeFelled(others, null, false, 2);
  assert.deepEqual([kills, falls], [[mine], [mine, others]]);
  foeKilledForGood(others);
  assert.equal(falls.length, 2, 'one fall is told once');
});

test('Rising Tempo quickens every swing by what its hits stand for now', () => {
  const { speed, seconds } = GEM_EFFECTS.risingTempo;
  const { player, weapon, wait } = gemScene(['risingTempo']);
  const before = attackSpeedPct(player);
  noteWeaponHit(player, weapon);
  assert.equal(attackSpeedPct(player) - before, speed);
  wait(seconds + 0.1);
  assert.equal(attackSpeedPct(player), before);
});

test('a slowed enemy waits longer between its blows, on the plain clock and the heavy one', () => {
  const foe = gemFoe(1);
  const { wait } = gemScene([], { foes: [foe] });
  const ai = { _dist: 50, feet: [0, 0, 0], yaw: 0, vitals: () => foe.entity, senses: null };
  const waited = () => {
    const attack = new EnemyAttack({ rolls: () => 0.99 });
    attack.meleeTimer = 1;
    attack.update(0.5, ai, [50, 0, 0]);
    return 1 - attack.meleeTimer;
  };
  const heavy = blowCooldown(foe.entity, 0.5);
  assert.equal(waited(), 0.5);
  slowFoe(foe.entity, 'frostbite', GEM_EFFECTS.frostbite.seconds);
  const pace = 1 - GEM_EFFECTS.frostbite.attackSlow / 100;
  assert.ok(Math.abs(waited() - 0.5 * pace) < 1e-9);
  assert.ok(Math.abs(blowCooldown(foe.entity, 0.5) - heavy / pace) < 1e-9);
  wait(GEM_EFFECTS.frostbite.seconds + 0.1);
  assert.equal(waited(), 0.5);
});
