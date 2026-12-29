// The trade-offs' effects on the player's page: what each gives and takes, two at once and the player's pick of them,
// the hits Long Fuse owes and the Blood Oath's Revenant.
import '../../modsOff.js';
import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { setTacticsClock } from '../../../src/ai/tacticsClock.js';
import { hurtPlayer, registerPlayerDeathSave } from '../../../src/characters/playerEntity.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { setHealthCountedProbe } from '../../../src/net/gsHealthCounted.js';
import { _resetCourtRulesForTests, regenShare } from '../../../src/systems/courtRules.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../../src/systems/chargen.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { healLanding, healMine } from '../../../src/systems/playerHeal.js';
import { offlineVitals } from '../../../src/systems/renownLayer.js';
import { setSetsDueling } from '../../../src/systems/sigil/sigilSets.js';
import { _resetSetPowersForTests, setStruck } from '../../../src/systems/sigil/sigilSetPowers.js';
import { careerStrideOf, runStrideOf } from '../../../src/systems/skills.js';
import { bloodPriceOf, costRefusal, payForCast } from '../../../src/systems/spell/bloodCasting.js';
import { spellPowerMult } from '../../../src/systems/spell/spellPower.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import * as LootPowers from '../../../src/systems/loot/lootPowers.js';
import { TRADEOFFS_AT_ONCE } from '../../../src/systems/loot/tradeoffPicks.js';
import { forgetTradeoffMemory } from '../../../src/systems/loot/tradeoffMemory.js';
import * as TradeoffPowers from '../../../src/systems/loot/tradeoffPowers.js';
import {
  activeTradeoffs,
  fuseParts,
  heavySetLess,
  pickTradeoff,
  wornTradeoffs,
} from '../../../src/systems/loot/tradeoffs.js';
import { plainPlayer, wearTradeoffs } from '../../tradeoffPieces.mjs';

let clock = 0;
let roll = 0.5;
const foe = (more = {}) => ({ careerIndex: 0, career: {}, health: 500, maxHealth: 500, level: 10, ...more });
const SPELL = Object.freeze({ effects: [{ type: 4, subType: 0 }] });
const HEAL = Object.freeze({ effects: [{ type: 10, subType: 8 }] });
/** A foe's blow of `damage` on the player, as the damage formula and the host's door land one. */
const strike = (player, damage, attacker = foe()) => {
  setStruck(attacker, player, damage);
  return hurtPlayer(player, damage);
};
/** Seconds pass on the enemies' clock, and the player's frame pays what is due. */
const passSeconds = (player, seconds) => {
  clock += seconds;
  TradeoffPowers.payFuse(player);
};

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  LootPowers._resetLootPowersForTests();
  _resetSetPowersForTests();
  _resetCourtRulesForTests();
  forgetTradeoffMemory();
  TradeoffPowers.setOathBearer(null);
  setSetsDueling(false);
  setHealthCountedProbe(null);
  clock = 100;
  roll = 0.5;
  setTacticsClock(() => clock);
  LootPowers._setLootPowersRandForTests(() => roll);
});

test('two trade-offs work at once: the first worn, until the player picks others', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'glassEdge', 'overchannel', 'gambler');
  assert.equal(wornTradeoffs(player).length, 3);
  const first = activeTradeoffs(player);
  assert.equal(first.length, TRADEOFFS_AT_ONCE);
  const asleep = wornTradeoffs(player).find((id) => !first.includes(id));
  assert.equal(pickTradeoff(player, asleep), true);
  assert.deepEqual(activeTradeoffs(player), [first[1], asleep], 'the pick made longest ago gives way');
  assert.equal(pickTradeoff(player, asleep), false, 'it works already');
  assert.equal(pickTradeoff(player, 'bloodOath'), false, 'a trade-off that is not worn is no pick');
});

test('a trade-off works once however many pieces carry it, and none in a duel or with loot rarity off', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'glassEdge', 'glassEdge');
  assert.deepEqual(activeTradeoffs(player), ['glassEdge']);
  assert.equal(LootPowers.lootDamageMod(player, 50), 55);
  setSetsDueling(true);
  assert.equal(LootPowers.lootDamageMod(player, 50), 50);
  setSetsDueling(false);
  setPref('lootRarity', false);
  assert.deepEqual(wornTradeoffs(player), []);
});

