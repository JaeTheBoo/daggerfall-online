// The account card, signed out. The game signs no one in: in the desktop app the launcher does, and on the web the
// website's account page does. That page is on this page's own origin, so it shares this page's storage, and the card
// picks the sign-in up when the player comes back (accountFlow.js pickUp).
import { t } from '../../systems/textManager.js';
import { SITE_LIVE, SITE_ORIGIN } from '../../site/siteMap.js';

/** Where the game's own pages are served while the website is not yet live. */
const GAME_SITE = 'https://daggerfalljs.dev';
/**
 * The website's account page, for the desktop app, whose own pages are not the website's. The service sends a
 * browser back from Discord to its SITE_URL, which must be this page's origin, or a link begun here comes back where
 * the player is not signed in (test/ui/enhanced/signinelsewhere.test.js pins the two, and the launcher's copy).
 */
export const ACCOUNT_PAGE = `${SITE_LIVE ? SITE_ORIGIN : GAME_SITE}/account/`;

/** Where this copy of the game signs in: the launcher in the desktop app, the website's account page elsewhere. */
export const signInHome = (shell = /** @type {any} */ (globalThis).daggerShell) => (shell ? 'launcher' : 'website');

/**
 * The account page: beside the game on the web (`../account/` from `/play/`, the same origin and storage), the site's
 * own from the desktop app, whose window hands an https address to the system browser.
 * @param {string} [hash] @param {{ href?: string, protocol?: string } | undefined} [loc] @param {any} [shell]
 */
export function accountPageUrl(
  hash = '',
  loc = globalThis.location,
  shell = /** @type {any} */ (globalThis).daggerShell,
) {
  if (!shell && /^https?:$/.test(loc?.protocol ?? '') && loc?.href) return new URL(`../account/${hash}`, loc.href).href;
  return `${ACCOUNT_PAGE}${hash}`;
}

/**
 * What the signed-out card says and offers: one line, and its acts, each opening the account page in a new window.
 * @param {'launcher' | 'website'} [home] @param {(hash: string) => string} [pageOf]
 * @returns {{ blurb: string, acts: { key: string, label: string, href: string, primary: boolean }[] }}
 */
export function signedOutCard(home = signInHome(), pageOf = accountPageUrl) {
  const create = {
    key: 'register',
    label: t('account.card.act.createAccount', 'Create account'),
    href: pageOf('#create'),
  };
  if (home === 'launcher') {
    return {
      blurb: t(
        'account.card.blurb.outApp',
        'Sign in from the launcher. Close the game and open DFO Online again to see it.',
      ),
      acts: [{ ...create, primary: true }],
    };
  }
  return {
    blurb: t(
      'account.card.blurb.outWeb',
      'Sign in on the account page. Come back here after, and the game signs in with you.',
    ),
    acts: [
      { key: 'login', label: t('account.card.act.signIn', 'Sign in'), href: pageOf(''), primary: true },
      { ...create, primary: false },
    ],
  };
}

/** Open the account page by the player's own press: a browser opens a new window only for a click. @param {string} href */
export const openAccountPage = (href) => {
  /** @type {any} */ (globalThis).open?.(href, '_blank', 'noopener');
};
