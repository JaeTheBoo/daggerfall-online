// A dungeon's foes on the page: the build stands each one in its dungeon (characters/farFoeStats.js), and the player's own
// hit on a strong one lands whole.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { strikeTraits } from '../../src/scenes/foeTraitsHost.js';
import { wearFarStats } from '../../src/characters/farFoeStats.js';
import { FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';

const LONG_BOW = { templateIndex: 130 };

test('my hit on a strong foe lands whole, whatever it is dealt with and however much of its health it is', () => {
  for (const [kind, weapon] of [['melee', null], ['spell', null], ['arrow', LONG_BOW]]) {
    const foe = { mobileType: MOBILE_TYPES.Lich, maxHealth: 800, health: 800 };
    wearFarStats(foe, MOBILE_TYPES.Lich, FAR_GRADE_MAX, FAR_FOES_FULL_LEVEL);
    for (const damage of [60, foe.maxHealth - 1, 5000]) assert.equal(strikeTraits(foe, damage, kind, weapon, null, false, () => {}, () => {}), damage, `${kind} of ${damage}`);
  }
});

test('the page stands each foe in its dungeon as the server does, after its marks, whichever way it is built', () => {
  const source = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  const build = /if \(e\.revenant && !puppet\) applyRevenant\(entity, e\.revenant, [^\n]*\n\s*standInDungeon\(entity, e, dfLocation, _farGrade, effectiveLevel\(D\.playerEntity\)\);/g;
  assert.equal(source.match(build)?.length, 2, 'the classes and the creatures');
  assert.match(source, /const enemies = standLayoutFoes\(_stoodEnemies, \{[^\n]*terms: _farTerms, dungeonType: dfLocation\.mapTableData\?\.dungeonType, seed: _foesSeed \}\);/);
});
