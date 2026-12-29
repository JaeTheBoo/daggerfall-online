// What the affixes that add damage do for a hit, a critical hit, a spell and an attribute (src/systems/loot/damagePowers.js,
// src/combat/criticalMight.js, src/systems/statMods.js), their tops, and where all of it sleeps.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { ruthlessBlow, ruthlessShare } from '../../../src/combat/criticalMight.js';
import { calculateAttackDamage, setPlayerAttackHook } from '../../../src/combat/formulas.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { setPvpFight } from '../../../src/combat/pvpPotions.js';
import { computeEntityMods, entityMight } from '../../../src/systems/entityMods.js';
import * as LootPowers from '../../../src/systems/loot/lootPowers.js';
import { DAMAGE_IDS, DAMAGE_MOST, DAMAGE_RANGES } from '../../../src/systems/loot/damageAffixes.js';
import { blowMight, spellMight } from '../../../src/systems/loot/damagePowers.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';
import { setSetsDueling } from '../../../src/systems/sigil/sigilSets.js';
import { liveStatTotal } from '../../../src/systems/statMods.js';
import { seededRolls } from '../../../src/systems/seededRolls.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

const BROADSWORD = 120;
const [FIRE, MAGIC] = [0, 4];
const foe = (x = 1) => ({
  dead: false,
  ai: { feet: [x, 0, 0], isHostile: true, detected: true, targetIsLocalPlayer: true },
  entity: { career: {}, careerIndex: 0, health: 500, maxHealth: 500 },
});
function wearer(...lists) {
  const player = plainPlayer();
  wearSupport(player, ...lists);
  computeEntityMods(player);
  return player;
}
const pieces = (count, ...line) => Array.from({ length: count }, () => [affix(...line)]);
const sword = (...affixes) =>
  Object.assign(
    createWeapon(BROADSWORD, 1, () => 0.5),
    { rarity: 'rare', isIdentified: true, affixes },
  );
/** The scene with `count` enemies that fight the player beside it. */
function crowd(count, far = 0) {
  const foes = [...Array.from({ length: count }, () => foe(2)), ...Array.from({ length: far }, () => foe(9))];
  setPlayerDoor({ foes: () => foes, feet: () => [0, 0, 0], castOnPlayer() {}, hurtFoe() {} });
}
/** What the loot's part adds to a hit of 100 with `held`. */
const more = (player, held, target = foe().entity) => LootPowers.lootBlow(held, 100, player, target, null) - 100;

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  LootPowers._resetLootPowersForTests();
  setSetsDueling(false);
  setPvpFight(false);
  setPlayerDoor(null);
});
afterEach(() => {
  setPvpFight(false);
  setSetsDueling(false);
  setPlayerDoor(null);
  _resetForTests();
});

test('every worn affix of a kind is added up, and never past its top', () => {
  const strikes = ['brawn', 'thriftyQuiver', 'blastArrows', 'poisonArrows'];
  for (const id of DAMAGE_IDS.filter((kind) => !strikes.includes(kind) && kind !== 'statPct')) {
    const param = id === 'elementPower' ? 'fire' : undefined;
    const key = param ? `${id}.${param}` : id;
    const [, most] = DAMAGE_RANGES[id].legendary;
    assert.equal(entityMight(wearer(...pieces(1, id, most, param)), key), most, id);
    assert.equal(entityMight(wearer(...pieces(8, id, most, param)), key), DAMAGE_MOST[id], `eight of ${id}`);
  }
  for (const id of strikes) assert.equal(entityMight(wearer([affix(id, 2)]), id), 0, `${id} is the weapon’s alone`);
  assert.equal(entityMight(wearer(...pieces(8, 'elementPower', 18, 'magic')), 'elementPower.magic'), 30);
});

test('a share of an attribute counts the character’s own points and the gear’s, once, and never a spell’s', () => {
  const player = wearer([affix('statPct', 10, 'strength'), affix('stat', 15, 'strength')]);
  player.stats.strength = 100;
  assert.equal(liveStatTotal(player, 'strength'), 126, '115, and a tenth of it');
  player.activeEffects = [{ kind: 'fortifyAttribute', stat: 'strength', magnitude: 20, roundsLeft: 5 }];
  assert.equal(liveStatTotal(player, 'strength'), 146, 'a Fortify adds its own points alone');
  const heavy = wearer(...pieces(4, 'statPct', 11, 'strength'));
  heavy.stats.strength = 100;
  assert.equal(liveStatTotal(heavy, 'strength'), 125, 'never past a quarter');
});

test('Brawn adds a per cent for its Strength, for the weapon that struck alone', () => {
  const player = wearer();
  player.stats.strength = 100;
  assert.equal(more(player, sword(affix('brawn', 1))), 5);
  assert.equal(more(player, sword(affix('brawn', 2))), 8);
  assert.equal(more(player, sword(affix('brawn', 3))), 12);
  assert.equal(more(player, sword()), 0);
});

