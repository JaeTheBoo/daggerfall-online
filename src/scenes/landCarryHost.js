// @ts-check
// A load's carry onto today's land past the Bay (world/tamriel/landCarry.js), in two halves. The save is carried before
// the character reads it (carryPastLand), so no record the land moved reaches the character. The rest waits for the
// save's quests to be restored, so a quest whose site the land moved is ended on the live machine: the town the player
// wakes in, a place by its id from the registry or the nearest town as /unstuck finds it
// (scenes/tamrielPlacesHost.js nearestTownOf).
import { carriedTown, siteOnMovedGround } from '../world/tamriel/landCarry.js';
import { t } from '../systems/textManager.js';

/**
 * The carry finished, once the save's quests are restored: the town a save from an older land wakes its player in, or
 * null where the player stays put. Each quest of `quests` (the restored machine) whose site stood on moved ground ends
 * quietly, and `say` tells the player once. A save of today's land (no carry) is left alone.
 * @param {{ stood: { x: number, y: number, mapId: unknown } | null } | null} carry carryPastLand's answer for the save
 * @param {{ worldPlaces: any, nearestTownOf: (p: { x: number, y: number }, accept?: (hit: any) => boolean) => any,
 *   quests?: { endQuestsOnMovedGround?: (moved: (site: any) => boolean) => any[] } | null, say?: ((line: string) => void) | null }} world
 */
export function landCarried(carry, { worldPlaces, nearestTownOf, quests = null, say = null }) {
  if (!carry) return null;
  const town = carriedTown(carry, {
    placeAt: (id) => {
      const place = worldPlaces?.byMapId(id);
      return place ? { x: place.px, y: place.py, name: place.name } : null;
    },
    townNear: (at) => {
      const hit = nearestTownOf(at, (candidate) => candidate.kind === 'city');
      return hit ? { x: hit.mapPixel.x, y: hit.mapPixel.y, name: hit.place?.name ?? '' } : null;
    },
  });
  const ended = quests?.endQuestsOnMovedGround?.(siteOnMovedGround) ?? [];
  if (ended.length > 0) say?.(landQuestsEndedText());
  return town;
}

/** What the player is told when a load carries them. @param {string} town */
export const landCarriedText = (town) =>
  town
    ? t('world.landCarry.town', 'The land beyond the Iliac Bay has changed since you last stood there. You wake in {town}.', { town })
    : t('world.landCarry.nearest', 'The land beyond the Iliac Bay has changed since you last stood there. You wake in the nearest town.');

/** What the player is told when a carry ends quests whose places the land moved. */
export const landQuestsEndedText = () =>
  t('world.landCarry.questsEnded', 'The land beyond the Iliac Bay has changed. Your quests whose places there are gone have ended, with no loss of standing.');
