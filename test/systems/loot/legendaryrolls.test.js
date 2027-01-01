// A Legendary rolls its own affixes: what every piece of a record shares is its name, its power, its enchantment and its
// lore. A gathering tool's record has no power, so its pieces have the record's affixes, and so has a piece found before.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPref } from '../../../src/systems/uiPrefs.js';
import * as LR from '../../../src/systems/loot/lootRarity.js';
import { codexLines } from '../../../src/systems/loot/lootCodex.js';
import { GILDED_RECORDS } from '../../../src/systems/gilded.js';
import { itemFindings } from '../../../src/systems/item/itemLaw.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { mintCondition } from '../../../src/systems/item/itemTemplates.js';
import { seededRolls } from '../../../src/systems/seededRolls.js';

setPref('lootRarity', true);

const PIECES = 200;
const [LEAST_NUMBERS, MOST_NUMBERS] = LR.AFFIX_COUNTS.legendary;
const LONGSWORD = 120;
const PICKAXE_RECORD = LR.allLegendaries().find((record) => !LR.rollsItsLines(record));
const wyrmbane = LR.legendaryById('wyrmbane');
const isSpecial = (affix) => !!LR.AFFIX_KINDS[affix.id].proc;
const kindsOf = (item) => item.affixes.map((affix) => `${affix.id}:${affix.param ?? ''}`);
/** Numbers a piece could roll and has not, each at its range's top. */
const freeNumbers = (item) => Object.keys(LR.AFFIX_KINDS)
  .filter((id) => LR.kindGoesOn(id, item) && id !== 'tradeoff' && !LR.AFFIX_KINDS[id].proc && !LR.AFFIX_KINDS[id].technique && !LR.AFFIX_KINDS[id].crafted)
  .flatMap((id) => (LR.kindParams(id, item) ?? [undefined]).map((param) => ({ id, ...(param === undefined ? {} : { param }), value: LR.AFFIX_RANGES[id].legendary[1] })))
  .filter((affix) => !kindsOf(item).includes(`${affix.id}:${affix.param ?? ''}`));
const longsword = () => createWeapon(LONGSWORD, 1);
const found = (roll, record = wyrmbane, base = longsword()) => LR.applyRarity(base, 'legendary', roll, [record]);
/** A piece with its record's affixes, as one was found before its record rolled them. */
const older = (extra = []) => ({ ...found(seededRolls('legendary rolls 1')), affixes: [...wyrmbane.affixes.map((affix) => ({ ...affix })), ...extra] });

test('a found Legendary rolls three or four numbers and special affixes up to five, each in the Legendary range, and keeps its record\'s name, power and enchantment', () => {
  const roll = seededRolls('legendary rolls 7');
  const rolledSets = new Set();
  for (let piece = 0; piece < PIECES; piece++) {
    const item = found(roll);
    const numbers = item.affixes.filter((affix) => !isSpecial(affix)).length;
    assert.ok(numbers >= LEAST_NUMBERS && numbers <= MOST_NUMBERS, `${numbers} numbers`);
    assert.equal(item.affixes.length, LR.LEGENDARY_AFFIXES);
    for (const [at, affix] of item.affixes.entries()) {
      const [low, high] = LR.AFFIX_RANGES[affix.id].legendary;
      assert.ok(affix.value >= low && affix.value <= high, `${affix.id} ${affix.value}`);
      assert.deepEqual(LR.affixBand(item, at), [low, high], 'its card shows the range it rolled in');
    }
    assert.equal(new Set(kindsOf(item)).size, item.affixes.length, 'none twice');
    assert.deepEqual([item.name, item.legendary, LR.powerOf(item.legendary)], [wyrmbane.name, wyrmbane.id, LR.powerOf(wyrmbane.id)]);
    assert.deepEqual([item.enchantments[0].type, item.enchantments[0].param], [wyrmbane.enchantment.type, wyrmbane.enchantment.param]);
    assert.deepEqual(itemFindings(item), [], 'lawful');
    rolledSets.add(kindsOf(item).join());
  }
  assert.ok(rolledSets.size > PIECES / 2, `${rolledSets.size} sets of affixes on ${PIECES} pieces`);
});

