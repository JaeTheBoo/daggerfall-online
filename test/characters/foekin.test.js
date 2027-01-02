// A foe's kin (characters/foeKin.js) and the search's mixed group in both hosts that stand it.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { foeKin, kinPickerOf, rollableFoes, KIN_FAMILIES, KIN_LEVEL_SLACK } from '../../src/characters/foeKin.js';
import {
  registerEncounterTableSelector,
  encounterTableIndices,
  _resetEncounterTableSelectors,
} from '../../src/characters/encounterTableDoor.js';
import { ENCOUNTER_TABLES } from '../../src/characters/encounterTables.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { installTamrielFauna, BIOME_BANDS, BIOME_TABLE_BASE } from '../../src/systems/tamrielFauna.js';

afterEach(() => _resetEncounterTableSelectors());

/** A table selector that answers one index past DFU's 45 (a biome's, past the Bay) with one table. */
const pastTheBay = (index, ids, { named = true } = {}) => ({
  table: () => null,
  choices: (i) => (i === index ? [ids] : null),
  ...(named ? { indices: () => [index] } : {}),
});

test("a Daedra Lord's kin are the Daedra the tables roll and the Imp, the Lord first", () => {
  assert.deepEqual(foeKin(31, 20), [31, 1, 25, 26, 27, 29]);
});

test('a beast whose team is its own kind alone has the rest of its family for kin', () => {
  assert.deepEqual(foeKin(13, 20), [13, 2, 8, 10, 16], 'a Harpy: the Spriggan, the Centaur, the Nymph and the Giant');
  assert.deepEqual(foeKin(6, 20), [6, 0, 3, 20], 'a Spider: the Rat, the Giant Bat and the Giant Scorpion');
  assert.deepEqual(foeKin(4, 20), [4, 5, 9, 14, 34], 'a Grizzly Bear: the Tiger, the werebeasts and the Dragonling');
  for (const [team, family] of Object.entries(KIN_FAMILIES))
    assert.ok(!family.teams || family.teams.includes(team), `${team} is of the family it leads`);
});

test('underground, a creature only the open world rolls is no kin', () => {
  const RIDER = 145,
    CLIMATE_TABLE_INDEX = 30,
    DUNGEON_TABLE_INDEX = 3;
  const rolledAt = (at) => ({ table: () => null, choices: (index) => [index === at ? [RIDER] : [128]] });
  registerEncounterTableSelector(rolledAt(CLIMATE_TABLE_INDEX));
  assert.deepEqual(foeKin(128, 20), [128, RIDER]);
  assert.deepEqual(foeKin(128, 20, { underground: true }), [128]);
  _resetEncounterTableSelectors();
  registerEncounterTableSelector(rolledAt(DUNGEON_TABLE_INDEX));
  assert.deepEqual(foeKin(128, 20, { underground: true }), [128, RIDER]);
});

test('a place that lets some creatures stand keeps the rest out of the kin', () => {
  assert.deepEqual(foeKin(31, 20, { allows: (id) => id >= 27 }), [31, 27, 29]);
});

test('no kin passes the foe\'s own level or the player\'s plus the slack', () => {
  assert.equal(KIN_LEVEL_SLACK, 3);
  // a Frost Daedra (17) beside a level-10 player: the Fire Daedra (17) may stand, the Daedroth (18) may not
  assert.deepEqual(foeKin(25, 10), [25, 1, 26]);
  // the player's own level lifts the cap: at 15 the Daedroth (18) stands, the Seducer (19) does not
  assert.deepEqual(foeKin(25, 15), [25, 1, 26, 27]);
  // a Mummy (11) beside a new character: the undead up to its level
  assert.deepEqual(foeKin(19, 1), [19, 15, 17, 18]);
});

test('kin share the team: a Knight brings knights and mages, never a criminal', () => {
  const kin = foeKin(145, 12);
  assert.ok(kin.length > 1);
  for (const id of kin) assert.equal(ENEMY_BASICS[id].team, 'KnightsAndMages', `${id}`);
  assert.ok(!kin.includes(138), 'no Thief');
});

test('a swimmer is kin to swimmers alone: any other foe stands on dry floor', () => {
  assert.deepEqual(foeKin(41, 30), [41], 'on dry floor the Dreugh stands alone');
  assert.deepEqual(foeKin(41, 30, { inWater: true }), [41, 11, 42], 'in water it brings the Slaughterfish and the Lamia');
  for (const id of rollableFoes())
    if (![11, 41, 42].includes(id)) assert.ok(!foeKin(id, 50, { inWater: true }).some((kin) => [11, 41, 42].includes(kin)), `${id}`);
});

test('a creature no table rolls is no kin, and one a table past the Bay rolls is', () => {
  assert.ok(!rollableFoes().has(40));
  assert.deepEqual(foeKin(34, 20), [34, 4, 5, 9, 14], 'the second Dragonling stands in no table of the Bay');
  registerEncounterTableSelector(pastTheBay(150, [34, 40]));
  assert.ok(encounterTableIndices().includes(150));
  assert.deepEqual(foeKin(34, 20), [34, 4, 5, 9, 14, 40], 'a biome table rolls it, so it is kin');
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
  assert.ok(!foeKin(34, 20).includes(40));
});

test('a creature with no row or no team has only itself', () => {
  assert.deepEqual(foeKin(9999, 20), [9999]);
});

test('no kind comes again until every kin has stood once, the lead first', () => {
  const kin = foeKin(31, 20);
  const nextKin = kinPickerOf(31, 20, { rolls: seededRolls('kin') });
  const firstRound = kin.slice(1).map(() => nextKin());
  assert.deepEqual([...firstRound].sort((a, b) => a - b), kin.slice(1), 'the lead stands already');
  const secondRound = kin.map(() => nextKin());
  assert.deepEqual([...secondRound].sort((a, b) => a - b), [...kin].sort((a, b) => a - b), 'then the lead among them');
});

test('each kin is as likely as another to stand second', () => {
  const rolls = seededRolls('even');
  const counts = new Map();
  for (let i = 0; i < 5000; i++) {
    const kind = kinPickerOf(31, 20, { rolls })();
    counts.set(kind, (counts.get(kind) ?? 0) + 1);
  }
  assert.equal(counts.size, 5);
  for (const [kind, count] of counts) assert.ok(Math.abs(count - 1000) < 150, `${kind}: ${count}`);
});

test('a foe with no kin is picked again and again', () => {
  const nextKin = kinPickerOf(9999, 20);
  assert.deepEqual([nextKin(), nextKin(), nextKin()], [9999, 9999, 9999]);
});

test("both hosts stand the named foe first and each of the rest as one of its kin", () => {
  const dungeon = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(dungeon, /nextKin = kinPickerOf\(type, level, \{ underground: true, allows: packFoesAllow\(dfLocation\) \}\)/);
  assert.match(dungeon, /spawnLooseFoe\(n === 0 \? type : nextKin\(\), spot\.at, \{[^}]*kinGroup \}/);
  const graves = readFileSync(new URL('../../src/scenes/searchPartyHost.js', import.meta.url), 'utf8');
  assert.match(graves, /\.spawnFoe\(n === 0 \? type : nextKin\(\), at,/);
});
