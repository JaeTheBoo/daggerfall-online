// What the special gems do by themselves as time passes (src/systems/specialGems/tickGems.js, coinDraw.js), what they keep
// from one scene to the next (gemState.js), and the page's listeners that lead to them (pageGems.js).
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { markPersonal } from '../../../src/systems/roomLoot.js';
import { GOLD_TEMPLATE } from '../../../src/systems/inventory.js';
import { tellFoeFell } from '../../../src/systems/foeFalls.js';
import { reportPlayerKill } from '../../../src/systems/playerKills.js';
import { healWhole } from '../../../src/systems/playerHeal.js';
import { tellShieldBroke } from '../../../src/systems/shieldBroke.js';
import { drawCoins, watchCoins } from '../../../src/systems/specialGems/coinDraw.js';
import { setGemLink } from '../../../src/systems/specialGems/gemLink.js';
import {
  carryGemState,
  gemStateOf,
  keepPlace,
  leaveGemPlaces,
  noteAverage,
  plan,
  shiftGemPlaces,
} from '../../../src/systems/specialGems/gemState.js';
import '../../../src/systems/specialGems/pageGems.js';
import { endGemScene, gemAlly, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(() => {
  setGemLink(null);
  endGemScene();
});

const AVERAGE = 100;
const fight = (effects, setting) => {
  const scene = gemScene(effects, setting);
  noteAverage(gemStateOf(scene.player), AVERAGE);
  return scene;
};

test('Guardian Flame burns the nearest enemy each two seconds', () => {
  const [near, other] = [gemFoe(1), gemFoe(2)];
  const scene = fight(['guardianFlame'], { foes: [other, near] });
  scene.pass(4.5);
  assert.deepEqual([scene.harmTo(near), scene.harmTo(other)], [45, 0]);
});

test('Breakwater pushes a crowd of three away and waits twenty seconds; a boss counts and stands', () => {
  const [a, b, boss] = [gemFoe(2), gemFoe(0, 1), gemFoe(-1, 0, { staffBoss: true })];
  const scene = fight(['breakwater'], { foes: [a, b] });
  scene.pass(0.2);
  assert.equal(scene.told.shoves.length, 0);
  scene.foes.push(boss);
  scene.pass(0.2);
  assert.deepEqual(scene.told.shoves, [
    { foe: b, x: 0, z: 4 },
    { foe: a, x: 4, z: 0 },
  ]);
  scene.pass(19);
  assert.equal(scene.told.shoves.length, 2);
  scene.pass(1.5);
  assert.equal(scene.told.shoves.length, 4);
});

test('Fire Trail leaves flames behind a runner alone, and they burn once a second until they go out', () => {
  const foe = gemFoe(1);
  const scene = fight(['fireTrail'], { foes: [foe] });
  scene.pass(0.5);
  assert.equal(gemStateOf(scene.player).flames.length, 0);
  scene.body.runs = true;
  scene.pass(0.2);
  scene.body.runs = false;
  scene.body.feet = [9, 0, 0];
  scene.pass(4);
  assert.equal(scene.harmTo(foe), 30);
  assert.equal(gemStateOf(scene.player).flames.length, 0);
});

test('Last Reserve gives magicka back under a fifth, once in forty-five seconds', () => {
  const scene = fight(['lastReserve']);
  scene.player.magicka = 20;
  scene.pass(0.2);
  assert.deepEqual(scene.told.gifts, []);
  scene.player.magicka = 19;
  scene.pass(1);
  assert.deepEqual(scene.told.gifts, [{ magicka: 30, effect: 'lastReserve' }]);
  scene.pass(45);
  assert.equal(scene.told.gifts.length, 2);
});

test('Clear Blood cures an ill that lasted two seconds, once a minute, also on a page whose health a server counts', () => {
  for (const givesPlayer of [true, false]) {
    const scene = fight(['clearBlood'], { givesPlayer });
    scene.body.ill = true;
    scene.pass(1.5);
    scene.body.ill = false;
    scene.pass(0.3);
    scene.body.ill = true;
    scene.pass(1.5);
    assert.equal(scene.told.cures, 0, 'two short ills are not one long one');
    scene.pass(1);
    assert.equal(scene.told.cures, 1);
    scene.pass(30);
    assert.equal(scene.told.cures, 1);
  }
});

test('on the page of a player whom a game server counts, nothing goes off by itself', () => {
  const scene = fight(['guardianFlame', 'circlingStones'], { foes: [gemFoe(1)], givesPlayer: false });
  scene.pass(20);
  assert.deepEqual([scene.told.harms.length, gemStateOf(scene.player).stones.count], [0, 0]);
});

test('a dead player’s gems rest', () => {
  const scene = fight(['guardianFlame'], { foes: [gemFoe(1)], player: { health: 0 } });
  scene.pass(5);
  assert.equal(scene.told.harms.length, 0);
});

test('places move with the scene’s origin, and stay behind with what leaned on them as the scene changes', () => {
  const scene = fight(['hailstorm']);
  const state = gemStateOf(scene.player);
  const place = keepPlace(state, [1, 2, 3]);
  state.orbs.push({ at: [5, 0, 5], until: Infinity });
  state.stars = { count: 3, until: Infinity };
  let ran = 0;
  plan(state, 1, () => ran++);
  shiftGemPlaces(scene.player, [10, 0, -10]);
  assert.deepEqual(
    [place, state.orbs[0].at],
    [
      [11, 2, -7],
      [15, 0, -5],
    ],
  );
  leaveGemPlaces(scene.player);
  scene.pass(2);
  assert.deepEqual([ran, state.orbs.length, state.stars.count], [0, 0, 3]);
});

test('a sheet read again goes on with what the gems remember', () => {
  const scene = fight(['constellation']);
  gemStateOf(scene.player).stars.count = 4;
  const fresh = { ...scene.player };
  carryGemState(scene.player, fresh);
  assert.equal(gemStateOf(fresh).stars.count, 4);
});

const gold = (count) => ({ group: 'Currency', templateIndex: GOLD_TEMPLATE, stackCount: count });
const body = (x, ...items) => Object.assign(gemFoe(x, 0, { items }), { dead: true });

test('Coin Draw brings the gold of a kill, as soon as the body shows it, and leaves the rest', () => {
  const dead = body(10);
  const scene = fight(['coinDraw'], { player: { goldPieces: 5 } });
  watchCoins(scene.player, dead);
  drawCoins(scene.player);
  assert.equal(scene.player.goldPieces, 5);
  const sword = { group: 'Weapons', templateIndex: 120 };
  dead.entity.items.push(sword, gold(40));
  drawCoins(scene.player);
  assert.equal(scene.player.goldPieces, 45);
  assert.deepEqual(dead.entity.items, [sword]);
  dead.entity.items.push(gold(40));
  drawCoins(scene.player);
  assert.equal(scene.player.goldPieces, 45, 'a claim the room refused shows again, and is not made twice');
});

test('Coin Draw takes an even share beside party mates, and all of the player’s own bonus', () => {
  const own = markPersonal(gold(7));
  const dead = body(10, gold(41), own);
  const [mate, sworn] = [gemAlly(5), gemAlly(5, { isSworn: true })];
  const scene = fight(['coinDraw'], { player: { goldPieces: 0 }, allies: [mate, sworn] });
  watchCoins(scene.player, dead);
  drawCoins(scene.player);
  assert.equal(scene.player.goldPieces, 21 + 7);
  assert.equal(dead.entity.items.length, 1);
  assert.equal(dead.entity.items[0].stackCount, 20);
});

test('Coin Draw reaches no body past fifteen metres, one that never pays, or one that showed its gold too late', () => {
  const late = body(3);
  const scene = fight(['coinDraw'], { player: { goldPieces: 0 } });
  watchCoins(scene.player, body(16, gold(10)));
  watchCoins(scene.player, Object.assign(body(3, gold(10)), { entity: { team: 'PlayerAlly', items: [gold(10)] } }));
  watchCoins(scene.player, late);
  scene.wait(11);
  late.entity.items.push(gold(10));
  drawCoins(scene.player);
  assert.equal(scene.player.goldPieces, 0);
});

test('the page’s own words reach the gems: a kill, a fall, a heal past full and a broken shield', () => {
  const [dead, next] = [gemFoe(1), gemFoe(2)];
  const scene = fight(['constellation', 'contagion'], { foes: [dead, next] });
  dead.entity.activeEffects = [{ kind: 'continuousDamage', caster: scene.player, roundsRemaining: 2, element: 0 }];
  dead.dead = true;
  reportPlayerKill(dead.entity, { kind: 'melee', foe: dead });
  tellFoeFell(dead);
  assert.deepEqual([gemStateOf(scene.player).stars.count, next.entity.activeEffects.length], [1, 1]);

  const other = fight(['overflow', 'shatterward'], { foes: [gemFoe(1)] });
  healWhole(other.player, 6);
  assert.equal(gemStateOf(other.player).overflow, 6);
  tellShieldBroke(other.player);
  assert.equal(other.told.harms.length, 0, 'the hurt that broke it is still landing');
  other.pass(0.05);
  assert.equal(other.harmTo(other.foes[0]), 80);
});

test('the page of a player whom a game server counts tells it of a broken shield, and kills of its enemies are not told twice', () => {
  const words = [];
  setGemLink((word) => words.push(word));
  const [mine, served] = [gemFoe(1), Object.assign(gemFoe(2), { elsewhere: true })];
  const scene = fight(['constellation', 'shatterward'], { foes: [mine, served], givesPlayer: false });
  tellShieldBroke(scene.player);
  assert.deepEqual(words, [{ e: 'shield' }]);
  reportPlayerKill(served.entity, { kind: 'melee', foe: served });
  assert.equal(gemStateOf(scene.player).stars.count, 0);
});
