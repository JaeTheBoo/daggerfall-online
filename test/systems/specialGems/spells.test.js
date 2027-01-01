// What the special gems do with the player's spells, heals and potions (src/systems/specialGems/spellGems.js,
// contagion.js, reflectGem.js), and Contagion's wounds (src/systems/loot/foeWounds.js).
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';

import { applySpell } from '../../../src/systems/effects.js';
import { layWound, payWounds } from '../../../src/systems/loot/damageWounds.js';
import { EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { tellSpellLanded } from '../../../src/systems/spell/spellPower.js';
import { passSpellsOn } from '../../../src/systems/specialGems/contagion.js';
import { gemStateOf } from '../../../src/systems/specialGems/gemState.js';
import { sentBack } from '../../../src/systems/specialGems/reflectGem.js';
import { healedByPotion, healedPastFull } from '../../../src/systems/specialGems/spellGems.js';
import { ALWAYS, NEVER, endGemScene, gemAlly, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(endGemScene);

/** A damage spell at one target from afar, or over an area. */
const spellOf = (rangeType, element = 0) => ({ rangeType, element, effects: [{ type: 4, subType: 0 }] });
const [BOLT, AROUND, BLAST] = [spellOf(2), spellOf(3), spellOf(4)];
const land = (scene, foe, spell, took = 100, cast = {}) =>
  tellSpellLanded({
    caster: scene.player,
    target: foe.entity,
    spell,
    self: false,
    reflected: false,
    took,
    cast,
    r: {},
  });

test('Split Bolt passes a tenth of a bolt to the two nearest, and nothing of an area spell', () => {
  const foes = [gemFoe(1), gemFoe(2), gemFoe(3), gemFoe(4)];
  const scene = gemScene(['splitBolt'], { foes });
  land(scene, foes[0], BOLT);
  assert.deepEqual(foes.map(scene.harmTo), [0, 10, 10, 0]);
  land(scene, foes[0], BLAST);
  land(scene, foes[0], BOLT, 100, null);
  assert.equal(scene.told.harms.length, 2, 'the spell of a strike enchantment is no cast');
});

test('Split Bolt does an enemy no harm that is immune to the spell’s element', () => {
  const foes = [gemFoe(1), gemFoe(2, 0, { career: { immunityFlags: EFFECT_FLAGS.Fire } }), gemFoe(3)];
  const scene = gemScene(['splitBolt'], { foes });
  land(scene, foes[0], BOLT);
  assert.deepEqual(foes.map(scene.harmTo), [0, 0, 10]);
});

test('Lingering Ground: one patch a cast, by its strongest landing, a harm a second for four seconds', () => {
  const [struck, other, walker] = [gemFoe(5), gemFoe(7), gemFoe(30)];
  const scene = gemScene(['lingeringGround'], { foes: [struck, other, walker] });
  const cast = {};
  land(scene, struck, BLAST, 100, cast);
  land(scene, other, BLAST, 200, cast);
  land(scene, struck, BOLT);
  assert.equal(gemStateOf(scene.player).patches.length, 1);
  scene.pass(2.05);
  walker.ai.feet = [6, 0, 0];
  scene.pass(4);
  assert.deepEqual([struck, other, walker].map(scene.harmTo), [40, 40, 20]);
  assert.equal(gemStateOf(scene.player).patches.length, 0);
});

test('Lingering Ground of a spell around the caster lies where the caster stood, and two patches do not add', () => {
  const foe = gemFoe(3);
  const scene = gemScene(['lingeringGround'], { foes: [foe] });
  land(scene, foe, AROUND, 100, {});
  land(scene, foe, AROUND, 60, {});
  assert.deepEqual(
    gemStateOf(scene.player).patches.map(({ at }) => at),
    [
      [0, 0, 0],
      [0, 0, 0],
    ],
  );
  scene.pass(1.05);
  assert.equal(scene.harmTo(foe), 5);
});

test('Healing Light heals the allies in the circle a fifth of the heal over four seconds, never the healer', () => {
  const [mate, far] = [gemAlly(2), gemAlly(8)];
  const scene = gemScene(['healingLight'], { allies: [mate, far] });
  tellSpellLanded({
    caster: scene.player,
    target: scene.player,
    spell: {},
    self: true,
    reflected: false,
    took: 0,
    cast: {},
    r: { healed: 100 },
  });
  scene.pass(4.05);
  assert.ok(Math.abs(mate.healed - 20) < 1e-9);
  assert.deepEqual([far.healed, scene.told.gifts.length], [0, 0]);
});

test('Shared Draught gives the allies near a part of a healing potion', () => {
  const [mate, far] = [gemAlly(6), gemAlly(9)];
  const scene = gemScene(['sharedDraught'], { allies: [mate, far] });
  healedByPotion(scene.player, 50);
  assert.deepEqual([mate.healed, far.healed], [15, 0]);
});

test('Overflow keeps what a heal had past full, up to a tenth of the most health', () => {
  const scene = gemScene(['overflow']);
  healedPastFull(scene.player, 4);
  assert.equal(gemStateOf(scene.player).overflow, 4);
  healedPastFull(scene.player, 40);
  assert.equal(gemStateOf(scene.player).overflow, 10);
});

test('the page of a player whom a game server counts keeps no shield and heals no ally of its own', () => {
  const mate = gemAlly(1);
  const scene = gemScene(['overflow', 'sharedDraught'], { allies: [mate], givesPlayer: false });
  healedPastFull(scene.player, 4);
  healedByPotion(scene.player, 50);
  assert.deepEqual([gemStateOf(scene.player).overflow, mate.healed], [0, 0]);
});

const burning = (caster, more = {}) => ({ kind: 'continuousDamage', caster, roundsRemaining: 3, element: 0, ...more });

test('Contagion: the player’s lasting spells go to the nearest who can take them, with the rounds they had left', () => {
  const dead = gemFoe(1);
  const immune = gemFoe(2, 0, { career: { immunityFlags: EFFECT_FLAGS.Fire } });
  const next = gemFoe(3);
  const scene = gemScene(['contagion'], { foes: [dead, immune, next] });
  dead.entity.activeEffects = [
    burning(scene.player),
    burning({}),
    burning(scene.player, { ended: true }),
    burning(scene.player, { roundsRemaining: 0 }),
  ];
  dead.dead = true;
  passSpellsOn(scene.player, dead.entity, dead.ai.feet);
  assert.deepEqual([immune.entity.activeEffects.length, next.entity.activeEffects.length], [0, 1]);
  assert.equal(next.entity.activeEffects[0].roundsRemaining, 3);
  assert.notEqual(next.entity.activeEffects[0], dead.entity.activeEffects[0]);
  assert.deepEqual(scene.told.afflicted, [next]);
});

test('Contagion: a bleed goes on from a dead enemy with the time it had left, and without the gem it ends', () => {
  for (const [effects, reached] of [
    [['contagion'], 20],
    [['pounce'], 0],
  ]) {
    const [dead, next] = [gemFoe(1), gemFoe(3)];
    const scene = gemScene(effects, { foes: [dead, next] });
    layWound(dead.entity, 'phantomBlades', 30);
    scene.wait(1);
    payWounds();
    assert.equal(scene.harmTo(dead), 10);
    dead.dead = true;
    for (let second = 0; second < 4; second++) {
      payWounds();
      scene.wait(1);
    }
    assert.equal(scene.harmTo(next), reached, effects[0]);
  }
});

test('Reflect sends a whole spell back when its chance comes up, once, and never what a server judged', () => {
  const caster = gemFoe(3);
  const scene = gemScene(['reflect'], { foes: [caster] });
  const harms = { damage() {}, heal() {} };
  const spell = { ...BOLT, effects: [{ type: 4, subType: 0, magnitudeBaseLow: 5, magnitudeBaseHigh: 5 }] };
  const land = (rolls, ctx = {}) => applySpell(spell, 5, scene.player, harms, rolls, { entity: caster.entity }, ctx);
  assert.equal(land(ALWAYS).turned, true);
  assert.notEqual(land(NEVER).turned, true);
  assert.notEqual(land(ALWAYS, { reflectedCount: 1 }).turned, true, 'no second bounce');
  assert.notEqual(land(ALWAYS, { spellTurned: false }).turned, true);
  assert.equal(land(NEVER, { spellTurned: true }).turned, true);
});

test('a spell that Reflect sent back lands whole, save for a caster immune to its element', () => {
  const fire = { element: 0 };
  assert.deepEqual(sentBack(fire, {}, true), { reflectedCount: 1, bypassSavingThrows: true });
  assert.deepEqual(sentBack(fire, {}, false), { reflectedCount: 1 });
  assert.equal(sentBack(fire, { career: { immunityFlags: EFFECT_FLAGS.Fire } }, true), null);
});
