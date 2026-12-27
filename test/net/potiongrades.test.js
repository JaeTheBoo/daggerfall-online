// The grades a potion no player made is brewed at: Novice, Apprentice, Journeyman and Expert, each a mixer of its rank,
// Intelligence and Luck at its apparatus, by the Potion Maker's law. None reaches what a player Master brews.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { POTION_GRADES, TOP_GRADE, gradedPotion } from '../../src/net/potionGrades.js';
import { mixEffectAt, mixFactor, mixQualityPct, mixRecordOk, mixStrength } from '../../src/net/mixLaw.js';
import { DISTILLER, MASTER_ALCHEMIST } from '../../src/net/alchemyLaw.js';
import { MIX_EFFECTS } from '../../src/net/mixTables.js';

/** One effect's magnitude at each grade. @param {string} effect */
const magnitudes = (effect) => POTION_GRADES.map((_, grade) => gradedPotion(effect, grade)?.record.e[0][1]);
/** What a player Master brews: rank 100, Intelligence and Luck 70, a full Grandmaster set, both quality choices. */
const MASTER_TOOLS = { mortar: 1.5, alembic: 1.5, retort: 1.5, calcinator: 1.5 };
const masterStrength = mixStrength(mixFactor({ rank: 100, intelligence: 70, luck: 70 }), 1.5, mixQualityPct(DISTILLER, MASTER_ALCHEMIST));

test("the four grades brew the design's numbers: Restore Health, Restore Magicka and Fortify Health, and their worth (mutants: the Novice's full set; a grade's rank; the worth's Mortar)", () => {
  assert.deepEqual(POTION_GRADES.map((grade) => grade.name), ['Novice', 'Apprentice', 'Journeyman', 'Expert']);
  assert.equal(TOP_GRADE, 3);
  assert.deepEqual(magnitudes('restoreHealth'), [13, 57, 141, 211]);
  assert.deepEqual(magnitudes('restoreMagicka'), [7, 43, 101, 142]);
  assert.deepEqual(magnitudes('fortifyHealth'), [1, 3, 8, 12]);
  assert.deepEqual(POTION_GRADES.map((_, grade) => gradedPotion('restoreHealth', grade)?.value), [10, 20, 61, 104]);
  assert.deepEqual(gradedPotion('fortifyHealth', 0)?.record, { e: [['fortifyHealth', 1, 4]] }, 'twenty seconds, four rounds');
});

test('a graded potion is a record a mix could make, of its one effect; no grade or a weak effect is none (mutants: the record unchecked)', () => {
  for (let grade = 0; grade <= TOP_GRADE; grade++)
    for (const effect of MIX_EFFECTS.filter((e) => e.potion && !e.harmful)) {
      const potion = gradedPotion(effect.id, grade);
      if (potion) assert.ok(mixRecordOk(potion.record) && potion.record.e.length === 1, `${effect.id} at ${grade}`);
    }
  assert.equal(gradedPotion('restoreHealth', 4), null);
  assert.equal(gradedPotion('restoreHealth', -1), null);
  assert.equal(gradedPotion('nothing', 0), null);
});

test('no grade brews as strong as a player Master (mutants: the Expert at Grandmaster)', () => {
  assert.equal(mixEffectAt('restoreHealth', masterStrength, MASTER_TOOLS)?.magnitude, 409);
  assert.equal(mixEffectAt('restoreMagicka', masterStrength, MASTER_TOOLS)?.magnitude, 250);
  for (const effect of MIX_EFFECTS.filter((e) => e.potion && !e.harmful)) {
    const expert = gradedPotion(effect.id, TOP_GRADE);
    const master = mixEffectAt(effect.id, masterStrength, MASTER_TOOLS);
    if (!expert || !master) continue;
    const [, magnitude, rounds] = expert.record.e[0];
    assert.ok(magnitude <= master.magnitude && rounds <= master.rounds, effect.id);
    assert.ok(magnitude < master.magnitude || rounds < master.rounds || (magnitude === 0 && rounds === 0), effect.id);
  }
});
