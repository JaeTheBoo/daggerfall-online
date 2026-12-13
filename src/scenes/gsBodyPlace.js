// @ts-check
// Where a held foe's body lies on the page, told to the game server in the `led` report. The server felled the foe
// where it last heard it stood, and a running foe or a flyer has left that place by the time the page lays its corpse.
// The server lays the body where the page says, within the foe's pace (game-server/src/ledFoes.js ledBodyLaid), so a
// take is judged from where the player sees the body.

/** How far a laid body's ground may shift on the page before its place is told again, in metres. */
export const BODY_PLACE_MOVED_M = 0.25;

/**
 * The `led` report's row for my held foe's body, or null where nothing need be told: no corpse yet, or its place
 * told already. A standing foe's shape, `[number, x, y, z, facing]`, which an older server passes by.
 * @param {number} number the foe's number among the room's encounters
 * @param {any} foe my dead held foe
 * @param {(feet: number[]) => number[] | null} inRoom a place on the page in the room's frame
 * @returns {number[] | null}
 */
export function bodyPlaceRow(number, foe, inRoom) {
  // a street's pool keeps the corpse's ground on its marker, a dungeon's on the foe (dungeonContext.js spawnCorpseNow)
  const ground = foe.corpseMarker?.pos ?? foe.corpsePos;
  const place = ground ? inRoom(ground) : null;
  if (!place) return null;
  const told = foe._gsBodyTold;
  if (told && Math.hypot(place[0] - told[0], place[1] - told[1], place[2] - told[2]) < BODY_PLACE_MOVED_M) return null;
  return [number, place[0], place[1], place[2], foe.ai?.yaw ?? 0];
}

/**
 * A body's row went to the server: its place is kept on the foe, so it is told again only when the body moves.
 * @param {any} foe @param {number[]} row the row bodyPlaceRow answered
 */
export function bodyPlaceTold(foe, row) {
  foe._gsBodyTold = row.slice(1, 4);
}
