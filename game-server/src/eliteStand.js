// @ts-check
// An Elite dungeon stands several foes at every marker of its layout (eliteFoesAtMarker), as its page's build stands them
// (scenes/dungeonContext.js `enemies`): each record then its copies, placed by the same rays on the room's own walls.
// The foes stream names each by its place in this list, so the count at each marker is the page's whatever the walls.
import { expandEliteEnemies, eliteCopyRays } from '../../src/characters/dungeonEnemies.js';
import { eliteFoesAtMarker } from '../../src/world/spawnedDungeons.js';

/**
 * The layout's records `list` with an Elite dungeon's copies laid in, in place, before the room's marks are picked
 * over them. Any other dungeon's list is left as it is. Answers the list.
 * @param {any[]} list @param {any} location @param {any} collider
 */
export function standElite(list, location, collider) {
  if (location?.elite !== true || !list.length) return list;
  const out = expandEliteEnemies(list, { copies: eliteFoesAtMarker(location), ...eliteCopyRays(collider) });
  list.splice(0, list.length, ...out);
  return list;
}
