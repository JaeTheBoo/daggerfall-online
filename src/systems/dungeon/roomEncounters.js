// @ts-check
// A rest's encounter that a room shares. A player who rests where another machine stands the room's foes asks that
// machine for the encounter, and it stands the foe by the asker's feet. The room's host on the relay
// (scenes/dungeonContext.js) and the game server (game-server/src/restEncounters.js) both read the ask, meter it
// and search for a spot with the code below, and carry the room's encounters on the foes frame by the cap and the
// kinds below, so the two never read an ask or a frame apart.
import { FOE_TYPE_MAX } from '../../net/wire.js';
import { PLACE_FOE_DEFAULTS, placeFoeFreely } from '../quest/sceneMount.js';

/** An asker's rest breaks once, inside this long after its ask goes, at the next hour. */
export const REST_ASK_WAIT_MS = 15000;
/** One ask a player this often. A rest breaks at its first encounter, so an honest client asks once a rest. */
export const REST_ASK_GAP_MS = 20000;
/** The widest band an ask may name. IntermittentEnemySpawn's dungeon arm is 20 (systems/encounters.js). */
export const REST_ASK_BAND_MAX = 64;
/** How far an asker's spot may sit off what the placement could have found: the ask's 0.01 rounding of the feet and
 *  the spot, and a ray's grazing, never a room's worth. */
export const REST_ASK_SPOT_SLACK = 0.05;
/** No feet or spot an honest ask names is this far out. */
export const REST_ASK_POS_MAX = 1e6;
/** The placement's tries. DFU's spawner retries every frame; a bounded loop lets a sealed room find no spot and stop. */
export const ENCOUNTER_PLACE_ATTEMPTS = 12;
/** The most of a room's encounters one foes frame carries, the standing first. A rest stands one. */
export const SHARED_FOES_MAX = 32;
/** A full frame's `xf`: every encounter of the room listed (XF_WHOLE), or every standing one, the cap having shed
 *  bodies past SHARED_FOES_MAX (XF_STANDING). An older build reads only XF_WHOLE. */
export const XF_WHOLE = 1,
  XF_STANDING = 2;

/** @param {unknown} value @returns {number[]|null} */
const point = (value) =>
  Array.isArray(value) &&
  value.length === 3 &&
  value.every((coord) => Number.isFinite(coord) && Math.abs(coord) <= REST_ASK_POS_MAX)
    ? [value[0], value[1], value[2]]
    : null;

/**
 * @typedef {{ t: number, lo: number, hi: number, v: boolean, f: number[], y: number, s: number[]|null }} RestAsk
 * A rest's ask (the act frame's `rs`): the species `t`, the band `lo`..`hi`, the sight test `v`, the asker's feet `f`
 * and yaw `y`, and the spot `s` its own placement found, or null from a client that names none.
 */

/** An ask held to what an honest rest sends, or null: the species a foe's kind, the band a rest's, the feet in reach.
 *  Whether the species is one the reader can stand is the reader's to judge: a mod may have added it.
 *  @returns {RestAsk|null} */
export function readRestAsk(/** @type {any} */ wire) {
  if (!wire || typeof wire !== 'object' || Array.isArray(wire)) return null;
  const { t: species, lo, hi } = wire;
  if (!Number.isInteger(species) || species < 0 || species > FOE_TYPE_MAX) return null;
  if (!(Number.isFinite(lo) && Number.isFinite(hi) && lo >= 0 && hi >= lo && hi <= REST_ASK_BAND_MAX)) return null;
  const feet = point(wire.f);
  if (!feet) return null;
  return { t: species, lo, hi, v: wire.v === 1, f: feet, y: Number.isFinite(wire.y) ? wire.y : 0, s: point(wire.s) };
}

/** One ask a REST_ASK_GAP_MS for each asker. Answers whether this one is due, and stamps it if so.
 *  @param {Map<unknown, number>} askedAt each asker's last ask @param {unknown} who @param {number} nowMs */
export function restAskDue(askedAt, who, nowMs) {
  if (nowMs - (askedAt.get(who) ?? -Infinity) < REST_ASK_GAP_MS) return false;
  askedAt.set(who, nowMs);
  return true;
}

/**
 * The spot an asker's placement found, stood where it holds, or null: the relay host's check. A spot is held to what
 * the placement asks of one it finds: inside the band round the feet, no wall between, a floor its separation under
 * it, open space, and out of a fire's ward. The game server reads no client's spot and searches for its own.
 * @param {number[]} spot @param {{ minDistance: number, maxDistance: number }} band @param {number[]} feet
 * @param {{ collider: any, occupied: (p: { x: number, y: number, z: number }, r: number) => boolean,
 *   warded: (p: { x: number, y: number, z: number }) => boolean }} room its walls, what stands in it, a fire's ward
 */
export function askedSpotStands(spot, { minDistance, maxDistance }, feet, { collider, occupied, warded }) {
  const rules = PLACE_FOE_DEFAULTS,
    slack = REST_ASK_SPOT_SLACK;
  const origin = [feet[0], feet[1] + 0.9, feet[2]];
  const dx = spot[0] - origin[0],
    dz = spot[2] - origin[2],
    dist = Math.hypot(dx, dz);
  if (!(dist >= minDistance - slack && dist <= maxDistance + slack) || dist < slack) return null;
  if (collider.raycastHit(origin, [dx / dist, 0, dz / dist], dist).dist < dist - slack) return null;
  const floor = collider.raycastHit(spot, [0, -1, 0], rules.maxFloorDistance).dist;
  if (!(Math.abs(floor - rules.separationDistance) <= slack)) return null;
  const stand = { x: spot[0], y: spot[1], z: spot[2] };
  if (collider.sphereOverlaps(spot, rules.overlapSphereRadius) || occupied(stand, rules.overlapSphereRadius))
    return null;
  if (warded(stand)) return null;
  return stand;
}

/**
 * The host's own search round the feet: PlaceFoeFreely over `env` (systems/quest/sceneMount.js), bounded at `tries`,
 * a spot in a fire's ward tried again. Null where none is found.
 * @param {any} env @param {any} band the arm's `{ minDistance, maxDistance, lineOfSightCheck }`
 * @param {(p: { x: number, y: number, z: number }) => boolean} warded
 */
export function encounterSpotIn(env, band, warded, tries = ENCOUNTER_PLACE_ATTEMPTS) {
  let spot = null;
  for (let i = 0; i < tries && !spot; i++) {
    spot = placeFoeFreely(env, band);
    if (spot && warded(spot)) spot = null;
  }
  return spot;
}
