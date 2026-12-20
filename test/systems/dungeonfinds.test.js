// Online a dungeon pile holds its kind's own finds on its ground: tombs Bonemeal and Gravedust, a Mine in Scrap
// Metal's homes Scrap Metal, a Ruined Castle in High Rock Crimson Moonflower, and a province's dungeons its
// Grandmaster apparatus. Rolled after the pile's list, through the room's roll the page and the game server share.
import '../modsOff.js';
import '../../src/systems/professions/profTemplates.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  FIND_DUNGEONS,
  GRANDMASTER_CHANCE,
  GRANDMASTER_HOMES,
  PILE_INGREDIENTS,
  pileIngredientChance,
  rollDungeonFinds,
} from '../../src/systems/loot/dungeonFinds.js';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { DUNGEON_TYPES } from '../../src/formats/mapsFile.js';
import { CLIMATES, REGION_RACES, BAY_REGION_COUNT, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { MIX_APPARATUS } from '../../src/net/mixTables.js';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';

const [MORROWIND, SUMMERSET, SKYRIM, BLACK_MARSH, CYRODIIL] = [4, 5, 3, 8, 9].map(regionOfTheatre);
const BRETON_BAY = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race === 0);
const REDGUARD_BAY = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race === 1);
const [BONEMEAL, GRAVEDUST, SCRAP_METAL, MOONFLOWER] = [720, 727, 730, 809];
const always = () => 0;
const never = () => 0.999999;
const found = (type, region, rolls = always) => rollDungeonFinds(type, region, rolls).map((find) => find.templateIndex);

/** Runs `run` as an online page. @template T @param {() => T} run @returns {T} */
function online(run) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return run();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}

test("the finds' dungeon kinds are Daggerfall's own (mutants: a kind renumbered)", () => {
  for (const [name, type] of Object.entries(FIND_DUNGEONS)) assert.equal(type, DUNGEON_TYPES[name], name);
});

test('tombs hold Bonemeal and Gravedust on any ground, none past their kind (mutants: a tomb unread; the Cemetery dropped)', () => {
  for (const tomb of [FIND_DUNGEONS.Crypt, FIND_DUNGEONS.Cemetery]) {
    assert.deepEqual(found(tomb, null), [BONEMEAL, GRAVEDUST]);
    assert.deepEqual(found(tomb, SKYRIM), [BONEMEAL, GRAVEDUST]);
    assert.deepEqual(found(tomb, SUMMERSET), [BONEMEAL, GRAVEDUST, 707], "and Summerset's Grandmaster Alembic");
  }
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, BRETON_BAY), []);
  assert.deepEqual(found(FIND_DUNGEONS.Crypt, null, never), []);
});

test("a Mine holds Scrap Metal in its homes alone, a Hammerfell side of the Bay among them; a Ruined Castle Crimson Moonflower in High Rock's (mutants: the homes unread; the Bay's side dropped)", () => {
  assert.deepEqual(found(FIND_DUNGEONS.Mine, SKYRIM), [SCRAP_METAL]);
  assert.deepEqual(found(FIND_DUNGEONS.Mine, REDGUARD_BAY), [SCRAP_METAL]);
  assert.deepEqual(found(FIND_DUNGEONS.Mine, BRETON_BAY), []);
  assert.deepEqual(found(FIND_DUNGEONS.Mine, null), []);
  assert.deepEqual(found(FIND_DUNGEONS.RuinedCastle, BRETON_BAY), [MOONFLOWER]);
  assert.deepEqual(found(FIND_DUNGEONS.RuinedCastle, regionOfTheatre(1)), [MOONFLOWER]);
  assert.deepEqual(found(FIND_DUNGEONS.RuinedCastle, REDGUARD_BAY), []);
});

test("a pile's ingredient stands at its rarity's chance (mutants: the chance unread)", () => {
  for (const { template, dungeons } of PILE_INGREDIENTS) {
    const chance = pileIngredientChance(template);
    assert.ok(chance > 0, `${template}`);
    const region = template === MOONFLOWER ? BRETON_BAY : SKYRIM;
    assert.ok(found(dungeons[0], region, () => (chance - 0.01) / 100).includes(template), `${template} under its chance`);
    assert.ok(!found(dungeons[0], region, () => chance / 100).includes(template), `${template} at its chance`);
  }
  assert.equal(pileIngredientChance(BONEMEAL), 40);
  assert.equal(pileIngredientChance(SCRAP_METAL), 15);
});

test("each province's dungeons hold its Grandmaster apparatus at GRANDMASTER_CHANCE in 1,000, any kind; the Bay none (mutants: the province turned; the chance unread)", () => {
  const grandmaster = (kind) => MIX_APPARATUS.find((tool) => tool.kind === kind && tool.tier === 'grandmaster')?.template;
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, MORROWIND), [grandmaster('mortar')]);
  assert.deepEqual(found(DUNGEON_TYPES.NaturalCave, SUMMERSET), [grandmaster('alembic')]);
  assert.deepEqual(found(DUNGEON_TYPES.Prison, CYRODIIL), [grandmaster('retort')]);
  assert.deepEqual(found(DUNGEON_TYPES.Coven, BLACK_MARSH), [grandmaster('calcinator')]);
  assert.equal(GRANDMASTER_HOMES.size, 4);
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, SKYRIM), []);
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, BRETON_BAY), []);
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, MORROWIND, () => (GRANDMASTER_CHANCE - 0.01) / 1000), [703]);
  assert.deepEqual(found(DUNGEON_TYPES.HumanStronghold, MORROWIND, () => GRANDMASTER_CHANCE / 1000), []);
});

/** BODIES piles of a dungeon of `type` on `ground`, rolled as the room. */
function piles(type, ground) {
  const place = { ...lootPlace({ location: { mapTableData: { dungeonType: type } } }), ground, tablesAt: () => REGIONAL_DEFAULTS };
  const items = [];
  for (let i = 0; i < 40; i++) items.push(...rollContainerBase(place, { pile: { stopKey: null } }, `pile:${i}`, { g: 1, lv: 12, n: 1, tm: 1_800_000_000_000 }).items);
  return items;
}

test("online a room's tomb piles hold Bonemeal and a Skyrim Mine's Scrap Metal, on the room's ground; offline neither (mutants: the finds offline; the ground unread)", () => {
  const crypt = online(() => piles(FIND_DUNGEONS.Crypt, { climate: CLIMATES.Mountain, region: SKYRIM }));
  assert.ok(crypt.some((item) => item.templateIndex === BONEMEAL), 'a crypt online');
  const mine = online(() => piles(FIND_DUNGEONS.Mine, { climate: CLIMATES.Mountain, region: SKYRIM }));
  assert.ok(mine.some((item) => item.templateIndex === SCRAP_METAL), "a Skyrim Mine online");
  const southMine = online(() => piles(FIND_DUNGEONS.Mine, { climate: CLIMATES.Subtropical, region: SUMMERSET }));
  assert.ok(!southMine.some((item) => item.templateIndex === SCRAP_METAL), 'a Summerset Mine online');
  const offline = piles(FIND_DUNGEONS.Crypt, { climate: CLIMATES.Mountain, region: SKYRIM });
  assert.ok(!offline.some((item) => item.templateIndex === BONEMEAL || item.templateIndex === GRAVEDUST), 'a crypt offline');
});
