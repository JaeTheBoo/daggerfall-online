// @ts-check
// Signing in to the panel: a staff handle, its password, and this browser's key. A browser the service has not
// seen is enrolled once, with an invite an owner makes; after that the key signs each sign-in by itself.
import { make, say } from './panelDom.js';
import { refusalText } from './panelApi.js';
import { deviceKey, keysSupported } from './panelKey.js';

/**
 * Open a session for the form. Answers the service's answer, or `{ ok: false, error }` with `need-invite` when
 * this browser has no enrolled key and no invite was given, `no-keys` when the browser cannot make one.
 * `again` with an invite enrols this browser anew, for a key the service has stopped taking.
 * @param {{ api: any, store: any, subtle: SubtleCrypto, now?: () => number }} io
 * @param {{ handle: string, password: string, invite?: string, label?: string, again?: boolean }} form
 */
export async function openSession({ api, store, subtle, now }, form) {
  const handle = String(form.handle ?? '').trim();
  if (!handle || !form.password) return { ok: false, error: 'staff-login' };
  const key = deviceKey(handle, { store, subtle, now });
  const invite = String(form.invite ?? '').trim();
  // an invite typed over an enrolled key means that key is no longer taken: it is forgotten, and a new one enrolled
  if (form.again && invite) await key.forget();
  const enrolled = (await key.held()) && (await key.enrolled());
  if (!enrolled && !invite) return { ok: false, error: 'need-invite' };
  if (!(await key.held())) {
    try {
      await key.make();
    } catch {
      return { ok: false, error: 'no-keys' };
    }
  }
  const proof = await key.proof(enrolled ? 'login' : 'enroll');
  if (!proof) return { ok: false, error: 'no-keys' };
  const answer = await api.open(enrolled ? { handle, password: form.password } : { handle, password: form.password, invite, label: form.label || 'Web panel' }, proof);
  if (answer.ok) await key.markEnrolled();
  return answer;
}

const WORDS = /** @type {Record<string, string>} */ ({
  'need-invite': 'This browser is not enrolled for that handle. Ask an owner for an invite and enter it below.',
  'no-keys': 'This browser cannot make the key the panel signs with. Use a current Chrome, Edge, Firefox or Safari.',
});

/**
 * The sign-in view. `done()` is called once a session is open.
 * @param {{ api: any, store: any, subtle: SubtleCrypto }} io @param {() => void} done
 */
export function signInView(io, done) {
  const said = make('p', { class: 'said', role: 'alert' });
  const handle = make('input', { class: 'input', name: 'handle', autocomplete: 'username', autocapitalize: 'off', spellcheck: 'false', required: true });
  const password = make('input', { class: 'input', name: 'password', type: 'password', autocomplete: 'current-password', required: true });
  const invite = make('input', { class: 'input', name: 'invite', autocomplete: 'off', autocapitalize: 'characters', spellcheck: 'false' });
  const label = make('input', { class: 'input', name: 'label', autocomplete: 'off', maxlength: '64', placeholder: 'Web panel (office laptop)' });
  const enrol = make('div', { class: 'form', hidden: true },
    make('label', { class: 'field' }, make('span', null, 'Invite'), invite, make('small', null, 'An owner makes one under Team. It works once, for a day.')),
    make('label', { class: 'field' }, make('span', null, 'A name for this browser'), label));
  const button = make('button', { class: 'btn primary', type: 'submit' }, 'Sign in');
  let again = false;
  // A key an owner has forgotten never signs in again, and the service says only that the sign-in was not accepted.
  // So a refused sign-in offers the way out: enrol this browser again, with a new invite.
  const reenrol = make('button', {
    class: 'btn',
    type: 'button',
    hidden: true,
    onclick: () => {
      again = true;
      enrol.hidden = false;
      reenrol.hidden = true;
      say(said, 'Ask an owner for a new invite and enter it below. This browser\'s old key is replaced.');
    },
  }, 'Enrol this browser again');
  const form = make('form', {
    class: 'form',
    onsubmit: async (/** @type {Event} */ event) => {
      event.preventDefault();
      if (button.disabled) return;
      button.disabled = true;
      say(said, 'Signing in.');
      const answer = await openSession(io, { handle: handle.value, password: password.value, invite: invite.value, label: label.value, again });
      button.disabled = false;
      if (answer.ok) {
        password.value = '';
        invite.value = '';
        return done();
      }
      if (answer.error === 'need-invite') enrol.hidden = false;
      if (answer.error === 'staff-login' && enrol.hidden) reenrol.hidden = false;
      return say(said, WORDS[answer.error] ?? refusalText(answer), 'bad');
    },
  },
  make('label', { class: 'field' }, make('span', null, 'Staff handle'), handle),
  make('label', { class: 'field' }, make('span', null, 'Password'), password),
  enrol, make('div', { class: 'row' }, button, reenrol), said);
  keysSupported(io.subtle).then((can) => {
    if (!can) say(said, WORDS['no-keys'], 'bad');
  });
  return make('div', { class: 'card signin' },
    make('h1', null, 'Staff Panel'),
    make('p', { class: 'note' }, 'For DFO Online staff. Every act here is written to the audit log.'),
    form);
}
