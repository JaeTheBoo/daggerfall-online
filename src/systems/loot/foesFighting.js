// @ts-check
// How many enemies that fight the player stand near, for the affixes that count them: Hold Fast and Outnumbered. The page
// counts through its player's door. A game server counts its own room's foes for the seat it rolls (asCrowdOf).
import { foeAlerted } from '../encounters.js';
import { playerDoor } from '../playerDoor.js';

/** The page's own count, from the scene its player stands in. @param {number} metres @returns {number} */
function foesByTheDoor(metres) {
  const door = playerDoor();
  const feet = door?.feet?.();
  if (!door || !feet) return 0;
  return door.foes().filter((foe) => {
    const at = foeAlerted(foe) ? foe.ai.feet : null;
    return !!at && Math.hypot(at[0] - feet[0], at[1] - feet[1], at[2] - feet[2]) <= metres;
  }).length;
}

let count = foesByTheDoor;
/** How many enemies that fight the player stand within `metres`. @param {number} metres @returns {number} */
export const foesFighting = (metres) => count(metres);

/**
 * Runs `fn` with another count in place: a game server's, of the foes around the seat it rolls. Answers what `fn` answers.
 * @template T @param {(metres: number) => number} counted @param {() => T} fn @returns {T}
 */
export function asCrowdOf(counted, fn) {
  const was = count;
  count = counted;
  try {
    return fn();
  } finally {
    count = was;
  }
}
