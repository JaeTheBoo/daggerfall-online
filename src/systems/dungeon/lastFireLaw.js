// LAST FIRE: online, a death in a dungeon wakes the player at the last of its fires they stood by, rather than outside
// the door with the dungeon respawning behind them. Standing a few seconds within reach of a lit fire makes it theirs;
// the gold penalty and the death screen are unchanged. A fire that goes out - the Abyss floods them - is no fire.
import { t } from '../textManager.js';

export const LAST_FIRE_PREF = 'dungeonLastFire';
/** How near (m) and how long (s) a player stands by a fire for it to become their last. */
export const LAST_FIRE_REACH_M = 3;
export const LAST_FIRE_HOLD_S = 4;
/** How far from the fire's heart (m) the player wakes, on the first side with floor and room. */
export const LAST_FIRE_WAKE_M = 1.6;

/** The fire a player at `feet` stands by: the index of the nearest within reach on their floor, or -1. */
export function fireAt(fires, feet) {
  let best = -1,
    bestD = Infinity;
  (fires ?? []).forEach((fire, i) => {
    if (!Array.isArray(fire) || Math.abs(fire[1] - feet[1]) > 2.5) return;
    const apart = Math.hypot(fire[0] - feet[0], fire[2] - feet[2]);
    if (apart <= LAST_FIRE_REACH_M && apart < bestD) {
      best = i;
      bestD = apart;
    }
  });
  return best;
}

/** The player's words. */
export const LAST_FIRE_TEXT = Object.freeze({
  claimed: () => t('dungeon.lastFire.claimed', 'If you fall in this dungeon, you will wake by this fire.'),
  woke: () => t('dungeon.lastFire.woke', 'You wake by the fire you last rested at.'),
});
