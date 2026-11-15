// @ts-check
// Signing in to the panel: a staff handle, its password, and this browser's key. A browser the service has not
// seen is enrolled once, with an invite an owner makes; after that the key signs each sign-in by itself.
import { make, say } from './panelDom.js';
import { refusalText } from './panelApi.js';
import { deviceKey, keysSupported } from './panelKey.js';

/**
 * The refusals after which enrolling again is offered. `staff-key` is the service's word for a key an owner has
 * forgotten, said to the browser that holds it. `staff-login` is every other refused sign-in: a wrong password most
 * often, and also a key the service does not hold though this browser's record says it is enrolled. Enrolling again
 * makes its key beside the old one, so the offer costs nothing where the password was the fault.
 */
export const ENROL_AGAIN_AFTER = Object.freeze(['staff-key', 'staff-login']);

/**
 * Open a session for the form, in one request. Answers the service's answer, or `{ ok: false, error }` with
 * `need-invite` when this browser has no enrolled key and no invite was given, `no-keys` when the browser cannot
 * make one. `again` with an invite enrols this browser anew, for a key the service has stopped taking: the new key
 * is made beside the old one, which is replaced only once the service has taken the new.
 * @param {{ api: any, store: any, subtle: SubtleCrypto, now?: () => number }} io
 * @param {{ handle: string, password: string, invite?: string, label?: string, again?: boolean }} form
 */
export async function openSession({ api, store, subtle, now }, form) {
  const handle = String(form.handle ?? '').trim();
  if (!handle || !form.password) return { ok: false, error: 'staff-login' };
  const invite = String(form.invite ?? '').trim();
  const anew = !!form.again && !!invite;
  const key = deviceKey(handle, { store, subtle, now, spare: anew });
  const enrolled = !anew && (await key.held()) && (await key.enrolled());
  if (!enrolled && !invite) return { ok: false, error: 'need-invite' };
  if (!(await key.held())) {
    try {
      await key.make();
    } catch {
      return { ok: false, error: 'no-keys' };
    }
  }
  // A key not known to be enrolled goes to the enrol door. An enrolment whose answer never came may have been made
  // all the same: the service then holds the key, and signs it in at that door itself, so no second request follows.
  const proof = await key.proof(enrolled ? 'login' : 'enroll');
  if (!proof) return { ok: false, error: 'no-keys' };
  const answer = await api.open(enrolled ? { handle, password: form.password } : { handle, password: form.password, invite, label: form.label || 'Web panel' }, proof);
  if (answer.ok) await (anew ? key.replaceOwn(proof.ts, proof.pub) : key.markEnrolled(proof.ts, proof.pub));
  // `key-taken` is the enrol door's word for a key it knows and will never enrol: one an owner forgot after an
  // enrolment whose answer was lost. Kept, it would be refused with every invite. So it is forgotten, and the next
  // try makes a new one. The invite was not spent.
  else if (!enrolled && answer.error === 'key-taken') await key.forget(proof.pub);
  return answer;
}

const WORDS = /** @type {Record<string, string>} */ ({
  'need-invite': 'This browser is not enrolled for that handle. Ask an owner for an invite and enter it below.',
  'key-taken': 'The service no longer takes the key this browser made, so it is forgotten. Sign in again with the same invite: a new key is made.',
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
  // A key the service does not take never signs in again. So a refusal that may mean the key offers the way out:
  // enrol this browser again, with a new invite. The old key stays until the service has taken the new one.
  const reenrol = make('button', {
    class: 'btn',
    type: 'button',
    hidden: true,
    onclick: () => {
      again = true;
      enrol.hidden = false;
      reenrol.hidden = true;
      say(said, 'Only where the service no longer takes this browser\'s key: ask an owner for a new invite and enter it below. The old key is kept until the new one is accepted.');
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
      // offered whether or not the invite box shows: an invite typed there alone still signs with the old key
      if (ENROL_AGAIN_AFTER.includes(answer.error) && !again) reenrol.hidden = false;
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
