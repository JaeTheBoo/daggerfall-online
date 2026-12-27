// Where an ingredient is at home: a herb by its land, every other ingredient by its row, and one with no row everywhere.
// A Bay region is at home for the Bay's own and its side's province. Past the Bay a region is its province.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PART_HOMES, ingredientHomes, landsOfRegion, atHome } from '../../src/net/ingredientHomes.js';
import { BAY_LAND, EVERYWHERE, herbLandOf } from '../../src/net/herbLands.js';
import { REGION_NAMES, REGION_RACES, BAY_REGION_COUNT, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { MIX_INGREDIENTS } from '../../src/net/mixTables.js';

const [HR, HF, SK, MO, SU] = [1, 2, 3, 4, 5];
const SUMMERSET = regionOfTheatre(SU);
const SKYRIM = regionOfTheatre(SK);
/** A Bay region of each side: a Breton people's (High Rock's) and a Redguard people's (Hammerfell's). */
const BRETON_BAY = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race === 0);
const REDGUARD_BAY = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race === 1);
const GORGON_SNAKE = 44;
const PEARL = 77;
const SCRAP_METAL = 730;
const UNICORN_HORN = 37;
const CORKBULB = 745;

test('a region stands in its province past the Bay, and in its side and the Bay on it; nowhere with no region (mutants: the side turned; the Bay dropped)', () => {
  assert.deepEqual(landsOfRegion(SUMMERSET), [SU]);
  assert.deepEqual(landsOfRegion(BRETON_BAY), [HR, BAY_LAND]);
  assert.deepEqual(landsOfRegion(REDGUARD_BAY), [HF, BAY_LAND]);
  assert.deepEqual(landsOfRegion(null), []);
  assert.deepEqual(landsOfRegion(REGION_NAMES.length), []);
  assert.deepEqual(landsOfRegion(-1), []);
});

test("an ingredient is at home in its lands alone: the Bay's own on the Bay, a province's on it and its Bay side (mutants: everywhere at home; the lands unread)", () => {
  assert.ok(atHome(GORGON_SNAKE, BRETON_BAY) && atHome(GORGON_SNAKE, REDGUARD_BAY), "the Bay's own on either side");
  assert.ok(!atHome(GORGON_SNAKE, SKYRIM), "the Bay's own away from the Bay");
  assert.ok(atHome(PEARL, SUMMERSET) && atHome(PEARL, BRETON_BAY), "the Pearl in Summerset and on High Rock's side");
  assert.ok(!atHome(PEARL, REDGUARD_BAY) && !atHome(PEARL, SKYRIM), "the Pearl away from its homes");
  assert.ok(atHome(SCRAP_METAL, REDGUARD_BAY) && atHome(SCRAP_METAL, SKYRIM) && !atHome(SCRAP_METAL, SUMMERSET));
  assert.ok(!atHome(UNICORN_HORN, null), 'no region is no home of a homed ingredient');
});

test("a herb's homes are its land's, an ingredient with no row is everywhere's (mutants: the herb read off the rows; no default)", () => {
  assert.equal(ingredientHomes(CORKBULB), herbLandOf(CORKBULB)?.homes);
  assert.ok(atHome(CORKBULB, regionOfTheatre(MO)) && !atHome(CORKBULB, SKYRIM), "Corkbulb Root at home in Morrowind alone");
  assert.deepEqual(ingredientHomes(59), [EVERYWHERE], 'Pure Water');
  assert.ok(atHome(59, null) && atHome(59, SKYRIM));
});

test('every row names a mixing ingredient that is no herb, in lands that are provinces or the Bay (mutants: a row of no ingredient)', () => {
  const ingredients = new Set(MIX_INGREDIENTS.map((ingredient) => ingredient.template));
  for (const [template, homes] of PART_HOMES) {
    assert.ok(ingredients.has(template), `${template} mixes`);
    assert.equal(herbLandOf(template), null, `${template} is no herb`);
    assert.ok(homes.length > 0 && homes.every((land) => land === BAY_LAND || (Number.isInteger(land) && land >= 1 && land <= 9)), `${template}'s lands`);
  }
});
