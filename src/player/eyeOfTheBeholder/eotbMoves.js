// @ts-check
// WHICH OF THE BODY'S MOVES A DRESSED SPRITE SHOWS (systems/studioArt/forgeBodyMoves.js), from the body's state: my
// own from the motor's motion bag (motor.js motionBagOf), another player's from their pose. One law for both, so the
// others see the move I see. It also says where such a picture stands: a hang's hands at the lip, a climb's at the
// reach, every other on the feet. A leaf that eotbDressState.js, the peers and the pose's sender read.
import { jumpAnimState } from '../../formats/morrowind/mwFirstPerson.js';
import { PARKOUR_HANG_DROP } from '../parkour.js';
import { POSE } from '../climb/climbPose.js';
import { motionBagOf } from '../motor.js';
import { FRAME_TIME_ON_FOOT, speedMod } from './eotbBillboard.js';

/** What the body's moves read: the motion bag's fields (motor.js motionBagOf), or a peer's as their pose says them.
 *  @typedef {{ swimming?: boolean, levitating?: boolean, grounded?: boolean, crouching?: boolean, moving?: boolean,
 *    running?: boolean, velY?: number, air?: number | null, climbing?: boolean, hanging?: boolean,
 *    climbKind?: string | null, climbAt?: number | null, wallMoving?: boolean, clock?: number,
 *    rollAt?: number | null }} BodyState */

/** Metres a second either side of nought that a body in the air shows the jump's top: a third of the jump's takeoff
 *  speed (motor.js JUMP_SPEED), so the rise, the top and the fall each hold a third of a standing jump. */
export const JUMP_TOP_SPEED = 1.5;
/** The jump's frames: rising, at the top, falling. */
const JUMP_FRAMES = 3;
/** Seconds one round of the shimmy or the climb takes while the body moves on the wall: four frames at the walk's
 *  frame time (eotbBillboard.js FRAME_TIME_ON_FOOT). */
export const MOVE_LOOP_S = 1;
/** How far the hands wrapped over a lip stand above it, and over a climb's hold (m). */
const HANDS_OVER = 0.05;

/** The jump's frame for a body moving up at `velY` m/s: 0 rising, 1 at the top, 2 falling. @param {number} velY */
export const jumpFrameOf = (velY) => (velY > JUMP_TOP_SPEED ? 0 : velY < -JUMP_TOP_SPEED ? 2 : 1);

/** The run's and the crouch walk's frames (tools/sprite-forge/agility.py MOVES). */
const STRIDE_FRAMES = 4;

/** A share through a loop of MOVE_LOOP_S at `clock` seconds. @param {number | undefined} clock */
const loopAt = (clock) => (Number.isFinite(clock) ? ((/** @type {number} */ (clock) / MOVE_LOOP_S) % 1 + 1) % 1 : 0);
const clamp01 = (/** @type {any} */ value) => (Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 0);
/** Where a stride (the run, the crouch walk) is in its loop at the state's clock, its frames paced as the walk's own
 *  (eotbBillboard.js speedMod: a run halves the frame, a crouch not running takes it four times). So a weapon drawn,
 *  whose tables hold two frames, still shows all four. None without a clock: the table's frame plays it.
 *  @param {BodyState} state */
function strideAt(state) {
  if (!Number.isFinite(state.clock)) return {};
  const running = !!state.running, crouching = !!state.crouching;
  const loop = STRIDE_FRAMES * FRAME_TIME_ON_FOOT * speedMod({ running, crouching, sneaking: crouching && !running });
  return { at: (((/** @type {number} */ (state.clock) / loop) % 1) + 1) % 1 };
}

/**
 * The move a climb in flight shows, by its kind (parkour.js): a mantle and a vault on their clock `progress`; a lower is the
 * mantle played backward, down over the edge to the hang; a catch is the hang it lands in; a corner is one round of
 * the shimmy; a leap is the jump in thirds; a wall run is the climb's loop, a reach one round of it. Null for a kind
 * that has no picture.
 * @param {string} kind @param {number} progress @param {number | undefined} clock
 */
