// THE DIRECTOR: Daggerfall's dungeon populations, made to act as though they live there - without one foe more. A fight
// is heard along the maze (by the length of the walk, not through rock) and the foes it reaches come to look; a few foes
// in each block walk a round between nearby markers; foes of one kind near a foe that has seen the player join it; and a
// foe due back by the respawn law waits while a player could watch it appear. DFU's spawn band still sleeps the rest.
// Pure laws here; the dungeon engine's director part drives the motors by their own doors (walkTo, makeHostileToPlayer).
import { laneRandom, dungeonLaneSeed } from '../../world/dungeon/plan/seedLanes.js';
import { RDB_SIDE } from '../../world/rdbLayout.js';

export const DIRECTOR_PREF = 'dungeonDirector';
/** How far a fight's noise carries: the walk's length (m), and the straight line it is first asked within. */
export const NOISE_PATH_M = 24;
export const NOISE_STRAIGHT_M = 20;
/** Without a navmesh, noise carries only through open air, within this straight line (m). */
export const NOISE_OPEN_M = 12;
/** How far apart in height (m) a noise and a foe may be and still be one floor's. */
export const NOISE_FLOOR_M = 6;
/** Kin: foes of one group this near (m) a foe that has seen the player join it. */
export const KIN_M = 8;
/** Patrols: at most this many a block; a round links markers this near (m) on one floor (this much height apart). */
export const PATROLS_PER_BLOCK = 2;
export const PATROL_LINK_M = 25;
export const PATROL_FLOOR_M = 2.5;
/** A patrol walks at this share of its pace, and only within this reach of a player (m), so far floors stay asleep. */
export const PATROL_PACE = 0.5;
export const PATROL_AWAKE_M = 40;
/** A woken foe's walk ends after this long (s) if it has not arrived or met the player. */
export const WAKE_WALK_S = 20;
/** A player this near a due foe's marker (m) in its block, or this near with a clear line to it, holds the respawn. */
export const RESPAWN_WATCH_M = 40;
export const RESPAWN_SIGHT_M = 100;

const dist = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/** The laid block a point stands over (blocks have no height), or -1. */
export function blockOf(blocks, x, z) {
  for (let i = 0; i < (blocks?.length ?? 0); i++) {
    const b = blocks[i];
    if (x >= b.originX && x < b.originX + RDB_SIDE && z >= b.originZ && z < b.originZ + RDB_SIDE) return i;
  }
  return -1;
}

/** May a foe record walk a round? A hostile random-marker foe of the layout: no fixed foe, no passive or allied one,
 *  no Elite copy, no heart guardian (it holds the heart). */
export const mayPatrol = (e) =>
  !!e && e.fixed !== true && e.reaction !== 'passive' && !e.allied && !e.eliteCopy && !e.heartGuardian && !e.questSpawn;

/**
 * The rounds the dungeon's foes walk, the same on every client: in each block, at most PATROLS_PER_BLOCK of its foes
 * that may patrol, drawn on the block's own lane; each walks from its marker to up to two others within PATROL_LINK_M
 * on its floor, nearest first, and back. Answers `[{ foe, route: [[x, y, z], ...] }]`, by the records' index.
 */
export function patrolRoutes(plan, records, blocks) {
  const byBlock = new Map();
  (records ?? []).forEach((e, i) => {
    if (!mayPatrol(e)) return;
    const blockIndex = blockOf(blocks, e.x, e.z);
    if (blockIndex < 0) return;
    if (!byBlock.has(blockIndex)) byBlock.set(blockIndex, []);
    byBlock.get(blockIndex).push(i);
  });
  const out = [];
  for (const blockIndex of [...byBlock.keys()].sort((a, b) => a - b)) {
    const pool = byBlock.get(blockIndex).slice();
    const lane = laneRandom(dungeonLaneSeed(plan, 'patrol', blockIndex));
    for (let n = 0; n < PATROLS_PER_BLOCK && pool.length; n++) {
      const i = pool.splice(Math.floor(lane.next() * pool.length), 1)[0];
      const me = records[i];
      const at = [me.x, me.y, me.z];
      const links = (records ?? [])
        .map((other, j) => ({ j, o: other }))
        .filter(
          ({ j, o: other }) =>
            j !== i &&
            other &&
            Number.isFinite(other.x) &&
            !other.eliteCopy &&
            Math.abs(other.y - me.y) <= PATROL_FLOOR_M &&
            dist([other.x, other.y, other.z], at) <= PATROL_LINK_M &&
            dist([other.x, other.y, other.z], at) > 2,
        )
        .sort((a, b) => dist([a.o.x, 0, a.o.z], at) - dist([b.o.x, 0, b.o.z], at) || a.j - b.j)
        .slice(0, 2)
        .map(({ o: other }) => [other.x, other.y, other.z]);
      if (links.length) out.push({ foe: i, route: [at, ...links] });
    }
  }
  return out;
}

/** The length of a path's walk (m) through its waypoints, from `from`; Infinity for no path. */
export function walkLength(from, points) {
  if (!Array.isArray(points) || !points.length) return Infinity;
  let len = 0,
    at = from;
  for (const point of points) {
    len += Math.hypot(point[0] - at[0], point[1] - at[1], point[2] - at[2]);
    at = point;
  }
  return len;
}

/**
 * Does a noise at `source` reach a foe at `feet`? Within NOISE_STRAIGHT_M on its floor, then by the walk: `pathTo`
 * answers the waypoints from the source to the foe, or null for no path; with no navmesh at all (`pathTo` null), only
 * through open air within NOISE_OPEN_M (`openAir`).
 */
export function noiseReaches(source, feet, { pathTo = null, openAir = () => false } = {}) {
  if (Math.abs(feet[1] - source[1]) > NOISE_FLOOR_M || dist(feet, source) > NOISE_STRAIGHT_M) return false;
  if (typeof pathTo !== 'function') return dist(feet, source) <= NOISE_OPEN_M && !!openAir(source, feet);
  return walkLength(source, pathTo(source, feet)) <= NOISE_PATH_M;
}

/**
 * Does a player hold a due foe's respawn? `players` the players' feet; `sees(from, to)` a clear line between two points.
 * A player within RESPAWN_WATCH_M of the marker in its block holds it, and one within RESPAWN_SIGHT_M with a clear line.
 */
export function respawnWatched(marker, players, blocks, sees = () => false) {
  const blockIndex = blockOf(blocks, marker[0], marker[2]);
  for (const point of players ?? []) {
    const apart = point ? dist(point, marker) : Infinity;
    if (apart > RESPAWN_SIGHT_M) continue;
    if (apart <= RESPAWN_WATCH_M && blockIndex >= 0 && blockOf(blocks, point[0], point[2]) === blockIndex) return true;
    if (sees([point[0], point[1] + 1.6, point[2]], [marker[0], marker[1] + 1, marker[2]])) return true;
  }
  return false;
}
