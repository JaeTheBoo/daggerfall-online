// @ts-check
// The bounds the sign-up form checks before it asks the service. They are the service's own (net/handleShape.js,
// server-account/src/password.js), read here so a form says what is wrong without a round trip.
import { HANDLE_RE, handleLooksLikeEmail } from '../../net/handleShape.js';

/** A password's bounds, as the service holds them (server-account/src/password.js PASSWORD_MIN, PASSWORD_MAX). */
export const SITE_PASSWORD_MIN = 8;
export const SITE_PASSWORD_MAX = 200;
/** A username's longest (net/accountClient.js SITE_HANDLE_MAX). */
export const SITE_HANDLE_MAX = 24;

/** What is wrong with a username, as the service's own refusal word, or null. @param {unknown} handle */
export function handleProblem(handle) {
  const name = typeof handle === 'string' ? handle.trim() : '';
  if (handleLooksLikeEmail(name)) return 'handle-email';
  return HANDLE_RE.test(name) ? null : 'handle-shape';
}

/** What is wrong with a password, or with its second typing, as a refusal word, or null. @param {unknown} password @param {unknown} [again] */
export function passwordProblem(password, again = password) {
  const text = typeof password === 'string' ? password.normalize('NFKC') : '';
  if (text.length < SITE_PASSWORD_MIN) return 'password-short';
  if (text.length > SITE_PASSWORD_MAX) return 'password-long';
  return password === again ? null : 'mismatch';
}

/**
 * A name for this device in the account's device list: the site, the browser and the system, as far as the browser
 * says. Free text the service never trusts.
 * @param {{ userAgent?: string, userAgentData?: { platform?: string, brands?: Array<{ brand: string }> } }|null|undefined} nav
 */
export function deviceLabel(nav) {
  const agent = String(nav?.userAgent ?? '');
  const browser = /Edg\//.test(agent) ? 'Edge' : /Firefox\//.test(agent) ? 'Firefox' : /Chrome\//.test(agent) ? 'Chrome' : /Safari\//.test(agent) ? 'Safari' : '';
  const system = /Windows/.test(agent) ? 'Windows' : /Android/.test(agent) ? 'Android' : /iPhone|iPad|iPod/.test(agent) ? 'iOS' : /Mac OS X|Macintosh/.test(agent) ? 'macOS' : /Linux|X11|CrOS/.test(agent) ? 'Linux' : '';
  const parts = [browser, system].filter(Boolean).join(', ');
  return parts ? `Website (${parts})` : 'Website';
}
