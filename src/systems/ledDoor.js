// Where the pools that stand foes (scenes/exteriorFoes.js, scenes/cityGuards.js) meet the host of the foes the game
// server holds (scenes/gsLedHost.js). A pool says it is stepping and is answered the door to those foes, or none. So
// no scene hands a pool its door, and the host finds the pools that are stepping where the player is: a building's
// pools step only in the building, the open world's only outside.
import { isCellRoom } from '../net/wire.js';

/** A pool's own asks are numbered in a half of the ask's range (net/gsWire.js GS_STAND_NUMBER_MAX), so two pools of
 *  one room never share a number. */
export const LED_NUMBERS = 32767;
/** A foe's ask number in the encounters' pool: its place in its owner's stream, so another page finds its puppet of
 *  it by the same number. */
export const ledNumberOf = (f) => (f.seq % LED_NUMBERS) + 1;
/** A watchman's ask number: his own number in the watch's pool, in the upper half. */
export const ledWatchNumberOf = (g) => LED_NUMBERS + 1 + (g.id % LED_NUMBERS);

/** Whether the game server runs the open world's fights: false once it has said its reach stops at the doors. */
let cellsServed = true;
/** The game server's word on the open world: it runs its fights, or it does not (scenes/gsShadowHost.js). */
export const setCellsServed = (on) => {
  cellsServed = on !== false;
};
/** Whether the game server runs the foes of the dungeon the player is in: its welcome's word, since it runs only
 *  some dungeons (scenes/gsLedHost.js). */
let dungeonServed = false;
export const setDungeonServed = (on) => {
  dungeonServed = on === true;
};
/** Whether the game server holds foes in room `key`, as far as this page was told: a building's room, a cell of
 *  the open world unless the server said it runs none, and a dungeon whose welcome said it runs its foes. */
export const serverHoldsFoesIn = (key) =>
  typeof key === 'string' && (key.startsWith('interior:') || (cellsServed && isCellRoom(key)) || (dungeonServed && key.startsWith('dungeon:')));
/** The room the player's body stands in, as the game server's socket is told it, or null with no game server. */
let stoodRoom = null;
export const setStoodRoom = (room) => {
  stoodRoom = typeof room === 'string' ? room : null;
};
/** Whether the game server holds foes in the room the player stands in. */
export const serverHoldsFoesHere = () => serverHoldsFoesIn(stoodRoom);

/** The host of the held foes while one is live, or null. */
let host = null;
/** @type {Map<object, number>} each pool that stepped, and when it last did */
const stepped = new Map();

/**
 * The host of the held foes, or none.
 * @param {{ doorOf: (pool: object) => object|null }|null} live
 */
export function setLedHost(live) {
  host = live ?? null;
  if (!host) stepped.clear();
}

/** The door of the held foes where one is open, for a caller that is no pool (scenes/gsBlowHost.js), or null. */
export const ledDoor = () => host?.doorOf(null) ?? null;
/** Whether the game server holds `f`: a foe of a pool's own, or its puppet of another player's. */
export const ledHeld = (f) => ledDoor()?.held(f) === true;

/**
 * A pool's step. With a host live the pool is noted as stepping now and answered the door of the held foes, where one
 * is open to it; with none it is answered null and nothing is kept.
 * @param {object} pool the pool's own handle @param {number} [now]
 */
export function ledDoorOf(pool, now = performance.now()) {
  if (!host) return null;
  stepped.set(pool, now);
  return host.doorOf(pool);
}

/** The pools that stepped within `staleMs` of `now`: the ones standing foes where the player is. */
export function ledPools(now = performance.now(), staleMs = 1000) {
  const out = [];
  for (const [pool, at] of stepped) {
    if (now - at < staleMs) out.push(pool);
    else stepped.delete(pool);
  }
  return out;
}

/** How a pool lands a number the game server rolled on its copy of a held foe: whole. The server's doors took
 *  their share of it already, so the pool's own take none (its traits, its ward, its shield, its fighters'
 *  weighing). */
export const LED_VERDICT = Object.freeze({ whole: true, bypassShield: true });
/**
 * How a pool lands a death the server called on its copy of a held foe. The record names the seat whose blow it
 * was: this player's (`mine`) is this player's kill, another's (`byOther`) a peer's, and one it names nobody for
 * is nobody's.
 * @param {boolean} [byOther] @param {boolean} [mine]
 */
export const ledDeathBlow = (byOther = false, mine = false) => ({ bypassShield: true, fromPlayer: mine === true || byOther === true, peer: byOther === true });
