// @ts-check
// The website's paths on the account service, sorted by the door each goes through.
import {
  SITE_NEWS_PATH, SITE_STATUS_PATH, SITE_CONFIG_PATH, PROOF_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH,
  PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH,
  PASSKEY_REMOVE_PATH, SESSION_CLOSE_PATH,
} from '../../src/net/sitePaths.js';

export { SITE_NEWS_PATH, SITE_STATUS_PATH };

/** The site's doors that take no session: each is a public read, or proven by what it carries. */
export const SITE_OPEN_ROUTES = new Set([
  SITE_NEWS_PATH, SITE_STATUS_PATH, SITE_CONFIG_PATH, PROOF_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH,
]);

/** The site's doors behind a session. */
export const SITE_SESSION_ROUTES = new Set([
  DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH, PASSKEY_REMOVE_PATH, SESSION_CLOSE_PATH,
]);

/** The doors whose bodies carry a passkey's answer, and the most bytes one may be. */
export const SITE_BIG_ROUTES = new Set([PASSKEY_LOGIN_FINISH_PATH, PASSKEY_ADD_FINISH_PATH]);
export const SITE_BODY_MAX = 16 * 1024;

/** Every path the site adds to the service. */
export const SITE_PATHS = Object.freeze([...SITE_OPEN_ROUTES, ...SITE_SESSION_ROUTES]);
