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
/** A rotation of `deg` about unit `axis`, rows of three (right-handed). */
function rotation(axis, deg) {
  const [x, y, z] = axis;
  const cos = Math.cos(deg * DEG),
    sin = Math.sin(deg * DEG),
    k = 1 - cos;
  return [
    cos + x * x * k,
    x * y * k - z * sin,
    x * z * k + y * sin,
    y * x * k + z * sin,
    cos + y * y * k,
    y * z * k - x * sin,
    z * x * k - y * sin,
    z * y * k + x * sin,
    cos + z * z * k,
  ];
}
/** `first` o `then`, rows of three. */
function times(first, then) {
  const out = new Array(9);
  for (let row = 0; row < 3; row++)
    for (let col = 0; col < 3; col++)
      out[row * 3 + col] =
        first[row * 3] * then[col] + first[row * 3 + 1] * then[3 + col] + first[row * 3 + 2] * then[6 + col];
  return out;
}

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
 * from bone name to its rotation, or null with no moment.
 */
export function touchTurns(moment, bearing = 0) {
  if (!moment || !TOUCH_LOWER[moment.kind]) return null;
  const { t: seconds, length } = moment;
  const e = Math.max(0, Math.min(1, seconds / EASE, (length - seconds) / EASE));
  const ease = e * e * (3 - 2 * e);
  const toward = Math.max(-TOUCH_TURN.most, Math.min(TOUCH_TURN.most, bearing / DEG));
  const lower = TOUCH_LOWER[moment.kind];
  const turns = new Map();
  let headTurn = 0;
  for (const [bone, share] of Object.entries(TOUCH_TURN.share)) {
    const z = -toward * share * ease;
    headTurn += z;
    turns.set(bone, times(rotation([0, 0, 1], z), rotation([1, 0, 0], (lower[bone] ?? 0) * ease)));
  }
  const side = rotation([0, 0, 1], headTurn);
  const across = [side[0], side[3], side[6]]; // the head's own side, turned with it
  turns.set('Ear.L', rotation(across, TOUCH_EARS[moment.kind] * ease));
  turns.set('Ear.R', rotation(across, TOUCH_EARS[moment.kind] * ease));
  if (moment.kind !== 'pet' && seconds >= CHEW.from) {
    const beat = 0.5 - 0.5 * Math.cos(2 * Math.PI * CHEW.hz * (seconds - CHEW.from));
    turns.set('Jaw', rotation(across, -(CHEW.open[0] + (CHEW.open[1] - CHEW.open[0]) * beat) * ease));
  }
  return turns;
}
