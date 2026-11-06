// @ts-check
// The lane a game server that judges a dungeon's loot keeps open to this page. Its welcome names the dungeon (its
// foes stream's key), and from then the room's loot (scenes/roomLootHost.js) says its claims up the game server's
// socket rather than to the relay, mints no terms of its own and gives nothing back when it leaves. The server's
// roll of this player's own bonus waits here until the room's loot next composes the container.

/** @typedef {{ key: string, send: (frame: object) => boolean, bonus: Map<string, { g: number, pieces: any[] }> }} GsLootLane */

/** @type {GsLootLane | null} */
let lane = null;

/** The server judges the loot of dungeon `key`; `send` puts a frame on its socket and answers whether it went. */
export function serveGsLoot(/** @type {string} */ key, /** @type {(frame: object) => boolean} */ send) {
  lane = { key, send, bonus: new Map() };
  return lane;
}

/** The socket closed or left the room. */
export function stopGsLoot() {
  lane = null;
}

/** The lane for dungeon `key`, or null when no game server judges its loot. */
export const gsLootLane = (/** @type {string} */ key) => (lane && lane.key === key ? lane : null);
