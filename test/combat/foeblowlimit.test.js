// The most one hit of a dungeon's foe takes from a player (combat/foeBlowLimit.js): a blow, an arrow on this page, a
// spell and each of its rounds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BLOW_LIMIT_FROM_LEVEL, BLOW_LIMIT_SHARE, limitBlowsOf, limitedBlow } from '../../src/combat/foeBlowLimit.js';
import { applySpell, tickActiveEffects } from '../../src/systems/effects.js';

const FULL = 500;
const MOST = FULL * BLOW_LIMIT_SHARE;
const playerOf = (level = 30, more = {}) => ({ isPlayer: true, level, maxHealth: FULL, health: FULL, stats: {}, activeEffects: [], ...more });
/** A foe of a dungeon, or of any other place. */
function foeOf(inDungeon = true, roomLevel = 0) {
  const foe = { level: 25, maxHealth: 900, health: 900, stats: {}, activeEffects: [] };
  if (inDungeon) limitBlowsOf(foe, roomLevel);
  return foe;
}
/** A spell's effect that always takes `n` health. */
const harm = (type, subType, n) => ({
  ...{ type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1 },
  ...{ magnitudeBaseLow: n, magnitudeBaseHigh: n, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 },
});
const [damageHealth, continuousDamage, transferHealth] = [(n) => harm(4, 0, n), (n) => harm(1, 0, n), (n) => harm(11, 8, n)];
/** What each harm of `effects`, cast by `caster` at `target`, took. */
function castAt(target, caster, effects) {
  const took = [];
  const sinks = { hurt: (n) => took.push(n), heal: () => {} };
  const healed = [];
  applySpell({ element: 4, rangeType: 2, effects }, 1, target, sinks, () => 0.999, { entity: caster, sinks: { heal: (n) => healed.push(n) } }, { bypassSavingThrows: true });
  return { took, healed, sinks };
}

test('a hit takes no more than the share of a strong player\'s full health', () => {
  assert.equal(limitedBlow(foeOf(), playerOf(), 480), MOST);
  assert.equal(limitedBlow(foeOf(), playerOf(), MOST - 1), MOST - 1);
  assert.equal(limitedBlow(foeOf(), playerOf(30, { health: 90 }), 480), MOST, 'of its full health, not of what is left');
  assert.equal(limitedBlow(foeOf(), playerOf(30, { maxHealth: 333 }), 480), 133);
  assert.equal(limitedBlow(foeOf(), playerOf(), 0), 0);
});

test('it holds from the first level on, for a mentor by the level it fights at', () => {
  assert.equal(limitedBlow(foeOf(), playerOf(BLOW_LIMIT_FROM_LEVEL - 1), 480), 480);
  assert.equal(limitedBlow(foeOf(), playerOf(BLOW_LIMIT_FROM_LEVEL), 480), MOST);
  assert.equal(limitedBlow(foeOf(), playerOf(40, { _mentor: { worldLevel: 8 } }), 480), 480);
});

test('it holds for a weak player too in a dungeon that stands for a strong one', () => {
  assert.equal(limitedBlow(foeOf(true, BLOW_LIMIT_FROM_LEVEL), playerOf(5), 480), MOST);
  assert.equal(limitedBlow(foeOf(true, BLOW_LIMIT_FROM_LEVEL - 1), playerOf(5), 480), 480);
  assert.equal(limitedBlow(foeOf(true, 5), playerOf(BLOW_LIMIT_FROM_LEVEL), 480), MOST, 'and for a strong one in any');
});

test('it holds for a dungeon\'s foes alone', () => {
  assert.equal(limitedBlow(foeOf(false), playerOf(), 480), 480);
  assert.equal(limitedBlow(null, playerOf(), 480), 480, 'a fall or a trap');
});

test('a foe\'s spell is one hit, however many harms it holds, and gives its caster no more than it took', () => {
  assert.deepEqual(castAt(playerOf(), foeOf(), [damageHealth(450)]).took, [MOST]);
  assert.deepEqual(castAt(playerOf(), foeOf(), [damageHealth(150), damageHealth(150)]).took, [150, MOST - 150]);
  const drained = castAt(playerOf(), foeOf(), [transferHealth(450)]);
  assert.deepEqual([drained.took, drained.healed], [[MOST], [MOST]]);
  assert.deepEqual(castAt(playerOf(), foeOf(false), [damageHealth(450)]).took, [450], 'past a dungeon it lands whole');
  assert.deepEqual(castAt(foeOf(), foeOf(), [damageHealth(450)]).took, [450], 'and so does one at another foe');
});

test('each round of a foe\'s spell is a hit of its own', () => {
  const player = playerOf();
  const { took, sinks } = castAt(player, foeOf(), [continuousDamage(450)]);
  tickActiveEffects(player, sinks, () => 0.999);
  assert.deepEqual(took, [MOST, MOST]);
});

test('a player\'s own spell is never limited', () => {
  assert.deepEqual(castAt(foeOf(), playerOf(), [damageHealth(450)]).took.length, 1);
  assert.ok(castAt(foeOf(), playerOf(), [damageHealth(450)]).took[0] >= 450);
});
