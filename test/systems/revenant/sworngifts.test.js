// @ts-check
// What the player's gear gives a sworn revenant (src/systems/revenant/swornGifts.js): its health and blows raised in
// proportion and given back as the gear comes off, the elements on its hits, and the bond.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { SUPPORT_MOST } from '../../../src/systems/loot/supportAffixes.js';
import '../../../src/systems/loot/supportPowers.js';
import {
  bareSwornHealth,
  laySwornGifts,
  swornBond,
  swornElementBlow,
} from '../../../src/systems/revenant/swornGifts.js';
import { EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

const near = (/** @type {number} */ value, /** @type {number} */ wanted) =>
  assert.ok(Math.abs(value - wanted) < 1e-9, `${value}, not ${wanted}`);
/** A player with these affixes on, a piece each. @param {...any} lines */
function wearer(...lines) {
  const player = plainPlayer();
  wearSupport(player, ...lines.map((line) => [line]));
  computeEntityMods(player);
  return player;
}
const sworn = (more = {}) =>
  /** @type {any} */ ({
    health: 50,
    maxHealth: 200,
    damageScale: 2,
    healthMult: 1,
    revenant: { sworn: true },
    ...more,
  });
const foe = (career = {}) => ({ health: 500, maxHealth: 500, career });

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
afterEach(() => _resetForTests());

test('Sworn Might raises its health, in proportion, and its blows, and follows the gear on and off', () => {
  const body = sworn();
  laySwornGifts(body, wearer());
  assert.deepEqual([body.health, body.maxHealth, body.damageScale], [50, 200, 2]);
  laySwornGifts(body, wearer(affix('swornMight', 25)));
  assert.deepEqual([body.health, body.maxHealth, body.damageScale, body.healthMult], [62.5, 250, 2.5, 1.25]);
  laySwornGifts(body, wearer(affix('swornMight', 25)));
  assert.equal(body.maxHealth, 250, 'and once, however often it is laid');
  laySwornGifts(body, wearer(affix('swornMight', 10)));
  near(body.damageScale, 2.2);
  assert.equal(body.maxHealth, 220);
  laySwornGifts(body, wearer());
  assert.deepEqual([body.maxHealth, Math.round(body.health)], [200, 50]);
  near(body.damageScale, 2);
});

test('Sworn Might is held to its top, never kills, and never raises a fallen one', () => {
  const four = Array.from({ length: 4 }, () => affix('swornMight', 25));
  const body = sworn({ health: 200 });
  laySwornGifts(body, wearer(...four));
  assert.equal(body.maxHealth, 200 * (1 + SUPPORT_MOST.swornMight / 100));
  body.health = 1;
  laySwornGifts(body, wearer());
  assert.equal(body.health, 1);
  const fallen = sworn({ health: 0 });
  laySwornGifts(fallen, wearer(...four));
  assert.equal(fallen.health, 0);
});

test('its record keeps the health it has without the gear', () => {
  const body = sworn();
  laySwornGifts(body, wearer(affix('swornMight', 25)));
  assert.deepEqual(bareSwornHealth(body, body.health, body.maxHealth), { health: 50, maxHealth: 200 });
  assert.deepEqual(bareSwornHealth(sworn(), 50, 200), { health: 50, maxHealth: 200 });
  assert.deepEqual(bareSwornHealth(null, 5, 9), { health: 5, maxHealth: 9 });
});

test('Sworn Element adds its share of a hit, less to a foe that resists it and none to one that is immune', () => {
  const body = sworn();
  laySwornGifts(body, wearer(affix('swornElement', 10, 'fire')));
  assert.equal(swornElementBlow(body, foe(), 100), 110);
  assert.equal(swornElementBlow(body, foe({ resistanceFlags: EFFECT_FLAGS.Fire }), 100), 105);
  assert.equal(swornElementBlow(body, foe({ immunityFlags: EFFECT_FLAGS.Fire }), 100), 100);
  assert.equal(swornElementBlow(body, foe(), 0), 0, 'a miss stays a miss');
  assert.equal(swornElementBlow(sworn(), foe(), 100), 100);
});

test('the part of a point left over goes to its next hit', () => {
  const body = sworn();
  laySwornGifts(body, wearer(affix('swornElement', 5, 'frost')));
  const added = Array.from({ length: 20 }, () => swornElementBlow(body, foe(), 9) - 9);
  assert.equal(
    added.reduce((sum, points) => sum + points, 0),
    9,
    '5% of 180',
  );
  assert.ok(added.every((points) => points <= 1));
});

test('the three elements together add at most one element’s top', () => {
  const body = sworn();
  const lines = ['fire', 'frost', 'shock'].flatMap((element) => [
    affix('swornElement', 15, element),
    affix('swornElement', 5, element),
  ]);
  laySwornGifts(body, wearer(...lines));
  assert.equal(body._swornElements.length, 3);
  assert.equal(swornElementBlow(body, foe(), 1000), 1000 + SUPPORT_MOST.swornElement * 10);
});

test('Sworn Bond is a share of a loss and of a rest, held to its top', () => {
  assert.equal(swornBond(wearer()), 0);
  near(swornBond(wearer(affix('swornBond', 25))), 0.25);
  near(swornBond(wearer(affix('swornBond', 35), affix('swornBond', 35))), SUPPORT_MOST.swornBond / 100);
});
