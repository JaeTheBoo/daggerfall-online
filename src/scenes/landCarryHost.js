// @ts-check
// A load's carry onto today's land past the Bay (world/tamriel/landCarry.js), over the world's places: a place by its
// id from the registry, and the nearest town as /unstuck finds it (scenes/tamrielPlacesHost.js nearestTownOf).
import { carryPastLand } from '../world/tamriel/landCarry.js';
import { t } from '../systems/textManager.js';

/**
 * The town a save from an older land wakes its player in, or null where the player stays put. The save is changed in
 * place: stamped, and its records past the Bay let go.
 * @param {any} snap
 * @param {{ worldPlaces: any, nearestTownOf: (p: { x: number, y: number }, accept?: (hit: any) => boolean) => any }} world
 */
export function landCarried(snap, { worldPlaces, nearestTownOf }) {
  return carryPastLand(snap, {
    placeAt: (id) => {
      const p = worldPlaces?.byMapId(id);
      return p ? { x: p.px, y: p.py, name: p.name } : null;
    },
    townNear: (at) => {
      const hit = nearestTownOf(at, (h) => h.kind === 'city');
      return hit ? { x: hit.mapPixel.x, y: hit.mapPixel.y, name: hit.place?.name ?? '' } : null;
    },
  });
}

/** What the player is told when a load carries them. @param {string} town */
export const landCarriedText = (town) =>
  town
    ? t('world.landCarry.town', 'The land beyond the Iliac Bay has changed since you last stood there. You wake in {town}.', { town })
    : t('world.landCarry.nearest', 'The land beyond the Iliac Bay has changed since you last stood there. You wake in the nearest town.');
