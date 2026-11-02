// @ts-check
// The staff phone page's pure parts (staff/index.html, src/tools/staffPhone.js): the words a staff key signs, the order
// Claude's reports are read in, and the refusals in plain words. No DOM, no storage, so node tests read them directly.

/** The account service. The same Worker the game and the Staff Panel ask (src/net/accountClient.js). */
export const STAFF_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';
export const SESSION_HEADER = 'x-staff-session';
/** Reports read a page at a time; the service caps a page at 50 (server-account/src/staffClaude.js CLAUDE_PAGE). */
export const PHONE_PAGE = 50;
/** The list asks again this often while the page is open and shown. */
export const REFRESH_MS = 60_000;

/** The handle as the service folds it (server-account/src/staff.js handleLc). @param {string} h */
export const handleLc = (h) => String(h ?? '').trim().toLowerCase().slice(0, 64);

/** What a staff key signs (server-account/src/staff.js staffWords). @param {'login'|'enroll'} what @param {string} handle @param {number} ts */
export const staffWords = (what, handle, ts) => `dfo-staff:v1:${what}:${handleLc(handle)}:${ts}`;

/** The second to sign at: now, or one past the last this phone signed (the service takes each second once). @param {number} nowS @param {number} lastTs */
export const nextTs = (nowS, lastTs) => Math.max(Math.floor(nowS), (Number(lastTs) || 0) + 1);

/** @param {ArrayBuffer|Uint8Array} buf */
export const b64url = (buf) => {
  const bytes = buf instanceof Uint8Array ? buf : new Uint8Array(buf);
  let s = '';
  for (const b of bytes) s += String.fromCharCode(b);
  return globalThis.btoa(s).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
};

/** A report's risk score, 0 to 100, or null when it carries none. @param {any} s */
export const riskOf = (s) => {
  const r = s?.evidence?.risk;
  return Number.isInteger(r) && r >= 0 && r <= 100 ? r : null;
};

/** Pending first, then urgent first, then the highest risk, then the newest. A copy; the list given is left alone. @param {any[]} list */
export const reportOrder = (list) =>
  [...list].sort((a, b) => (a.status === 'pending' ? 0 : 1) - (b.status === 'pending' ? 0 : 1)
    || (a.urgency === 'urgent' ? 0 : 1) - (b.urgency === 'urgent' ? 0 : 1)
    || (riskOf(b) ?? -1) - (riskOf(a) ?? -1)
    || (b.createdAt ?? 0) - (a.createdAt ?? 0)
    || (b.id ?? 0) - (a.id ?? 0));

/** How long ago, short. @param {number} atS @param {number} nowS */
export function ago(atS, nowS) {
  const s = Math.max(0, Math.floor(nowS - atS));
  if (s < 60) return 'just now';
  if (s < 3600) return `${Math.floor(s / 60)} min ago`;
  if (s < 86400) return `${Math.floor(s / 3600)} h ago`;
  return `${Math.floor(s / 86400)} d ago`;
}

/** What Claude suggests staff do, in words. Null when it suggests only reading. @param {any} action */
export function actionWords(action) {
  if (!action || typeof action !== 'object') return null;
  if (action.act === 'mute') return `Suggests: mute ${Number(action.args?.minutes) || 30} min`;
  if (action.act === 'hold') return 'Suggests: trade hold';
  if (action.act === 'watch') return 'Suggests: watch';
  return null;
}

/** The kinds, in words. */
export const KIND_WORDS = Object.freeze({
  report: 'Chat report', 'bot-ring': 'Possible bot ring', net: 'Network burst', monster: 'Monster watch',
  dupe: 'Copies found', gains: 'Unexplained gains', hold: 'Trade hold', reactions: 'Bot check',
});

/** The refusals this page can meet, in words a staff member can act on. */
export const PHONE_WORDS = Object.freeze({
  'staff-login': 'Sign-in refused. Check the name and password. A new phone needs an invite code from your Team page. If the phone clock is more than 5 minutes off, fix it.',
  'staff-session': 'Your staff session ended. Sign in again.',
  'staff-admin': 'Your role cannot read these.',
  'staff-keys-full': 'This account already has 5 keys. Forget one on the Staff Panel first.',
  rate: 'Too many tries. Wait 15 minutes, then try again.',
  network: 'Could not reach the account service.',
  'no-crypto': 'This browser cannot make a staff key. Update Chrome, then try again.',
  'not-found': 'The account service does not have Claude reports yet.',
});

/** @param {string} code */
export const phoneWords = (code) => /** @type {Record<string, string>} */ (PHONE_WORDS)[code] ?? `The service refused (${code}).`;
