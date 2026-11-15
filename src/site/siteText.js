// @ts-check
// The site in the reader's language. A page arrives in English, filled at build; this puts the chosen language's
// words over it. The words are the game's own catalog (every string is a `t()` in `src/site/words/`), and each
// language's site strings are fetched as one small file.
import { askLimit } from './siteApi.js';
import {
  registerLocale,
  patchLocaleTable,
  setLocale,
  runtimeCollectionName,
  TextCollections,
  BASE_LOCALE,
} from '../systems/textManager.js';
import { LOCALE_CATALOG, localeForBrowser } from '../systems/localeCatalog.js';
import { SITE_LOCALES, SITE_LOCALE_DIR } from './siteLocales.js';

/** The attributes a page may take words into, as `data-t-<attr>`. */
export const SITE_WORD_ATTRS = Object.freeze(['content', 'aria-label', 'placeholder', 'title', 'alt', 'label']);

/** Where the site keeps the language chosen in its own picker. */
export const SITE_LANG_KEY = 'dagger.site.lang';
/** The game's own shelf of choices, read for the language picked in the game (systems/uiPrefs.js writes it). */
export const GAME_PREFS_KEY = 'dagger.ui.v1';

const offered = (/** @type {unknown} */ code) => typeof code === 'string' && (code === BASE_LOCALE || SITE_LOCALES.includes(code));

/** The language the game was set to on this device, or null. @param {any} storage */
export function gameLanguage(storage) {
  try {
    const language = JSON.parse(storage?.getItem?.(GAME_PREFS_KEY) ?? 'null')?.language;
    return typeof language === 'string' ? language : null;
  } catch {
    return null;
  }
}

/**
 * The language a visit is read in: the address's `?lang=`, then the site's own picker, then the game's choice, then
 * the browser's first language the site offers, then English.
 * `asked` is what the address said, read by its caller. @param {{ asked?: string|null, storage?: any, languages?: readonly string[] }} [from]
 */
export function wantedLocale({ asked = null, storage = null, languages = [] } = {}) {
  let kept = null;
  try {
    kept = storage?.getItem?.(SITE_LANG_KEY) ?? null;
  } catch {
    kept = null;
  }
  for (const code of [asked, kept, gameLanguage(storage)]) if (offered(code)) return /** @type {string} */ (code);
  const has = /** @type {any} */ ((/** @type {string} */ code) => SITE_LOCALES.includes(code));
  return localeForBrowser(languages, has) ?? BASE_LOCALE;
}

/** Keep the picker's choice for the next visit. @param {any} storage @param {string} code */
export function keepLocale(storage, code) {
  if (!offered(code)) return false;
  try {
    storage?.setItem?.(SITE_LANG_KEY, code);
    return true;
  } catch {
    return false;
  }
}

/** How long a page waits for its language before it reads on in English, ms. */
export const SITE_LOCALE_WAIT_MS = 6000;

/**
 * Fetch `code`'s site words and make it the language `t()` answers in. A language that will not load leaves English
 * standing, and the page is still whole.
 * @param {string} code @param {{ fetch?: typeof fetch, base?: string }} [io] @returns {Promise<string>} the language now read
 */
export async function loadSiteLocale(code, { fetch: ask = globalThis.fetch, base = '../' } = {}) {
  if (code === BASE_LOCALE || !SITE_LOCALES.includes(code)) {
    setLocale(BASE_LOCALE);
    return BASE_LOCALE;
  }
  try {
    // a language that will not come stands aside for English: no page waits on it for long
    const answer = await ask(`${base}${SITE_LOCALE_DIR}/${code}.json`, { signal: askLimit(SITE_LOCALE_WAIT_MS) });
    if (!answer.ok) throw new Error(`status ${answer.status}`);
    const table = await answer.json();
    const entry = LOCALE_CATALOG.find((item) => item.code === code);
    registerLocale({ code, name: entry?.name ?? code, englishName: entry?.englishName ?? code });
    patchLocaleTable(code, runtimeCollectionName(TextCollections.Port), Object.entries(table));
    setLocale(code);
    return code;
  } catch (err) {
    console.warn('[site] the language could not load; English stands:', err?.message ?? err);
    setLocale(BASE_LOCALE);
    return BASE_LOCALE;
  }
}

/**
 * Lay the words of the language chosen now over a page: each `data-t` element's text and each `data-t-<attr>`
 * attribute, read from `words` (a page's name to its words function).
 * @param {any} root @param {Record<string, () => Record<string, string>>} words @returns {number} how many were laid
 */
export function applySiteWords(root, words) {
  const now = /** @type {Record<string, Record<string, string>>} */ ({});
  const read = (/** @type {string} */ ref) => {
    const [page, name] = ref.split('.');
    if (!words[page]) return null;
    now[page] ??= words[page]();
    return now[page][name] ?? null;
  };
  let laid = 0;
  for (const node of root.querySelectorAll('[data-t]')) {
    const text = read(node.getAttribute('data-t') ?? '');
    if (text == null) continue;
    node.textContent = text;
    laid += 1;
  }
  for (const attr of SITE_WORD_ATTRS) {
    for (const node of root.querySelectorAll(`[data-t-${attr}]`)) {
      const text = read(node.getAttribute(`data-t-${attr}`) ?? '');
      if (text == null) continue;
      node.setAttribute(attr, text);
      laid += 1;
    }
  }
  return laid;
}
