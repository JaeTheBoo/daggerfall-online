// @ts-check
// The Regenerates Health enchantment on a player's gear: a share of the maximum health each magic round, never less than
// Daggerfall's point every four rounds, and one top for everything worn.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENCHANTMENT_TYPES, enchantmentMagicRound } from '../../src/systems/enchantments.js';
import { equipTableOf } from '../../src/systems/equip.js';
import { itemRegenPct } from '../../src/systems/itemRegen.js';

const regenerating = (param = 0) => ({
  group: 'Jewellery',
  templateIndex: 133,
  currentCondition: 100,
  maxCondition: 100,
  isIdentified: true,
  enchantments: [{ type: ENCHANTMENT_TYPES.RegensHealth, param }],
});
/** A player with `count` regenerating pieces on, hurt to one point of `maxHealth`. */
function player(count, maxHealth, param = 0) {
  const items = Array.from({ length: count }, (_, slot) => ({ ...regenerating(param), equipSlot: slot }));
  const wearer = { isPlayer: true, health: 1, maxHealth, items, career: {}, stats: {}, skills: [] };
  items.forEach((piece, slot) => (equipTableOf(wearer)[slot] = piece));
  return wearer;
}
/** The health `wearer` gains over `rounds` magic rounds. */
function gained(wearer, rounds, ctx = {}) {
  const from = wearer.health;
  for (let round = 1; round <= rounds; round++) enchantmentMagicRound(wearer, round, { ctx });
  return wearer.health - from;
}

test('one piece gives 0.2% of the maximum health a round, the part of a point carried', () => {
  assert.equal(gained(player(1, 859), 12), 20, 'a minute at 859 health: 12 rounds of 1.718');
  assert.equal(gained(player(1, 1000), 5), 10);
});

test('a weak character gets no less than Daggerfall gave: a point every four rounds for each piece', () => {
  assert.equal(gained(player(1, 40), 8), 2);
  assert.equal(gained(player(4, 100), 4), 4, 'four pieces, a point each');
});

test('everything worn gives 0.6% together at most', () => {
  assert.equal(gained(player(3, 1000), 10), 60);
  assert.equal(gained(player(6, 1000), 10), 60);
});

test('a piece that asks for the dark or the sun gives nothing without it', () => {
  assert.equal(gained(player(1, 1000, 2), 10), 0);
  assert.equal(gained(player(1, 1000, 2), 10, { inDarkness: () => true }), 20);
  assert.equal(gained(player(1, 1000, 1), 10, { inSunlight: () => true }), 20);
});

test('the server credits what worn pieces may give, and none for a broken one', () => {
  assert.equal(itemRegenPct(player(2, 1000), 1000), 0.4);
  assert.equal(itemRegenPct(player(1, 50), 50), 0.5, 'a quarter of a point of fifty');
  const broken = player(1, 1000);
  broken.items[0].currentCondition = 0;
  assert.equal(itemRegenPct(broken, 1000), 0);
  assert.equal(itemRegenPct(player(0, 1000), 1000), 0);
});
