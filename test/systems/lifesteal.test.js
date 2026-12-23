// Life steal's limit (src/systems/lifeSteal.js): a leech, a Vampiric Effect when it strikes and the Berserker's leech
// give back at most a share of the player's health in any one second, all together. Only health the player lacks counts.
import '../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { LIFE_STEAL_SHARE_A_SECOND, stealLife } from '../../src/systems/lifeSteal.js';
import { createHealthRate } from '../../src/systems/healthRate.js';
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

test('life steal: one great blow gives back at most a twentieth of the player’s health, and a small one its own share', () => {
  assert.equal(LIFE_STEAL_SHARE_A_SECOND, 0.05);
  assert.equal(stealLife(playerOf(1000, 100), 3000, 0), 50);
  assert.equal(stealLife(playerOf(1000, 100), 12, 0), 12);
});

test('life steal: quick blows share the limit, which opens again as each heal passes a second', () => {
  const player = playerOf(1000, 100);
  assert.deepEqual([0, 300, 600, 900, 1000, 1300].map((at) => stealLife(player, 20, at)), [20, 20, 10, 0, 20, 20]);
});

test('life steal: only health the player lacks spends the limit', () => {
  const player = playerOf(1000, 1000);
  assert.equal(stealLife(player, 400, 0), 0);
  player.health = 700;
  assert.equal(stealLife(player, 400, 100), 50, 'the blows at full health spent nothing');
  const nearlyWhole = playerOf(1000, 990);
  assert.equal(stealLife(nearlyWhole, 400, 0), 10);
  nearlyWhole.health = 500;
  assert.equal(stealLife(nearlyWhole, 400, 100), 40, 'what the 10 left of it');
  assert.equal(stealLife(playerOf(1000, 0), 400, 0), 0, 'a body is never raised');
});

test('life steal: a leech and a Vampiric Effect on one blow spend the same limit', () => {
  const player = playerOf(1000, 100);
  const weapon = blade([10], true);
  strike(player, weapon, 30);
  assert.equal(player.health, 130, 'the Vampiric Effect heals what the blow dealt');
  lootStrikeGifts(player, foe(), 300, weapon);
  assert.equal(player.health, 150, 'and the leech’s 30 has 20 left');
  strike(player, weapon, 900);
  assert.equal(player.health, 150);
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

test('a health rate: it counts each holder apart, for the window it was made with, and is never under a point', () => {
  const rate = createHealthRate({ share: 0.1, windowMs: 500 });
  const [ledger, other] = [{}, {}];
  assert.equal(rate.take(ledger, 80, 0, 500), 50);
  assert.equal(rate.take(ledger, 80, 499, 500), 0);
  assert.equal(rate.take(other, 80, 499, 500), 50);
  assert.equal(rate.take(ledger, 80, 500, 500), 50);
  assert.equal(rate.most(4), 1);
});
