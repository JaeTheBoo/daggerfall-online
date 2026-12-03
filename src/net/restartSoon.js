// @ts-check
// A restart the realm's servers say is coming (server/src/restartNotice.js): the hub's frame `{ t: 'restart', s }`,
// `s` the seconds until it. The game's link hands it here (net/online.js); whoever saves the character listens
// (systems/online/onlineCheckpointClock.js), so the page saves at once and says so. A leaf of the text core alone.
import { t } from '../systems/textManager.js';

/** The least and the most seconds a restart is told ahead. */
export const RESTART_SECONDS_MIN = 5;
export const RESTART_SECONDS_MAX = 900;
/** Whether `s` is a count of seconds a restart may be told ahead. @param {unknown} s */
export const restartSecondsOk = (s) => Number.isSafeInteger(s) && /** @type {number} */ (s) >= RESTART_SECONDS_MIN && /** @type {number} */ (s) <= RESTART_SECONDS_MAX;
/** The line a player reads. @param {number} s */
export const restartSoonText = (s) => {
  const m = Math.max(1, Math.round(s / 60));
  return t('net.restart.soon', 'The server restarts in about {minutes, plural, one {# minute} other {# minutes}}. Your game is saved now. You can sign in again after the restart.', { minutes: m });
};

/** @type {((s: number) => void) | null} */
let heard = null;
/** Who hears a restart told: one listener, the last set; null for none. @param {((s: number) => void) | null} fn */
export const setRestartHeard = (fn) => {
  heard = typeof fn === 'function' ? fn : null;
};
/** A restart told `s` seconds ahead: handed to the listener, whose fault is never the link's. @param {number} s */
export function restartHeard(s) {
  if (!restartSecondsOk(s)) return false;
  try {
    heard?.(s);
  } catch (e) {
    console.warn('[realm] the restart word was not heard', e);
  }
  return true;
}
