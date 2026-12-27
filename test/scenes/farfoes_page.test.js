// A dungeon's foes on the page: the build stands each one in its dungeon, and the player's own hit on a strong foe takes
// no more than its share (characters/farFoeStats.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { strikeTraits } from '../../src/scenes/foeTraitsHost.js';

const LONG_BOW = { templateIndex: 130 };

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
