// A dungeon far from a city on the game server (game-server/src/foes.js _stand, loot.js mark, restEncounters.js): its
// roster and its marks are its page's at any level, a rest's foe is turned as the others are, the balance log says its
// grade, and its loot and its vault pay by it. In the Bay and past it, on real dungeons.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { installRoomMods } from '../../game-server/src/mods.js';
import { dungeonLevel, loadGameFiles } from '../../game-server/src/levels.js';
import { worldSpawnAt } from '../../game-server/src/madeDungeons.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { standElite } from '../../game-server/src/eliteStand.js';
import { delveVaultList, vaultDungeonsReady, vaultLocationOf } from '../../game-server/src/delveVaultRoll.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BALANCE_LINE } from '../../game-server/src/balanceLog.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL, foeRankOf } from '../../src/characters/farFoes.js';
import { roomKeyFor } from '../../src/net/online.js';
import { markDungeonChampions } from '../../src/systems/champions.js';
import { dungeonFarGrade, FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { pickDungeonElites } from '../../src/systems/eliteFoes.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { spawnsDungeon, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { setCityMaps } from '../../src/world/cityDistance.js';
import { FAR_LOOT } from '../../src/systems/loot/farLoot.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { farTermsAsPage, stoodAsPage } from './pageLayout.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
installRoomMods();

let files = null;
const game = () => (files ??= loadGameFiles(ARENA2));
/** The level the server builds for the room a page at `location` enters. */
const levelOf = (location) => {
  const size = dungeonRoomSize(dungeonLocationFor(location, { online: true }));
  return dungeonLevel(game(), roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size }), undefined, { reach: 'all' });
};
/** The first dungeon of the Bay of grade `grade` whose room holds at least `least` foes, built. */
function bayDungeonOf(grade, least = 20) {
  const { maps } = game();
  for (let region = 0; region < maps.regionCount; region++)
    for (let index = 0; index < (maps.getRegion(region)?.mapTable?.length ?? 0); index++) {
      const location = maps.getLocation(region, index);
      if (!location?.hasDungeon || dungeonFarGrade(location) !== grade) continue;
      const level = levelOf(location);
      if (level && laidOf(level, 1).length >= least) return level;
    }
  return null;
}
/** The first spawned dungeon past the Bay of grade `grade`, built. */
function spawnPastTheBayOf(grade) {
  for (let py = -800; py < 1500; py += 7)
    for (let px = -1200; px < 3500; px += 11) {
      if (inBay(px, py) || !spawnsDungeon(WORLD_SALT, px, py)) continue;
      const location = worldSpawnAt(game().maps, px, py);
      const level = location && dungeonFarGrade(location) === grade ? levelOf(location) : null;
      if (level) return level;
    }
  return null;
}
/** The layout's records at `playerLevel`, an Elite dungeon's copies among them. */
const laidOf = (level, playerLevel) =>
  standElite(
    collectDungeonEnemies(
      level.dungeon.blocks.map((block) => ({ markers: block.layout.markers, waterLevel: block.layout.waterLevel, originX: block.originX, originZ: block.originZ })),
      { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel, alternate: false },
    ),
    level.location,
    level.collider,
  ).filter((record) => ENEMY_BASICS[record.mobileType]);
/** The roster an online page at `playerLevel` builds, with its marks on it. */
function pageRoster(level, playerLevel) {
  const { location } = level;
  const records = stoodAsPage(laidOf(level, playerLevel), location, playerLevel);
  const seed = location.dungeon.recordElement.header.locationId;
  const far = farTermsAsPage(location, playerLevel);
  markDungeonChampions(records, seed, far.championPerMille);
  pickDungeonElites(records, seed, { elite: !!location.elite, count: null, classLevel: Infinity, extra: far.elites });
  return records.map(({ mobileType, champion = null, eliteFoe = false }) => ({ mobileType, champion, elite: !!eliteFoe }));
}
/** The room the server stands of `level` at `playerLevel`, its log lines beside it. */
async function serverRoom(level, playerLevel) {
  const lines = [];
  const room = new RoomFoes({ level, log: (line) => lines.push(String(line)) });
  await room.stand(playerLevel);
  return { room, lines };
}
const rosterOf = (room) =>
  room.foes.map((foe) => {
    const { champion = null, eliteFoe = false } = room.loot.marks.get(foe.src);
    return { mobileType: foe.t, champion, elite: !!eliteFoe };
  });
const highOf = (roster) => roster.filter((foe) => foeRankOf(foe.mobileType) === 2).length;
const count = (roster, mark) => roster.filter((foe) => foe[mark] !== null && foe[mark] !== false).length;

