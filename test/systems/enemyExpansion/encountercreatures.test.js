// Every encounter table a roll can read names only creatures the game can stand, with any of the enemy mods loaded and
// past the Bay too. A place that names none stands no foe, so a dungeon stands fewer foes at the levels that roll it,
// and a page at another level than its room matches the wrong foes. Its mutants are in tools/mutants/mudex1.json.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import {
  _resetEncounterTableSelectors,
  encounterTableChoices,
  encounterTableIndices,
} from '../../../src/characters/encounterTableDoor.js';
import { ENEMY_BASICS, enemyEntityType } from '../../../src/characters/enemy/enemyBasics.js';
import { clearCustomEnemies } from '../../../src/characters/enemy/customEnemies.js';
import { _resetMintRowEditors } from '../../../src/characters/enemy/enemyEntity.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { DEX_VENDOR, _resetEnemyExpansion, dexRead, installEnemyExpansion } from '../../../src/systems/enemyExpansion/dexInstall.js';
import { MISPRINTED_CREATURES, readEncounterTables, replaceUnknownCreatures } from '../../../src/systems/enemyExpansion/dexTables.js';
import { DEX_TABLE_TEXT } from '../../../src/systems/enemyExpansion/dexTableText.js';
import { MUDEX_TABLE_TEXT } from '../../../src/systems/enemyExpansion/mudexTableText.js';
import { latchModLoaded } from '../../../src/systems/modSettings.js';
import { _resetExtraQuestRows } from '../../../src/systems/quest/tables.js';
import { BIOME_TABLE_BASE, installTamrielFauna } from '../../../src/systems/tamrielFauna.js';

const PLACES = 20;
const silent = () => {};

afterEach(() => {
  _resetEnemyExpansion();
  _resetEncounterTableSelectors();
  clearCustomEnemies();
  _resetMintRowEditors();
  _resetExtraQuestRows();
  latchModLoaded(DEX_VENDOR, undefined);
});

/** Whether the page's and the server's builds stand a creature: a row with a picture, of a monster or a class. */
const stands = (creatureId) =>
  !!ENEMY_BASICS[creatureId]?.maleTexture && ['monster', 'class'].includes(enemyEntityType(creatureId));

for (const [mods, on, meaner] of [
  ['no mod', false, false],
  ['Daggerfall Enemy Expansion', true, false],
  ['Daggerfall Enemy Expansion and MUDEX', true, true],
])
  test(`every encounter table rolls only creatures the game can stand: ${mods}`, () => {
    installEnemyExpansion({ on, meaner, log: silent });
    installTamrielFauna();
    const indices = encounterTableIndices();
    assert.ok(indices.includes(0) && indices.includes(BIOME_TABLE_BASE), "the Bay's tables and those past it");
    for (const index of indices) {
      const tables = encounterTableChoices(index);
      assert.ok(tables.length > 0, `index ${index} has a table`);
      for (const table of tables) {
        assert.equal(table.length, PLACES, `index ${index}: every level's place`);
        assert.deepEqual(table.filter((creatureId) => !stands(creatureId)), [], `index ${index}: ${table}`);
      }
    }
  });

/** The places of the mods' tables that a roll reads otherwise than their files write: `[table, place, written, rolled]`. */
function replacedPlaces(tableTexts, mudex) {
  const files = Object.entries(tableTexts).filter(([file]) => file.endsWith('.tdb.csv'));
  const rolledTables = dexRead({ mudex, log: silent }).encounters.tables;
  return [...readEncounterTables(files).tables.values()].flatMap(({ name, enemyIds }) =>
    enemyIds
      .map((written, place) => [name, place, written, rolledTables.get(name).enemyIds[place]])
      .filter(([, , written, rolled]) => written !== rolled),
  );
}

test("MUDEX's two Animals tables end on the Dragonling they misprint, and every other place is as the mods wrote it", () => {
  assert.deepEqual(replacedPlaces(DEX_TABLE_TEXT, false), []);
  assert.deepEqual(replacedPlaces({ ...DEX_TABLE_TEXT, ...MUDEX_TABLE_TEXT }, true), [
    ['MUDEX_Mine_Animals', 19, 334, MOBILE_TYPES.Dragonling],
    ['MUDEX_NatCave_Animals', 19, 334, MOBILE_TYPES.Dragonling],
  ]);
  assert.deepEqual([...MISPRINTED_CREATURES.keys()].filter(stands), [], 'a misprint is no creature of its own');
});

/** A read of tables by name, as readEncounterTables answers it. */
const readOf = (tables) => ({
  tables: new Map(Object.entries(tables).map(([name, enemyIds]) => [name, { name, tableIndices: [0], enemyIds }])),
  byIndex: new Map(),
});
const isClassicMonster = (creatureId) => creatureId >= 0 && creatureId <= 42;

test('an unknown creature takes its nearest neighbour, the earlier first', () => {
  const read = replaceUnknownCreatures(
    readOf({ Middle: [1, 2, 900, 901, 5], First: [900, 901, 3, 4], Whole: [1, 2, 3] }),
    isClassicMonster,
  );
  assert.deepEqual(read.tables.get('Middle').enemyIds, [1, 2, 2, 2, 5]);
  assert.deepEqual(read.tables.get('First').enemyIds, [3, 3, 3, 4], 'none before it: the next one after');
  assert.deepEqual(read.tables.get('Whole').enemyIds, [1, 2, 3]);
});

test('a table with no creature the game can stand keeps no ids, as one that will not parse', () => {
  const read = replaceUnknownCreatures(readOf({ Lost: [900, 901], Unparsed: null }), isClassicMonster);
  assert.equal(read.tables.get('Lost').enemyIds, null);
  assert.equal(read.tables.get('Unparsed').enemyIds, null);
});
