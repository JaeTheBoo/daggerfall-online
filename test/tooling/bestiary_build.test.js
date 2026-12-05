// The bestiary build's pieces that need no game run (tools/bestiary/): the lanes it rolls, and a tally made into the
// page's rates and a grid cell.
import test from 'node:test';
import assert from 'node:assert/strict';

import { bestiaryLanes, PLACES, GRID_LEVELS, RENOWN_SAMPLES } from '../../tools/bestiary/bestiaryLanes.mjs';
import { ratesOf, gridCellOf, GRID_FIELDS } from '../../tools/bestiary/mergeBestiary.mjs';
import { LUCK_STEPS } from '../../tools/bestiary/gameRules.mjs';

test('every lane has a name of its own, every place reads a lane, and the grids are whole', () => {
  const lanes = bestiaryLanes(0.01);
  const names = new Set(lanes.map((lane) => lane.id));
  assert.equal(names.size, lanes.length);
  for (const place of PLACES) assert.ok(names.has(place.lane), place.id);
  for (const level of GRID_LEVELS) for (const luck of LUCK_STEPS) assert.ok(names.has(`levelGrid${level}_${luck}`));
  for (const renown of RENOWN_SAMPLES) assert.ok(names.has(`renown${renown}`));
  assert.ok(lanes.every((lane) => lane.bodies >= 40), 'even a quick build rolls some bodies');
});

test("a tally's counts become shares of the bodies and of the pieces", () => {
  const tally = {
    bodies: 200, weapon: 50, armour: 20, jewellery: 0, clothing: 10, anyGear: 70, magicOrBetter: 20, rareOrBetter: 4, legendary: 1, pieces: 100,
    tiers: { common: 80, magic: 15, rare: 4, legendary: 1 }, weaponMetals: { Iron: 30, Steel: 10 }, armourMaterials: { Leather: 20 },
  };
  const rates = ratesOf(tally);
  assert.deepEqual([rates.anyGear, rates.weapon, rates.magicOrBetter, rates.piecesPerBody], [35, 25, 10, 0.5]);
  assert.deepEqual(rates.weaponMetals, { Iron: 75, Steel: 25 });
  assert.equal(rates.weaponPieces, 40);
  const cell = gridCellOf(tally);
  assert.equal(cell.length, GRID_FIELDS.length);
  assert.deepEqual(cell.slice(-3), [20, 5, 1], 'the pieces at least Magic, at least Rare, and Legendary');
});
