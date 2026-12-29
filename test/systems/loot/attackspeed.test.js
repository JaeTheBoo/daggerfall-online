// Flurry, Swift Technique and Thrifty Quiver on the page (src/systems/loot/attackSpeed.js, damagePowers.js): a swing and a
// bow's reload that come faster by what the gear adds up to, the swing's limit in a fight with a player and out of one,
// the bow's wait for a shot at full damage, its aim and its arrow, a technique's wait, and the arrow that a shot keeps.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../../src/characters/weapons.js';
import {
  bowReloadSeconds,
  getMeleeWeaponAnimTime,
  PVP_SWING_FLOOR_S,
  PVP_SWING_FRAME_MIN,
  registerSwingPaceMod,
  SWING_FLOOR_S,
  SWING_FRAME_MIN,
} from '../../../src/characters/weaponStates.js';
import { bowKindOf, bowShotStamp, ownBowKind } from '../../../src/combat/bowBloom.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { setPvpFight } from '../../../src/combat/pvpPotions.js';
import '../../../src/combat/swingLaw.js';
import { SIGNATURE_TECHNIQUES } from '../../../src/systems/martialPaths.js';
import { TECHNIQUES } from '../../../src/combat/technique/techniqueRoster.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { ammoCountFor, ARROW_TEMPLATE, isSummoned, spendAmmoFor } from '../../../src/systems/inventory.js';
import { attackSpeedPct, techniqueCooldown } from '../../../src/systems/loot/attackSpeed.js';
import { roundsKept } from '../../../src/systems/loot/damagePowers.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';
import { setSetsDueling } from '../../../src/systems/sigil/sigilSets.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

const near = (/** @type {number} */ got, /** @type {number} */ want, /** @type {string} */ what) =>
  assert.ok(Math.abs(got - want) < 1e-9, `${what}: ${got}, not ${want}`);
/** A player who wears one Rare piece for each list of affixes. */
function wearer(...lists) {
  const player = plainPlayer();
  wearSupport(player, ...lists);
  computeEntityMods(player);
  return player;
}
const swingContext = (player) => ({ entity: player, weaponType: 0, usingRightHand: true });
/** A bow with `affixes`. */
const bow = (...affixes) =>
  Object.assign(
    createWeapon(WEAPONS.Short_Bow, 1, () => 0.5),
    { rarity: 'rare', isIdentified: true, affixes },
  );
const arrows = (stackCount) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount, flags: 0 });

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  setSetsDueling(false);
  setPvpFight(false);
  setPlayerDoor(null);
});
afterEach(() => {
  registerSwingPaceMod('test:more', null);
  setPvpFight(false);
  setSetsDueling(false);
  setPlayerDoor(null);
  _resetForTests();
});

test('Flurry makes each swing and each reload of a bow faster by what the gear adds up to', () => {
  const [plain, quick] = [plainPlayer(), wearer([affix('flurry', 8)], [affix('flurry', 5)])];
  assert.equal(attackSpeedPct(quick), 13);
  near(
    getMeleeWeaponAnimTime(50, swingContext(quick)),
    getMeleeWeaponAnimTime(50, swingContext(plain)) / 1.13,
    'a frame of a swing',
  );
  const reload = (player) => bowReloadSeconds(50, { entity: player, weaponType: 9 });
  assert.ok(reload(quick) < reload(plain), 'the bow is loaded sooner');
  const most = wearer(...Array.from({ length: 5 }, () => [affix('flurry', 8)]));
  assert.equal(attackSpeedPct(most), 20, 'no more than 20%, whatever is worn');
});

test('no swing takes less than 0.25 s, nor less than 0.45 s in a fight with a player', () => {
  near(SWING_FLOOR_S, 0.25, 'the limit');
  near(PVP_SWING_FLOOR_S, 0.45, 'the limit against a player');
  registerSwingPaceMod('test:more', () => 5000);
  const frame = () => getMeleeWeaponAnimTime(100, swingContext(plainPlayer()));
  assert.equal(frame(), SWING_FRAME_MIN);
  setPvpFight(true);
  assert.equal(frame(), PVP_SWING_FRAME_MIN, 'the PvP flag');
  setPvpFight(false);
  setSetsDueling(true);
  assert.equal(frame(), PVP_SWING_FRAME_MIN, 'a duel');
  setSetsDueling(false);
  assert.equal(frame(), SWING_FRAME_MIN);
});

test('Flurry on a bow shortens the wait for full damage, steadies the aim sooner and speeds the arrow', () => {
  const [player, held] = [wearer([affix('flurry', 5)], [affix('flurry', 5)]), bow()];
  setPlayerDoor({ player: () => player, foes: () => [], feet: () => [0, 0, 0] });
  const [plain, own] = [bowKindOf(held), ownBowKind(held)];
  near(own.within, plain.within / 1.1, 'the wait');
  near(own.settle, plain.settle * 1.1, 'the aim');
  assert.equal(own.pull, plain.pull, 'its damage stays');
  near(bowShotStamp(held).speedScale, 1.1, 'the arrow');
  setPlayerDoor(null);
  assert.equal(bowShotStamp(held).speedScale, undefined, 'a plain archer’s arrow carries no word');
  assert.equal(ownBowKind(held).within, plain.within);
});

test('Swift Technique shortens the wait of every technique, by 40% at the most', () => {
  const player = wearer([affix('swiftTechnique', 18)], [affix('swiftTechnique', 7)]);
  for (const rule of [...Object.values(TECHNIQUES), ...Object.values(SIGNATURE_TECHNIQUES)]) {
    near(techniqueCooldown(player, rule), rule.cooldown * 0.75, rule.name);
    assert.equal(techniqueCooldown(plainPlayer(), rule), rule.cooldown, 'plain gear');
  }
  near(
    techniqueCooldown(wearer(...Array.from({ length: 4 }, () => [affix('swiftTechnique', 18)])), { cooldown: 10 }),
    6,
    'the most',
  );
});

test('Thrifty Quiver keeps an arrow by its share of the shots, and the shaft flies as a conjured one', (context) => {
  const held = bow(affix('thriftyQuiver', 30));
  near(roundsKept(held), 0.3, 'its share');
  const pack = [arrows(5)];
  const roll = context.mock.method(Math, 'random', () => 0.29);
  const kept = { summoned: false };
  assert.equal(spendAmmoFor(pack, held, kept), true);
  assert.deepEqual([ammoCountFor(pack, held), kept.summoned], [5, true], 'kept');
  roll.mock.mockImplementation(() => 0.3);
  const spent = { summoned: false };
  assert.equal(spendAmmoFor(pack, held, spent), true);
  assert.deepEqual([ammoCountFor(pack, held), spent.summoned], [4, false], 'spent');
  roll.mock.mockImplementation(() => 0);
  assert.equal(spendAmmoFor(pack, bow(), { summoned: false }), true);
  assert.equal(ammoCountFor(pack, held), 3, 'a plain bow spends each');
  assert.equal(spendAmmoFor([], held, { summoned: false }), false, 'an empty quiver keeps nothing');
  assert.equal(spendAmmoFor(pack, held), true);
  assert.equal(ammoCountFor(pack, held), 2, 'a shot whose shaft cannot carry the word spends its arrow');
  setPvpFight(true);
  assert.equal(roundsKept(held), 0, 'nothing in a fight between players');
  assert.equal(isSummoned(pack[0]), false);
});
