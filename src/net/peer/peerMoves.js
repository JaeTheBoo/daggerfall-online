// @ts-check
// ANOTHER PLAYER'S BODY MOVE, for their dressed sprite (player/eyeOfTheBeholder/eotbMoves.js spriteMoveOf, the law my
// own sprite takes). The pose says the run (`mv` 2), the crouch and the air (`ca`, as their own sprite chose it) and
// the climb (`cl`, `ck`); a move's clock is rebuilt as the peers' bodies rebuild it (peerClimb.js PeerClimbTrack), and
// a shimmy or a climb is the feet moving along the wall since the frame before, as the peers' climb sounds read it.
import { spriteMoveOf } from '../../player/eyeOfTheBeholder/eotbMoves.js';
import { PeerClimbTrack, PEER_CLIMB, peerMoving } from './peerClimb.js';
import { CLIMB_MOVE_KINDS } from '../wire.js';

/** Feet moved along the wall less than this between frames (m) hold still; a metre or more is a snap, no climb. */
const WALL_STILL_M = 1e-4;
const WALL_SNAP_M = 1;

/**
 * A walker's body move this frame, `{ anim, at }` or null. `held` is the walker's own record, kept across frames: its
 * move's clock and its feet on the wall last frame. `feet` where it is drawn, `nowMs` the clock.
 * @param {any} held @param {any} pose @param {number[]} feet @param {number} nowMs
 */
export function peerSpriteMove(held, pose, feet, nowMs) {
  const climbState = pose?.cl | 0, crouchAir = pose?.ca | 0;
  const track = (held.moveTrack ??= new PeerClimbTrack());
  const climbAt = track.input(pose, feet, 0, nowMs)?.move?.t ?? null;
  const onWall = climbState === PEER_CLIMB.HANG || climbState === PEER_CLIMB.FACE;
  const was = held.wallAt;
  held.wallAt = onWall && feet ? [feet[0], feet[1], feet[2]] : null;
  const dx = was && held.wallAt ? held.wallAt[0] - was[0] : 0, dz = was && held.wallAt ? held.wallAt[2] - was[2] : 0;
  const dy = was && held.wallAt && climbState === PEER_CLIMB.FACE ? held.wallAt[1] - was[1] : 0;   // along a lip, across alone
  const step = Math.hypot(dx, dy, dz);
  return spriteMoveOf({
    grounded: crouchAir < 2, crouching: crouchAir === 1, air: crouchAir >= 2 ? crouchAir - 2 : null, moving: peerMoving(pose),
    running: (pose?.mv | 0) === 2,
    climbing: onWall, hanging: climbState === PEER_CLIMB.HANG, wallMoving: step > WALL_STILL_M && step < WALL_SNAP_M,
    climbKind: climbState === PEER_CLIMB.MOVE ? CLIMB_MOVE_KINDS[(pose.ck | 0) - 1] ?? null : null, climbAt, clock: nowMs / 1000,
  });
}
