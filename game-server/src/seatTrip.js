// A journey a seat's page names (src/net/gsTripLaw.js `trip`): the line its body walks while an accelerated journey
// runs, for the body of a cell (fieldBody.js): its pace under GS_CELL_PACE=own, and a long placement along it as a
// step under any law. The page names no pace. The server decides it from what it holds: the ground under the body
// (journeyGround.js), the held foes alerted to the seat, which slow it as the page's governor does (travelThreat.js)
// down to the near-enemies pace its player set, and the paralysis it holds; at no more than the room's most
// (paceLaw.js paceCapOf). A step that ends off the line is the character's own. A journey ends at the page's word and
// at the seat's death, and goes with its character over a cell's edge (seatEvents.js carryOut). A fight's frame does
// not end one: the page travels on past a foe that swings at it, so a journey ended here would hold it to its own pace.
import { readGsTrip, offLineM, lineHeading, foeFloorOf, JOURNEY_LANE_M } from '../../src/net/gsTripLaw.js';
import { paceCapOf } from '../../src/net/realm/paceLaw.js';
import { threatCap } from '../../src/systems/travel/travelThreat.js';
import { SIGHT_RADIUS } from '../../src/characters/enemy/enemyMotor.js';
import { walkSpeed } from '../../src/player/motor.js';
import { liveStat } from '../../src/systems/statMods.js';
import { groundPace, onRoadAt } from './journeyGround.js';

/** Where a seat's journey is kept: on its character's carries, or on the seat where it has none. @param {any} seat */
const holderOf = (seat) => seat.events?.carry ?? seat;

/** Why a journey may not run for `seat` in `room`, or null where it may: a room with walls, a dead count. */
export function tripRefused(/** @type {any} */ room, /** @type {any} */ seat) {
  if (!room?.level?.field) return 'room';
  if (seat.vitals?.dead === true) return 'dead';
  return null;
}

/**
 * A `trip` frame from `seat`'s page: a journey named where one may run, from where the server's body stands along the
 * line named, or ended. A refusal is logged once a journey. Answers false for a frame that is no `trip`.
 * @param {any} rooms @param {any} seat @param {any} frame
 */
export function tripFrame(rooms, seat, frame) {
  const trip = readGsTrip(frame);
  if (!trip) return false;
  const h = holderOf(seat);
  const why = trip.w ? tripRefused(rooms.get(seat.roomKey), seat) : null;
  if (why && h.walkNo !== why) (seat.log ?? console.log)(`trip: ${seat.name} in ${seat.roomKey} named a journey: refused, ${why}`);
  h.walkNo = why;
  const body = seat.shadow?.anchored ? seat.shadow.motor.pos : null;
  h.walk = trip.w && !why ? { line: body ? [[body[0], body[2]], ...trip.w] : trip.w, f: trip.f } : null;
  return true;
}

/**
 * The pace a journey adds to `seat`'s step from `from` to `to` (the room's frame) in `room` at `atMs`: 1 where none
 * runs, the body is held or dead, or the step ends off the journey's line.
 * @param {any} seat @param {any} room @param {number} atMs @param {ArrayLike<number>} from @param {ArrayLike<number>} to
 */
export function tripPace(seat, room, atMs, from, to) {
  if (!onTripLine(seat, atMs, to)) return 1;
  const w = holderOf(seat).walk;
  const p = [to[0], to[2]];
  const maps = room?.level?.maps ?? null;
  const ground = Math.max(groundPace(maps, [from[0], from[2]]), groundPace(maps, p));
  return Math.max(1, Math.min(ground, foesPace(seat, room, p, w, ground), paceCapOf(seat.roomKey)));
}

/**
 * Whether `seat`'s body walks its journey at `to` (the room's frame) at `atMs`: a journey runs, the body is neither
 * held nor dead, and `to` lies within JOURNEY_LANE_M of the journey's line.
 * @param {any} seat @param {number} atMs @param {ArrayLike<number>} to @returns {boolean}
 */
export function onTripLine(seat, atMs, to) {
  const w = holderOf(seat).walk;
  if (!w || seat.vitals?.dead === true || seat.shadow?.held?.(atMs) === true) return false;
  return offLineM([to[0], to[2]], w.line) <= JOURNEY_LANE_M;
}

/**
 * The pace the held foes alerted to `seat` let its journey run at `p`: the page's governor on the server's foes, the
 * seat's own walk its pace, never under the near-enemies pace its player set. Infinity where none is near.
 * @param {any} seat @param {any} room @param {number[]} p @param {{ line: number[][], f: number }} w @param {number} want
 */
function foesPace(seat, room, p, w, want) {
  const threats = [];
  for (const f of room?.foes?.foes ?? []) {
    const ai = f?.ai;
    if (!ai?.feet || f.dead || f.target !== seat || ai.isHostile === false || !(ai.detected || ai.giveUpTimer > 0)) continue;
    threats.push({ dx: ai.feet[0] - p[0], dz: ai.feet[2] - p[1], reach: ai.sightRadius ?? SIGHT_RADIUS });
  }
  if (!threats.length) return Infinity;
  const way = lineHeading(p, w.line);
  const speed = seat.sheet?.stats?.speed != null ? liveStat(seat.sheet, 'speed') : 50;
  const { cap } = threatCap({ threats, heading: way ? { x: way[0], z: way[1] } : null, speedMps: walkSpeed(speed) });
  return Math.min(want, Math.max(cap, foeFloorOf(w.f, onRoadAt(p))));
}
