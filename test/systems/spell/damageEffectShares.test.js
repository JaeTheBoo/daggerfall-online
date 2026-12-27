// A spell with more than one damage effect: the strongest lands in full, each other one lands and costs half - in the
// damage, in its rounds, in the price, and in the marks the books and the spellmaker show.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  damageEffectShares,
  hasExtraDamageEffect,
  landedShare,
  EXTRA_DAMAGE_EFFECT_SHARE,
} from '../../../src/systems/spell/damageEffectShares.js';
import { applySpell, tickActiveEffects } from '../../../src/systems/effects.js';
import { calculateCastCost } from '../../../src/systems/spellcost.js';
import { castingLevel } from '../../../src/systems/mentorMode.js';
import { SpellbookWindow, halfDamageMarkText, halfDamageNoteText } from '../../../src/ui/spellbookWindow.js';
import { bookModel } from '../../../src/ui/enhanced/enhancedSpellbook.js';
import { SpellMakerWindow } from '../../../src/ui/spell/spellMakerWindow.js';
import { SPELLBOOK_TEMPLATE_INDEX } from '../../../src/systems/spell/spellMaker.js';
import { tutorialById } from '../../../src/systems/tutorials.js';

/** A Damage Health record of a fixed magnitude. */
const damageHealth = (magnitude) => ({
  type: 4, subType: 0,
  magnitudeBaseLow: magnitude, magnitudeBaseHigh: magnitude, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
  durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 1,
});
/** A Continuous Damage Health record of a fixed magnitude a round, for `rounds` rounds. */
const continuousDamage = (magnitude, rounds) => ({ ...damageHealth(magnitude), type: 1, durationBase: rounds });
/** A Heal Health record: no damage, so never shared. */
const healHealth = (magnitude) => ({ ...damageHealth(magnitude), type: 10, subType: 8 });
const EMPTY_SLOT = { type: -1, subType: -1 };
/** A caster-only spell: it lands with no saving throw, so its numbers are the records' own. */
const selfSpell = (effects) => ({ name: 'Test', element: 0, rangeType: 0, effects });
const target = () => ({ stats: { willpower: 50 }, career: {}, health: 500, maxHealth: 500, activeEffects: [] });

/** The damage a spell lands at once, and the target it landed on. */
function landedAtOnce(spell, casterLevel = 1) {
  const struck = target();
  let damage = 0;
  applySpell(spell, casterLevel, struck, { hurt: (amount) => { damage += amount; } }, () => 0);
  return { damage, struck };
}

test('the rule: the strongest damage effect keeps its whole share, every other one keeps half; other effects keep theirs', () => {
  assert.equal(EXTRA_DAMAGE_EFFECT_SHARE, 0.5);
  assert.deepEqual(damageEffectShares([damageHealth(10)], 1), [1], 'one damage effect is untouched');
  assert.deepEqual(damageEffectShares([damageHealth(10), healHealth(30)], 1), [1, 1], 'a heal is no damage effect');
  assert.deepEqual(damageEffectShares([damageHealth(10), damageHealth(30)], 1), [0.5, 1], 'the stronger one lands in full, wherever it stands');
  assert.deepEqual(damageEffectShares([damageHealth(20), damageHealth(20)], 1), [1, 0.5], 'a tie goes to the earlier slot');
  assert.deepEqual(damageEffectShares([damageHealth(10), EMPTY_SLOT, damageHealth(30)], 1), [0.5, 1, 1], 'an empty slot is no effect');
  assert.deepEqual(damageEffectShares([null, damageHealth(5)], 1), [1, 1]);
  assert.deepEqual(damageEffectShares(undefined, 1), []);
});

test('the rule: a continuous effect is weighed by its magnitude times its rounds, and a second one is always the extra', () => {
  assert.deepEqual(damageEffectShares([damageHealth(30), continuousDamage(5, 10)], 1), [0.5, 1], '5 for 10 rounds beats 30 at once');
  assert.deepEqual(damageEffectShares([damageHealth(30), continuousDamage(5, 4)], 1), [1, 0.5], '5 for 4 rounds does not');
  assert.deepEqual(damageEffectShares([continuousDamage(1, 2), continuousDamage(50, 50)], 1), [1, 0.5],
    'the second continuous effect only renews the first, so it is never the strongest');
  const growing = { ...damageHealth(5), magnitudeLevelBase: 4, magnitudeLevelHigh: 4 };
  assert.deepEqual(damageEffectShares([damageHealth(20), growing], 1), [1, 0.5], 'at level 1: 20 against 9');
  assert.deepEqual(damageEffectShares([damageHealth(20), growing], 10), [0.5, 1], 'at level 10: 20 against 45, so the level picks');
});

