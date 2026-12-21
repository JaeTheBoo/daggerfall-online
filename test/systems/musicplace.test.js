// The facts of a place the music tags read: the region and its province, the climate, the family of a dungeon's foes,
// the fight with its hold, and the names of the place and the building - and the director playing what they choose.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  regionTagsOf, climateTagOf, foeFamilyOf, mainFoeFamily, dungeonFoeFamily, createFightHold, COMBAT_HOLD_MS,
} from '../../src/systems/song/musicPlace.js';
import { CLIMATE_TAGS, ENEMY_TAGS } from '../../src/systems/song/musicTags.js';
import { setPlayerMusic } from '../../src/systems/song/musicPlaylists.js';
import { createMusicPlaceHost } from '../../src/scenes/musicPlaceHost.js';
import { createMusicDirector } from '../../src/scenes/shared.js';
import { CLIMATES, REGION_NAMES } from '../../src/formats/mapsTables.js';
import { MapsFile } from '../../src/formats/mapsFile.js';
import { groundMaps } from '../../src/world/tamriel/tamrielGround.js';
import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { CITIES } from '../../src/world/tamriel/tamrielGeography.js';
import { inBay, pictureToBay, setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { ENCOUNTER_TABLES } from '../../src/characters/encounterTables.js';
import { registerEncounterTableSelector, _resetEncounterTableSelectors } from '../../src/characters/encounterTableDoor.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { ENEMY_GROUPS, registerEnemyGroup, _resetEnemyGroups } from '../../src/combat/enemyGroups.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';

setTamrielTrace(null);
setTamrielFit(null);

/** DFU's dungeon types, by their encounter tables' indices. */
const CRYPT = 0, ORC_STRONGHOLD = 1, HUMAN_STRONGHOLD = 2, COVEN = 7, HARPY_NEST = 10, SPIDER_NEST = 12, GIANT_STRONGHOLD = 13;
/** Region indices: two Bay regions, one of each province, and Skyrim's past the Bay. */
const DAGGERFALL = 17, SENTINEL = 20, SKYRIM = 64;

/** A city's map pixel, by the continent's authored fit. */
const cityPixel = (name) => {
  const city = CITIES.find((candidate) => candidate.name === name);
  return pictureToBay(city.at[0], city.at[1]).map(Math.floor);
};

/** A dungeon's DFLocation, as the facts read it. */
const dungeonAt = (name, dungeonType) => ({
  name,
  regionIndex: SENTINEL,
  mapTableData: { dungeonType },
  dungeon: { recordElement: { header: { locationId: 77, unknown2: 5 } } },
});

test('a region\'s tags: a Bay region names itself and its province, a province past the Bay its own name', () => {
  assert.deepEqual([...regionTagsOf(DAGGERFALL)], ['Daggerfall', 'High Rock']);
  assert.deepEqual([...regionTagsOf(SENTINEL)], ['Sentinel', 'Hammerfell']);
  assert.deepEqual([...regionTagsOf(0)], ["Alik'r Desert", 'Hammerfell']);
  assert.deepEqual([...regionTagsOf(SKYRIM)], ['Skyrim']);
  assert.deepEqual([...regionTagsOf(REGION_NAMES.length - 1)], ['Cyrodiil']);
  for (const nothing of [-1, REGION_NAMES.length, null, undefined, 1.5]) assert.equal(regionTagsOf(nothing), null);
});

test('a climate\'s tag: each climate of the world map by its tag, anything else none', () => {
  assert.deepEqual(Object.values(CLIMATES).map(climateTagOf), [...CLIMATE_TAGS]);
  assert.equal(climateTagOf(CLIMATES.Mountain), 'mountain');
  for (const nothing of [0, 222, 233, null, undefined]) assert.equal(climateTagOf(nothing), null);
});

test('a foe\'s family: DFU\'s groups for undead, daedra and beasts, orcs and people by their rows, atronachs as daedra', () => {
  const families = {
    Rat: 'beasts', GiantBat: 'beasts', Spider: 'beasts', Slaughterfish: 'beasts',
    SkeletalWarrior: 'undead', Vampire: 'undead', AncientLich: 'undead',
    Daedroth: 'daedra', DaedraLord: 'daedra', FireAtronach: 'daedra', IronAtronach: 'daedra',
    Orc: 'orcs', OrcWarlord: 'orcs', OrcShaman: 'orcs',
    Harpy: 'monsters', Giant: 'monsters', Imp: 'monsters', Werewolf: 'monsters', Lamia: 'monsters',
  };
  for (const [name, family] of Object.entries(families)) assert.equal(foeFamilyOf(MOBILE_TYPES[name]), family, name);
  for (let id = 128; id <= 146; id++) assert.equal(foeFamilyOf(id), 'humans', `class ${id}`);
  assert.equal(foeFamilyOf(999), null, 'no row, no family');
  for (let id = 0; id <= 146; id++) {
    const family = foeFamilyOf(id);
    assert.ok(family === null || ENEMY_TAGS.includes(family), `${id}: ${family}`);
  }
});

test('a mod\'s foe takes its family from its row and the group the mod answers', () => {
  const MOD_FOE = 300;
  ENEMY_BASICS[String(MOD_FOE)] = { team: 'Magic', affinity: 'Darkness' };
  try {
    assert.equal(foeFamilyOf(MOD_FOE), 'monsters');
    registerEnemyGroup((careerIndex) => (careerIndex === MOD_FOE ? ENEMY_GROUPS.Daedra : null));
    assert.equal(foeFamilyOf(MOD_FOE), 'daedra');
  } finally {
    delete ENEMY_BASICS[String(MOD_FOE)];
    _resetEnemyGroups();
  }
});

test('a dungeon\'s main family: most of its table, a tie to the rarer family', () => {
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[CRYPT]), 'undead');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[ORC_STRONGHOLD]), 'orcs');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[HUMAN_STRONGHOLD]), 'humans');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[COVEN]), 'daedra');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[SPIDER_NEST]), 'beasts');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[HARPY_NEST]), 'monsters', 'five harpies against five rats and bats');
  assert.equal(mainFoeFamily(ENCOUNTER_TABLES[GIANT_STRONGHOLD]), 'monsters', 'the giants against the vermin');
  const { Rat, Daedroth } = MOBILE_TYPES;
  assert.equal(mainFoeFamily([Rat, Daedroth]), 'daedra', 'one each: the rarer');
  assert.equal(mainFoeFamily([Rat, Rat, Daedroth]), 'beasts', 'more is more');
  assert.equal(mainFoeFamily([]), null);
  assert.equal(mainFoeFamily(null), null);
  assert.equal(mainFoeFamily([999]), null, 'no family among them');
});

