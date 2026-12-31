// What the affixes that add no damage do for the player who wears them: their totals and tops, health and magicka, the
// guards, the ward, Recovery, the enemies near for Hold Fast, a weapon's own two, and where all of it sleeps.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { hurtPlayer, registerPlayerDeathSave } from '../../../src/characters/playerEntity.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { GRAZE_KEEPS, blowBand, landsPastDodging } from '../../../src/combat/dodgeRoll.js';
import { pcaaoShieldBlockChanceCalculation } from '../../../src/combat/pcaao.js';
import { setPvpFight } from '../../../src/combat/pvpPotions.js';
import * as SupportGuard from '../../../src/combat/supportGuard.js';
import { attributeVitalsRound } from '../../../src/systems/attributeVitals.js';
import { defineLiveMaxHealth, defineLiveMaxMagicka } from '../../../src/systems/chargen.js';
import { applySpell } from '../../../src/systems/effects.js';
import { computeEntityMods, entitySupport } from '../../../src/systems/entityMods.js';
import { withFoeHarmLanding } from '../../../src/systems/harmMark.js';
import * as LootPowers from '../../../src/systems/loot/lootPowers.js';
import { SUPPORT_IDS, SUPPORT_MOST, SUPPORT_RANGES } from '../../../src/systems/loot/supportAffixes.js';
import { _resetSupportGuardsForTests, payRecovery } from '../../../src/systems/loot/supportGuards.js';
import { gathererWord, strikeSupport, supportPlaceMoved } from '../../../src/systems/loot/supportPowers.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';
import { offlineVitals } from '../../../src/systems/renownLayer.js';
import { setSetsDueling } from '../../../src/systems/sigil/sigilSets.js';
import { _resetSetPowersForTests, setSpireRecovery, setStruck } from '../../../src/systems/sigil/sigilSetPowers.js';
import { jumpSpeedMultiplier, runStrideOf, walkStrideOf } from '../../../src/systems/skills.js';
import { FATIGUE_MULTIPLIER } from '../../../src/systems/statMods.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

let clock = 0;
const near = (value, wanted, words) =>
  assert.ok(Math.abs(value - wanted) < 1e-9, `${words ?? ''} ${value}, not ${wanted}`);
const foe = (more = {}) => ({
  careerIndex: 0,
  career: {},
  health: 500,
  maxHealth: 500,
  fatigue: 6400,
  level: 10,
  ...more,
});
/** A player of 100 health with a piece on for each list of affixes. */
function wearer(...lists) {
  const player = plainPlayer();
  wearSupport(player, ...lists);
  computeEntityMods(player);
  return player;
}
/** `count` pieces with one affix each. */
const pieces = (count, ...line) => Array.from({ length: count }, () => [affix(...line)]);
/** A foe's blow of `damage` on the player, as the damage formula and the host's door land one. */
function strike(player, damage, attacker = foe()) {
  setStruck(attacker, player, damage);
  hurtPlayer(player, damage);
}
/** A foe's spell of `damage` on the player. */
const spellHurt = (player, damage) =>
  withFoeHarmLanding({ foe: foe(), kind: 'spell' }, () => hurtPlayer(player, damage));

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  LootPowers._resetLootPowersForTests();
  _resetSetPowersForTests();
  setSetsDueling(false);
  setPvpFight(false);
  setPlayerDoor(null);
  clock = 1000;
  _resetSupportGuardsForTests(() => clock);
});
afterEach(() => {
  setPvpFight(false);
  setSetsDueling(false);
  setPlayerDoor(null);
  _resetSupportGuardsForTests();
  _resetForTests();
});

test('every worn affix of a kind is added up, and never past its top', () => {
  for (const id of SUPPORT_IDS.filter(
    (kind) => !['tongues', 'guarding', 'wearying', 'weakening', 'swornElement'].includes(kind),
  )) {
    const [, most] = SUPPORT_RANGES[id].legendary;
    const one = entitySupport(wearer(...pieces(1, id, most)), id);
    near(one, id === 'holdFast' ? most / 2 : most, id);
    near(entitySupport(wearer(...pieces(2, id, most)), id), Math.min(SUPPORT_MOST[id], one * 2), `two of ${id}`);
    assert.equal(entitySupport(wearer(...pieces(8, id, most)), id), SUPPORT_MOST[id], `eight of ${id}`);
  }
  const elements = wearer(...pieces(4, 'swornElement', 15, 'fire'), ...pieces(1, 'swornElement', 10, 'frost'));
  assert.equal(entitySupport(elements, 'swornElement.fire'), SUPPORT_MOST.swornElement);
  assert.equal(entitySupport(elements, 'swornElement.frost'), 10);
});