test('Outnumbered adds for each enemy that fights within 8 metres, up to five', () => {
  const player = wearer([affix('outnumbered', 3)], [affix('outnumbered', 3)]);
  const with_ = (count, far) => {
    crowd(count, far);
    return more(player, sword());
  };
  assert.deepEqual([with_(0), with_(1), with_(5), with_(9)], [0, 4, 20, 20]);
  assert.equal(with_(1, 4), 4, 'none from farther off');
  crowd(2);
  assert.equal(blowMight(player, sword()), 8);
  assert.equal(spellMight(player, FIRE), 8, 'a spell too');
});

test('an element’s affix raises a weapon’s element and a spell of it, under the top of all spell damage', () => {
  const player = wearer(...pieces(2, 'elementPower', 18, 'fire'), [affix('elementPower', 12, 'magic')]);
  assert.equal(more(player, sword(affix('elemental', 10, 'fire'))), 13);
  assert.equal(more(player, sword(affix('elemental', 10, 'frost'))), 10);
  assert.deepEqual([spellMight(player, FIRE), spellMight(player, MAGIC), spellMight(player, null)], [36, 10, 0]);
  crowd(5);
  const all = wearer(...pieces(4, 'elementPower', 18, 'fire'), ...pieces(2, 'outnumbered', 3));
  assert.equal(LootPowers.lootSpellPower(all, foe().entity, { element: FIRE }), LootPowers.SPELL_POWER_MOST);
});

test('Ruthless adds to a critical hit’s own bonus, and only against an enemy', () => {
  const player = wearer([affix('ruthless', 30)]);
  assert.equal(ruthlessShare(player, foe().entity), 0.3);
  assert.equal(ruthlessShare(player, { isPlayer: true }), 0);
  assert.equal(ruthlessBlow(player, foe().entity, 100), 130);
});

test('Ruthless raises each critical hit under the game’s own combat rules too, which only make one likelier to land', () => {
  /** What the 60 swings of `player` did, each with the same rolls whoever swings it. */
  const swings = (player) => {
    const told = [];
    setPlayerAttackHook((blow) => told.push(blow));
    for (let seed = 1; seed <= 60; seed++) {
      const target = { ...foe().entity, skills: {}, stats: {}, armorValues: [90, 90, 90, 90, 90, 90, 90] };
      calculateAttackDamage(player, target, { weapon: sword(), rolls: seededRolls(String(seed)), dfRand: () => 0 });
    }
    setPlayerAttackHook(null);
    return told;
  };
  const plain = swings(wearer());
  const ruthless = swings(wearer([affix('ruthless', 50)]));
  const criticals = plain.map((blow, i) => i).filter((i) => plain[i].hit && plain[i].critical);
  assert.ok(criticals.length > 0 && criticals.length < 60, `${criticals.length} critical hits`);
  plain.forEach((blow, i) => {
    const more = criticals.includes(i) ? 1.5 : 1;
    assert.ok(Math.abs(ruthless[i].damage - blow.damage * more) <= 1, `${blow.damage} then ${ruthless[i].damage}`);
  });
});

test('Shield Counter waits for a block, and the next hit that lands spends it', () => {
  const player = wearer([affix('shieldCounter', 25)]);
  const target = foe().entity;
  assert.equal(more(player, sword(), target), 0);
  LootPowers.lootBlocked(player);
  assert.equal(more(player, sword(), target), 25);
  assert.equal(more(player, sword(), target), 25, 'a hit that is only worked out spends nothing');
  assert.deepEqual(
    LootPowers.lootHudChips(player).map((chip) => [chip.key, chip.text]),
    [['shieldCounter', '+25%']],
  );
  LootPowers.lootStrikeKept(player, target, 60, sword());
  assert.equal(more(player, sword(), target), 0);
  assert.deepEqual(LootPowers.lootHudChips(player), []);
});

test('they sleep with loot rarity off, in a duel, in a fight with a player and for another player’s stand-in', () => {
  const lines = [affix('outnumbered', 3), affix('elementPower', 12, 'fire'), affix('statPct', 10, 'strength')];
  const player = wearer(lines);
  player.stats.strength = 100;
  crowd(5);
  const now = (who = player) => {
    computeEntityMods(who);
    return [more(who, sword(affix('brawn', 2))), spellMight(who, FIRE), liveStatTotal(who, 'strength')];
  };
  const asleep = [0, 0, 100];
  assert.deepEqual(now(), [23, 27, 110], 'and a point of Strength past 100 counts for less, to Brawn too');
  setSetsDueling(true);
  assert.deepEqual(now(), asleep);
  setSetsDueling(false);
  setPvpFight(true);
  assert.deepEqual(now(), asleep);
  setPvpFight(false);
  assert.deepEqual(now({ ...player, peer: true }), asleep);
  setPref('lootRarity', false);
  assert.deepEqual(now(), asleep);
});