test('every record with a power rolls its affixes, and only a gathering tool\'s has none', () => {
  for (const record of LR.allLegendaries()) assert.equal(LR.rollsItsLines(record), LR.powerOf(record.id) !== null, record.id);
  assert.ok(LR.LEGENDARIES.every(LR.rollsItsLines), 'every weapon, piece of armour and accessory');
  assert.equal(LR.rollsItsLines(null), false);
  const tool = found(seededRolls('legendary rolls 3'), PICKAXE_RECORD, mintCondition({ group: PICKAXE_RECORD.group, templateIndex: PICKAXE_RECORD.templates[0], name: 'Tool', flags: 0 }));
  assert.deepEqual(tool.affixes.slice(0, PICKAXE_RECORD.affixes.length), PICKAXE_RECORD.affixes.map((affix) => ({ ...affix })), 'a tool has its record\'s');
});

test('a piece with its record\'s affixes stays lawful and keeps them fixed, an Exalted one too', () => {
  const item = older();
  assert.deepEqual(itemFindings(item), []);
  assert.equal(LR.hasRecordLines(item), true);
  item.affixes.forEach((affix, at) => assert.equal(LR.affixBand(item, at), null, 'no roll made it'));
  const exalted = { ...older(freeNumbers(older()).slice(0, 1)), exalted: true };
  assert.deepEqual(itemFindings(exalted), [], 'an older Exalted has its record\'s own values and one more');
});

test('the item law refuses a Legendary no roll makes: a value out of its range, too many numbers, too few, a crafted affix', () => {
  const roll = seededRolls('legendary rolls 11');
  const item = Array.from({ length: PIECES }, () => found(roll)).find((piece) => !LR.hasRecordLines(piece));
  assert.ok(item, 'a piece with affixes of its own');
  const withAffixes = (affixes) => itemFindings({ ...item, affixes });
  const numbers = item.affixes.filter((affix) => !isSpecial(affix));
  const first = item.affixes.findIndex((affix) => LR.AFFIX_RANGES[affix.id].legendary[0] > 1);
  const changed = (value) => item.affixes.map((affix, at) => (at === first ? { ...affix, value } : affix));
  const [low, high] = LR.AFFIX_RANGES[item.affixes[first].id].legendary;
  assert.ok(withAffixes(changed(low - 1)).includes('affixes'), 'below its range');
  assert.ok(withAffixes(changed(high + 1)).includes('affixes'), 'past its range');
  assert.ok(withAffixes(numbers.slice(0, LEAST_NUMBERS - 1)).includes('affixes'), 'too few numbers');
  const more = freeNumbers(item).slice(0, LR.LEGENDARY_AFFIXES + 1 - numbers.length);
  assert.ok(withAffixes([...numbers, ...more]).includes('affixes'), 'too many affixes');
  assert.ok(withAffixes([{ ...item.affixes[0], gemTable: 'ruby', strength: 'good' }, ...item.affixes.slice(1)]).includes('affixes'), 'a crafted affix');
  assert.ok(itemFindings({ ...item, exalted: true }).includes('affixes'), 'an Exalted not at its top');
});

test('the codex shows a record\'s affixes only where every piece has them: a tool\'s and a Gilded record\'s', () => {
  assert.deepEqual(codexLines({ id: wyrmbane.id, kind: 'legendary' }), []);
  assert.equal(codexLines({ id: PICKAXE_RECORD.id, kind: 'legendary' }).length, PICKAXE_RECORD.affixes.length);
  const gilded = GILDED_RECORDS[0];
  assert.equal(codexLines({ id: gilded.id, kind: 'gilded' }).length, gilded.affixes.length);
  assert.deepEqual(codexLines({ id: 'nothing', kind: 'legendary' }), []);
});
