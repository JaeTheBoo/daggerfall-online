// @ts-check
// The pace law: how fast a journey's clock may run where a character stands, on what the server itself knows. A page
// says its journey's pace beside each pose (`tv`, stepLaw.js), and the pace multiplies what the body may cover. The
// room a pose is said in bounds it: the game's top on the road and the open country, a town's on its streets, and
// none at all indoors or in a dungeon, where no journey runs. Pure: the relay and the tests run it.
import { isCellRoom } from '../wire.js';
import { isCapitalPlaceId } from '../../world/capitalLane.js';
import { STEP_PACE_MAX } from './stepLaw.js';

/** The fastest a journey's clock runs on a town's streets, and on the Imperial City's
 *  (systems/travel/townWalk.js TOWN_PACE_MAX and IMPERIAL_PACE_MAX). */
export const TOWN_PACE = 5;
export const IMPERIAL_PACE = 60;
/** The Imperial City's ordinal among the capitals: the low four bits of a capital place's map id
 *  (world/tamrielCapitals.js CAPITALS, capitalPlaceId). */
export const IMPERIAL_ORDINAL = 0;
const TOWN_ID = /^town:m(\d{1,10})(?!\d)/;

/**
 * The most a journey's pace counts for in the room `key`: STEP_PACE_MAX in a world cell, a town's pace in a town's
 * room (the Imperial City's slices their own), and 1 anywhere else. @param {unknown} key @returns {number}
 */
export function paceCapOf(key) {
  if (isCellRoom(key)) return STEP_PACE_MAX;
  const k = String(key ?? '');
  if (!k.startsWith('town:')) return 1;
  const id = Number(TOWN_ID.exec(k)?.[1] ?? 0) >>> 0;
  return isCapitalPlaceId(id) && (id & 0xf) === IMPERIAL_ORDINAL ? IMPERIAL_PACE : TOWN_PACE;
}

/** How near a body must stand to one that carries it, in metres, and the seconds of its own speed added to that: two
 *  bodies say their poses at different moments. */
export const CARRY_NEAR_M = 30;
export const CARRY_LAG_S = 0.5;
/** A carrier's pose is no older than this, it moves at least this share of the carried body's speed, and a body that
 *  was carried within this long carries nobody, so two bodies never explain each other. */
export const CARRY_FRESH_MS = 2_000;
export const CARRY_SPEED_SHARE = 0.5;
export const CARRY_ALONE_MS = 5_000;

/**
 * Whether a body `apart` metres from another, moving at `mps`, may be carried by it: a wagon's rider, a boat's
 * passenger. The other moves `carrierMps`, said its pose `age` milliseconds ago, has no step held against it, is not
 * put back, and was itself carried `rode` milliseconds ago (Infinity for never).
 * @param {{ apart: number, mps: number, carrierMps: number, age: number, held: number, pinned: boolean, rode: number }} o
 */
export const carriedBy = ({ apart, mps, carrierMps, age, held, pinned, rode }) =>
  held === 0 &&
  !pinned &&
  age >= 0 &&
  age <= CARRY_FRESH_MS &&
  rode >= CARRY_ALONE_MS &&
  carrierMps >= mps * CARRY_SPEED_SHARE &&
  apart <= CARRY_NEAR_M + mps * CARRY_LAG_S;
