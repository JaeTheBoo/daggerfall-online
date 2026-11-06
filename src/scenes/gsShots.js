// The client's half of the server's shots (game-server/src/shots.js). While a game server runs the dungeon's foes, a
// shot this player looses goes up as a `shot` frame: where it left, its aim, the draw and the bow. The server judges,
// flies and rolls it. The dungeon still flies its own shaft, so the arrow is seen and its blood and sound play on the
// puppet it meets, but the blow that shaft lands is the server's to say (gsFoesHost.js drops it).
import { GS_SHOT_ID_MAX, GS_SHOT_DRAW_MS_MAX } from '../net/gsWire.js';

/** @type {((shaft: any, drawMs: number) => boolean)|null} */
let door = null;

/** The game server's door for this player's shots, or null for none: it answers whether a server took the shot. */
export function setShotDoor(fn) {
  door = typeof fn === 'function' ? fn : null;
}

/** A shaft this player loosed (the dungeon's missile) and the bow's draw in ms: told to the door, if one stands. */
export const tellPlayerShot = (shaft, drawMs) => (door ? door(shaft, drawMs) === true : false);

const toMm = (value) => Math.round(value * 1000) / 1000;
const toTenThousandth = (value) => Math.round(value * 10000) / 10000;

/** The `shot` frame for the dungeon's missile `shaft`, loosed after a draw of `drawMs`, as the `count`th shot. */
export function gsShotOf(shaft, drawMs, count) {
  const length = Math.hypot(shaft.dir[0], shaft.dir[1], shaft.dir[2]) || 1;
  return {
    t: 'shot',
    n: ((count - 1) % GS_SHOT_ID_MAX) + 1,
    o: [toMm(shaft.pos[0]), toMm(shaft.pos[1]), toMm(shaft.pos[2])],
    d: [toTenThousandth(shaft.dir[0] / length), toTenThousandth(shaft.dir[1] / length), toTenThousandth(shaft.dir[2] / length)],
    dr: Math.min(GS_SHOT_DRAW_MS_MAX, Math.max(0, Math.round(Number(drawMs) || 0))),
    w: [shaft.weapon?.templateIndex ?? 0, shaft.weapon?.material ?? 0],
    ...(shaft.summoned ? { s: 1 } : {}),
  };
}
