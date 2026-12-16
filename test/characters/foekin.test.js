// A foe's kin (characters/foeKin.js) and the search's mixed group in both hosts that stand it.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { foeKin, pickFoeKin, rollableFoes, KIN_LEVEL_SLACK } from '../../src/characters/foeKin.js';
import {
  registerEncounterTableSelector,
  encounterTableIndices,
  _resetEncounterTableSelectors,
} from '../../src/characters/encounterTableDoor.js';
import { ENCOUNTER_TABLES } from '../../src/characters/encounterTables.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { installTamrielFauna, BIOME_BANDS, BIOME_TABLE_BASE } from '../../src/systems/tamrielFauna.js';

afterEach(() => _resetEncounterTableSelectors());

/** A table selector that answers one index past DFU's 45 (a biome's, past the Bay) with one table. */
const pastTheBay = (index, ids, { named = true } = {}) => ({
  table: () => null,
  choices: (i) => (i === index ? [ids] : null),
  ...(named ? { indices: () => [index] } : {}),
});

test("a Daedra Lord's kin are the Daedra the tables roll, the Lord first", () => {
  assert.deepEqual(foeKin(31, 20), [31, 25, 26, 27, 29]);
});

test('no kin passes the foe\'s own level or the player\'s plus the slack', () => {
  assert.equal(KIN_LEVEL_SLACK, 3);
  // a Frost Daedra (17) beside a level-10 player: the Fire Daedra (17) may stand, the Daedroth (18) may not
  assert.deepEqual(foeKin(25, 10), [25, 26]);
  // the player's own level lifts the cap: at 15 the Daedroth (18) stands, the Seducer (19) does not
  assert.deepEqual(foeKin(25, 15), [25, 26, 27]);
  // a Mummy (11) beside a new character: the undead up to its level
  assert.deepEqual(foeKin(19, 1), [19, 15, 17, 18]);
});

test('kin share the team: a Knight brings knights and mages, never a criminal', () => {
  const kin = foeKin(145, 12);
  assert.ok(kin.length > 1);
  for (const id of kin) assert.equal(ENEMY_BASICS[id].team, 'KnightsAndMages', `${id}`);
  assert.ok(!kin.includes(138), 'no Thief');
});

test('a swimmer is no kin: it would stand on dry floor', () => {
  assert.deepEqual(foeKin(41, 30), [41], 'the Dreugh stands alone, never the Slaughterfish or the Lamia');
});

test('a creature no table rolls is no kin, and one a table past the Bay rolls is', () => {
  assert.ok(!rollableFoes().has(40));
  assert.deepEqual(foeKin(34, 20), [34], 'the second Dragonling stands in no table of the Bay');
  registerEncounterTableSelector(pastTheBay(150, [34, 40]));
  assert.ok(encounterTableIndices().includes(150));
  assert.deepEqual(foeKin(34, 20), [34, 40], 'a biome table rolls it, so it is kin');
});

test("past the Bay the biome tables are read: the fauna's selector names its indices", () => {
  installTamrielFauna();
  const indices = encounterTableIndices();
  for (const band of BIOME_BANDS.values()) for (const i of band) assert.ok(indices.includes(i), `${i}`);
  assert.ok(indices.includes(BIOME_TABLE_BASE));
});

test("the door reads a selector's own indices only where it names them", () => {
  assert.deepEqual(encounterTableIndices(), [...ENCOUNTER_TABLES.keys()]);
  registerEncounterTableSelector(pastTheBay(150, [34, 40], { named: false }));
  assert.ok(!encounterTableIndices().includes(150));
  assert.deepEqual(foeKin(34, 20), [34]);
});

test('a creature with no row or no team has only itself', () => {
  assert.deepEqual(foeKin(9999, 20), [9999]);
});

test('the pick is even over the kin, the foe itself among them', () => {
  const kin = foeKin(31, 20);
  const drawn = kin.map((_, i) => pickFoeKin(31, 20, () => (i + 0.5) / kin.length));
  assert.deepEqual(drawn, kin);
  assert.equal(pickFoeKin(31, 20, () => 0.9999999), kin.at(-1));
});

test("both hosts stand the named foe first and each of the rest as one of its kin", () => {
  const dungeon = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(dungeon, /spawnLooseFoe\(n === 0 \? type : pickFoeKin\(type, level\), spot\.at,/);
  const graves = readFileSync(new URL('../../src/scenes/searchPartyHost.js', import.meta.url), 'utf8');
  assert.match(graves, /\.spawnFoe\(n === 0 \? type : pickFoeKin\(type, level\), at,/);
});
