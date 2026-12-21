// A seller's potion shelf by law (src/net/potionShelfLaw.js): the grade its building and its town earn, the staples a
// busy town stocks more of, a general store's Restore Health, and the province's own, which differ across Tamriel.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  sellerScore, gradeOfScore, sellerGrade, stapleBottles, provinceOwnCount, storeHealthBottles, provinceOwnEffects,
  POTION_STAPLES, SELLER_GRADE_FROM, SELLER_TOWN_MOST,
} from '../../src/net/potionShelfLaw.js';
import { POTION_GRADES } from '../../src/net/potionGrades.js';
import { MIX_EFFECTS, MIX_INGREDIENTS } from '../../src/net/mixTables.js';
import { atHome } from '../../src/net/ingredientHomes.js';

/** A region of the Bay, and one of each province past it. */
const BAY_REGION = 17;
const PROVINCES = Object.freeze({ highRock: 62, hammerfell: 63, skyrim: 64, morrowind: 65, summerset: 66, valenwood: 67, elsweyr: 68, blackMarsh: 69, cyrodiil: 70 });

test("a seller's score is its quality and a point for every 4 of its town's blocks, at most 16 (mutants: the cap; the quarter)", () => {
  assert.equal(sellerScore(10, 0), 10);
  assert.equal(sellerScore(10, 3), 10, 'three blocks earn nothing');
  assert.equal(sellerScore(10, 4), 11, 'a village of 4 earns a point');
  assert.equal(sellerScore(10, 12), 13, 'a town of 12 earns 3');
  assert.equal(sellerScore(10, 64), 26, 'a city of 64 earns 16');
  assert.equal(sellerScore(10, 100), 10 + SELLER_TOWN_MOST, 'never more than 16');
  assert.equal(sellerScore(25, 0), 20, 'a quality past the files is held to 20');
  assert.equal(sellerScore(Number.NaN, 8), 2, 'no quality is none');
});

test('the grades: Novice to 11, Apprentice 12 to 19, Journeyman 20 to 27, Expert from 28 (mutants: each threshold)', () => {
  assert.equal(SELLER_GRADE_FROM.length, POTION_GRADES.length);
  const at = [0, 11, 12, 19, 20, 27, 28, 36].map(gradeOfScore);
  assert.deepEqual(at, [0, 0, 1, 1, 2, 2, 3, 3]);
  assert.equal(sellerGrade(20, 64), 3, 'the best shop of a city is an Expert');
  assert.equal(sellerGrade(1, 4), 0, 'the poorest of a village a Novice');
});

test('the staples by Prosperity: Restore Health 2 to 7, Restore Magicka and Fatigue 1 to 3, a cure each (mutants: each step)', () => {
  const count = (p) => Object.fromEntries(stapleBottles(p));
  assert.deepEqual(Object.keys(count(0)), [...POTION_STAPLES]);
  assert.deepEqual(count(0), { restoreHealth: 2, restoreMagicka: 1, restoreFatigue: 1, curePoison: 1, cureCommonDisease: 1 });
  assert.deepEqual(count(34), { restoreHealth: 3, restoreMagicka: 2, restoreFatigue: 2, curePoison: 1, cureCommonDisease: 1 });
  assert.deepEqual(count(100), { restoreHealth: 7, restoreMagicka: 3, restoreFatigue: 3, curePoison: 1, cureCommonDisease: 1 });
  assert.deepEqual([19, 20, 33, 68].map((p) => [count(p).restoreHealth, count(p).restoreMagicka]), [[2, 1], [3, 1], [3, 1], [5, 3]]);
  assert.deepEqual(count(500), count(100), 'past the scale is its top');
  assert.deepEqual([0, 33, 34, 68, 100].map(provinceOwnCount), [2, 2, 3, 4, 4]);
});

test("a general store's Restore Health: 1 + quality/10 bottles, 1 to 3 (mutants: the tenth)", () => {
  assert.deepEqual([1, 9, 10, 19, 20].map(storeHealthBottles), [1, 1, 2, 2, 3]);
});

test("a province's own: helpful, no staple, shared by two of its ingredients, 33 to 43 a province, and they differ (mutants: the share of two; harm let in)", () => {
  const helpful = new Set(MIX_EFFECTS.filter((e) => e.potion && !e.harmful).map((e) => e.id));
  for (const region of [BAY_REGION, ...Object.values(PROVINCES)]) {
    const own = provinceOwnEffects(region);
    assert.ok(own.length >= 33 && own.length <= 43, `region ${region}: ${own.length}`);
    for (const id of own) {
      assert.ok(helpful.has(id) && !POTION_STAPLES.includes(id), `${id} is helpful and no staple`);
      const sharing = MIX_INGREDIENTS.filter((i) => atHome(i.template, region) && i.effects.includes(id)).length;
      assert.ok(sharing >= 2, `region ${region}: ${id} is shared by ${sharing}`);
    }
  }
  const morrowind = provinceOwnEffects(PROVINCES.morrowind);
  const valenwood = provinceOwnEffects(PROVINCES.valenwood);
  assert.ok(morrowind.length > valenwood.length, 'Morrowind, home of the most ingredients, has the most');
  assert.ok(morrowind.some((id) => !valenwood.includes(id)), 'a traveller finds new ones');
  assert.equal(provinceOwnEffects(PROVINCES.morrowind), morrowind, 'kept, not worked out again');
});
