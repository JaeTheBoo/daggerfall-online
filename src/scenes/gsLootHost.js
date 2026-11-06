// The client's half of the server's dungeon loot (game-server/src/loot.js). A game server that runs a dungeon's foes
// judges its loot too: its welcome names the dungeon, and from then the room's loot says its claims up the server's
// socket (net/gsLootLane.js). The server's `loot` frames are the room's words about each body and pile, landed as the
// room host's words are, with this player's own bonus beside them.
import { GS_FOE_OWNER, readGsLoot } from '../net/gsWire.js';
import { serveGsLoot, stopGsLoot } from '../net/gsLootLane.js';

/**
 * `modes` is the world's mode machine, whose dungeon lands the words; `send` puts a frame on the game server's socket
 * and answers whether it went.
 * @param {any} modes @param {{ send: (frame: object) => boolean, log?: (line: string) => void }} io
 */
export function createGsLootHost(modes, { send, log = console.info }) {
  /** @type {import('../net/gsLootLane.js').GsLootLane | null} */
  let lane = null;
  return {
    /** The welcome's word: the key of the dungeon whose loot the server judges, or nothing. */
    welcome(key) {
      lane = typeof key === 'string' && key ? serveGsLoot(key, send) : null;
      if (!lane) stopGsLoot();
      else log(`[gs] the server judges this dungeon's loot`);
    },
    /** One `loot` frame: this player's bonus kept for the next compose, then the room's words landed. */
    apply(frame) {
      const read = readGsLoot(frame);
      if (!lane || !read) return false;
      for (const row of read.b) lane.bonus.set(row.k, { g: row.g, pieces: row.pieces });
      if (!read.l.length) return true;
      return modes?.applyDungeonActions?.(GS_FOE_OWNER, { k: lane.key, l: read.l }) === true;
    },
    /** The socket closed or left the room. */
    stop() {
      lane = null;
      stopGsLoot();
    },
    get live() {
      return !!lane;
    },
  };
}
