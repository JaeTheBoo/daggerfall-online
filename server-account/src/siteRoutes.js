// @ts-check
// The website's paths on the account service, sorted by the door each goes through.
import {
  SITE_NEWS_PATH, SITE_STATUS_PATH, SITE_CONFIG_PATH, PROOF_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH,
  PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH,
  PASSKEY_REMOVE_PATH, SESSION_CLOSE_PATH, STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_PATH, DELETE_CANCEL_PATH, BANNED_PATH, DISCORD_LINK_PATH, DISCORD_LINK_START_PATH,
  DISCORD_UNLINK_PATH, DISCORD_CALLBACK_PATH, DISCORD_LOGIN_START_PATH, SITE_HALLS_PATH, SITE_CHARACTER_PATH, SITE_CARD_PATH, PUBLIC_CHARS_PATH,
  GIFT_PATH, PUSH_PATH,
} from '../../src/net/sitePaths.js';

export { SITE_NEWS_PATH, SITE_STATUS_PATH };

/** The site's doors that take no session: each is a public read, or proven by what it carries. */
export const SITE_OPEN_ROUTES = new Set([
  SITE_NEWS_PATH, SITE_STATUS_PATH, SITE_CONFIG_PATH, PROOF_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH,
  BANNED_PATH, DISCORD_CALLBACK_PATH, DISCORD_LOGIN_START_PATH, SITE_HALLS_PATH, SITE_CHARACTER_PATH, SITE_CARD_PATH,
]);

/** The doors a banned account still opens: they are how it is heard, and how it takes its data or leaves. */
export const SITE_BANNED_ROUTES = new Set([STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_PATH, DELETE_CANCEL_PATH]);
/** Of those, the ones a frozen account opens too. A frozen account does not ask to be deleted; it may take a request back. */
export const SITE_FROZEN_PATHS = Object.freeze([STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_CANCEL_PATH]);

/** The site's doors behind a session. */
export const SITE_SESSION_ROUTES = new Set([
  DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH, PASSKEY_REMOVE_PATH, SESSION_CLOSE_PATH,
  ...SITE_BANNED_ROUTES, DISCORD_LINK_PATH, DISCORD_LINK_START_PATH, DISCORD_UNLINK_PATH, PUBLIC_CHARS_PATH, GIFT_PATH, PUSH_PATH,
]);

// The panel's doors the site's features add, and the status of each refusal word they say. They are kept here, in a
// file that imports none of the service, because the panel's own tables are built from them as the service loads.
export const APPEAL_ROUTES = Object.freeze(['/v1/staff/appeals', '/v1/staff/appeal/answer']);
export const APPEAL_STATUS = Object.freeze({ 'no-appeal': 404, 'appeal-own': 409 });
export const GIFT_ROUTES = Object.freeze(['/v1/staff/gifts', '/v1/staff/gift/make', '/v1/staff/gift/void']);
export const GIFT_STATUS = Object.freeze({ 'gifts-off': 404, 'no-gift': 404, 'gift-code': 404, 'gift-used': 409, 'gift-guest': 403 });
export const SITE_STAFF_PATHS = Object.freeze([...APPEAL_ROUTES, ...GIFT_ROUTES]);

/** The doors whose bodies carry a passkey's answer, and the most bytes one may be. */
export const SITE_BIG_ROUTES = new Set([PASSKEY_LOGIN_FINISH_PATH, PASSKEY_ADD_FINISH_PATH]);
export const SITE_BODY_MAX = 16 * 1024;

/** Every path the site adds to the service. */
export const SITE_PATHS = Object.freeze([...SITE_OPEN_ROUTES, ...SITE_SESSION_ROUTES, ...SITE_STAFF_PATHS]);
