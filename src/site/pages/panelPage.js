// @ts-check
// The Discord bot's page: the site's shell around the game's panel, which signs in with Discord and draws everything
// else from the bot's answers (src/panel/panelMain.js). The panel steers by the address's hash, so the skip link takes
// the focus to it instead of naming a hash of its own.
import { startSite } from '../siteShell.js';
import { panelPageWords } from '../words/panelPageWords.js';
import { startPanel } from '../../panel/panelMain.js';

/** Take the skip link's press: the focus goes to the panel, and the address is left as it is. @param {any} doc */
export function skipToPanel(doc) {
  const skip = doc.querySelector('.skip');
  const panel = doc.getElementById('app');
  if (!skip || !panel) return false;
  skip.addEventListener('click', (/** @type {any} */ event) => {
    event.preventDefault();
    panel.focus();
  });
  return true;
}

if (typeof document !== 'undefined') {
  document.getElementById('panel-off')?.remove();
  skipToPanel(document);
  startSite({ words: { panel: panelPageWords } });
  startPanel(document.getElementById('app'));
}
