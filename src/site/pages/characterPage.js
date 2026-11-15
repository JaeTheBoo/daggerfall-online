// @ts-check
// The Character page's entry: the character its address names, where its player chose to show it.
import { startSite } from '../siteShell.js';
import { characterWords } from '../words/characterPageWords.js';
import { shellWords } from '../words/shellWords.js';
import { siteGet, siteServiceBase } from '../siteApi.js';
import { pageCharacterLine, guildLine, pageCharacterId } from '../hallsView.js';
import { SITE_CHARACTER_PATH, SITE_CARD_PATH } from '../../net/sitePaths.js';
import { t } from '../../systems/textManager.js';

/**
 * Lay a character over the page. With none, the page says the character is not shown.
 * @param {any} doc @param {any} who the service's answer, or null @param {string} card the share card's address
 */
export function showCharacter(doc, who, card) {
  const said = doc.getElementById('character-said');
  const win = doc.getElementById('character');
  if (said) {
    said.hidden = !!who;
    said.textContent = who ? '' : t('site.character.none', 'This character is not shown. Its player can turn its page on from the Account page.');
  }
  if (!win) return false;
  win.hidden = !who;
  if (!who) return false;
  doc.getElementById('character-name').textContent = String(who.name);
  doc.getElementById('character-what').textContent = pageCharacterLine(who);
  const guild = doc.getElementById('character-guild');
  guild.textContent = guildLine(who.guild);
  guild.hidden = !who.guild;
  doc.getElementById('character-fallen').hidden = !who.fallen;
  doc.getElementById('character-card')?.setAttribute('data-card', card);
  return true;
}

if (typeof document !== 'undefined') {
  startSite({ words: { character: characterWords } }).then(async ({ storage }) => {
    const doc = document;
    doc.getElementById('character-off')?.remove();
    const id = pageCharacterId(location.search);
    const base = siteServiceBase(storage);
    const answer = id ? await siteGet(`${SITE_CHARACTER_PATH}?id=${id}`, { base }) : { ok: false };
    if (showCharacter(doc, answer.ok ? answer.data : null, `${base}${SITE_CARD_PATH}?id=${id}`)) doc.title = `${answer.data.name} - ${shellWords().brand}`;
    doc.getElementById('character-card')?.addEventListener('click', (event) => {
      const card = /** @type {any} */ (event.currentTarget)?.getAttribute('data-card');
      if (card?.startsWith(`${base}${SITE_CARD_PATH}?id=`)) window.open(card, '_blank', 'noopener');
    });
    doc.getElementById('character-copy')?.addEventListener('click', async () => {
      await navigator.clipboard?.writeText(location.href);
      const copied = doc.getElementById('character-copied');
      if (copied) copied.textContent = t('site.character.copied', 'The link is copied.');
    });
  });
}
