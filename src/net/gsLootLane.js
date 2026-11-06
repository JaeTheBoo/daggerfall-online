// @ts-check
// The lane a game server that judges a dungeon's loot keeps open to this page. Its welcome names the dungeon (its
// foes stream's key), and from then the room's loot (scenes/roomLootHost.js) says its claims up the game server's
// socket rather than to the relay, mints no terms of its own and gives nothing back when it leaves. The server's
// roll of this player's own bonus waits here until the room's loot next composes the container, and so do the ids
// of the pieces it granted. A new welcome opens a new lane, so what this page asked the last one is asked again.

/** The most granted pieces' ids the lane holds; the oldest goes first. */
export const GS_LOOT_UIDS_KEPT = 256;

/**
 * @typedef {{ key: string, send: (frame: object) => boolean, served: boolean,
 *   bonus: Map<string, { g: number, pieces: any[], h: string | null }>, asked: Map<string, number>, uids: Map<string, string>, fresh: Set<string> }} GsLootLane
 * `served` the server rolls this player a bonus (a seat with no realm character gets none); `asked` the generation
 * each container's bonus was last asked at; `uids` the id of each granted claim's piece; `fresh` the containers to
 * compose again, since what they show changed off the room's words.
 */
let lane = /** @type {GsLootLane | null} */ (null);

/** The server judges the loot of dungeon `key`; `send` puts a frame on its socket and answers whether it went. */
export function serveGsLoot(/** @type {string} */ key, /** @type {(frame: object) => boolean} */ send, served = true) {
  lane = { key, send, served, bonus: new Map(), asked: new Map(), uids: new Map(), fresh: new Set() };
  return lane;
}

/** A granted piece's id, held until its verdict lands. */
export function heldGsUid(/** @type {GsLootLane} */ at, /** @type {string} */ id, /** @type {string} */ uid) {
  at.uids.set(id, uid);
  while (at.uids.size > GS_LOOT_UIDS_KEPT) at.uids.delete(/** @type {string} */ (at.uids.keys().next().value));
}

/** The socket closed or left the room. */
export function stopGsLoot() {
  lane = null;
}

/** The lane for dungeon `key`, or null when no game server judges its loot. */
export const gsLootLane = (/** @type {string} */ key) => (lane && lane.key === key ? lane : null);
