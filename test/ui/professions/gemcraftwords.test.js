// What the crafting pages hold and say of a craft with gems: the gems a player set (gemPicks.js), the words of strengths,
// themes and chaos (gemCraftWords.js), the quality boxes (qualityBoxes.js) and the dyes' colours (dyeSwatch.js).
import '../../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { CHAOS_RESULTS, GEM_RESULTS, affixRangeAt } from '../../../src/net/gemCraftLaw.js';
import { gemPlaces, QUALITY_NAMES, recipeById } from '../../../src/net/recipeLaw.js';
import { setNewAffixBook } from '../../../src/net/newAffixSwitch.js';
import { CLOTHING_DYES } from '../../../src/characters/dyes.js';
import { STRENGTHS, gemListsFor } from '../../../src/systems/loot/gemAffixes.js';
import { GEM_GRADES, GEM_IDS } from '../../../src/systems/loot/gemGrades.js';
import { element } from '../../../src/ui/domElement.js';
import { dyeSwatch } from '../../../src/ui/professions/dyeSwatch.js';
import {
  affixRangeWords,
  chaosDoes,
  chaosWord,
  gemGradeWord,
  gemThemeWord,
  percentWords,
  rangeWords,
  strengthWord,
} from '../../../src/ui/professions/gemCraft/gemCraftWords.js';
import {
  CHAOS_IDS,
  GEM_TABLE,
  PLACES_MOST,
  SHOWN,
  gemKeyOf,
  gemPicksOf,
  gemsLeft,
  gemsSet,
  hasCraftAffixes,
  kindOfKey,
  placeGem,
  resetGemPicks,
} from '../../../src/ui/professions/gemCraft/gemPicks.js';
import { drawQualityBoxes, oddsAfterSteps } from '../../../src/ui/professions/qualityBoxes.js';

const PLATINUM_RING = recipeById('ring:platinum:set');
const ONE_PLACE = recipeById('dagger:iron');
const NO_PLACE = recipeById('table-small:oak');
const RUBY = 'gem:perfect-ruby';
const JADE = 'gem:flawed-jade';

test('a station keeps its gems through a change of piece: one with fewer places leaves the last out, and they come back', () => {
  const state = {};
  assert.deepEqual([gemPlaces(PLATINUM_RING), gemPlaces(ONE_PLACE), PLACES_MOST], [3, 1, 3]);
  assert.deepEqual(gemsSet(state, PLATINUM_RING), [], 'none at first');
  gemPicksOf(state).picking = 2;
  placeGem(state, 0, RUBY);
  assert.equal(gemPicksOf(state).picking, null, 'the place was chosen for');
  placeGem(state, 2, JADE);
  assert.deepEqual(gemsSet(state, PLATINUM_RING), [RUBY, JADE], 'in the order of their places');
  assert.deepEqual(gemsSet(state, ONE_PLACE), [RUBY], 'one place, one gem');
  assert.deepEqual(gemsSet(state, NO_PLACE), [], 'furniture takes none');
  assert.deepEqual(gemsSet(state, PLATINUM_RING, false), [], 'nor any station before gem crafting opens');
  assert.deepEqual(gemsSet(state, PLATINUM_RING), [RUBY, JADE], 'and all are there again');
  placeGem(state, 0, null);
  assert.deepEqual(gemsSet(state, PLATINUM_RING), [JADE], 'a place emptied');
  resetGemPicks(state);
  assert.deepEqual(gemsSet(state, PLATINUM_RING), [], 'a fresh visit');
});

test("a gem set in another place is no longer left for this one, and one past the piece's places holds none back", () => {
  const state = {};
  const held = (key) => (key === RUBY ? 2 : 0);
  placeGem(state, 0, RUBY);
  placeGem(state, 1, RUBY);
  assert.equal(gemsLeft(state, PLATINUM_RING, 2, RUBY, held), 0);
  assert.equal(gemsLeft(state, PLATINUM_RING, 1, RUBY, held), 1, "the place's own gem is still its to keep");
  assert.equal(gemsLeft(state, ONE_PLACE, 0, RUBY, held), 2);
  assert.equal(gemsLeft(state, PLATINUM_RING, 0, JADE, held), 0, 'never below none');
});

test("a tool's places open by its crafter's rank, and it takes gems only while the tools' affixes are open", () => {
  const pickAxe = recipeById('pickaxe:iron');
  const state = {};
  for (const [place, gem] of [RUBY, JADE, RUBY].entries()) placeGem(state, place, gem);
  assert.deepEqual(gemsSet(state, pickAxe, true, 10), [RUBY]);
  assert.deepEqual(gemsSet(state, pickAxe, true, 25), [RUBY, JADE]);
  assert.deepEqual(gemsSet(state, pickAxe, true, 55), [RUBY, JADE, RUBY]);
  assert.equal(
    gemsLeft(state, pickAxe, 0, RUBY, () => 1, 25),
    1,
    'the third place, shut at rank 25, holds none back',
  );
  assert.equal(
    gemsLeft(state, pickAxe, 0, RUBY, () => 1, 55),
    0,
  );
  assert.equal(hasCraftAffixes(pickAxe), false, 'closed until the service has said');
  setNewAffixBook({ newAffixesOpen: () => false, toolAffixesOpen: () => true });
  assert.deepEqual([hasCraftAffixes(pickAxe), hasCraftAffixes(recipeById('spade:iron'))], [true, false]);
  setNewAffixBook(null);
  assert.equal(hasCraftAffixes(PLATINUM_RING), true);
});