test('the rule: hasExtraDamageEffect and landedShare', () => {
  assert.equal(hasExtraDamageEffect(selfSpell([damageHealth(5), continuousDamage(1, 3)])), true);
  assert.equal(hasExtraDamageEffect(selfSpell([damageHealth(5), healHealth(3)])), false);
  assert.equal(hasExtraDamageEffect(null), false);
  assert.equal(landedShare(7, 1), 7);
  assert.equal(landedShare(7, 0.5), 4, 'rounded to a whole point');
  assert.equal(landedShare(1, 0.5), 1, 'a point of damage stays a point');
  assert.equal(landedShare(0, 0.5), 0);
});

test('applySpell: two Damage Health effects land the strong one whole and the weak one at half', () => {
  assert.equal(landedAtOnce(selfSpell([damageHealth(30)])).damage, 30, 'the fixture lands its records verbatim');
  assert.equal(landedAtOnce(selfSpell([damageHealth(10), damageHealth(30)])).damage, 35);
  assert.equal(landedAtOnce(selfSpell([damageHealth(30), damageHealth(30), damageHealth(30)])).damage, 60);
  assert.equal(landedAtOnce(selfSpell([damageHealth(30), healHealth(10)])).damage, 30, 'one damage effect lands in full');
});

test('applySpell: a continuous effect that is the extra carries its share into every round', () => {
  const { damage, struck } = landedAtOnce(selfSpell([damageHealth(40), continuousDamage(6, 3)]));
  const entry = struck.activeEffects.find((active) => active.kind === 'continuousDamage');
  assert.equal(entry.share, 0.5, 'the round entry keeps the share');
  assert.equal(damage, 40 + 3, 'the Damage Health in full, the first round at half');
  let roundDamage = 0;
  tickActiveEffects(struck, { hurt: (amount) => { roundDamage += amount; } });
  assert.equal(roundDamage, 3, 'and each later round at half');

  const lone = landedAtOnce(selfSpell([continuousDamage(6, 3)]));
  assert.equal(lone.struck.activeEffects.find((active) => active.kind === 'continuousDamage').share, undefined,
    'a lone continuous effect carries no share');
  assert.equal(lone.damage, 6);
});

test('calculateCastCost: the extra damage effect costs half its gold and half its magicka', () => {
  const caster = { level: 1, isPlayer: true, skills: [] };
  const costOf = (effects) => calculateCastCost(selfSpell(effects), caster, { portMods: false, online: false });
  const strong = costOf([damageHealth(30)]);
  const weak = costOf([damageHealth(10)]);
  const both = costOf([damageHealth(10), damageHealth(30)]);
  assert.equal(both.gold, Math.trunc(strong.gold + weak.gold / 2));
  assert.equal(both.sp, Math.trunc(strong.sp + weak.sp / 2));
  assert.ok(both.gold < strong.gold + weak.gold, 'cheaper than the two effects cast apart');
  const heal = costOf([healHealth(10)]);
  assert.equal(costOf([damageHealth(30), healHealth(10)]).gold, strong.gold + heal.gold, 'a heal beside one damage effect costs in full');
});

