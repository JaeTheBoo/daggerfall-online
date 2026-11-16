// @ts-check
// A BLOW ON ITS OWN CLOCK (eotbDressed.js): a person in the forge's dress swings the owner's blow for the stroke and
// the hold (tools/sprite-forge/blows.py), its frame chosen by how far the swing has run, not spread over the swing
// record's. Its frames before the landing one run up to the hit, the landing frame shows as the blow lands, and the
// follow-through and the guard come quickly after, so the body strikes when the blow does. The player's own body and
// another player's walker each pass their clip's progress and its stroke in. A leaf the body and the peers wire.
import { HIT_FRAME_MELEE, MELEE_NUM_FRAMES } from '../../characters/weaponStates.js';
import { FORGE_BLOW, blowFrameAt } from '../../systems/studioArt/forgeMoves.js';

/** A melee swing's length in the weapon's own frames: its blow lands on HIT_FRAME_MELEE of them. */
export const SWING_FRAMES = MELEE_NUM_FRAMES.StrikeDown;

/**
 * How far a melee clip's blow has run, in the weapon's frames (0 to SWING_FRAMES): the clip spans the weapon's whole
 * swing (eotbBillboard.js meleeAnimTickTime), so its share run is the swing's. Null for any other clip.
 * @param {{ table?: string, frames?: ReadonlyArray<number>, i?: number, timer?: number, interval?: number } | null | undefined} clip
 */
export function swingOf(clip) {
  const n = clip?.frames?.length ?? 0;
  if (!clip || clip.table !== 'AttackMelee' || !n || !((clip.interval ?? 0) > 0)) return null;
  const run = Math.min(n, Math.max(0, clip.i ?? 0) + Math.min(1, Math.max(0, (clip.timer ?? 0) / /** @type {number} */ (clip.interval))));
  return (SWING_FRAMES * run) / n;
}

/** A walker's melee shot (net/peer/peerRiders.js `r.shot`) and its clock, as swingOf reads a clip.
 *  @param {{ table?: string, frames?: ReadonlyArray<number>, i?: number, tick?: number } | null | undefined} shot @param {number} clock */
export const shotSwingOf = (shot, clock) => (shot ? swingOf({ table: shot.table, frames: shot.frames, i: shot.i, timer: clock, interval: shot.tick }) : null);

/**
 * The share of a blow's frames a swing `swing` frames in shows (eotbDressed.js personRecord's `at`): the landing frame
 * as the blow lands (HIT_FRAME_MELEE), the frames after it over the blow's recovery. @param {number} swing
 */
export const blowShare = (swing) => (blowFrameAt(swing, HIT_FRAME_MELEE) + 0.5) / FORGE_BLOW.frames;
