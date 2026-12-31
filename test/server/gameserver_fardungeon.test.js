// A dungeon far from a city on the game server (game-server/src/foes.js _stand, loot.js mark, restEncounters.js): its
// roster and its marks are its page's at any level, a rest's foe is turned as the others are, the balance log says its
// grade, and its loot and its vault pay by it. In the Bay and past it, on real dungeons.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { installRoomMods } from '../../game-server/src/mods.js';
import { delveVaultList, vaultDungeonsReady, vaultLocationOf } from '../../game-server/src/delveVaultRoll.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { BALANCE_LINE } from '../../game-server/src/balanceLog.js';
import { FAR_FOES_FROM_LEVEL, FAR_FOES_FULL_LEVEL } from '../../src/characters/farFoes.js';
import { companionCount } from '../../src/characters/foeCompanions.js';
import { foeRankOf } from '../../src/characters/foeRank.js';
import { roomKeyFor } from '../../src/net/online.js';
import { markDungeonChampions } from '../../src/systems/champions.js';
import { dungeonFarGrade, FAR_GRADE_MAX } from '../../src/systems/dungeon/farDungeon.js';
import { pickDungeonElites } from '../../src/systems/eliteFoes.js';
import { setCityMaps } from '../../src/world/cityDistance.js';
import { FAR_LOOT } from '../../src/systems/loot/farLoot.js';
import { setHarderEnemiesBook } from '../../src/net/harderEnemiesSwitch.js';
import { farTermsAsPage, packedAsPage, stoodAsPage } from './pageLayout.mjs';
import { bayDungeonOf, game, laidOf, skip, spawnPastTheBayOf } from './farRooms.mjs';

installRoomMods();

/** The roster an online page at `playerLevel` builds, with its marks on it and the companions of its packs. */
function pageRoster(level, playerLevel) {
  const { location } = level;
  const records = stoodAsPage(laidOf(level, playerLevel), location, playerLevel);
  const seed = location.dungeon.recordElement.header.locationId;
  const far = farTermsAsPage(location, playerLevel);
  markDungeonChampions(records, seed, far.championPerMille);
  pickDungeonElites(records, seed, { elite: !!location.elite, count: null, classLevel: Infinity, extra: far.elites });
  return packedAsPage(records, level, playerLevel).map(({ mobileType, champion = null, eliteFoe = false }) => ({ mobileType, champion, elite: !!eliteFoe }));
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
  const own = laidOf(level, 1).length;
  for (const [playerLevel, roster] of rosters) {
    assert.equal(roster.length, own + companionCount(own, playerLevel), `a companion for each enemy as the packs grow, at level ${playerLevel}`);
  }
}

test('far in the Bay the server stands its page\'s foes and marks, stronger from the first level on', { skip }, async () => {
  await holdsFar(bayDungeonOf(FAR_GRADE_MAX));
});

test('far past the Bay the same holds of a spawned dungeon', { skip }, async () => {
  await holdsFar(await spawnPastTheBayOf(FAR_GRADE_MAX));
});

test('near a city a dungeon stands what it always stood, at any level', { skip }, async () => {
  const level = bayDungeonOf(0);
  const { room } = await serverRoom(level, 60);
  assert.equal(room.farGrade, 0);
  assert.deepEqual(rosterOf(room), pageRoster(level, 60));
  setHarderEnemiesBook({ harderEnemiesOpen: () => false });
  try {
    const own = laidOf(level, 60);
    markDungeonChampions(own, level.location.dungeon.recordElement.header.locationId);
    const { room: ungrown } = await serverRoom(level, 60);
    assert.equal(ungrown.foes.length, own.length, 'and with packs that do not grow, no more than the layout');
    assert.equal(count(rosterOf(ungrown), 'champion'), own.filter((record) => record.champion !== undefined).length);
  } finally {
    setHarderEnemiesBook(null);
  }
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