test('the classic spellbook marks the weaker damage effect (half) and its box says why', () => {
  const spell = { name: 'Twin Bolt', cost: 10, icon: 0, element: 0, rangeType: 2, effects: [damageHealth(10), damageHealth(30), EMPTY_SLOT] };
  const entity = { name: 'Caster', level: 1, magicka: 50, maxMagicka: 50, spells: [spell], items: [], stats: {} };
  const book = new SpellbookWindow({ spells: () => entity.spells, entity, castCost: (sp) => sp.cost, onReady: () => {}, rows: () => [] });
  const [, weakSubgroup] = book.effectLabels(0);
  const [, strongSubgroup] = book.effectLabels(1);
  assert.ok(weakSubgroup.endsWith(halfDamageMarkText()), `the weaker effect wears the mark (got ${weakSubgroup})`);
  assert.ok(!strongSubgroup.includes(halfDamageMarkText()), 'the strongest does not');
  assert.ok(weakSubgroup.length <= 24, 'and the row still fits the panel');
  book.click(...effectPanelPoint(0));
  assert.ok(book._noteRows.includes(halfDamageNoteText()), 'the effect box ends with the note');
});

/** A point inside the classic book's effect panel `slot`, in the window's own coordinates. */
function effectPanelPoint(slot) {
  const [x, y] = [[138, 40], [138, 78], [138, 116]][slot];
  return [(320 - 259) / 2 + x + 4, (200 - 164) / 2 + y + 4];
}

test('the enhanced spellbook marks the weaker damage effect half, at the caster\'s level', () => {
  const growing = { ...damageHealth(5), magnitudeLevelBase: 4, magnitudeLevelHigh: 4 };
  const spell = { name: 'Rising Bolt', effects: [damageHealth(30), growing] };
  const [lowRow] = bookModel([spell], () => 0, 1);
  assert.deepEqual(lowRow.effects.map((effect) => effect.half), [false, true]);
  const [highRow] = bookModel([spell], () => 0, 10);
  assert.deepEqual(highRow.effects.map((effect) => effect.half), [true, false], 'at level 10 the growing effect is the strongest');
  const [plainRow] = bookModel([{ name: 'Bolt', effects: [damageHealth(30)] }], () => 0);
  assert.deepEqual(plainRow.effects.map((effect) => effect.half), [false]);
});

test('a mentor\'s books mark and its spells cost at the level it casts at, not its own', () => {
  const growing = { ...damageHealth(5), magnitudeLevelBase: 4, magnitudeLevelHigh: 4 };
  const spell = selfSpell([damageHealth(30), growing]);
  const mentor = { name: 'Caster', level: 10, _mentor: { level: 1 }, isPlayer: true, stats: {}, skills: [], items: [], spells: [spell] };
  const book = new SpellbookWindow({ spells: () => mentor.spells, entity: mentor, castCost: () => 5, onReady: () => {}, rows: () => [] });
  assert.ok(book.effectLabels(1)[1].endsWith(halfDamageMarkText()), 'at level 1 the growing effect is the weaker one');
  const costOf = (caster) => calculateCastCost(spell, caster, { portMods: false, online: false });
  assert.deepEqual(costOf(mentor), costOf({ level: 1, isPlayer: true, skills: [] }));
  assert.equal(landedAtOnce(spell, castingLevel(mentor)).damage, 30 + Math.round(9 / 2), 'as the cast lands');
});

test('the spellmaker marks the weaker slot (half), prices the spell lower and pops the page once', () => {
  const maker = new SpellMakerWindow({ entity: {
    name: 'Caster', level: 1, stats: {}, skills: [50], maxMagicka: 40, goldPieces: 100000,
    items: [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }], spells: [],
  } });
  const slot = (magnitude) => ({ type: 4, subType: 0, key: '4,0', settings: { magnitudeBaseLow: magnitude, magnitudeBaseHigh: magnitude } });
  const priceOf = (slots) => {
    maker.slots = slots;
    maker._updateSpellCosts();
    return maker.totalGoldCost;
  };
  const weakGold = priceOf([slot(10), null, null]);
  assert.deepEqual(maker.slotShares, [1, 1, 1]);
  const strongGold = priceOf([null, null, slot(30)]);
  const bothGold = priceOf([slot(10), null, slot(30)]);
  assert.deepEqual(maker.slotShares, [0.5, 1, 1], 'the weaker slot is marked, the empty middle one is not');
  assert.ok(bothGold > strongGold && bothGold < strongGold + weakGold, `the weaker slot is priced at half (${weakGold}, ${strongGold}, ${bothGold})`);
  assert.ok(tutorialById('stacked-damage'), 'the page the maker and the ready pop');
  assert.equal(tutorialById('stacked-damage').group, 'combat');
});
