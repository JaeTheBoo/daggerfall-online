// @ts-check
// What every page of the site does once it is read: speak the reader's language, fold the menu on a narrow screen,
// and offer the other languages. A page's own module calls `startSite` first and builds on what it answers.
import { appStorage } from '../systems/appStorage.js';
import { pageParam } from '../systems/pageQuery.js';
import { BASE_LOCALE } from '../systems/textManager.js';
import { shellWords } from './words/shellWords.js';
import { SITE_LOCALES, siteLocaleName } from './siteLocales.js';
import { wantedLocale, loadSiteLocale, applySiteWords, keepLocale } from './siteText.js';
import { readSession } from './account/siteSession.js';
import { followRoll } from './siteMotion.js';

/** The site's storage: the game's own, through the game's one door to it, or null where it is switched off. */
export const siteStorage = () => appStorage();

/**
 * The folded menu's manners. The menu folds and opens by its tick box with no script; this closes it once a link in
 * it is pressed, and on Escape, giving the focus back to the box.
 */
export function foldMenu(doc) {
  const check = /** @type {any} */ (doc.getElementById('bar-check'));
  if (!check) return false;
  doc.getElementById('bar-nav')?.addEventListener('click', () => {
    check.checked = false;
  });
  doc.addEventListener?.('keydown', (/** @type {any} */ event) => {
    if (event.key !== 'Escape' || !check.checked) return;
    check.checked = false;
    check.focus?.();
  });
  return true;
}

/** The bar's account link says who is signed in on this device, where somebody is. @param {any} doc @param {any} storage */
export function nameAccount(doc, storage) {
  const link = doc.querySelector('.bar-account');
  const name = readSession(storage)?.name;
  if (!link) return false;
  // the bar's own word is kept, to put back when the device signs out
  if (!link.hasAttribute('data-word')) link.setAttribute('data-word', link.textContent ?? '');
  if (typeof name !== 'string' || !name) {
    link.textContent = link.getAttribute('data-word') ?? '';
    link.removeAttribute('data-signed-in');
    return false;
  }
  link.textContent = name;
  link.setAttribute('data-signed-in', '');
  return true;
}

/** The foot's picker: English and every language offered, each under its own name. Choosing one reads the page again. */
function offerLanguages(doc, storage, code) {
  const picker = /** @type {HTMLSelectElement|null} */ (doc.getElementById('site-lang'));
  if (!picker) return;
  for (const each of [BASE_LOCALE, ...SITE_LOCALES]) {
    const option = doc.createElement('option');
    option.value = each;
    option.textContent = siteLocaleName(each) ?? each;
    option.selected = each === code;
    picker.append(option);
  }
  picker.addEventListener('change', () => {
    keepLocale(storage, picker.value);
    const next = new URL(location.href);
    next.searchParams.delete('lang');
    location.replace(next.href);
  });
}

/**
 * Start a page. `words` is the page's own words by its name (`{ home: homeWords }`); the shell's are added.
 * Answers the language now read and the words to draw anything more in.
 * @param {{ words?: Record<string, () => Record<string, string>> }} [page]
 */
export async function startSite({ words = {} } = {}) {
  const doc = document;
  const storage = siteStorage();
  const all = { shell: shellWords, ...words };
  foldMenu(doc);
  followRoll(doc, window);
  const wanted = wantedLocale({
    asked: pageParam('lang'),
    storage,
    languages: navigator.languages ?? [],
  });
  const locale = await loadSiteLocale(wanted);
  if (locale !== BASE_LOCALE) {
    applySiteWords(doc, all);
    doc.documentElement.lang = locale;
  }
  offerLanguages(doc, storage, locale);
  nameAccount(doc, storage);
  doc.documentElement.setAttribute('data-ready', '');
  return { locale, words: all, storage };
}
