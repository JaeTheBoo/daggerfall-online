// @ts-check
// The Halls page's entry: it asks the service once and draws each hall.
import { startSite } from '../siteShell.js';
import { hallsWords } from '../words/hallsPageWords.js';
import { siteGet, siteServiceBase } from '../siteApi.js';
import { drawHalls } from '../hallsView.js';
import { SITE_HALLS_PATH } from '../../net/sitePaths.js';
import { t } from '../../systems/textManager.js';

/** Lay the answer over the page; where the service gave none, say so. @param {any} doc @param {any} answer */
export function showHalls(doc, answer) {
  const said = doc.getElementById('halls-said');
  if (said) {
    said.hidden = answer.ok;
    said.textContent = answer.ok ? '' : t('site.halls.unread', 'The halls cannot be read right now. Try again later.');
  }
  return drawHalls(doc, doc.getElementById('halls'), answer.ok ? answer.data : {});
}

if (typeof document !== 'undefined') {
  startSite({ words: { halls: hallsWords } }).then(async ({ storage }) => {
    document.getElementById('halls-off')?.remove();
    showHalls(document, await siteGet(SITE_HALLS_PATH, { base: siteServiceBase(storage) }));
  });
}
