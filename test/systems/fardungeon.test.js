// How far from a city a dungeon stands, as a grade (systems/dungeon/farDungeon.js), and the word its sign says it in.
import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import { dungeonFarGrade, FAR_GRADE_MAX, FAR_GRADE_PIXELS } from '../../src/systems/dungeon/farDungeon.js';
import { DUNGEON_FAR_TEXT, tierPhrase } from '../../src/systems/dungeon/dungeonTier.js';
import { dungeonTierLabel } from '../../src/world/dungeon/dungeonLabel.js';
import { cityDistanceAt, setCityMaps } from '../../src/world/cityDistance.js';
import { LOCATION_TYPES, mapPixelToLongitudeLatitude } from '../../src/formats/mapsFile.js';
import { MAIN_STORY_DUNGEON_IDS } from '../../src/world/dungeon/dungeonTextures.js';
import { cloneDungeon } from '../../src/world/oceanHoles.js';
import { gateArenaLocation } from '../../src/world/gate/gateArena.js';
import { arenaFloorLocation } from '../../src/world/arena/arenaFloor.js';
import { sdRealmLocation } from '../../src/world/superDungeon/sdRealm.js';
import { egHallLocation } from '../../src/world/eliteGates/egHall.js';
import { ketchShipLocation } from '../../src/world/ketch/ketchShip.js';
import { synthesizeDungeonLocation, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { inBay, setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';

/** The one city of these maps' Bay. */
const CITY = Object.freeze([500, 250]);
/** The map table fields that put a place on pixel (x, y). */
const placeAt = (x, y) => {
  const place = mapPixelToLongitudeLatitude(x, y);
  return { longitude: place.x, latitude: place.y };
};
/** A dungeon `pixels` east of the city, with `more` over its location. */
const dungeonAt = (pixels, more = {}) => ({
  name: 'Old Ruin',
  hasDungeon: true,
  mapTableData: { mapId: 700, ...placeAt(CITY[0] + pixels, CITY[1]) },
  dungeon: { blocks: [], recordElement: { header: { locationId: 42 } } },
  ...more,
});
/** Farther than any grade starts at. */
const FARTHEST = 300;

before(() => {
  setCityMaps({
    regionCount: 1,
    getRegion: () => ({ mapTable: [{ ...placeAt(...CITY), locationType: LOCATION_TYPES.TownCity }] }),
    baseLocationCount: () => 1,
  });
});
after(() => {
  setCityMaps(null);
  setTamrielTrace(null);
  setTamrielFit(null);
});

test('in the Bay each grade starts at its own distance from a city', () => {
  assert.equal(dungeonFarGrade(dungeonAt(0)), 0);
  FAR_GRADE_PIXELS.bay.forEach((start, index) => {
    assert.equal(dungeonFarGrade(dungeonAt(start - 1)), index, `short of ${start}`);
    assert.equal(dungeonFarGrade(dungeonAt(start)), index + 1, `at ${start}`);
  });
  assert.equal(dungeonFarGrade(dungeonAt(FARTHEST)), FAR_GRADE_MAX);
});

test('a place with no dungeon, or none on the map, has no grade', () => {
  assert.equal(dungeonFarGrade(null), 0);
  assert.equal(dungeonFarGrade(dungeonAt(FARTHEST, { hasDungeon: false })), 0);
  assert.equal(dungeonFarGrade(dungeonAt(FARTHEST, { mapTableData: { mapId: 700 } })), 0);
  assert.equal(dungeonFarGrade({ hasDungeon: true }), 0);
});

test('a dungeon that sets its own difficulty has no grade, however far', () => {
  const [mainStoryId] = MAIN_STORY_DUNGEON_IDS;
  const { mapTableData } = dungeonAt(FARTHEST);
  assert.equal(dungeonFarGrade(dungeonAt(FARTHEST, { mapTableData: { ...mapTableData, mapId: mainStoryId } })), 0, 'the main quest');
  const own = { superTier: true, wildRing: 2, wildHall: 'x', capital: 'x', ether: true, arenaUndercroft: true };
  for (const [field, value] of Object.entries(own)) assert.equal(dungeonFarGrade(dungeonAt(FARTHEST, { [field]: value })), 0, field);
  assert.equal(dungeonFarGrade(dungeonAt(FARTHEST, { elite: true, wildRing: 0 })), FAR_GRADE_MAX, 'an Elite dungeon is graded as any other');
});

test('an Ocean Hole\'s abyss has no grade, though the dungeon it copies has', () => {
  const template = dungeonAt(FARTHEST);
  assert.equal(dungeonFarGrade(template), FAR_GRADE_MAX);
  assert.equal(dungeonFarGrade(cloneDungeon(template, 'The Abyss')), 0);
});

test('the places the game makes on no map have no grade', () => {
  assert.ok(cityDistanceAt(0, 499) > FAR_GRADE_PIXELS.bay.at(-1), 'the pixel their empty coordinates read as is far out');
  const made = {
    'the Burning Court': gateArenaLocation({ day: 1 }),
    'the arena\'s floor': arenaFloorLocation(),
    'the Shattered Hour': sdRealmLocation({ s: 1 }),
    'an Elite Breach\'s hall': egHallLocation({}),
    'the Sky-Ketch': ketchShipLocation({}),
  };
  for (const [name, location] of Object.entries(made)) assert.equal(dungeonFarGrade(location), 0, name);
});

test('the sign says the distance after the size, and nothing near a city', () => {
  assert.equal(DUNGEON_FAR_TEXT.length, FAR_GRADE_MAX + 1);
  const signAt = (pixels) => tierPhrase(dungeonTierLabel(dungeonAt(pixels)));
  const [first, second, third] = FAR_GRADE_PIXELS.bay;
  assert.deepEqual([0, first, second, third].map(signAt), [
    'Regular Dungeon',
    'Regular Dungeon, Outlying',
    'Regular Dungeon, Remote',
    'Regular Dungeon, Forsaken',
  ]);
});

test('past the Bay the grades start farther out, for a spawned dungeon as its page and the server make it', { skip: NO_ARENA2 }, async () => {
  const template = { ...dungeonAt(0), regionIndex: 3, regionName: 'Alik\'r', dungeon: { blocks: [], recordElement: { header: { locationId: 42 } } } };
  const spawnAt = (px, py) => synthesizeDungeonLocation(template, { salt: WORLD_SALT, px, py });
  assert.equal(dungeonFarGrade(spawnAt(-300, 100)), 0, 'no grade before the continent is loaded');
  await installLoreWorld();
  const seen = new Set();
  for (let py = -700; py < 1400; py += 90)
    for (let px = -1000; px < 2600; px += 90) {
      if (inBay(px, py)) continue;
      const distance = cityDistanceAt(px, py);
      const expected = FAR_GRADE_PIXELS.pastTheBay.filter((start) => distance >= start).length;
      assert.equal(dungeonFarGrade(spawnAt(px, py)), expected, `${px},${py} at ${distance}`);
      seen.add(expected);
    }
  assert.deepEqual([...seen].sort(), [0, 1, 2, 3], 'every grade stands past the Bay');
});