test('Glass Edge: 15% more weapon damage, and every hurt 10% more', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'glassEdge');
  assert.equal(
    LootPowers.lootBlow(
      createWeapon(116, 1, () => 0.5),
      100,
      player,
      foe(),
      null,
    ),
    115,
  );
  assert.equal(
    LootPowers.lootBlow(
      createWeapon(116, 1, () => 0.5),
      100,
      player,
      { ...foe(), isPlayer: true },
      null,
    ),
    100,
  );
  hurtPlayer(player, 50);
  assert.equal(player.health, 45);
});

test('Overchannel: 15% more spell damage at a foe, and each spell 25% more magicka', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'overchannel');
  assert.equal(LootPowers.lootSpellPower(player, foe()), 15);
  assert.equal(LootPowers.lootSpellPower(player, { ...foe(), isPlayer: true }), 0);
  assert.equal(LootPowers.lootCastCost(player, 20), 25);
});

test('Heavy Set: 20% less of the part of a hit above a quarter of the health, and a slower run', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'heavySet');
  computeEntityMods(player);
  assert.equal(heavySetLess(25, 100), 0);
  assert.equal(LootPowers.lootDamageMod(player, 25), 25);
  assert.equal(LootPowers.lootDamageMod(player, 75), 65);
  assert.ok(Math.abs(runStrideOf(player) - 0.9 * careerStrideOf(player)) < 1e-9);
});

test('Blood Price: the leech heals twice as much, and nothing but a Regenerate spell regenerates', () => {
  const sword = createWeapon(116, 1, () => 0.5);
  sword.rarity = 'rare';
  sword.affixes = [{ id: 'leech', value: 4 }];
  const plain = plainPlayer({ health: 40 });
  LootPowers.lootStrikeGifts(plain, foe(), 50, sword);
  assert.equal(plain.health, 42);
  const player = plainPlayer({ health: 40 });
  wearTradeoffs(player, 'bloodPrice');
  LootPowers.lootStrikeGifts(player, foe(), 50, sword);
  assert.equal(player.health, 44);
  for (const source of ['career', 'item', 'hist', 'firmament', 'grit', 'steadfast', 'rapid'])
    assert.equal(regenShare(3, source, player), 0, source);
  assert.equal(regenShare(3, 'spell', player), 3);
  assert.equal(regenShare(3, 'career', plain), 3);
});

test('Long Fuse: 30% of a foe hit comes over six seconds, past guards, and a fall comes whole', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'longFuse');
  strike(player, 50);
  assert.equal(player.health, 65);
  const chip = LootPowers.lootHudChips(player).find((shown) => shown.key === 'longFuse');
  assert.match(chip.name, /15/);
  passSeconds(player, 1);
  assert.equal(player.health, 62);
  passSeconds(player, 5);
  assert.equal(player.health, 50, 'the whole hit in the end');
  passSeconds(player, 60);
  assert.equal(player.health, 50);
  hurtPlayer(player, 20);
  assert.equal(player.health, 30, 'no enemy struck: nothing is held back');
});

test('Long Fuse: the parts of a hit are whole points that sum to it', () => {
  for (const held of [1, 5, 6, 7, 15, 100]) {
    const parts = fuseParts(held);
    assert.equal(parts.length, 6);
    assert.equal(
      parts.reduce((total, part) => total + part, 0),
      held,
    );
    assert.ok(parts.every((part) => Number.isInteger(part) && part >= 0));
  }
});

test('Long Fuse: what it owes can kill, and a hit a death save turns owes nothing', () => {
  const player = plainPlayer({ health: 12 });
  wearTradeoffs(player, 'longFuse');
  strike(player, 14);
  assert.equal(player.health, 2);
  passSeconds(player, 6);
  assert.equal(player.health, 0);
  const saved = plainPlayer({ health: 12 });
  wearTradeoffs(saved, 'longFuse');
  registerPlayerDeathSave('test', () => true);
  try {
    strike(saved, 40);
  } finally {
    registerPlayerDeathSave('test', null);
  }
  assert.equal(saved.health, 1);
  passSeconds(saved, 10);
  assert.equal(saved.health, 1);
});

