// @ts-check
// A restart the realm's servers say is coming, and then say is done (server/src/restartNotice.js). The hub's frames are
// `{ t: 'restart', s, w }`, `s` the seconds until it, and `{ t: 'restarted', w }`; `w` names what restarts. The game's
// link hands both here (net/online.js) and puts the line in the chat. Whoever saves the character listens
// (systems/online/onlineCheckpointClock.js): the page saves at once and shows the line. A leaf of the text core alone.
import { t } from '../systems/textManager.js';

/** The least and the most seconds a restart is told ahead. */
export const RESTART_SECONDS_MIN = 5;
export const RESTART_SECONDS_MAX = 900;
/** Whether `s` is a count of seconds a restart may be told ahead. @param {unknown} s */
export const restartSecondsOk = (s) => Number.isSafeInteger(s) && /** @type {number} */ (s) >= RESTART_SECONDS_MIN && /** @type {number} */ (s) <= RESTART_SECONDS_MAX;

/**
 * What restarts: the relay, the server (the game server or the account service), or both.
 * @typedef {'server' | 'relay' | 'both'} RestartWhat
 */
/** @type {readonly RestartWhat[]} */
export const RESTART_WHATS = Object.freeze(['server', 'relay', 'both']);
/** Whether `w` names what restarts. @param {unknown} w @returns {w is RestartWhat} */
export const restartWhatOk = (w) => RESTART_WHATS.includes(/** @type {RestartWhat} */ (w));
/** What a frame names, read as the server when it names nothing this build knows: a relay before `w` said none. */
const whatOf = (/** @type {unknown} */ w) => (restartWhatOk(w) ? w : 'server');

/** The line a player reads before the restart. @param {unknown} w */
export function restartSoonText(w) {
  const what = whatOf(w);
  if (what === 'relay') return t('net.restart.soonRelay', 'The Relay is being updated, there may be a disruption in service.');
  if (what === 'both') return t('net.restart.soonBoth', 'The Server and Relay are being updated, there may be a disruption in service.');
  return t('net.restart.soonServer', 'The Server is being updated, there may be a disruption in service.');
}
/** The line a player reads once the restart is done. @param {unknown} w */
export function restartDoneText(w) {
  const what = whatOf(w);
  if (what === 'relay') return t('net.restart.doneRelay', 'The Relay has been updated.');
  if (what === 'both') return t('net.restart.doneBoth', 'The Server and Relay have been updated.');
  return t('net.restart.doneServer', 'The Server has been updated.');
}

/** How long after the word ahead a page still waits for the word that the restart is done, ms. The deploy says it once
 *  every service answers again, a few minutes at most; past this the page stops waiting and says nothing. */
export const RESTART_TOLD_KEEP_MS = 30 * 60_000;

/**
 * Who hears the two words: `soon` saves and shows the line, `done` shows the line. One listener, the last set.
 * @typedef {{ soon: (s: number, w: RestartWhat) => void, done: (w: RestartWhat) => void }} RestartEars
 */
/** @type {RestartEars | null} */
let ears = null;
/** The restart this page was told ahead and not yet told done, or null. @type {{ w: RestartWhat, at: number } | null} */
let told = null;

/** @param {RestartEars | null} next */
export const setRestartHeard = (next) => {
  ears = next && typeof next.soon === 'function' && typeof next.done === 'function' ? next : null;
};
/** A listener's fault is never the link's. @param {() => void} run */
function tellEars(run) {
  try {
    run();
  } catch (e) {
    console.warn('[realm] the restart word was not heard', e);
  }
}

/**
 * A restart told `s` seconds ahead. Answers the line for the chat, or null for a frame that is no restart's.
 * @param {unknown} s @param {unknown} w @param {number} [now]
 */
export function restartHeard(s, w, now = Date.now()) {
  if (!restartSecondsOk(s)) return null;
  const what = whatOf(w);
  told = { w: what, at: now };
  tellEars(() => ears?.soon(/** @type {number} */ (s), what));
  return restartSoonText(what);
}

/**
 * The restart is done. Answers the line for the chat once, and only on a page that was told the restart ahead: the hub
 * says it again to every socket that joins for a while after, so a page that came back late still hears it, and a
 * page that opened after the restart, or already heard it, says nothing.
 * @param {unknown} w @param {number} [now]
 */
export function restartDone(w, now = Date.now()) {
  if (!restartToldAhead(now)) return null;
  const what = restartWhatOk(w) ? w : /** @type {{ w: RestartWhat }} */ (told).w;
  told = null;
  tellEars(() => ears?.done(what));
  return restartDoneText(what);
}

/** Whether this page was told a restart ahead and has not heard it done. The relay's new version, heard as its sockets
 *  come back, is then not news of its own (net/updateNotice.js): the word that the restart is done says it. */
export function restartToldAhead(now = Date.now()) {
  if (told && now - told.at > RESTART_TOLD_KEEP_MS) told = null;
  return told !== null;
}

/** The tests drive a fresh page per case. */
export function resetRestartTold() {
  told = null;
}
