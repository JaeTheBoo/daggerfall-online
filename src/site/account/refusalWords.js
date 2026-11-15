// @ts-check
// What the account service's refusals mean, in the reader's language. The service answers one machine word; these
// are the sentences the game already says for the same words, read from the same catalog keys.
import { t } from '../../systems/textManager.js';
import { SITE_HANDLE_MAX, SITE_PASSWORD_MIN, SITE_PASSWORD_MAX } from './accountLaw.js';
import { SITE_REFUSAL_WORDS } from '../../net/siteRefusals.js';

const REFUSALS = /** @type {Record<string, () => string>} */ ({
  'handle-shape': () => t('account.refusal.handleShape', 'A username is one word, 3 to {max} characters, starting with a letter, and no spaces.', { max: SITE_HANDLE_MAX }),
  'handle-refused': () => t('account.refusal.handleRefused', 'That username is not allowed. Pick another.'),
  'handle-email': () => t('account.refusal.handleEmail', 'A username cannot be an email address, because other players see it. Pick another name.'),
  'handle-taken': () => t('account.refusal.handleTaken', 'Somebody already has that username. Pick another.'),
  'password-shape': () => t('account.refusal.passwordShape', 'That password cannot be used. Choose another.'),
  'password-short': () => t('account.refusal.passwordShort', 'A password is at least {min} characters.', { min: SITE_PASSWORD_MIN }),
  'password-long': () => t('account.refusal.passwordLong', 'A password is at most {max} characters.', { max: SITE_PASSWORD_MAX }),
  'already-registered': () => t('account.refusal.alreadyRegistered', 'This account already has a username.'),
  'not-registered': () => t('account.refusal.notRegistered', 'This account has no password yet.'),
  'terms-unaccepted': () => t('account.refusal.termsUnaccepted', 'Tick both boxes to agree to the Terms of Service and the Privacy Policy.'),
  'terms-stale': () => t('site.account.termsStale', 'The Terms of Service or the Privacy Policy has changed. Reload this page to read the current version, then tick the boxes again.'),
  'no-account': () => t('account.refusal.noAccount', 'That account no longer exists.'),
  'bad-login': () => t('account.refusal.badLogin', 'That username and password do not match.'),
  'bad-code': () => t('account.refusal.badCode', 'That username and recovery code do not match.'),
  'codes-moved': () => t('account.refusal.codesMoved', 'Your recovery codes changed in the meantime. Try again.'),
  rate: () => t('account.refusal.rate', 'Too many attempts. Wait a few minutes and try again.'),
  auth: () => t('account.refusal.auth', 'You have been signed out. Sign in again.'),
  queue: () => t('account.refusal.queue', 'Many players are signing in at once, so you are in line. Try again in a few seconds.'),
  'no-storage': () => t('account.refusal.noStorage', 'Cloud saves are unavailable right now. Try again later.'),
  server: () => t('account.refusal.server', 'The account service had a problem. Try again.'),
  offline: () => t('account.refusal.offline', 'Could not reach the account service. Check your connection.'),
  maintenance: () => t('site.account.maintenance', 'The servers are down for maintenance. Try again in a few minutes.'),
  mismatch: () => t('site.account.mismatch', 'The two passwords are not the same.'),
  'not-kept': () => t('site.account.notKept', 'This browser would not keep you signed in. Allow site data for this address and try again.'),
  'password-breached': () => t('account.refusal.passwordBreached', 'That password has appeared in a data breach. Choose another.'),
  ...SITE_REFUSAL_WORDS,
});

/** The time, in seconds, at or past which a ban has no end. */
export const BAN_FOR_GOOD_S = 253402300799;

/** A ban as a sentence: its end where it has one, and its reason where one was given. @param {{ until?: number, reason?: string|null }} ban @param {string} locale */
export function siteBannedText(ban, locale = 'en') {
  const asked = Number.isSafeInteger(ban?.until) && /** @type {number} */ (ban.until) > 0 ? /** @type {number} */ (ban.until) : 0;
  // a ban with no end is written as the last second a calendar holds, and is said as a ban with no end
  const until = asked >= BAN_FOR_GOOD_S ? 0 : asked;
  let day = '';
  if (until) {
    try {
      day = new Intl.DateTimeFormat(locale, { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date(until * 1000));
    } catch {
      day = new Date(until * 1000).toISOString().slice(0, 10);
    }
  }
  const said = day ? t('site.account.bannedUntil', 'This account is banned until {day}.', { day }) : t('account.refusal.banned', 'This account is banned.');
  return ban?.reason ? `${said} ${t('site.account.bannedReason', 'Reason: {reason}', { reason: ban.reason })}` : said;
}

/**
 * The sentence for a refused answer. A word this table does not hold is said as a problem at the service.
 * @param {{ error?: string, until?: number, reason?: string|null }|string} refused @param {string} [locale]
 */
export function siteRefusalText(refused, locale = 'en') {
  const error = typeof refused === 'string' ? refused : refused?.error;
  if (error === 'banned') return siteBannedText(typeof refused === 'string' ? {} : refused, locale);
  return (REFUSALS[error] ?? REFUSALS.server)();
}

/** Every refusal the site has a sentence for. */
export const REFUSAL_WORDS = Object.freeze(Object.keys(REFUSALS));
