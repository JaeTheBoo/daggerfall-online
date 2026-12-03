// The client's half of the server's shots (game-server/src/shots.js). While a game server runs the dungeon's foes, a
// shot this player looses goes up as a `shot` frame: where it left, its aim, the draw, the bow and its hand. The
// server judges, flies and rolls it. The dungeon still flies its own shaft, so the arrow is seen and its blood and
// sound play on the puppet it meets, but the blow that shaft lands is the server's to say (gsFoesHost.js drops it). A
// technique's loose goes up once: a Piercing Shot names its technique, and a Volley's first shaft carries the fall.
// Where the page flies its own shafts (a cell, a building), each shaft that met a held foe goes up by itself.
import { GS_SHOT_ID_MAX, GS_SHOT_DRAW_MS_MAX } from '../net/gsWire.js';

/** @type {((shaft: any, drawMs: number, offHand: boolean) => boolean)|null} */
let door = null;

/** The game server's door for this player's shots, or null for none: it answers whether a server took the shot. */
export function setShotDoor(fn) {
  door = typeof fn === 'function' ? fn : null;
}

/**
 * A shaft this player loosed (the dungeon's missile), the bow's draw in ms, and whether it left the off hand of a pair:
 * told to the door, if one stands.
 */
export const tellPlayerShot = (shaft, drawMs, offHand = false) => (door ? door(shaft, drawMs, offHand) === true : false);

const toMm = (value) => Math.round(value * 1000) / 1000;
const toTenThousandth = (value) => Math.round(value * 10000) / 10000;

/** The falls whose shafts went up whole with their first. */
const toldFalls = new WeakSet();

/** Whether `shaft` is a Volley's after its first: the first carried the whole fall up, so this one sends nothing. */
export function carriedShaft(shaft) {
  const fall = shaft?.technique?.fall;
  if (!fall || typeof fall !== 'object') return false;
  if (toldFalls.has(fall)) return true;
  toldFalls.add(fall);
  return false;
}

/** The page's number for each Volley whose shaft met a held foe: the server holds the Volley's shafts together by it. */
const fallNumbers = new WeakMap();
let fallsTold = 0;
function fallNumber(fall) {
  if (!fallNumbers.has(fall)) fallNumbers.set(fall, (fallsTold = (fallsTold % GS_SHOT_ID_MAX) + 1));
  return fallNumbers.get(fall);
}

/**
 * A shaft's technique as the frame carries it: its id, and a Volley's fall (combat/techniques.js), or null. A
 * Volley's shaft that `met` a held foe carries no disc: it names its Volley and its own place among its shafts.
 */
function techniquePart(technique, met) {
  if (typeof technique?.id !== 'string') return null;
  const fall = technique.fall;
  if (!fall) return { i: technique.id };
  let conjured = 0;
  for (let i = 0; i < fall.n; i++) if (fall.conjured?.[i]) conjured |= 1 << i;
  if (met) return { i: technique.id, v: fallNumber(fall), k: technique.place, n: fall.n, m: conjured };
  return { i: technique.id, c: [toMm(fall.point[0]), toMm(fall.point[1]), toMm(fall.point[2])], n: fall.n, r: fall.turn, m: conjured };
}

/**
 * The `shot` frame for the missile `shaft`, loosed after a draw of `drawMs`, as the `count`th shot. `on` is the held
 * foe the page's own shaft met, by the server's number for it, where the server flies none.
 */
export function gsShotOf(shaft, drawMs, count, offHand = false, on = null) {
  const length = Math.hypot(shaft.dir[0], shaft.dir[1], shaft.dir[2]) || 1;
  const technique = techniquePart(shaft.technique, on != null);
  return {
    t: 'shot',
    n: ((count - 1) % GS_SHOT_ID_MAX) + 1,
    o: [toMm(shaft.pos[0]), toMm(shaft.pos[1]), toMm(shaft.pos[2])],
    d: [toTenThousandth(shaft.dir[0] / length), toTenThousandth(shaft.dir[1] / length), toTenThousandth(shaft.dir[2] / length)],
    dr: Math.min(GS_SHOT_DRAW_MS_MAX, Math.max(0, Math.round(Number(drawMs) || 0))),
    w: [shaft.weapon?.templateIndex ?? 0, shaft.weapon?.material ?? 0],
    ...(shaft.summoned ? { s: 1 } : {}),
    ...(offHand ? { oh: 1 } : {}),
    ...(technique ? { tc: technique } : {}),
    ...(on != null ? { on } : {}),
  };
}
