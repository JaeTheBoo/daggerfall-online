// @ts-check
// A Recall's anchor laid in a dungeon, told to the game server (`mark`). The server keeps where it believes the body
// stands at that word, with the character (game-server/src/placeCause.js mark), so a Recall back to the anchor is a
// placement it can explain however far the character went between. The page names no place: an anchor it did not
// lay where the body stands now, as a save's restored one, is never told.

/** How near the body an anchor must lie to be the one just laid here, in metres. */
export const MARK_HERE_M = 1;

/** `entity` holds the anchor (`anchorPosition`); `motor` the body, in the dungeon's own frame as the anchor is. @param {{ entity: any, motor: any }} deps */
export function createMarkTell({ entity, motor }) {
  let told = entity?.anchorPosition ?? null;
  return {
    /** Tells a new anchor once, on the shadow host's socket. @param {(frame: object) => boolean} send */
    pump(send) {
      const a = entity?.anchorPosition ?? null;
      if (a === told) return;
      const p = motor?.pos;
      const here = a?.insideDungeon === true && Array.isArray(a.local) && p && Math.hypot(a.local[0] - p[0], a.local[1] - p[1], a.local[2] - p[2]) <= MARK_HERE_M;
      if (here && !send({ t: 'mark' })) return;
      told = a;
    },
  };
}