test('a dungeon\'s family is read off the table its foes are drawn from, a mod\'s where one answers', () => {
  assert.equal(dungeonFoeFamily(dungeonAt('Orc Hold', ORC_STRONGHOLD)), 'orcs');
  assert.equal(dungeonFoeFamily({ mapTableData: { dungeonType: CRYPT } }), 'undead', 'no record element: DFU\'s table');
  assert.equal(dungeonFoeFamily({ mapTableData: {} }), null);
  assert.equal(dungeonFoeFamily(null), null);
  const { FrostDaedra } = MOBILE_TYPES;
  const asked = [];
  registerEncounterTableSelector({
    table: (index, place) => { asked.push(place); return index === ORC_STRONGHOLD ? [FrostDaedra, FrostDaedra] : null; },
    choices: () => null,
  });
  try {
    assert.equal(dungeonFoeFamily(dungeonAt('Orc Hold', ORC_STRONGHOLD)), 'daedra');
    assert.deepEqual(asked[0], { dungeon: { unknown2: 5, region: SENTINEL }, local: true }, 'the place the fill asks for');
  } finally {
    _resetEncounterTableSelectors();
  }
});

test('the fight: combat while it is on and for the hold after, so a foe out of sight a moment does not flip it', () => {
  const hold = createFightHold();
  assert.equal(hold.update(false, 0), 'exploration');
  assert.equal(hold.update(true, 1000), 'combat');
  assert.equal(hold.update(false, 1000 + COMBAT_HOLD_MS - 1), 'combat', 'held');
  assert.equal(hold.update(true, 1000 + COMBAT_HOLD_MS - 1), 'combat', 'back in it');
  assert.equal(hold.update(false, 1000 + 2 * COMBAT_HOLD_MS - 1), 'exploration', 'the hold runs from the last fighting frame');
  assert.equal(createFightHold({ holdMs: 0 }).update(true, 5), 'exploration', 'no hold, no combat');
});

/** A world host's reads, each overridable, at Daggerfall's streets on a quiet day. */
function worldReads(overrides = {}) {
  return {
    mode: () => 'exterior',
    pixel: () => ({ x: 207, y: 213 }),
    regionAt: () => DAGGERFALL,
    climateAt: () => CLIMATES.Woodlands,
    location: () => ({ name: 'Daggerfall' }),
    inLocationRect: () => true,
    dungeonLocation: () => null,
    building: () => null,
    foes: () => [],
    otherFight: () => false,
    now: () => 0,
    ...overrides,
  };
}

/** A foe alerted to the player, and one that has not noticed them. */
const ALERTED = { ai: { detected: true, targetIsLocalPlayer: true }, entity: {} };
const UNAWARE = { ai: { detected: false, targetIsLocalPlayer: true }, entity: {} };

