// @ts-check
// A place of the page in its game-server room's own frame, and back. A dungeon's frame is the page's. A building's stands
// at `at`. A cell of the open world is told in the world's own metres, by `to`. A body's place is a typed array, which JSON
// writes as an object, so each answer is a plain one. A leaf: it imports nothing.

/** @typedef {{ at?: number[], to?: (place: number[]) => number[] } | null | undefined} RoomFrame */

/** A place of the page in the room's frame, or null while the room has none. @param {RoomFrame} frame
 *  @param {ArrayLike<number>} place @returns {number[] | null} */
export function placeInRoom(frame, place) {
  if (frame?.to) return frame.to(Array.from(place));
  const at = frame?.at;
  return at ? Array.from(place, (value, axis) => value - at[axis]) : null;
}

/** A place of the room's frame on the page, or null while the room has none. A cell's frame is only told one way, so its
 *  place is laid off from a place known in both, such as the player's. @param {RoomFrame} frame @param {ArrayLike<number>} place
 *  @param {ArrayLike<number>} known a place of the page @returns {number[] | null} */
export function placeOnPage(frame, place, known) {
  const same = placeInRoom(frame, known);
  return same ? Array.from(place, (value, axis) => value - same[axis] + known[axis]) : null;
}
