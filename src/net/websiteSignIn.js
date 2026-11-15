// @ts-check
// SIGNING THIS DEVICE IN FROM THE WEBSITE. The game asks the service for a short code and shows it; its player
// approves the code on the website, where they are signed in (with a password or a passkey); the game, which has
// been asking, is handed a session of its own. No password is typed in the game, so a game that cannot hold a
// passkey - the desktop app - signs in with one all the same.
import { call } from './accountClient.js';
import { SITE_CONFIG_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH } from './sitePaths.js';
import { TERMS_URL } from './legalLaw.js';

/** Whether the service has this way of signing in on. Learned once a page; until then it is not offered. */
let offered = false;
/** Whether the service was asked already: the question goes out once a page, however often a window is drawn. */
let asked = false;
export const websiteSignInOffered = () => offered;
export const websiteSignInAsked = () => asked;
/** Tests stand fresh pages. */
export function _resetWebsiteSignInForTests() {
  offered = false;
  asked = false;
}

/** The longest this side goes on asking after one code, ms: a little past the life the service gives a code. */
export const DEVICE_ASK_MS = 11 * 60 * 1000;

/** Ask the service whether a device may be signed in from the website. @param {any} via how the service is asked */
export async function learnWebsiteSignIn(via) {
  asked = true;
  const said = await call(via, SITE_CONFIG_PATH);
  // a call that never reached the service is no answer: the next drawing of the window asks again
  if (!said.ok && (said.error === 'offline' || said.error === 'server')) asked = false;
  offered = said.ok && said.data?.device === true;
  return offered;
}

/** The website's page that approves a code, with the code filled in. The site stands beside its own Terms. @param {string} code */
export const websiteDeviceUrl = (code) => new URL(`../account/#device=${encodeURIComponent(code)}`, TERMS_URL).href;

/**
 * One sign-in from the website. `start()` answers `{ ok, code, url, expires }`; `until()` asks the service until the
 * code is approved and answers the session (`{ ok: true, data }`), or `{ ok: false, error }`: the service's own
 * refusal, `device-gone` once the code has lapsed, or `cancelled`.
 * @param {{ io: any, label?: string|null, wait?: (span: number) => Promise<void>, now?: () => number }} how
 */
export function websiteSignIn({ io: via, label = null, wait = (span) => new Promise((go) => setTimeout(go, span)), now = () => Date.now() }) {
  let held = /** @type {{ device: string, every: number, expires: number, until: number }|null} */ (null);
  let stopped = false;
  return {
    async start() {
      const said = await call(via, DEVICE_START_PATH, { label });
      if (!said.ok) return said;
      // The code's end is the service's time, and this device's clock may be far from it. The service says when the
      // code has lapsed; this side only stops asking a while after any code could have, by its own clock's count.
      held = { device: said.data.device, every: Math.max(2, Number(said.data.every) || 4), expires: Number(said.data.expires) || 0, until: now() + DEVICE_ASK_MS };
      return { ok: true, code: String(said.data.code), url: websiteDeviceUrl(String(said.data.code)), expires: held.expires };
    },
    async until() {
      while (held && !stopped) {
        await wait(held.every * 1000);
        if (stopped) break;
        if (now() >= held.until) return { ok: false, error: 'device-gone' };
        const said = await call(via, DEVICE_POLL_PATH, { device: held.device });
        if (said.ok && said.data?.secret) return { ok: true, data: said.data };
        if (!said.ok && said.error !== 'offline' && said.error !== 'server' && said.error !== 'rate') return said;
      }
      return { ok: false, error: 'cancelled' };
    },
    cancel() {
      stopped = true;
    },
  };
}
