// A dungeon layout's foes as an online page's build lists them (scenes/dungeonContext.js `enemies`), for the tests that
// hold the game server's roster to it.
import { farTermsOf, standLayoutFoes } from '../../src/characters/farFoes.js';
import { standDungeonPacks } from '../../src/scenes/dungeonPacks.js';
import { dungeonFarGrade } from '../../src/systems/dungeon/farDungeon.js';
import { packLevelFor } from '../../src/systems/packLevel.js';
import { wildHallAllows } from '../../src/systems/wild/wildDungeons.js';

/** The chance table's terms an online page reads for the dungeon at `location` and a player of `playerLevel`. */
export const farTermsAsPage = (location, playerLevel) => farTermsOf(dungeonFarGrade(location), playerLevel);

/**
 * The layout's records `records` of the dungeon at `location` as a page stands them for `playerLevel`: each group mixed
 * over its kin, then the far foes among them.
 */
export function stoodAsPage(records, location, playerLevel) {
  const seed = location.dungeon.recordElement.header.locationId;
  return standLayoutFoes(records, {
    level: playerLevel,
    allows: wildHallAllows(location.wildRing),
    terms: farTermsAsPage(location, playerLevel),
    dungeonType: location.mapTableData.dungeonType,
    seed,
  });
}

/**
 * `enemies`, a page's list with its marks picked, and the companions its packs bring for a player of `playerLevel` who
 * walks alone, as the page stands them: with a champion on each large pack that has no leader.
 */
export function packedAsPage(enemies, level, playerLevel, seed = level.location.dungeon.recordElement.header.locationId) {
  const { location, collider } = level;
  const allows = wildHallAllows(location.wildRing);
  standDungeonPacks(enemies, { location, seed, level: playerLevel, packLevel: packLevelFor(playerLevel), collider, allows });
  return enemies;
}
