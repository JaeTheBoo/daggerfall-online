// @ts-check
// The special gems of the other players near, as this player sees them: Giant Form on their bodies, and the techniques
// that a gem gives. The player's own go out on their pose (net/gemPose.js).
import { TECHNIQUES, techniqueSeconds } from '../../combat/technique/techniqueRoster.js';
import { playerDoor } from '../../systems/playerDoor.js';
import { GiantSize } from '../../systems/specialGems/giantSize.js';
import { othersEffectShown } from './peerEffects.js';

/** The techniques that a gem alone gives, in the order a pose counts them. */
export const GEM_TECHNIQUES = Object.freeze(Object.keys(TECHNIQUES).filter((id) => TECHNIQUES[id].gemOnly));
/** The most techniques counted before the count starts over. */
const COUNT_MOST = 65535;

const freshWord = () => ({ isGiant: false, count: 0, which: 0 });
/** What this player's own pose says. */
let mine = freshWord();

/** Whether this player is a giant now. @param {boolean} isGiant */
export function noteMyGiant(isGiant) {
  mine.isGiant = isGiant;
}
/** This player used a technique that a gem gave them. @param {string} id its row of the roster */
export function noteMyTechnique(id) {
  mine.count = (mine.count % COUNT_MOST) + 1;
  mine.which = GEM_TECHNIQUES.indexOf(id) + 1;
}
/** The fields that this player's pose carries now. */
export const myGemPose = () => ({
  ...(mine.isGiant ? { gi: 1 } : {}),
  ...(mine.count && mine.which ? { zk: mine.count, zi: mine.which } : {}),
});
/** Forgets what was said, for the tests. */
export const _resetPeerGemsForTests = () => (mine = freshWord());

/** How many times its size another player's body is drawn now. `body` is what its layer keeps of it from frame to frame.
 *  Nobody grows in the saddle. @param {{ giant?: GiantSize }} body @param {any} pose @param {number} dt */
export function peerGiantTimes(body, pose, dt) {
  if (!pose?.gi && !body.giant) return 1;
  return (body.giant ??= new GiantSize()).step(!!pose?.gi && !pose.rd, dt);
}

/**
 * Shows a technique that another player used since their last pose, where they stand.
 * @param {{ zk?: number, by?: { feet: ArrayLike<number>, yaw: number } }} seen what is kept of them while they are in view
 * @param {any} pose @param {ArrayLike<number>} feet where they are drawn
 */
export function showPeerTechnique(seen, pose, feet) {
  // a look that runs goes with its player
  if (seen.by) Object.assign(seen.by, { feet, yaw: pose.yaw });
  const count = pose.zk | 0;
  if (count === (seen.zk ?? 0)) return;
  seen.zk = count;
  const id = GEM_TECHNIQUES[(pose.zi | 0) - 1];
  if (!count || !id || !othersEffectShown(feet)) return;
  seen.by ??= { feet, yaw: pose.yaw };
  playerDoor()?.gemFx?.(id, { seconds: techniqueSeconds(TECHNIQUES[id]), at: feet, by: seen.by });
}