test('they sleep with loot rarity off, in a duel, in a fight with a player and for another player’s stand-in', () => {
  const player = wearer([affix('vigour', 6)]);
  const now = (who = player) => {
    computeEntityMods(who);
    return entitySupport(who, 'vigour');
  };
  assert.equal(now(), 6);
  setSetsDueling(true);
  assert.equal(now(), 0);
  setSetsDueling(false);
  supportPlaceMoved();
  setPvpFight(true);
  assert.equal(supportPlaceMoved(), true, 'a fight with a player began: the page folds again');
  assert.equal(supportPlaceMoved(), false);
  assert.equal(now(), 0);
  setPvpFight(false);
  assert.equal(supportPlaceMoved(), true);
  assert.equal(now({ ...player, peer: true }), 0);
  setPref('lootRarity', false);
  assert.equal(now(), 0);
});

test('Springstep and Long Stride move the body, and do nothing in an Elite Gate', () => {
  const player = wearer([affix('springstep', 40), affix('longStride', 10)]);
  const plain = wearer();
  near((jumpSpeedMultiplier(player) / jumpSpeedMultiplier(plain)) ** 2, 1.4, 'the height of a jump');
  near(runStrideOf(player), runStrideOf(plain) + 0.1);
  near(walkStrideOf(player), 1.1);
  setSpireRecovery(() => 7);
  supportPlaceMoved();
  computeEntityMods(player);
  near(jumpSpeedMultiplier(player), jumpSpeedMultiplier(plain));
  near(walkStrideOf(player), 1);
});

test('Vigour and Deep Reserve raise the maximum by a share of the character’s own, and a save keeps the vitals under it', () => {
  const player = plainPlayer({ career: null });
  defineLiveMaxHealth(player);
  defineLiveMaxMagicka(player);
  const magicka = player.maxMagicka;
  wearSupport(player, [affix('vigour', 6), affix('deepReserve', 5)]);
  computeEntityMods(player);
  assert.deepEqual([player.maxHealth, player.maxMagicka], [106, magicka + Math.trunc(magicka / 20)]);
  player.health = 106;
  assert.equal(offlineVitals(player).health, 106);
  attributeVitalsRound(player);
  player.items = [];
  player.equip = undefined;
  computeEntityMods(player);
  assert.equal(player.maxHealth, 100);
  attributeVitalsRound(player);
  assert.equal(player.health, 100, 'the health the gear lent goes with it');
});

test('Bracing takes its share off the part of a hit above a quarter of the health', () => {
  const player = wearer(...pieces(2, 'bracing', 15));
  hurtPlayer(player, 25);
  assert.equal(player.health, 75, 'nothing of a hit at the line');
  player.health = 100;
  hurtPlayer(player, 75);
  assert.equal(player.health, 40, '30% of the 50 above it');
});

test('Spellguard takes its share off an enemy’s spell alone', () => {
  const player = wearer(...pieces(3, 'spellguard', 10));
  spellHurt(player, 40);
  assert.equal(player.health, 70, '25% at most');
  player.health = 100;
  strike(player, 40);
  assert.equal(player.health, 60);
  player.health = 100;
  hurtPlayer(player, 40);
  assert.equal(player.health, 60, 'a fall is no spell');
});

test('Hold Fast counts the enemies that fight the player within 8 metres, five at most, and only for an enemy’s hit', () => {
  const player = wearer(...pieces(2, 'holdFast', 3));
  const alerted = (x, more = {}) => ({
    entity: foe(),
    dead: false,
    ai: { isHostile: true, targetIsLocalPlayer: true, detected: true, feet: [x, 0, 0], ...more },
  });
  const foes = [alerted(1), alerted(7.9), alerted(8.1), alerted(2, { targetIsLocalPlayer: false })];
  setPlayerDoor({ foes: () => foes, feet: () => [0, 0, 0], player: () => player, hurtFoe() {}, castOnPlayer() {} });
  strike(player, 50);
  assert.equal(player.health, 53, 'two of them: 3% each');
  for (let i = 0; i < 8; i++) foes.push(alerted(3));
  player.health = 100;
  strike(player, 50);
  assert.equal(player.health, 57, '15% at most, 42.5 as whole points');
  player.health = 100;
  hurtPlayer(player, 50);
  assert.equal(player.health, 50, 'a fall is no hit of an enemy');
});

