// @ts-check
// The languages the site offers and where each one's words are kept in a build.
import { LOCALE_CATALOG } from '../systems/localeCatalog.js';

/**
 * The keys the site reads start with one of these, so a language's site words can be cut from its whole table: the
 * site's own, the game's sentences for the account service's refusals, which the Account page says too, and the
 * game's name for the Elite Breach, which the Halls page says.
 */
export const SITE_KEY_PREFIXES = Object.freeze(['site.', 'account.refusal.', 'coll.src.spire']);

/** The folder of a build that holds one small file of site words a language (`site-locale/fr.json`). */
export const SITE_LOCALE_DIR = 'site-locale';

/** The languages offered beside English: the ones whose own strings are drafted whole. */
export const SITE_LOCALES = Object.freeze(
  LOCALE_CATALOG.filter((entry) => entry.code !== 'en' && !entry.hidden && !entry.drafting).map((entry) => entry.code),
);

/** A language's own name for the picker, or null for one the site does not offer. @param {string} code */
export function siteLocaleName(code) {
  if (code === 'en') return 'English';
  return SITE_LOCALES.includes(code) ? (LOCALE_CATALOG.find((entry) => entry.code === code)?.name ?? null) : null;
}
