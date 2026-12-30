// A technique that a gem gives (src/systems/specialGems/techniqueGem.js): the line it stands in for, its words on the
// item's card, and what a hit that no blade makes leaves alone.
import '../../modsOff.js';
import '../../../src/systems/loot/lootPowers.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../../src/characters/weapons.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { calculateAttackDamage, setPlayerAttackHook } from '../../../src/combat/formulas.js';
import { bareHandPiece } from '../../../src/combat/techniques.js';
import { OFF_HAND_BLOW } from '../../../src/combat/twoHands/handsLaw.js';
import { zoneHitOptions } from '../../../src/combat/technique/zoneBlow.js';
import { TECHNIQUES, techniqueMult } from '../../../src/combat/technique/techniqueRoster.js';
import { setSpecialGemWord } from '../../../src/net/specialGemSwitch.js';
import { backstabSkillOf, backstabSkillSeen } from '../../../src/scenes/hostCombat.js';
import { techniqueCardView, techniqueOf } from '../../../src/systems/loot/lootRarity.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { GEM_TECHNIQUE_POWER } from '../../../src/systems/specialGems/effectNumbers.js';
import { gemStateOf } from '../../../src/systems/specialGems/gemState.js';
import { openZone } from '../../../src/systems/specialGems/zones.js';
import { numberFor } from '../../../src/ui/hitNumbers.js';
import { endGemScene, gemFoe, gemScene } from '../../gemScene.mjs';
import { gemOfEffect, gemSword, setGems } from '../../specialGemPieces.mjs';

afterEach(() => {
  setPlayerAttackHook(null);
  setSpecialGemWord({ closedGems: [] });
  endGemScene();
});

test('a technique gem gives its piece the technique at the gem’s own power, unless the gem is switched off or the piece has a technique', () => {
  gemScene([]);
  const sword = gemSword('tornado');
  assert.deepEqual(techniqueOf(sword), { param: 'tornado', value: GEM_TECHNIQUE_POWER });
  assert.equal(techniqueOf(sword), techniqueOf(sword), 'the same object while the sockets hold the same');
  sword.sockets[0] = 'empty';
  assert.equal(techniqueOf(sword), null);
  const other = gemSword('tornado');
  setSpecialGemWord({ closedGems: [gemOfEffect('tornado').id] });
  assert.equal(techniqueOf(other), null);
  setSpecialGemWord({ closedGems: [] });
  other.affixes = [{ id: 'technique', param: 'leap', value: 22 }];
  assert.equal(techniqueOf(other).param, 'leap', 'its own line first');
  assert.equal(techniqueOf(gemSword('firebrand')), null);
});

test('the card says what the key does and that the power is the gem’s, with no band it was rolled in', () => {
  gemScene([]);
  const view = techniqueCardView(gemSword('dragonBreath'));
  const { base, fatigue, cooldown, name } = TECHNIQUES.dragonBreath;
  assert.deepEqual(
    [view.name, view.value, view.band, view.isGem, view.base, view.fatigue, view.cooldown, view.aims],
    [name, GEM_TECHNIQUE_POWER, null, true, base, fatigue, cooldown, false],
  );
  assert.ok(view.what.length > 0 && !/undefined|NaN/.test(view.what));
  assert.ok(techniqueCardView(gemSword('basaltWave')).aims);
});

test('bare hands have the technique of the Hand Wraps where those carry one, else the Gauntlets’', () => {
  gemScene([]);
  const wraps = setGems({ group: 'Weapons' }, ['smokescreen']);
  const gloves = setGems({ group: 'Armor' }, ['dragonBreath']);
  assert.equal(bareHandPiece(wraps, gloves), wraps);
  assert.equal(bareHandPiece({ group: 'Weapons' }, gloves), gloves);
  assert.equal(bareHandPiece(null, gloves), gloves);
});

test('a hit that no blade makes wears nothing, spends no poison and counts in no average, and its number is its share of the roll', () => {
  const foe = gemFoe(1);
  const { player } = gemScene([], { foes: [foe] });
  const hit = (landing) => {
    const sword = Object.assign(createWeapon(WEAPONS.Longsword, 1), { poisonType: 130 });
    const shown = [];
    setPlayerAttackHook((result) => shown.push(numberFor(result).text));
    const { currentCondition } = sword;
    const damage = calculateAttackDamage(player, foe.entity, { weapon: sword, rolls: () => 0, landing });
    return { damage, shown, isWorn: sword.currentCondition < currentCondition, hasPoison: sword.poisonType === 130 };
  };
  const plain = hit({ times: 1 });
  assert.deepEqual([plain.isWorn, plain.hasPoison], [true, false]);
  const { average } = gemStateOf(player);
  assert.ok(average > 0);
  const times = techniqueMult(5, GEM_TECHNIQUE_POWER);
  const burnt = hit({ times, quiet: false, bladeless: true, element: 'fire' });
  assert.deepEqual([burnt.isWorn, burnt.hasPoison], [false, true]);
  assert.deepEqual(burnt.shown, [String(Math.round(burnt.damage * times))]);
  assert.equal(gemStateOf(player).average, average);
});

test('a technique’s hit weighs what its hand’s blow weighs, and a later one of a fast series nothing', () => {
  const { player } = gemScene([]);
  const weight = (offHand, quiet) =>
    zoneHitOptions(player, { weapon: null, wraps: null, offHand }, TECHNIQUES.tornado, 0, { quiet }).blowWeight;
  assert.deepEqual([weight(false, false), weight(true, false)], [1, OFF_HAND_BLOW.blowWeight]);
  assert.deepEqual([weight(false, true), weight(true, true)], [0, 0]);
});

test('in the smoke every hit is one from behind, and a technique’s later hits count no use of the skill', () => {
  const { player } = gemScene([]);
  Object.assign(player, { skillUses: new Array(35).fill(0) });
  const facingMe = { ai: { yaw: 0 }, entity: {} };
  assert.equal(backstabSkillOf(player, false, facingMe), 0);
  openZone(player, 'smokescreen', GEM_TECHNIQUE_POWER, { strike: () => 0 });
  assert.equal(backstabSkillSeen(player, false, facingMe), 30);
  assert.equal(player.skillUses[SKILLS.Backstabbing], 0);
  assert.equal(backstabSkillOf(player, false, facingMe), 30);
  assert.ok(player.skillUses[SKILLS.Backstabbing] > 0);
});