function climbMoveOf(kind, progress, clock) {
  switch (kind) {
    case 'mantle': case 'vault': return { anim: kind, at: progress };
    case 'lower': return { anim: 'mantle', at: 1 - progress };
    case 'catch': return { anim: 'hang', at: 0 };
    case 'corner': return { anim: 'shimmy', at: progress };
    case 'leap': return { anim: 'jump', at: progress };
    case 'wallrun': return { anim: 'climb', at: loopAt(clock) };
    case 'reach': return { anim: 'climb', at: progress };
    default: return null;
  }
}

/**
 * The body move a sprite shows, `{ anim, at }` (`at` its share; none plays it as the table plays its frames), or null.
 * Swimming or levitating, none. A dodge roll under way (`rollAt`, its share done), the roll. A climb in flight shows its
 * kind (climbMoveOf); a hang the hang, or the shimmy's loop while moving along the lip; a face or the classic climb, the
 * climb's loop while it moves, else its first frame. In the air off the wall the jump by `velY`, or by `air` (a peer's
 * frame). Crouched, the crouch, walking or still. Running and moving, the run, on its own clock (strideAt).
 * @param {BodyState} state @returns {{ anim: string, at?: number } | null}
 */
export function spriteMoveOf(state = {}) {
  if (state.swimming || state.levitating) return null;
  if (Number.isFinite(state.rollAt)) return { anim: 'roll', at: clamp01(/** @type {number} */ (state.rollAt)) };
  if (state.climbKind) return climbMoveOf(state.climbKind, clamp01(state.climbAt), state.clock);
  if (state.hanging) return { anim: state.wallMoving ? 'shimmy' : 'hang', at: state.wallMoving ? loopAt(state.clock) : 0 };
  if (state.climbing) return { anim: 'climb', at: state.wallMoving ? loopAt(state.clock) : 0 };
  if (jumpAnimState({ grounded: state.grounded !== false }).jump === 'inair') {
    const frame = Number.isInteger(state.air) && /** @type {number} */ (state.air) >= 0 && /** @type {number} */ (state.air) < JUMP_FRAMES ? /** @type {number} */ (state.air) : jumpFrameOf(state.velY ?? 0);
    return { anim: 'jump', at: (frame + 0.5) / JUMP_FRAMES };
  }
  if (state.crouching) return state.moving ? { anim: 'crouch_walk', ...strideAt(state) } : { anim: 'crouch_idle' };
  if (state.running && state.moving) return { anim: 'run', ...strideAt(state) };
  return null;
}

/** The pose's crouch and air (net/wire.js validPose `ca`) of `player` (the motor, read through its motion bag): 1
 *  crouched, 2 rising, 3 at the top, 4 falling; none otherwise, the wire's omission law. The climb rides the climb's own
 *  fields. @param {any} player */
export function crouchAirPoseOf(player) {
  const bag = motionBagOf(player ?? {});
  const move = spriteMoveOf(bag);
  if (move?.anim === 'crouch_idle' || move?.anim === 'crouch_walk') return { ca: 1 };
  if (move?.anim === 'jump' && !bag.climbKind) return { ca: 2 + Math.min(JUMP_FRAMES - 1, Math.floor((move.at ?? 0) * JUMP_FRAMES)) };
  return {};
}

/**
 * How far a body move's picture stands over the body's feet (m), `height` its picture's height: a hang and a shimmy
 * with the hands at the lip (the motor hangs every hold PARKOUR_HANG_DROP over the feet), a climb with them at the
 * reach the climbing body's hands rest at (climbPose.js POSE.CLIMB_HAND_UP); any other on the feet.
 * @param {string | null | undefined} move @param {number} height
 */
export function bodyMoveLift(move, height) {
  if (!(height > 0)) return 0;
  if (move === 'hang' || move === 'shimmy') return PARKOUR_HANG_DROP + HANDS_OVER - height;
  if (move === 'climb') return POSE.CLIMB_HAND_UP + HANDS_OVER - height;
  return 0;
}
