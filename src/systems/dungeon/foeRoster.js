// @ts-check
// Which foes a dungeon stands. DFU rolls a dungeon's foes from its LocationId, so they are the same every day. Online
// each player has a copy of the dungeon of their own (net/instanceRoom.js), and its foes are rolled for that player and
// the day. A party stands in its leader's copy, so it meets the leader's roll. The page and the game server both take
// the seed from here, so they stand the same list. Not a DFU member.
import { hashStream } from '../seededRolls.js';
import { isMainStoryDungeon } from '../../world/dungeon/dungeonTextures.js';
import { CASTLE_MAP_IDS } from '../../net/instanceRoom.js';

/** Whether a dungeon's foes are its own, whoever comes: the main quest's dungeons and the crowns' castles. @param {number} mapId */
const keepsItsFoes = (mapId) => isMainStoryDungeon(mapId) || CASTLE_MAP_IDS.includes(mapId);

/**
 * The seed every roll of a dungeon's foes takes, its kinds, its groups, its champions and its elites alike: the
 * dungeon's own LocationId, or in a player's own copy one for that player and day.
 * @param {any} location a location as the world builds it
 * @param {{ owner?: string | null, day?: number | null } | null} [roll] whose copy it is (instanceRoom.js instanceOf) and
 * the UTC day (world/dungeon/dungeonDayRoll.js dungeonDayOf), none for a room all share or a list rolled for no day
 * @returns {number}
 */
export function foeRosterSeed(location, roll) {
  const locationId = location.dungeon.recordElement.header.locationId;
  const mapId = (location.mapTableData?.mapId ?? 0) >>> 0;
  if (!roll?.owner || !Number.isSafeInteger(roll.day) || keepsItsFoes(mapId)) return locationId;
  return hashStream(`foes:${mapId}:${locationId}:${roll.owner}:${roll.day}`)();
}
