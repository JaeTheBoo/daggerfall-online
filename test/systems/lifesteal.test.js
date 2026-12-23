// What a player's own blows give back: a Vampiric Effect when it strikes heals the whole of each blow, and a leech its
// share of each. Blows struck close together each heal; only the player's maximum health stops them.
import '../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { ENCHANTMENT_TYPES, PAYLOAD, doItemEnchantmentPayloads } from '../../src/systems/enchantments.js';
import { LEECH_CAP, leechOf, lootStrikeGifts } from '../../src/systems/loot/lootPowers.js';
import { _resetPlayerHealForTests } from '../../src/systems/playerHeal.js';
import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';

const DAGGER = 113;
const playerOf = (maxHealth, health) => ({ isPlayer: true, level: 30, items: [], career: {}, activeEffects: [], stats: {}, skills: [], health, maxHealth });
const foe = () => ({ affinity: 'Human', careerIndex: 0, health: 5000, maxHealth: 5000, level: 20 });
/** A weapon whose lines leech `percents`, and which carries a Vampiric Effect when it strikes where `vampiric`. */
const blade = (percents, vampiric = false) =>
  Object.assign(createWeapon(DAGGER, 3, () => 0.5), {
    rarity: 'legendary',
    affixes: percents.map((value) => ({ id: 'leech', value })),
    ...(vampiric ? { enchantments: [{ type: ENCHANTMENT_TYPES.VampiricEffect, param: 1 }] } : {}),
  });
const strike = (entity, weapon, damage) => doItemEnchantmentPayloads(PAYLOAD.Strikes, weapon, { entity, target: foe(), damage });

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  _resetPlayerHealForTests();
});

test('life steal: a Vampiric Effect heals the whole of every blow, however close together, up to full health', () => {
  const player = playerOf(1000, 100);
  const weapon = blade([], true);
  const healthAfter = [200, 200, 200].map((damage) => {
    strike(player, weapon, damage);
    return player.health;
  });
  assert.deepEqual(healthAfter, [300, 500, 700]);
  strike(player, weapon, 3000);
  assert.equal(player.health, 1000, 'never past the maximum');
});

test('life steal: a leech heals its share of every blow, beside the Vampiric Effect of the same blow', () => {
  const player = playerOf(1000, 100);
  const weapon = blade([10], true);
  for (const expected of [180, 260]) {
    lootStrikeGifts(player, foe(), 800, weapon);
    assert.equal(player.health, expected);
  }
  strike(player, weapon, 300);
  assert.equal(player.health, 560, 'the blow is healed whole, whatever the leech gave');
});

test('life steal: a foe’s own Vampiric weapon heals it as a player’s does', () => {
  const vampire = { isPlayer: false, health: 100, maxHealth: 1000 };
  strike(vampire, blade([], true), 400);
  assert.equal(vampire.health, 500);
});

test('life steal: a weapon’s leech is its lines and gems summed, held to the cap', () => {
  assert.equal(leechOf(blade([4])), 4);
  assert.equal(leechOf(blade([7, 6])), LEECH_CAP);
  assert.equal(leechOf(null), 0);
});
