// A dungeon's foes on the page: the build stands each one in its dungeon, a hit of theirs that the page rolls takes no
// more than its limit (combat/foeBlowLimit.js), and the player's own hit on a strong foe takes no more than its share
// (characters/farFoeStats.js). The dungeon's own swing is driven in gsserved_blow.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { BLOW_LIMIT_FROM_LEVEL, BLOW_LIMIT_SHARE, limitBlowsOf } from '../../src/combat/foeBlowLimit.js';
import { foeShaftOnPlayer } from '../../src/scenes/foeShaft.js';
import { strikeTraits } from '../../src/scenes/foeTraitsHost.js';
import { audio } from '../../src/systems/audio.js';

const LONG_BOW = { templateIndex: 130 };
const HEALTH = 200;

/** The player at `level` with HEALTH health and no sound, put back after `t`. */
function standPlayer(t, level) {
  const { health, maxHealth, items, skillUses, level: was } = playerEntity;
  const { playOneShot, play3d } = audio;
  audio.playOneShot = () => null;
  audio.play3d = () => null;
  Object.assign(playerEntity, { health: HEALTH, maxHealth: HEALTH, items: [], level });
  playerEntity.skillUses = Array.isArray(skillUses) ? [...skillUses] : skillUses;
  t.after(() => {
    Object.assign(playerEntity, { health, maxHealth, items, skillUses, level: was });
    Object.assign(audio, { playOneShot, play3d });
  });
}

/** What an arrow rolled at 500 takes from the player, loosed by a foe that `limited` says stands in a dungeon. */
function arrowTakes(limited) {
  const shooter = { ai: { feet: [0, 0, 0] }, entity: {} };
  if (limited) limitBlowsOf(shooter.entity);
  const hurt = [];
  const deps = { _weighHit: (_foe, damage) => damage, hurtPlayer: (damage) => hurt.push(damage), say() {}, minutes: { value: 0 } };
  const answered = foeShaftOnPlayer({ shooterFoe: shooter, weapon: LONG_BOW }, { calculateAttackDamage: () => 500 }, deps);
  assert.deepEqual(hurt, [answered], 'what it answers is what the player lost');
  return answered;
}

test('an arrow of a dungeon\'s foe takes no more than the limit from a strong player', (t) => {
  standPlayer(t, BLOW_LIMIT_FROM_LEVEL);
  assert.equal(arrowTakes(true), HEALTH * BLOW_LIMIT_SHARE);
  assert.equal(arrowTakes(false), 500, 'a foe of the open world');
});

test('an arrow takes its whole blow from a player under the first level', (t) => {
  standPlayer(t, BLOW_LIMIT_FROM_LEVEL - 1);
  assert.equal(arrowTakes(true), 500);
});

test('my hit takes from a strong foe no more than its share, and twice that with a bow', () => {
  const foe = () => ({ maxHealth: 800, health: 800, fewestHits: 8 });
  const struck = (kind, { damage = 5000, weapon = null, whole = false } = {}) => strikeTraits(foe(), damage, kind, weapon, null, whole, () => {}, () => {});
  assert.equal(struck('melee'), 100);
  assert.equal(struck('spell'), 100);
  assert.equal(struck('arrow', { weapon: LONG_BOW }), 200);
  assert.equal(struck('melee', { damage: 60 }), 60, 'a lighter hit lands whole');
  assert.equal(struck('melee', { whole: true }), 5000, 'a kill that is no blow');
});

test('the page stands each foe in its dungeon as the server does, after its marks, whichever way it is built', () => {
  const source = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  const build = /if \(e\.revenant && !puppet\) applyRevenant\(entity, e\.revenant, [^\n]*\n\s*standInDungeon\(entity, e, dfLocation, _farGrade, effectiveLevel\(D\.playerEntity\)\);/g;
  assert.equal(source.match(build)?.length, 2, 'the classes and the creatures');
  assert.match(source, /const enemies = standLayoutFoes\(_stoodEnemies, \{[^\n]*terms: _farTerms, dungeonType: dfLocation\.mapTableData\?\.dungeonType, seed: _foesSeed \}\);/);
});
