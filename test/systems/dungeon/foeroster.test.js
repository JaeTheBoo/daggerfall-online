// Which foes a dungeon stands (src/systems/dungeon/foeRoster.js): the same every day in a room all players share, and
// in a player's own copy of the dungeon a roll for that player and day, which every machine makes alike.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { foeRosterSeed } from '../../../src/systems/dungeon/foeRoster.js';
import { collectDungeonEnemies } from '../../../src/characters/dungeonEnemies.js';
import { markDungeonChampions } from '../../../src/systems/champions.js';
import { CASTLE_MAP_IDS } from '../../../src/net/instanceRoom.js';
import { MAIN_STORY_DUNGEON_IDS } from '../../../src/world/dungeon/dungeonTextures.js';

const [ANN, BEN] = ['0123456789abcdef', 'fedcba9876543210'];
const DAY = 20813;
const LOCATION_ID = 33000;
const dungeonOf = (mapId, locationId = LOCATION_ID) => ({ mapTableData: { mapId, dungeonType: 0 }, dungeon: { recordElement: { header: { locationId } } } });
const CRYPT = dungeonOf(12345678);

/** The kinds a dungeon of sixty random markers stands by `seed`. */
function kindsBy(seed) {
  const markers = Array.from({ length: 60 }, (_, i) => ({ record: 15, flags: i * 4, x: i, y: 0, z: 0, rawY: 0, factionOrMobileId: 0, actionByte: 0, soundIndex: 0 }));
  return collectDungeonEnemies([{ markers, waterLevel: 10000, originX: 0, originZ: 0 }], { locationId: seed, dungeonType: 0, playerLevel: 10, alternate: false }).map((record) => record.mobileType);
}

test('a room all players share, and a dungeon offline, stand the dungeon\'s own foes every day', () => {
  for (const owner of [null, undefined, '']) assert.equal(foeRosterSeed(CRYPT, { owner, day: DAY }), LOCATION_ID);
  for (const roll of [undefined, null, { owner: ANN, day: null }]) assert.equal(foeRosterSeed(CRYPT, roll), LOCATION_ID, 'and so does a copy that was rolled for no day');
});

test('a player\'s own copy is one roll for the player, the day and the dungeon', () => {
  const seed = foeRosterSeed(CRYPT, { owner: ANN, day: DAY });
  assert.equal(foeRosterSeed(structuredClone(CRYPT), { owner: ANN, day: DAY }), seed, 'the same on every machine');
  assert.ok(Number.isInteger(seed) && seed >= 0 && seed < 2 ** 32);
  const others = [foeRosterSeed(CRYPT, { owner: ANN, day: DAY + 1 }), foeRosterSeed(CRYPT, { owner: BEN, day: DAY }), foeRosterSeed(dungeonOf(12345679), { owner: ANN, day: DAY }), foeRosterSeed(dungeonOf(12345678, LOCATION_ID + 1), { owner: ANN, day: DAY }), LOCATION_ID];
  assert.equal(new Set([seed, ...others]).size, 6, 'another day, player or dungeon is another roll');
});

test('the main quest\'s dungeons and the crowns\' castles keep their own foes', () => {
  for (const mapId of [...MAIN_STORY_DUNGEON_IDS, ...CASTLE_MAP_IDS]) assert.equal(foeRosterSeed(dungeonOf(mapId), { owner: ANN, day: DAY }), LOCATION_ID, `${mapId}`);
});

test('the seed changes the kinds that stand and who among them is a champion', () => {
  const [ann, ben] = [ANN, BEN].map((owner) => foeRosterSeed(CRYPT, { owner, day: DAY }));
  const kinds = kindsBy(ann);
  assert.ok(kinds.length > 40);
  assert.deepEqual(kindsBy(ann), kinds);
  assert.notDeepEqual(kindsBy(ben), kinds);
  const championsBy = (seed) => {
    const records = Array.from({ length: 200 }, () => ({ mobileType: 13, reaction: 'hostile' }));
    markDungeonChampions(records, seed);
    return records.map((record) => record.champion ?? null);
  };
  assert.deepEqual(championsBy(ann), championsBy(ann));
  assert.notDeepEqual(championsBy(ann), championsBy(ben));
});