test('Long Fuse: every heal on the player is a fifth weaker, the fractions kept', () => {
  const player = plainPlayer({ health: 10 });
  wearTradeoffs(player, 'longFuse');
  assert.equal(healMine(player, 10), 8);
  assert.equal(healLanding(player, 10), 8);
  assert.equal(
    Array.from({ length: 5 }, () => healLanding(player, 1)).reduce((total, n) => total + n, 0),
    4,
  );
  assert.equal(healLanding(plainPlayer(), 10), 10);
});

test('Long Fuse: a part long overdue on a counted health is let go, for the server has taken it', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'longFuse');
  setHealthCountedProbe(() => true);
  const realNow = performance.now;
  let wall = 5_000_000;
  performance.now = () => wall;
  try {
    strike(player, 50);
    assert.equal(player.health, 65);
    wall += 2000;
    TradeoffPowers.payFuse(player);
    assert.equal(player.health, 60);
    wall += 60_000;
    TradeoffPowers.payFuse(player);
    assert.equal(player.health, 60);
  } finally {
    performance.now = realNow;
  }
});

test('Gambler: each hit rolls between 60% and 150%, a fist and a spell alike', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'gambler');
  const sword = createWeapon(116, 1, () => 0.5);
  roll = 0;
  assert.equal(LootPowers.lootWholeBlow(sword, 100, player, foe()), 60);
  assert.ok(Math.abs(spellPowerMult(player, foe()) - 0.6) < 1e-9);
  roll = 1;
  assert.equal(LootPowers.lootWholeBlow(null, 100, player, foe()), 150);
  assert.ok(Math.abs(spellPowerMult(player, foe()) - 1.5) < 1e-9);
  assert.equal(LootPowers.lootWholeBlow(sword, 100, plainPlayer(), foe()), 100);
});

test('Blood Casting: a fifth less magicka, and health pays what magicka cannot, never the last of it', () => {
  const player = plainPlayer();
  defineLiveMaxMagicka(player);
  player.career = null;
  wearTradeoffs(player, 'bloodCasting');
  assert.equal(player.maxMagicka, 80);
  player.magicka = 8;
  assert.equal(costRefusal(player, SPELL, 8), null);
  assert.equal(bloodPriceOf(player, SPELL, 8), 10, 'a tenth of the magicka is a tenth of the health');
  assert.equal(costRefusal(player, SPELL, 16), null);
  payForCast(player, SPELL, 16);
  assert.deepEqual([player.magicka, player.health], [0, 90]);
  assert.equal(costRefusal(player, HEAL, 16), 'magicka', 'a healing spell still needs its magicka');
  player.health = 20;
  assert.equal(costRefusal(player, SPELL, 16), 'health');
  assert.equal(costRefusal(plainPlayer({ magicka: 0 }), SPELL, 16), 'magicka');
});

test('Blood Oath: the sworn Revenant takes a fifth of a foe hit, and its fall costs health for a time', () => {
  const player = plainPlayer();
  defineLiveMaxHealth(player);
  wearTradeoffs(player, 'bloodOath');
  strike(player, 50);
  assert.equal(player.health, 50, 'with no Revenant at the side the hit lands whole');
  const borne = [];
  TradeoffPowers.setOathBearer(() => ({ hurt: (points) => borne.push(points) }));
  strike(player, 20);
  assert.deepEqual([player.health, borne], [34, [4]]);
  hurtPlayer(player, 10);
  assert.deepEqual([player.health, borne.length], [24, 1], 'a fall is no hit of an enemy');
  player.health = 100;
  const realNow = performance.now;
  let wall = 9_000_000;
  performance.now = () => wall;
  try {
    TradeoffPowers.swornFell(player);
    assert.deepEqual([player.maxHealth, player.health], [80, 80]);
    assert.equal(LootPowers.lootHudChips(player)[0].key, 'bloodOath');
    player.renownHp = 10;
    assert.equal(offlineVitals(player).health, 73, 'a save keeps the share of the whole maximum');
    player.renownHp = 0;
    wall += 31_000;
    computeEntityMods(player);
    assert.equal(player.maxHealth, 100);
  } finally {
    performance.now = realNow;
  }
});