test('the Ward takes a hurt after every other guard, and stands whole again after 10 seconds without damage', () => {
  const player = wearer(...pieces(3, 'ward', 8));
  const chip = () => LootPowers.lootHudChips(player).find((shown) => shown.key === 'ward');
  assert.deepEqual([chip().text, chip().state], ['20', 'active'], '20% of 100 at most');
  hurtPlayer(player, 15);
  assert.deepEqual([player.health, chip().text], [100, '5']);
  hurtPlayer(player, 15);
  assert.equal(player.health, 90);
  assert.deepEqual([chip().text, chip().state], ['10s', 'recovering']);
  clock += 9;
  hurtPlayer(player, 10);
  assert.equal(player.health, 80, 'each hurt starts the wait again');
  clock += 9;
  assert.equal(chip().text, '1s');
  clock += 1;
  assert.equal(chip().text, '20');
  hurtPlayer(player, 30);
  assert.equal(player.health, 70);
});

test('Recovery gives back its share of an enemy’s hit over 10 seconds, and nothing of a fall or of a hit a death save turned', () => {
  const player = wearer(...pieces(3, 'recovery', 15));
  strike(player, 50);
  assert.equal(player.health, 50);
  clock += 5;
  payRecovery(player);
  assert.equal(player.health, 57, 'half of 15, in whole points');
  clock += 6;
  payRecovery(player);
  assert.equal(player.health, 65);
  hurtPlayer(player, 20);
  clock += 10;
  payRecovery(player);
  assert.equal(player.health, 45, 'a fall gives nothing back');
  spellHurt(player, 20);
  clock += 10;
  payRecovery(player);
  assert.equal(player.health, 31, 'a spell does');
  registerPlayerDeathSave('test', () => true);
  try {
    strike(player, 90);
  } finally {
    registerPlayerDeathSave('test', null);
  }
  clock += 10;
  payRecovery(player);
  assert.equal(player.health, 1);
});

test('a death ends what Recovery still owed', () => {
  const player = wearer(...pieces(2, 'recovery', 15));
  strike(player, 40);
  strike(player, 90);
  assert.equal(player.health, 0);
  payRecovery(player);
  player.health = 50;
  clock += 5;
  payRecovery(player);
  assert.equal(player.health, 50, 'risen, the player is owed nothing');
});

test('Evasive raises the chance to be grazed, and lowers what a graze deals from a half to 35% at its top', () => {
  const plain = SupportGuard.evasiveGraze(wearer());
  assert.deepEqual(plain, { chance: 0, keeps: GRAZE_KEEPS });
  near(SupportGuard.evasiveGraze(wearer(...pieces(1, 'evasive', 4))).keeps, 0.44);
  const most = SupportGuard.evasiveGraze(wearer(...pieces(4, 'evasive', 4)));
  assert.equal(most.chance, 10);
  near(most.keeps, 0.35);
  const landed = (gear) =>
    Array.from({ length: 1000 }, (_, i) => blowBand(100, 0, (i + 0.5) / 1000, gear)).filter((band) => band === 'graze')
      .length;
  assert.equal(landed(10) - landed(0), 100, 'ten hits in a hundred more');
  const notes = {};
  landsPastDodging(100, 0, 0.9999, notes, most);
  assert.deepEqual([notes.grazed, notes.grazeKeeps], [true, most.keeps]);
});

test('Tempered turns an enemy’s critical hit into a normal one, half of them at most, and never a player’s', () => {
  const player = wearer(...pieces(4, 'tempered', 20));
  assert.equal(
    SupportGuard.temperedTurns(foe(), player, () => 0.499),
    true,
  );
  assert.equal(
    SupportGuard.temperedTurns(foe(), player, () => 0.5),
    false,
  );
  assert.equal(
    SupportGuard.temperedTurns({ isPlayer: true }, player, () => 0),
    false,
  );
  assert.equal(
    SupportGuard.temperedTurns(foe(), wearer(), () => assert.fail('no die without it')),
    false,
  );
});

