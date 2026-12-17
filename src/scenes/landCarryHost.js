// @ts-check
// A load's carry onto today's land past the Bay (world/tamriel/landCarry.js), over the world's places: a place by its
// id from the registry, and the nearest town as /unstuck finds it (scenes/tamrielPlacesHost.js nearestTownOf). The
// save's quests are restored before it, so a quest whose site the land moved is ended on the live machine.
import { carryPastLand, siteOnMovedGround } from '../world/tamriel/landCarry.js';
import { LAND_LAW, landOfStamp } from '../world/tamriel/landLaw.js';
import { t } from '../systems/textManager.js';

/**
 * The town a save from an older land wakes its player in, or null where the player stays put. The save is changed in
 * place: stamped, and its records past the Bay let go. Each quest of `quests` (the restored machine) whose site stood
 * on moved ground ends quietly, and `say` tells the player once.
 * @param {any} snap
 * @param {{ worldPlaces: any, nearestTownOf: (p: { x: number, y: number }, accept?: (hit: any) => boolean) => any,
 *   quests?: { endQuestsOnMovedGround?: (moved: (site: any) => boolean) => any[] } | null, say?: ((line: string) => void) | null }} world
 */
export function landCarried(snap, { worldPlaces, nearestTownOf, quests = null, say = null }) {
  const older = !!snap && typeof snap === 'object' && landOfStamp(snap.land) !== LAND_LAW;
  const town = carryPastLand(snap, {
    placeAt: (id) => {
      const p = worldPlaces?.byMapId(id);
      return p ? { x: p.px, y: p.py, name: p.name } : null;
    },
    townNear: (at) => {
      const hit = nearestTownOf(at, (h) => h.kind === 'city');
      return hit ? { x: hit.mapPixel.x, y: hit.mapPixel.y, name: hit.place?.name ?? '' } : null;
    },
  });
  const ended = older ? (quests?.endQuestsOnMovedGround?.(siteOnMovedGround) ?? []) : [];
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
