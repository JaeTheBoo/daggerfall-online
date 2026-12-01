// The staff site's sign-in as one line in place of the page or a tab: a button that sends the browser to Discord,
// and the words for a sign-in that came back refused. The service decides who is let in; this only says what it said.
import { h } from './dom.js';

/** The words for each refusal of the staff site's sign-in. */
export const SIGN_IN_WORDS = Object.freeze({
  'discord-state': 'That sign-in ran out or was already used. Sign in again.',
  'discord-declined': 'Discord did not sign you in. Sign in again to try once more.',
  'discord-member': 'This Discord account is not on the Daggerfall Online server.',
  'discord-role': 'This Discord account has no role that opens this realm.',
  'discord-down': 'Discord did not answer. Try again in a moment.',
  'staff-login': 'No staff account signs in with this Discord account. Sign in to the game with it once first.',
  'staff-admin': 'Only an Admin or a staff role this site names can use it.',
  rate: 'Too many sign-ins from here. Wait a minute, then try again.',
  'not-found': 'This service has no staff sign-in.',
  offline: 'The account service did not answer. Try again in a moment.',
});

/** The words for a refusal, or for one this page has no words for. @param {string} error */
export const signInWordsOf = (error) => SIGN_IN_WORDS[/** @type {keyof typeof SIGN_IN_WORDS} */ (error)] ?? `The sign-in was refused (${error}). Sign in again.`;

/**
 * The line that asks a member to sign in, with the refusal of the last try first where there was one.
 * @param {{ begin: () => Promise<{ ok: boolean, error?: string }> }} staff the tab's staff door @param {string} [refused]
 */
export function signInLine(staff, refused = '') {
  const words = h('span', { text: `${refused ? signInWordsOf(refused) : 'You are not signed in to staff.'} ` });
  const button = h('button', {
    class: 'btn',
    type: 'button',
    onclick: async () => {
      button.setAttribute('disabled', '');
      const begun = await staff.begin();
      if (begun.ok) return;
      button.removeAttribute('disabled');
      words.textContent = `${signInWordsOf(begun.error ?? 'offline')} `;
    },
  }, 'Sign in with Discord');
  return h('p', { class: 'gate-line', role: 'status' }, words, button);
}