test('Guarding adds to a shield’s chance to block, inside the limits it has', () => {
  const shield = { group: 'Armor', templateIndex: 111 };
  const blocks = (player, strong) =>
    Array.from({ length: 100 }, (_, i) =>
      pcaaoShieldBlockChanceCalculation(player, strong, shield, () => i / 100),
    ).filter(Boolean).length;
  const plain = wearer();
  const guard = wearer(...pieces(1, 'guarding', 10));
  assert.equal(blocks(guard, true) - blocks(plain, true), 10);
  assert.equal(blocks(guard, false) - blocks(plain, false), 10);
  const wall = wearer(...pieces(8, 'guarding', 10));
  assert.ok(blocks(wall, true) <= 95 && blocks(wall, false) <= 50, 'no more than any shield may reach');
});

test('a Weakening weapon lowers its foe’s damage for six seconds, up to five times and 15%', () => {
  const enemy = foe();
  for (let hit = 1; hit <= 7; hit++) {
    SupportGuard.weakenFoe(enemy, 3, 10);
    near(SupportGuard.weakenedShare(enemy, 10), 1 - Math.min(5, hit) * 0.03, `after ${hit}`);
  }
  near(SupportGuard.weakenedShare(enemy, 15.9), 0.85);
  assert.equal(SupportGuard.weakenedShare(enemy, 16), 1);
  SupportGuard.weakenFoe(enemy, 2, 20);
  near(SupportGuard.weakenedShare(enemy, 20), 0.98, 'a later hit starts anew');
  const struck = foe();
  for (let hit = 0; hit < 5; hit++) SupportGuard.weakenFoe(struck, 3);
  assert.equal(SupportGuard.weakenedBlow(struck, 100), 85);
  assert.equal(SupportGuard.weakenedBlow(struck, 1), 1);
  assert.equal(SupportGuard.weakenedBlow({ isPlayer: true }, 100), 100);
  const player = wearer();
  const bolt = {
    element: 4,
    effects: [
      {
        type: 4,
        subType: 0,
        magnitudeBaseLow: 40,
        magnitudeBaseHigh: 40,
        magnitudeLevelBase: 0,
        magnitudeLevelHigh: 0,
        magnitudePerLevel: 1,
        durationBase: 0,
        durationMod: 0,
        durationPerLevel: 1,
        chanceBase: 0,
        chanceMod: 0,
        chancePerLevel: 1,
      },
    ],
  };
  const hurt = [];
  applySpell(
    bolt,
    1,
    player,
    { hurt: (points) => hurt.push(points) },
    () => 0.99,
    { entity: struck },
    { bypassSavingThrows: true },
  );
  assert.deepEqual(hurt, [34], 'its spells too');
});

test('the weapon that struck gives its Wearying and Weakening, and a Wearying hit drains the foe it struck', () => {
  const player = wearer();
  const axe = Object.assign(
    createWeapon(116, 1, () => 0.5),
    { rarity: 'rare', affixes: [affix('wearying', 4), affix('weakening', 2)] },
  );
  assert.deepEqual([strikeSupport(axe, 'wearying'), strikeSupport(axe, 'weakening')], [4, 2]);
  assert.equal(strikeSupport(null, 'wearying'), 0);
  for (const id of ['wearying', 'weakening'])
    assert.equal(entitySupport(wearer([affix(id, 2)]), id), 0, `${id} is no worn total`);
  setSetsDueling(true);
  assert.equal(strikeSupport(axe, 'wearying'), 0);
  setSetsDueling(false);
  const enemy = { entity: foe(), dead: false, ai: { feet: [1, 0, 0] } };
  const drained = [];
  setPlayerDoor({
    foes: () => [enemy],
    feet: () => [0, 0, 0],
    player: () => player,
    hurtFoe() {},
    castOnPlayer() {},
    drainFatigue: (one, points) => drained.push([one, points]),
  });
  LootPowers.lootFollowUps(player, enemy.entity, 20, axe);
  assert.deepEqual(drained, [[enemy, 4 * FATIGUE_MULTIPLIER]]);
  LootPowers.lootFollowUps(player, enemy.entity, 20, axe, { blow: false });
  assert.equal(drained.length, 1, 'a hit that is no blow of its own drains nothing');
  LootPowers.lootStrike(player, enemy.entity, 20, axe);
  near(SupportGuard.weakenedShare(enemy.entity), 0.98);
});

test('an act of gathering tells the service what Gatherer its player wears, and nothing where none is worn', () => {
  assert.deepEqual(gathererWord(wearer(...pieces(4, 'gatherer', 10))), { gatherer: SUPPORT_MOST.gatherer });
  assert.deepEqual(gathererWord(wearer()), {});
});
