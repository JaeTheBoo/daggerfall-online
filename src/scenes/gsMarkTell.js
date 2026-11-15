// @ts-check
// A Recall's anchor laid in a dungeon or in the open country, told to the game server (`mark`). The server keeps where
// it believes the body stands at that word, with the character (game-server/src/placeCause.js mark), so a Recall back
// to the anchor is a placement it can explain however far the character went between. The page names no place: an
// anchor it did not lay where the body stands now, as a save's restored one, is never told.
import { STEP_UNITS_PER_M } from '../net/realm/stepLaw.js';
import { WORLD_CONTEXT, anchorContextOf } from '../systems/teleportAnchor.js';

/** How near the body an anchor must lie to be the one just laid here, in metres. */
export const MARK_HERE_M = 1;

/**
 * `entity` holds the anchor (`anchorPosition`); `motor` the body, in the dungeon's own frame as a dungeon's anchor is.
 * `toWorld` tells a point of the body in the map's units, as an anchor laid outdoors names its place (nativeX, nativeZ).
 * @param {{ entity: any, motor: any, toWorld?: ((p: number[]) => number[]) | null }} deps
 */
export function createMarkTell({ entity, motor, toWorld = null }) {
  let told = entity?.anchorPosition ?? null;
  return {
    /** Tells a new anchor once, on the shadow host's socket. @param {(frame: object) => boolean} send */
    pump(send) {
      const a = entity?.anchorPosition ?? null;
      if (a === told) return;
      if (here(a, motor?.pos, toWorld) && !send({ t: 'mark' })) return;
      told = a;
    },
  };
}

/** Whether anchor `a` lies at the body's feet `p`: in a dungeon by its own frame, outdoors across the map's ground. */
function here(/** @type {any} */ a, /** @type {number[] | undefined} */ p, /** @type {((p: number[]) => number[]) | null} */ toWorld) {
  if (!a || !p) return false;
  if (a.insideDungeon === true) return Array.isArray(a.local) && Math.hypot(a.local[0] - p[0], a.local[1] - p[1], a.local[2] - p[2]) <= MARK_HERE_M;
  if (anchorContextOf(a) !== WORLD_CONTEXT.Exterior || !toWorld) return false;
  const w = toWorld(p);
  return Number.isFinite(a.nativeX) && Number.isFinite(a.nativeZ) && Math.hypot(a.nativeX - w[0], a.nativeZ - w[2]) <= MARK_HERE_M * STEP_UNITS_PER_M;
}
