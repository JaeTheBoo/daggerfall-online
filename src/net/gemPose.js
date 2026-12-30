// @ts-check
// What a player's pose says of their special gems, for the others to draw: that they are a giant (`gi` 1), how many
// techniques of a gem they have used (`zk`), and which one the last was (`zi`, its place in the client's list from 1 on).
// All of it is only drawn: no fight is reckoned from it. Each is left out where there is nothing to say.

/** How many techniques a gem can give, beside the weapons' own. */
export const POSE_GEM_TECHNIQUES = 6;
const COUNT_MOST = 65535;

/** Whether a word of the wire is a whole number from 1 to a most. @param {any} value @param {number} most */
const isCount = (value, most) => Number.isInteger(value) && value >= 1 && value <= most;

/** The fields as the wire keeps them. A technique that no list has is none. @param {any} gi @param {any} zk @param {any} zi */
export const gemPoseOf = (gi, zk, zi) => ({
  ...(gi === 1 ? { gi: 1 } : {}),
  ...(isCount(zk, COUNT_MOST) && isCount(zi, POSE_GEM_TECHNIQUES) ? { zk, zi } : {}),
});

/** Whether two poses say something else of the gems: that goes out at once. @param {any} one @param {any} other */
export const gemPoseChanged = (one, other) => (one.gi | 0) !== (other.gi | 0) || (one.zk | 0) !== (other.zk | 0);
