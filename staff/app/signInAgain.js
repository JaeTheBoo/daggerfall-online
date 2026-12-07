// @ts-check
// Signing in again without leaving the page. When the staff session lapses (staffDoor.js onLapse), a red bar at the
// top says so, and its Refresh opens Discord's sign-in in a small window. Discord sends that window back to the staff
// page with a one-time pass. The window hands the pass to the tab that began the sign-in, which alone holds its
// verifier, over a channel only this site's own tabs hear. That tab trades it for a new session, and the page and
// every unsaved word in it stay as they were.
import { h } from './dom.js';
import { signInWordsOf } from './signInGate.js';

/** The channel a sign-in window and the tab that opened it speak on. Only this origin's tabs hear it. */
export const SIGN_IN_CHANNEL = 'dfo-staff-sign-in';
/** How long a sign-in window waits for the tab that began it to take its pass, ms. */
export const HAND_BACK_WAIT_MS = 1500;
/** The sign-in window's name and size. */
const WINDOW_NAME = 'dfo-staff-sign-in';
const WINDOW_FEATURES = 'popup,width=520,height=760';

/** What the bar says. */
export const SIGN_IN_AGAIN_WORDS = Object.freeze({
  lapsed: 'Your Discord sign-in has expired. Press Refresh to sign in again. This page stays as it is.',
  waiting: 'Sign in with Discord in the window that opened.',
  blocked: 'Your browser blocked the sign-in window. Allow pop-ups for this site, then press Refresh again.',
  done: 'Signed in again. Carry on where you were.',
  closing: 'Signed in. Close this window if it stays open.',
});

/** A channel by name, or null where the browser has none. @param {string} name */
const broadcastChannel = (name) => (typeof globalThis.BroadcastChannel === 'function' ? new globalThis.BroadcastChannel(name) : null);

/**
 * In a sign-in window: hands the pass Discord sent back to the tab that began the sign-in. Answers whether that tab
 * took it; with no taker in time the window finishes the sign-in itself, as a whole-page sign-in does.
 * @param {{ state: string, pass: string }} back
 * @param {{ channelOf?: (name: string) => any, wait?: (done: () => void, ms: number) => unknown, waitMs?: number }} [deps]
 * @returns {Promise<boolean>}
 */
export function handBack(back, { channelOf = broadcastChannel, wait = (done, ms) => setTimeout(done, ms), waitMs = HAND_BACK_WAIT_MS } = {}) {
  return new Promise((resolve) => {
    const channel = channelOf(SIGN_IN_CHANNEL);
    if (!channel) {
      resolve(false);
      return;
    }
    let ended = false;
    const end = (/** @type {boolean} */ taken) => {
      if (ended) return;
      ended = true;
      channel.close();
      resolve(taken);
    };
    channel.onmessage = (/** @type {{ data: any }} */ event) => {
      if (event.data?.kind === 'taken' && event.data.state === back.state) end(true);
    };
    channel.postMessage({ kind: 'back', state: back.state, pass: back.pass });
    wait(() => end(false), waitMs);
  });
}

/**
 * In the tab that began a sign-in: hears a sign-in window's pass for it, says it is taken, and hands it to `onBack`.
 * A pass for a sign-in another tab began is left to that tab. Answers the function that stops hearing.
 * @param {{ pendingFor: (state: unknown) => boolean, onBack: (back: { state: string, pass: string }) => void, channelOf?: (name: string) => any }} deps
 */
export function hearBack({ pendingFor, onBack, channelOf = broadcastChannel }) {
  const channel = channelOf(SIGN_IN_CHANNEL);
  if (!channel) return () => {};
  channel.onmessage = (/** @type {{ data: any }} */ event) => {
    const said = event.data;
    if (said?.kind !== 'back' || typeof said.state !== 'string' || typeof said.pass !== 'string' || !pendingFor(said.state)) return;
    channel.postMessage({ kind: 'taken', state: said.state });
    onBack({ state: said.state, pass: said.pass });
  };
  return () => channel.close();
}

/**
 * The red bar and its Refresh. `show()` puts it up, once however often the session lapses; a sign-in that lands puts
 * it away and calls `onSignedIn`.
 * @param {{
 *   staff: { begin: (where?: { goTo?: (url: string) => void }) => Promise<{ ok: boolean, error?: string }>,
 *     collect: (back: { state: string, pass: string }) => Promise<{ ok: boolean, error?: string }>, pendingFor: (state: unknown) => boolean },
 *   onSignedIn: () => void,
 *   openWindow?: (url: string, name: string, features: string) => any,
 *   channelOf?: (name: string) => any,
 * }} deps
 */
export function createSignInAgain({ staff, onSignedIn, openWindow = (url, name, features) => globalThis.open(url, name, features), channelOf = broadcastChannel }) {
  const words = h('span', { text: SIGN_IN_AGAIN_WORDS.lapsed });
  const button = h('button', { class: 'btn', type: 'button', hint: 'Opens a small Discord window to sign you in again. This page and your work stay as they are.' }, 'Refresh');
  const el = h('div', { class: 'signagain', role: 'alert', hidden: true }, words, button);
  let shown = false;
  let stopHearing = () => {};
  const say = (/** @type {string} */ text) => {
    words.textContent = text;
  };

  function show() {
    if (shown) return;
    shown = true;
    say(SIGN_IN_AGAIN_WORDS.lapsed);
    button.disabled = false;
    el.hidden = false;
  }
  function hide() {
    shown = false;
    el.hidden = true;
    stopHearing();
    stopHearing = () => {};
  }

  /** The pass a sign-in window handed back, traded for a new session. @param {{ state: string, pass: string }} back */
  async function finish(back) {
    stopHearing();
    stopHearing = () => {};
    button.disabled = true;
    const collected = await staff.collect(back);
    button.disabled = false;
    if (!collected.ok) {
      say(signInWordsOf(collected.error ?? 'offline'));
      return;
    }
    hide();
    onSignedIn();
  }

  button.addEventListener('click', async () => {
    // the window opens on the press itself, before the service is asked, so the browser lets it open
    const signInWindow = openWindow('about:blank', WINDOW_NAME, WINDOW_FEATURES);
    if (!signInWindow) {
      say(SIGN_IN_AGAIN_WORDS.blocked);
      return;
    }
    stopHearing();
    stopHearing = hearBack({ pendingFor: staff.pendingFor, onBack: finish, channelOf });
    button.disabled = true;
    const begun = await staff.begin({ goTo: (url) => signInWindow.location.replace(url) });
    // pressed again, Refresh starts a new sign-in in a new window, and the first one's pass is then nobody's
    button.disabled = false;
    if (!begun.ok) {
      signInWindow.close();
      say(signInWordsOf(begun.error ?? 'offline'));
      return;
    }
    say(SIGN_IN_AGAIN_WORDS.waiting);
  });

  return { el, show, hide, shown: () => shown };
}