test('the world host\'s facts outdoors: the region and province, the climate, the town inside its bounds and none outside', () => {
  const place = createMusicPlaceHost(worldReads());
  assert.deepEqual(JSON.parse(JSON.stringify(place.facts())), {
    region: ['Daggerfall', 'High Rock'], climate: 'woodlands', enemies: null, mode: 'exploration', location: ['Daggerfall'],
  });
  const wild = createMusicPlaceHost(worldReads({ inLocationRect: () => false }));
  assert.equal(wild.facts().location, null, 'out in the pixel\'s wilds: no town');
  const nowhere = createMusicPlaceHost(worldReads({ location: () => null }));
  assert.equal(nowhere.facts().location, null);
});

test('the world host\'s facts inside: a building adds its name to the town\'s, a dungeon names itself and its foes', () => {
  const tavern = createMusicPlaceHost(worldReads({ mode: () => 'interior', inLocationRect: () => false, building: () => ({ name: 'The Rusty Mermaid' }) }));
  assert.deepEqual(tavern.facts().location, ['Daggerfall', 'The Rusty Mermaid']);
  const home = createMusicPlaceHost(worldReads({ mode: () => 'interior', building: () => ({ name: '' }) }));
  assert.deepEqual(home.facts().location, ['Daggerfall'], 'a building with no name adds none');
  let typeReads = 0;
  const crypt = dungeonAt('Castle Sentinel Dungeon', CRYPT);
  Object.defineProperty(crypt.mapTableData, 'dungeonType', { get: () => { typeReads++; return CRYPT; } });
  const dungeon = createMusicPlaceHost(worldReads({ mode: () => 'dungeon', dungeonLocation: () => crypt, regionAt: () => SENTINEL }));
  const facts = dungeon.facts();
  assert.deepEqual([facts.location, facts.enemies, facts.region], [['Castle Sentinel Dungeon'], 'undead', regionTagsOf(SENTINEL)]);
  dungeon.facts();
  dungeon.facts();
  assert.equal(typeReads, 1, 'the family is read once a visit');
});

test('the world host\'s fight: a foe alerted to the player or a fight no pool holds; a foe that has not noticed them is none', () => {
  let clock = 0;
  let foes = [UNAWARE];
  let otherFight = false;
  const place = createMusicPlaceHost(worldReads({ foes: () => foes, otherFight: () => otherFight, now: () => clock }));
  assert.equal(place.facts().mode, 'exploration');
  foes = [UNAWARE, ALERTED];
  assert.equal(place.facts().mode, 'combat');
  foes = [];
  clock = COMBAT_HOLD_MS - 1;
  assert.equal(place.facts().mode, 'combat', 'held');
  clock = COMBAT_HOLD_MS;
  assert.equal(place.facts().mode, 'exploration');
  otherFight = true;
  assert.equal(place.facts().mode, 'combat', 'a duel, a bout or a hostile ship');
});

test('past the Bay: Solitude\'s pixel reads Skyrim and a climate through the Tamriel-wide map reads', () => {
  const maps = Object.create(MapsFile.prototype);
  maps.getPoliticIndex = () => 128 + DAGGERFALL;
  maps.getClimateIndex = () => CLIMATES.Woodlands;
  groundMaps(maps);
  const [x, y] = cityPixel('Solitude');
  assert.equal(inBay(x, y), false);
  const place = createMusicPlaceHost(worldReads({
    pixel: () => ({ x, y }),
    regionAt: (px, py) => maps.getRegionIndexAt(px, py),
    climateAt: (px, py) => maps.getClimateIndex(px, py),
    location: () => ({ name: 'Solitude' }),
  }));
  const facts = place.facts();
  assert.deepEqual([...facts.region], ['Skyrim']);
  assert.ok(CLIMATE_TAGS.includes(String(facts.climate)), `a climate of the map: ${facts.climate}`);
  assert.deepEqual(facts.location, ['Solitude']);
});

test('the director plays what the place\'s facts choose: a player\'s song for Hammerfell\'s fights starts with the fight', () => {
  setPlayerMusic({ songs: [{ song: 'FIGHT.MID', tags: [{ region: ['Hammerfell'], mode: ['combat'] }] }] });
  try {
    let fighting = false;
    const played = [];
    const director = createMusicDirector({
      fm: false,
      play: (name) => played.push(name),
      stop: () => {},
      playing: () => true,
      place: () => ({ region: regionTagsOf(SENTINEL), mode: fighting ? 'combat' : 'exploration' }),
    });
    const street = { inside: false, inLocationRect: true, locationType: 0, locationIndex: 1, weather: 'sunny', night: false, gameDays: 5 };
    director.update(street, null);
    assert.notEqual(played.at(-1), 'FIGHT.MID', 'exploring: the game\'s street song');
    fighting = true;
    director.update(street, null);
    assert.equal(played.at(-1), 'FIGHT.MID');
    director.update({ ...street, mode: 'exploration' }, null);
    assert.notEqual(played.at(-1), 'FIGHT.MID', 'the host\'s own word outranks the place\'s');
  } finally {
    setPlayerMusic({ songs: [] });
  }
});
