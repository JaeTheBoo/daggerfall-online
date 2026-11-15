// @ts-check
// A touch's pose on the 3D horse (horseTouch.js's moment): its neck and head turned toward the player and lowered to the
// hand, its ears forward, and while it eats its jaw chewing, eased in and out over the moment. Each is a bone turn about
// an axis of the bake's frame (+X the horse's right, +Y ahead, +Z up), at the bone's joint (world/horseModel.js
// writeHorsePalette's `turns`). The ears and the jaw turn about the head's own side, as the head has turned.

/** The head's turn toward the player: at most this many degrees, shared down the neck. */
export const TOUCH_TURN = Object.freeze({
  most: 55,
  share: Object.freeze({ NeckBase: 0.3, NeckUpper: 0.35, Head: 0.35 }),
});
/** Each moment's lowering, degrees about the side (down negative): a pet a nod into the hand, a feed the lower lip to
 *  the palm held out (the close-up's, tools/sprite-forge/fptouch.py PET_LOWER and FEED_LOWER). */
const FEED_LOWER = Object.freeze({ NeckBase: -5.3, NeckUpper: 2.3, Head: 0 });
export const TOUCH_LOWER = Object.freeze({
  pet: Object.freeze({ NeckBase: -8, Head: -6 }),
  apple: FEED_LOWER,
  oats: FEED_LOWER,
});
/** The ears forward, degrees: a little and soft for a pet, pricked for a feed. */
export const TOUCH_EARS = Object.freeze({ pet: -5, apple: -15, oats: -15 });
/** The chewing: from this second of a feed (the jaw's first close after the bite), this many chews a second, the jaw
 *  open between these degrees, as the close-up chews. */
export const CHEW = Object.freeze({ from: 1.4, hz: 1.25, open: Object.freeze([3, 9]) });
/** Seconds the pose eases in at a moment's start and out at its end. */
const EASE = 0.45;

const DEG = Math.PI / 180;
const AXIS_UP = Object.freeze([0, 0, 1]),
  SIDE = Object.freeze([1, 0, 0]);
/** The neck's bones and their shares of the turn, read once. */
const SHARES = Object.freeze(Object.entries(TOUCH_TURN.share));
/** A rotation of `deg` about unit `axis`, rows of three (right-handed), into `out`. */
function rotation(axis, deg, out = new Array(9)) {
  const x = axis[0],
    y = axis[1],
    z = axis[2];
  const cos = Math.cos(deg * DEG),
    sin = Math.sin(deg * DEG),
    k = 1 - cos;
  out[0] = cos + x * x * k;
  out[1] = x * y * k - z * sin;
  out[2] = x * z * k + y * sin;
  out[3] = y * x * k + z * sin;
  out[4] = cos + y * y * k;
  out[5] = y * z * k - x * sin;
  out[6] = z * x * k - y * sin;
  out[7] = z * y * k + x * sin;
  out[8] = cos + z * z * k;
  return out;
}
/** `first` o `then`, rows of three, into `out` (neither of them). */
function times(first, then, out = new Array(9)) {
  for (let row = 0; row < 3; row++)
    for (let col = 0; col < 3; col++)
      out[row * 3 + col] =
        first[row * 3] * then[col] + first[row * 3 + 1] * then[3 + col] + first[row * 3 + 2] * then[6 + col];
  return out;
}
/** The pose's working rows: the two turns a neck bone's is made of, the head's turn and its own side. */
const turnScratch = new Array(9),
  lowerScratch = new Array(9),
  sideScratch = new Array(9),
  across = [0, 0, 0];
/** Bone `bone`'s rotation in `turns`, its rows kept from the last pose when it has them. */
const rowsOf = (turns, bone) => {
  let rows = turns.get(bone);
  if (!rows) turns.set(bone, (rows = new Array(9)));
  return rows;
};

/** The player's bearing from a horse, radians, positive to its right: its `feet`, `forward` (x, z) and the `eye`. */
export function bearingFromHorse(feet, forward, eye) {
  if (!feet || !forward || !eye) return 0;
  const dx = eye[0] - feet[0],
    dz = eye[2] - feet[2];
  const ahead = dx * forward[0] + dz * forward[2],
    right = dx * forward[2] - dz * forward[0];
  return Math.atan2(right, ahead);
}

/**
 * The bone turns for `moment` (horseTouch.js touchMoment's `{ kind, t, length }`) with the player at `bearing`: a Map
 * from bone name to its rotation, or null with no moment. `out` takes them, its rows written over in place, so a pose
 * stepped every frame into one map makes no new rows.
 */
export function touchTurns(moment, bearing = 0, out = new Map()) {
  if (!moment || !TOUCH_LOWER[moment.kind]) return null;
  const { t: seconds, length } = moment;
  const e = Math.max(0, Math.min(1, seconds / EASE, (length - seconds) / EASE));
  const ease = e * e * (3 - 2 * e);
  const toward = Math.max(-TOUCH_TURN.most, Math.min(TOUCH_TURN.most, bearing / DEG));
  const lower = TOUCH_LOWER[moment.kind];
  let headTurn = 0;
  for (let i = 0; i < SHARES.length; i++) {
    const bone = SHARES[i][0],
      z = -toward * SHARES[i][1] * ease;
    headTurn += z;
    times(
      rotation(AXIS_UP, z, turnScratch),
      rotation(SIDE, (lower[bone] ?? 0) * ease, lowerScratch),
      rowsOf(out, bone),
    );
  }
  const side = rotation(AXIS_UP, headTurn, sideScratch);
  across[0] = side[0]; // the head's own side, turned with it
  across[1] = side[3];
  across[2] = side[6];
  rotation(across, TOUCH_EARS[moment.kind] * ease, rowsOf(out, 'Ear.L'));
  rotation(across, TOUCH_EARS[moment.kind] * ease, rowsOf(out, 'Ear.R'));
  if (moment.kind !== 'pet' && seconds >= CHEW.from) {
    const beat = 0.5 - 0.5 * Math.cos(2 * Math.PI * CHEW.hz * (seconds - CHEW.from));
    rotation(across, -(CHEW.open[0] + (CHEW.open[1] - CHEW.open[0]) * beat) * ease, rowsOf(out, 'Jaw'));
  } else out.delete('Jaw');
  return out;
}
