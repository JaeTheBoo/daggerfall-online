// @ts-check
// How much a dungeon's treasure piles hold for its day (src/world/dungeon/dungeonRichness.js): its roll's richness moves
// how many pieces a pile's one roll gives (src/scenes/roomBaseRoll.js rollPileLoot) and its gold, on the page and on the
// game server alike, and nothing else: no body's loot, no piece's rarity, no dungeon laid from no roll.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { RICHNESS_LOOT, richerGold, richnessOf } from '../../src/world/dungeon/dungeonRichness.js';
import { DAY_RICHNESS, DEFAULT_DAY_ODDS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { eliteLootOptions, lootPlace, rollPileLoot } from '../../src/scenes/roomBaseRoll.js';
import { goldStack, isGoldPieces } from '../../src/systems/inventory.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { seededRng } from '../../src/systems/wind/wind.js';

/** The day the rolls here stand for. */
const DAY = 20_800;
/** Piles enough that a kind's average sits well inside the step between two. */
const PILES = 600;

/** A spawned dungeon laid from a roll of `richness`. @param {string} richness @param {boolean} [elite] */
const spawnOf = (richness, elite = false) => ({
  elite,
  mapTableData: { dungeonType: DUNGEON_TYPES.Crypt },
  dayRoll: { day: DAY, roll: { elite, size: 'small', richness, layoutSeed: 1 } },
});

/** The pieces and the gold of PILES piles of a place, on average. @param {any} location */
function pilesOf(location) {
  const place = lootPlace({ location });
  const rolls = seededRng(17);
  let pieces = 0;
  let gold = 0;
  for (let n = 0; n < PILES; n += 1) {
    for (const item of rollPileLoot(place, { rolls, level: 10, gender: 'male', luck: 50, quarters: 1, find: 1 })) {
      if (isGoldPieces(item)) gold += item.stackCount;
      else pieces += 1;
    }
  }
  return { pieces: pieces / PILES, gold: gold / PILES };
}

test('a location\'s richness is its day\'s roll\'s, a lair\'s in its countryside record, and 1 with no roll', () => {
  assert.deepEqual(Object.keys(RICHNESS_LOOT), [...DAY_RICHNESS], 'every richness a roll may name, least first');
  assert.ok(RICHNESS_LOOT.poor < RICHNESS_LOOT.normal && RICHNESS_LOOT.normal < RICHNESS_LOOT.rich);
  for (const richness of DAY_RICHNESS) assert.equal(richnessOf(spawnOf(richness)), RICHNESS_LOOT[/** @type {'poor'} */ (richness)]);
  assert.equal(richnessOf({ country: { dayRoll: { day: DAY, roll: { richness: 'rich' } } } }), RICHNESS_LOOT.rich, 'a lair');
  for (const unrolled of [{}, undefined, { dayRoll: { day: DAY, roll: null } }, { country: { dayRoll: null } }]) assert.equal(richnessOf(unrolled), 1);
});

test('on the default odds a day\'s piles hold as much on the whole as if none were poor or rich', () => {
  const odds = DEFAULT_DAY_ODDS.richness;
  const total = Object.values(odds).reduce((sum, weight) => sum + weight, 0);
  assert.equal(DAY_RICHNESS.reduce((sum, richness) => sum + odds[richness] * RICHNESS_LOOT[/** @type {'poor'} */ (richness)], 0) / total, 1);
});

test('a pile\'s gold is its richness\'s share, never under one piece, and every other item is left as it was', () => {
  const sword = { name: 'Broadsword' };
  const items = [goldStack(30), sword, goldStack(1)];
  const rich = richerGold(items, 1.5);
  assert.deepEqual([rich[0].stackCount, rich[2].stackCount], [45, 2]);
  assert.equal(rich[1], sword);
  assert.equal(items[0].stackCount, 30, 'the list it was handed is left alone');
  assert.equal(richerGold(items, 0.1)[2].stackCount, 1);
  assert.equal(richerGold(items, 1), items);
});

test('a poor dungeon\'s piles hold fewer pieces and less gold than a normal one\'s, a rich one\'s more, Elite or not', () => {
  for (const elite of [false, true]) {
    const [poor, normal, rich] = DAY_RICHNESS.map((richness) => pilesOf(spawnOf(richness, elite)));
    const said = JSON.stringify({ poor, normal, rich });
    assert.ok(poor.pieces < normal.pieces * 0.75 && rich.pieces > normal.pieces * 1.25, said);
    assert.ok(poor.gold < normal.gold * 0.75 && rich.gold > normal.gold * 1.25, said);
  }
  const unrolled = { elite: false, mapTableData: { dungeonType: DUNGEON_TYPES.Crypt } };
  assert.deepEqual(pilesOf(unrolled), pilesOf(spawnOf('normal')), 'no roll: a normal dungeon\'s piles');
});

test('a foe\'s body is its own whatever the dungeon\'s richness', () => {
  for (const record of [{}, { elite: true }]) {
    assert.deepEqual(eliteLootOptions(record, lootPlace({ location: spawnOf('rich') })), eliteLootOptions(record, lootPlace({ location: spawnOf('normal') })));
  }
});
