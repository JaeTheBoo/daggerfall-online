// @ts-check
// THE TEST GROUND'S QUIET SCREEN. While it stands, survival (its cold, hunger and thirst, and their messages), the
// quest herald's cards and the tutorial's pages are off, so nothing speaks over the sprites. They are held for the page
// alone (uiPrefs.js setSessionPref), never written to the player's stored prefs, so no crash can leave them off.
import { setSessionPref } from '../../systems/uiPrefs.js';

/** The game's own switches the test ground turns off while it stands. */
export const QUIET_PREFS = Object.freeze({ survival: false, questHerald: false, tutorialPopups: false });

/** Turn the quiet switches off for this page; `restore` lets them go, as the page goes. @param {{ target?: any }} [doors] */
export function quietWhileHere({ target = globalThis } = {}) {
  for (const [key, value] of Object.entries(QUIET_PREFS)) setSessionPref(key, value);
  let restored = false;
  function restore() {
    if (restored) return;
    restored = true;
    for (const key of Object.keys(QUIET_PREFS)) setSessionPref(key, undefined);
  }
  target?.addEventListener?.('pagehide', restore);
  return { restore };
}
