// Real dungeons by how far from a city they stand, for the tests of the foes far from one.
import { existsSync } from 'node:fs';
import { dungeonLevel, loadGameFiles } from '../../game-server/src/levels.js';
import { standElite } from '../../game-server/src/eliteStand.js';
import { worldSpawnAt } from '../../game-server/src/madeDungeons.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { collectDungeonEnemies, dungeonPlace } from '../../src/characters/dungeonEnemies.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonFarGrade } from '../../src/systems/dungeon/farDungeon.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { spawnsDungeon, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';

const ARENA2 = process.env.ARENA2_PATH;
/** Why the tests that read the game's files are skipped, or false. */
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

let files = null;
/** The game's files, read once. */
export const game = () => (files ??= loadGameFiles(ARENA2));

/** The level the server builds for the room a page at `location` enters. */
export const levelOf = (location) => {
  const size = dungeonRoomSize(dungeonLocationFor(location, { online: true }));
  return dungeonLevel(game(), roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size }), undefined, { reach: 'all' });
};

/** The layout's records at `playerLevel`, an Elite dungeon's copies among them. */
export const laidOf = (level, playerLevel) =>
  standElite(
    collectDungeonEnemies(
      level.dungeon.blocks.map((block) => ({ markers: block.layout.markers, waterLevel: block.layout.waterLevel, originX: block.originX, originZ: block.originZ })),
      { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel, alternate: false },
    ),
    level.location,
    level.collider,
  ).filter((record) => ENEMY_BASICS[record.mobileType]);

/** The first dungeon of the Bay of grade `grade` whose room holds at least `least` foes, built. */
export function bayDungeonOf(grade, least = 20) {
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
export async function spawnPastTheBayOf(grade) {
  if (!(await tamrielReady(game()))) return null;
  for (let py = -800; py < 1500; py += 7)
    for (let px = -1200; px < 3500; px += 11) {
      if (inBay(px, py) || !spawnsDungeon(WORLD_SALT, px, py)) continue;
      const location = worldSpawnAt(game().maps, px, py);
      const level = location && dungeonFarGrade(location) === grade ? levelOf(location) : null;
      if (level) return level;
    }
  return null;
}