/** What holds of one far dungeon at `level`, whichever ground it stands on. */
async function holdsFar(level) {
  assert.equal(dungeonFarGrade(level.location), FAR_GRADE_MAX, level.location.name);
  const rosters = new Map();
  for (const playerLevel of [FAR_FOES_FROM_LEVEL - 1, FAR_FOES_FROM_LEVEL, 25, FAR_FOES_FULL_LEVEL]) {
    const { room, lines } = await serverRoom(level, playerLevel);
    assert.equal(room.farGrade, FAR_GRADE_MAX);
    assert.equal(room.loot.place.farGrade, FAR_GRADE_MAX, 'and its loot rolls at it');
    assert.deepEqual(rosterOf(room), pageRoster(level, playerLevel), `the page's roster and marks at level ${playerLevel}`);
    const stood = lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length)));
    assert.equal(stood.find((line) => line.kind === 'room')?.far, FAR_GRADE_MAX, 'the balance log says the grade');
    rosters.set(playerLevel, rosterOf(room));
  }
  const [under, whole] = [rosters.get(FAR_FOES_FROM_LEVEL - 1), rosters.get(FAR_FOES_FULL_LEVEL)];
  assert.ok(highOf(whole) > highOf(under), `high-end foes: ${highOf(under)} under the first level, ${highOf(whole)} at the last`);
  assert.ok(count(whole, 'champion') >= count(under, 'champion'));
  assert.equal(count(whole, 'elite'), count(under, 'elite') + 2);
  for (const roster of rosters.values()) assert.equal(roster.length, whole.length, 'as many foes at every level');
}

test('far in the Bay the server stands its page\'s foes and marks, stronger from the first level on', { skip }, async () => {
  await holdsFar(bayDungeonOf(FAR_GRADE_MAX));
});

test('far past the Bay the same holds of a spawned dungeon', { skip }, async () => {
  assert.equal(await tamrielReady(game()), true);
  await holdsFar(spawnPastTheBayOf(FAR_GRADE_MAX));
});

test('near a city a dungeon stands what it always stood, at any level', { skip }, async () => {
  const level = bayDungeonOf(0);
  const { room } = await serverRoom(level, 60);
  assert.equal(room.farGrade, 0);
  assert.deepEqual(rosterOf(room), pageRoster(level, 60));
  const own = laidOf(level, 60);
  markDungeonChampions(own, level.location.dungeon.recordElement.header.locationId);
  assert.equal(count(rosterOf(room), 'champion'), own.filter((record) => record.champion !== undefined).length);
});

test('a rest far from a city calls stronger foes to a strong character, and the table\'s own to any other', { skip }, async () => {
  const { room } = await serverRoom(bayDungeonOf(FAR_GRADE_MAX), 10);
  const highShare = (level) => {
    const called = Array.from({ length: 1500 }, () => room.rest._species({ level })).filter((type) => type !== null);
    return called.filter((type) => foeRankOf(type) === 2).length / called.length;
  };
  const [under, whole] = [highShare(FAR_FOES_FROM_LEVEL - 1), highShare(FAR_FOES_FULL_LEVEL)];
  assert.ok(whole > under + 0.12, `${under} under the first level, ${whole} at the last`);
  room.farGrade = 0;
  assert.ok(Math.abs(highShare(FAR_FOES_FULL_LEVEL) - under) < 0.1);
});

test('a delve\'s vault far from a city holds more gold than one near a city, once its opener is strong enough', { skip }, () => {
  const { blocks, bytes } = game();
  const [near, far] = [bayDungeonOf(0), bayDungeonOf(FAR_GRADE_MAX)].map((level) => level.location);
  setCityMaps(null); // a judge's thread has read no maps before it readies its vaults
  vaultDungeonsReady({ blocks, bytes });
  const roomOf = (location) => roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId });
  assert.equal(dungeonFarGrade(vaultLocationOf(roomOf(far))), FAR_GRADE_MAX);
  // the two vaults on one pile, so their gold alone is compared
  const { dungeonType } = near.mapTableData;
  const goldOf = (location, level) => {
    const same = { ...location, mapTableData: { ...location.mapTableData, dungeonType } };
    const vaults = Array.from({ length: 400 }, (_, seed) => delveVaultList(seed + 1, level, { location: same }).at(-1).gold);
    return vaults.reduce((sum, gold) => sum + gold, 0);
  };
  const paid = (level) => goldOf(far, level) / goldOf(near, level);
  assert.ok(Math.abs(paid(FAR_FOES_FROM_LEVEL - 1) - 1) < 0.03, 'under the first level the two hold alike');
  assert.ok(Math.abs(paid(FAR_FOES_FULL_LEVEL) - FAR_LOOT[FAR_GRADE_MAX]) < 0.05, `at the last ${paid(FAR_FOES_FULL_LEVEL)} as much`);
});
