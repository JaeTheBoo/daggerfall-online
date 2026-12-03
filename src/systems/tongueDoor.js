// @ts-check
// A held foe's first meeting with the player, where the game server rolls it (game-server/src/seatDeeds.js
// heldTongue). A held foe's brain is its page's, so only the page sees it detect the player. While the home holds every
// skill, the page tells the server of the meeting and shows the server's roll: the foe talked down or not, and the
// language's uses are the server's count. A foe the server does not hold, a room it does not run, and a home that
// holds only the five keep the page's own roll, as before (scenes/hostCombat.js tryLanguagePacification).
import { askTongue, deedServed } from './deedDoor.js';
import { serverCounts } from './practiceDoor.js';

/** @type {((ai: any) => any) | null} the held foe whose brain is `ai`, or null (scenes/gsLedHost.js) */
let heldOf = null;

/** The held foes' door, or null while the server holds none. @param {((ai: any) => any) | null} fn */
export function setTongueHeld(fn) {
  heldOf = typeof fn === 'function' ? fn : null;
}

/**
 * Whether the server takes the meeting of the foe whose brain is `ai`, in language skill `lang`. It is then asked, and
 * `shown(calmed, lang)` runs with the server's roll once it comes, for a foe still standing; a meeting the server
 * made no roll of shows nothing. @param {any} ai @param {number} lang
 * @param {(calmed: boolean, lang: number) => void} shown
 */
export function tongueServed(ai, lang, shown) {
  if (!heldOf || !serverCounts(lang) || !deedServed()) return false;
  const foe = heldOf(ai);
  if (!foe || !Number.isInteger(foe._gs)) return false;
  void askTongue(foe._gs).then((a) => {
    if (a && !foe.dead && foe.ai === ai) shown(a.ok, a.s);
  });
  return true;
}
