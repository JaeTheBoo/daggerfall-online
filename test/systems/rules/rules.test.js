// The rules table: three classic rules files - SPELLS.STD, MAGIC.DEF, CLASSES.DAT - as a code table
// (tools/rulesTable.mjs), so no rules file is read for the spells, the magic items or the class questions.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { RULES_TABLE } from '../../../src/systems/rules/rulesTable.js';
import { classicSpellRecords, classicMagicItems, classicClassWeights } from '../../../src/systems/rules/rules.js';
import { standardSpellsByIndex } from '../../../src/systems/spell/standardSpells.js';
import { loadMagicRegistries } from '../../../src/scenes/shared.js';

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('no rules file is read for the spells, the magic items or the class questions; each answer a fresh copy', async () => {
  assert.equal(classicSpellRecords().length, RULES_TABLE.spells.length);
  assert.notEqual(classicSpellRecords()[0], classicSpellRecords()[0], 'a fresh copy each call');
  assert.equal(classicMagicItems().length, 59);
  assert.equal(classicMagicItems()[0].name, 'The Masque of Clavicus');
  assert.notEqual(classicMagicItems()[0], RULES_TABLE.magicItems[0]);
  assert.equal(classicClassWeights().length, 216);
  assert.ok(classicClassWeights() instanceof Uint8Array);
  const byIndex = standardSpellsByIndex();
  assert.equal(byIndex.get(58).name, 'Holy Word', 'the first of a duplicate index, as DFU keeps it');
  const noFile = async (name) => {
    if (name === 'SPELLS.STD' || name === 'MAGIC.DEF') throw new Error(`${name}: no rules file is read`);
    throw new Error(`no ${name}`);
  };
  const { spellsByIndex, magicItemTemplates } = await loadMagicRegistries(noFile);
  assert.equal(spellsByIndex.size, byIndex.size);
  assert.equal(magicItemTemplates.length, 59);
});

test('the rules table on ARENA2: measured again, it is the table', needsData, async () => {
  const { measureRulesTable } = await import('../../../tools/rulesTable.mjs');
  assert.deepEqual(measureRulesTable(ARENA2), JSON.parse(JSON.stringify(RULES_TABLE)), 'tools/rulesTable.mjs: the table, measured again');
});
