// @ts-check
// What the account service's refusals mean, in the reader's language. The service answers one machine word; these
// are the sentences the game already says for the same words, read from the same catalog keys.
import { t } from '../../systems/textManager.js';
import { HANDLE_MAX_LEN, PASSWORD_MIN_LEN, PASSWORD_MAX_LEN } from './accountLaw.js';

const REFUSALS = /** @type {Record<string, () => string>} */ ({
  'handle-shape': () => t('account.refusal.handleShape', 'A username is one word, 3 to {max} characters, starting with a letter, and no spaces.', { max: HANDLE_MAX_LEN }),
  'handle-refused': () => t('account.refusal.handleRefused', 'That username is not allowed. Pick another.'),
  'handle-email': () => t('account.refusal.handleEmail', 'A username cannot be an email address, because other players see it. Pick another name.'),
  'handle-taken': () => t('account.refusal.handleTaken', 'Somebody already has that username. Pick another.'),
  'password-shape': () => t('account.refusal.passwordShape', 'That password cannot be used. Choose another.'),
  'password-short': () => t('account.refusal.passwordShort', 'A password is at least {min} characters.', { min: PASSWORD_MIN_LEN }),
  'password-long': () => t('account.refusal.passwordLong', 'A password is at most {max} characters.', { max: PASSWORD_MAX_LEN }),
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
  'password-breached': () => t('account.refusal.passwordBreached', 'That password has appeared in a data breach. Choose another.'),
  'proof-needed': () => t('site.account.proof', 'This device could not finish a check. Try again.'),
  'proof-bad': () => t('site.account.proof', 'This device could not finish a check. Try again.'),
  'proof-weak': () => t('site.account.proof', 'This device could not finish a check. Try again.'),
  'proof-spent': () => t('site.account.proof', 'This device could not finish a check. Try again.'),
  'bad-passkey': () => t('site.account.badPasskey', 'That passkey did not sign you in. Try again, or use your password.'),
  'passkey-cancelled': () => t('site.account.passkeyCancelled', 'The passkey was not used.'),
  'passkeys-off': () => t('site.account.passkeysOff', 'Passkeys are not available right now.'),
  'passkeys-full': () => t('site.account.passkeysFull', 'This account has the most passkeys it can hold. Remove one first.'),
  'passkey-taken': () => t('site.account.passkeyTaken', 'That passkey is already on an account.'),
  'device-code': () => t('site.account.deviceCodeBad', 'That code is not waiting. Check it, or get a new code on the device.'),
  'device-off': () => t('site.account.deviceOff', 'Signing in a device with a code is not available right now.'),
  'appeals-off': () => t('site.account.appealsOff', 'Appeals are not open right now. Write to support.'),
  'appeal-none': () => t('site.account.appealNone', 'Nothing stands against this account, so there is nothing to appeal.'),
  'appeal-open': () => t('site.account.appealOpen', 'Your appeal is waiting for an answer.'),
  'appeal-answered': () => t('site.account.appealAnswered', 'This decision was appealed already.'),
  'appeal-short': () => t('site.account.appealShort', 'Write a little more, so staff can understand what happened.'),
  'appeal-long': () => t('site.account.appealLong', 'That is too long. Keep it under 1,500 characters.'),
  'delete-off': () => t('site.account.deleteOff', 'Accounts cannot be deleted here right now. Write to support.'),
  'delete-guild': () => t('site.account.deleteGuild', 'You are the master of a guild with other members. Hand the guild to another member in the game first.'),
  'not-banned': () => t('site.account.notBanned', 'This account is not banned. Sign in.'),
  'gifts-off': () => t('site.account.giftsOff', 'Gift codes are not open right now.'),
  'gift-code': () => t('site.account.giftBad', 'That code is not valid. Check it and try again.'),
  'gift-used': () => t('site.account.giftUsed', 'You have already redeemed that code.'),
  'gift-guest': () => t('site.account.giftGuest', 'Register your account to redeem a code.'),
  'aurum-closed': () => t('site.account.aurumClosed', 'Aurum is not open right now.'),
  'push-denied': () => t('site.account.pushDenied', 'This browser did not allow notifications.'),
  'push-sub': () => t('site.account.pushDenied', 'This browser did not allow notifications.'),
  'no-character': () => t('site.account.noCharacter', 'That character cannot be shown.'),
  'discord-off': () => t('site.account.discordOff', 'Discord is not available here right now.'),
  'discord-failed': () => t('site.account.discordFailed', 'Discord did not finish. Try again.'),
  'discord-taken': () => t('site.account.discordTaken', 'That Discord account is linked to another player.'),
  'device-gone': () => t('site.account.discordFailed', 'Discord did not finish. Try again.'),
});

/** A ban as a sentence: its end where it has one, and its reason where one was given. @param {{ until?: number, reason?: string|null }} ban @param {string} locale */
export function bannedText(ban, locale = 'en') {
  const until = Number.isSafeInteger(ban?.until) && /** @type {number} */ (ban.until) > 0 ? /** @type {number} */ (ban.until) : 0;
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
export function refusalText(refused, locale = 'en') {
  const error = typeof refused === 'string' ? refused : refused?.error;
  if (error === 'banned') return bannedText(typeof refused === 'string' ? {} : refused, locale);
  return (REFUSALS[error] ?? REFUSALS.server)();
}

/** Every refusal the site has a sentence for. */
export const REFUSAL_WORDS = Object.freeze(Object.keys(REFUSALS));