test("a gem's theme on a tool is another than on a piece of gear", () => {
  const themes = GEM_IDS.map((gem) => gemThemeWord(gem, recipeById('pickaxe:iron')));
  assert.equal(new Set(themes).size, GEM_IDS.length);
  for (const [index, gem] of GEM_IDS.entries()) assert.notEqual(themes[index], gemThemeWord(gem, PLATINUM_RING), gem);
});

test('the table of gems holds each gem once, by the key the Stores know it by', () => {
  assert.equal(new Set(GEM_TABLE.flatMap(({ keys }) => keys)).size, GEM_IDS.length * GEM_GRADES.length);
  for (const { kind, keys } of GEM_TABLE)
    assert.ok(
      keys.every((key) => kindOfKey(key) === kind),
      kind,
    );
  assert.equal(gemKeyOf('ruby', 'perfect'), RUBY);
  assert.deepEqual([kindOfKey(null), kindOfKey('ingot:iron')], ['', '']);
});

test('every strength, theme, grade and chaos result has words of its own, and an unknown one has none', () => {
  assert.deepEqual([SHOWN, CHAOS_IDS], [GEM_RESULTS, CHAOS_RESULTS.map(({ id }) => id)]);
  for (const [say, ids] of [
    [strengthWord, [...new Set([...STRENGTHS, ...GEM_RESULTS])]],
    [gemThemeWord, GEM_IDS],
    [gemGradeWord, GEM_GRADES],
    [chaosWord, CHAOS_IDS],
    [chaosDoes, CHAOS_IDS],
  ]) {
    const words = ids.map(say);
    assert.ok(words.every(Boolean), String(words));
    assert.equal(new Set(words).size, ids.length, String(words));
    assert.equal(say('no-such'), '');
  }
});

test('a chance shows one place under 10% and a whole number from there', () => {
  assert.deepEqual([0, 3, 4.25, 9.96, 10, 12.5, 66.4].map(percentWords), [
    '0%',
    '3%',
    '4.3%',
    '10.0%',
    '10%',
    '13%',
    '66%',
  ]);
});

test('an affix says both ends of its values, one value once, and a line with no number none', () => {
  assert.match(rangeWords({ id: 'damage' }, [6, 9]), /6 to 9/);
  assert.doesNotMatch(rangeWords({ id: 'damage' }, [6, 6]), / to /);
  const lists = Object.values(gemListsFor({ group: 'Jewellery' }));
  for (const { common, prized } of lists)
    for (const row of [...common, ...prized]) {
      const strength = row.id === 'tradeoff' ? 'twisted' : 'prized';
      const words = affixRangeWords(row, strength);
      assert.ok(words && !words.includes('undefined') && !words.includes('NaN'), `${row.id}: ${words}`);
      const [low, high] = affixRangeAt(row, strength);
      assert.equal(/\d to [\d.]+/.test(words), row.id !== 'enchantment' && low !== high, words);
    }
});

test('the odds of a piece move up by the steps the craft is sure of, and what would pass Masterwork stays there', () => {
  const odds = [10, 40, 30, 15, 5];
  assert.deepEqual(oddsAfterSteps(odds, 0), odds);
  assert.deepEqual(oddsAfterSteps(odds, 1), [0, 10, 40, 30, 20]);
  assert.deepEqual(oddsAfterSteps(odds, 2), [0, 0, 10, 40, 50]);
  assert.deepEqual(odds, [10, 40, 30, 15, 5], 'the odds handed in are not changed');
});

test('the quality boxes show each quality with its chance, dim one that cannot come, and list the facts', () => {
  const box = element('div');
  drawQualityBoxes(box, element, { odds: [0, 10, 40, 30, 20], facts: ['A clean heat adds a step.'] });
  const boxes = [...box.querySelectorAll('.quality-box')];
  assert.deepEqual(
    boxes.map((step) => step.textContent),
    QUALITY_NAMES.map((name, at) => `${[0, 10, 40, 30, 20][at]}%${name}`),
  );
  assert.deepEqual(
    boxes.map((step) => step.className.includes('none')),
    [true, false, false, false, false],
  );
  assert.deepEqual(
    [...box.querySelectorAll('.quality-fact')].map((fact) => fact.textContent),
    ['A clean heat adds a step.'],
  );
});

test('every dye of the loom shows a colour of its own, and undyed cloth none', () => {
  const colours = CLOTHING_DYES.map(dyeSwatch);
  assert.ok(
    colours.every((colour) => /^#[0-9a-f]{6}$/.test(colour ?? '')),
    String(colours),
  );
  assert.equal(new Set(colours).size, CLOTHING_DYES.length);
  assert.equal(dyeSwatch(null), null);
});
