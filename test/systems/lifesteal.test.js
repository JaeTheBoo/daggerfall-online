// Life steal (src/systems/lifeSteal.js): a leech, a Vampiric Effect when it strikes and the Berserker's leech heal on
// every strike at once, and all that one strike steals gives back at most a share of the player's maximum health.
import '../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { LIFE_STEAL_SHARE_A_STRIKE, lifeStealMost, stealLife } from '../../src/systems/lifeSteal.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { ENCHANTMENT_TYPES, PAYLOAD, doItemEnchantmentPayloads } from '../../src/systems/enchantments.js';
import { LEECH_CAP, leechOf } from '../../src/systems/loot/lootPowers.js';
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

test('life steal: every strike heals at once, by what it steals up to a twentieth of the player’s health', () => {
  assert.equal(LIFE_STEAL_SHARE_A_STRIKE, 0.05);
  const player = playerOf(1000, 100);
  assert.deepEqual([3000, 12, 3000, 3000].map((amount) => stealLife(player, amount)), [50, 12, 50, 50]);
  assert.equal(player.health, 262);
  assert.equal(lifeStealMost(8), 1, 'a low level still feels it');
});

test('life steal: it never heals past the maximum, and never raises a body', () => {
  assert.equal(stealLife(playerOf(1000, 990), 400), 10);
  assert.equal(stealLife(playerOf(1000, 0), 400), 0);
});

test('life steal: all that one strike steals shares its limit, and the next strike has its own', () => {
  const player = playerOf(1000, 100);
  const [first, second] = [{}, {}];
  assert.deepEqual([30, 30, 30].map((amount) => stealLife(player, amount, first)), [30, 20, 0]);
  assert.equal(stealLife(player, 30, second), 30);
});

test('life steal: a blow of the player’s own, by the real formula, heals once for its leech and Vampiric Effect together', () => {
  const player = playerOf(1000, 100);
  const weapon = blade([10], true);
  const blow = () => calculateAttackDamage(player, foe(), { weapon, damageMod: 3000, toHitMod: 1000, rolls: () => 0.5 });
  assert.ok(blow() >= 1000, 'a blow whose leech and Vampiric Effect each pass the limit');
  assert.equal(player.health, 150);
  blow();
  assert.equal(player.health, 200, 'and the next heals again at once');
});

test('life steal: a foe’s own Vampiric weapon is not a player’s, and heals it whole', () => {
  const vampire = { isPlayer: false, health: 100, maxHealth: 1000 };
  strike(vampire, blade([], true), 400);
  assert.equal(vampire.health, 500);
});

test('life steal: a weapon’s leech is its lines and gems summed, held to the cap', () => {
  assert.equal(leechOf(blade([4])), 4);
  assert.equal(leechOf(blade([7, 6])), LEECH_CAP);
  assert.equal(leechOf(null), 0);
});
