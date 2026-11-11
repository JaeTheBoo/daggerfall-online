// @ts-check
// A STRUCK TREE SHUDDERS. Each chop that lands rocks the tree, its crown swinging back and forth across the
// striker's view and a little away from them, and settling, its root still: the renderer leans the one tree whose
// root stands at the shudder's place (renderer.setShake), its 3D model near the eye or its picture farther off, as
// the wind leans the flora. A sway straight away from the eye would barely show from where the axe is held.

/** The shudder: how far the crown leans at its first swing (a share of the tree's height), how often it swings a
 *  second, how fast it settles (seconds to a third), how long it lasts, and how much of it is away from the striker
 *  against across their view. */
export const SHAKE = Object.freeze({ lean: 0.035, hz: 2.6, settle: 0.28, s: 0.9, away: 0.5 });

/** The crown's lean `t` seconds into a shudder, a share of the tree's height: away first, then back and settling. */
export const shakeAt = (seconds) => (seconds >= 0 && seconds < SHAKE.s ? SHAKE.lean * Math.exp(-seconds / SHAKE.settle) * Math.sin(2 * Math.PI * SHAKE.hz * seconds) : 0);

/**
 * @param {{ setShake?: (v: number[]|null) => void }|null} renderer
 */
export function createTreeShake(renderer) {
  let now = /** @type {{ x: number, z: number, dx: number, dz: number, t: number, place: { entry: any, local: ArrayLike<number> } | null }|null} */ (null);
  const shake = [0, 0, 0, 0];
  return {
    /** A blow landed on the tree whose root stands at `root` (world), struck from `from` (the eye): its crown goes
     *  first to the right of the striker's view, the way the Wood-Axe's swing carries. `place` - its pixel's `entry` and
     *  the root in that pixel's frame (`local`) - keeps it on the tree as the world's origin moves under it. */
    start(root, from, place = null) {
      if (!root || !from) return;
      let dx = root[0] - from[0],
        dz = root[2] - from[2];
      const reach = Math.hypot(dx, dz);
      if (reach < 1e-6) [dx, dz] = [0, 1];
      else [dx, dz] = [dx / reach, dz / reach];
      // across the view (its right, as the eye sees it) and a little away
      const awayX = dz + dx * SHAKE.away,
        awayZ = -dx + dz * SHAKE.away,
        awayLength = Math.hypot(awayX, awayZ);
      now = { x: root[0], z: root[2], dx: awayX / awayLength, dz: awayZ / awayLength, t: 0, place };
    },
    /** Every frame: the shudder's lean handed to the renderer, none once it has settled. `translation(entry)` a pixel's
     *  translation now, or null once it is gone. */
    frame(dt, translation = null) {
      if (!now) return;
      const at = now.place && translation ? translation(now.place.entry) : null;
      if (at) {
        now.x = now.place.local[0] + at[0];
        now.z = now.place.local[2] + at[2];
      }
      now.t += Math.max(0, Number(dt) || 0);
      if (now.t >= SHAKE.s) {
        now = null;
        renderer?.setShake?.(null);
        return;
      }
      const k = shakeAt(now.t);
      shake[0] = now.x;
      shake[1] = now.z;
      shake[2] = now.dx * k;
      shake[3] = now.dz * k;
      renderer?.setShake?.(shake);
    },
    /** Whether a shudder is under way. */
    get on() {
      return !!now;
    },
  };
}
