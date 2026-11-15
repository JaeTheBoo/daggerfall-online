// @ts-check
// The sentences for the refusals the website's doors on the account service can answer: signing in with a passkey or
// a device code, an appeal, a deletion, a gift code, Discord. The service answers one machine word; the website and
// the game both say it with these, so a word has one sentence wherever it is read.
import { t } from '../systems/textManager.js';

/** Each word's sentence, read when it is said, in the reader's language. */
export const SITE_REFUSAL_WORDS = /** @type {Readonly<Record<string, () => string>>} */ (Object.freeze({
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
  'not-muted': () => t('account.refusal.notMuted', 'That account is not muted.'),
  'gifts-off': () => t('site.account.giftsOff', 'Gift codes are not open right now.'),
  'gift-code': () => t('site.account.giftBad', 'That code is not valid. Check it and try again.'),
  'gift-used': () => t('site.account.giftUsed', 'You have already redeemed that code.'),
  'gift-guest': () => t('site.account.giftGuest', 'Register your account to redeem a code.'),
  'aurum-closed': () => t('site.account.aurumClosed', 'Aurum is not open right now.'),
  'push-denied': () => t('site.account.pushDenied', 'This browser did not allow notifications.'),
  'push-sub': () => t('site.account.pushDenied', 'This browser did not allow notifications.'),
  'push-full': () => t('account.refusal.pushFull', 'This account has notifications on the most browsers it can. Turn them off on another browser first.'),
  'no-page': () => t('site.account.noCharacter', 'That character cannot be shown.'),
  'discord-off': () => t('site.account.discordOff', 'Discord is not available here right now.'),
  'discord-failed': () => t('site.account.discordFailed', 'Discord did not finish. Try again.'),
  'discord-taken': () => t('site.account.discordTaken', 'That Discord account is linked to another player.'),
  'device-gone': () => t('site.account.deviceGone', 'That code ran out. Get a new code on the device.'),
  'no-appeal': () => t('site.account.noAppeal', 'That appeal is answered or does not exist.'),
  'appeal-own': () => t('site.account.appealOwn', 'Another staff member must uphold a decision you made.'),
  'no-gift': () => t('site.account.noGift', 'That gift code does not exist.'),
  'site-closed': () => t('site.account.siteClosed', 'This part of the website is not open right now.'),
}));
