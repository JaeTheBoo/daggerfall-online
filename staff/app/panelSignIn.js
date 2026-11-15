// @ts-check
// Signing in to the panel: a staff handle, its password, and this browser's key. A browser the service has not
// seen is enrolled once, with an invite an owner makes; after that the key signs each sign-in by itself.
import { make, say } from './panelDom.js';
import { refusalText } from './panelApi.js';
import { deviceKey, keysSupported } from './panelKey.js';

/** The refusals after which a held key may still be one the service took, so a plain sign-in with it is tried. */
export const KEY_MAY_STAND = Object.freeze(['staff-login', 'key-taken']);
/**
 * The refusals after which enrolling again is offered. `staff-key` says the key is no longer taken. `staff-login` is
 * the service's one word for a wrong password and for a key it has forgotten, and the panel cannot tell which.
 */
export const ENROL_AGAIN_AFTER = Object.freeze(['staff-key', 'staff-login']);

/** Whether the service answered at all: a call that reached nothing, or a service in trouble, says nothing either way. */
const answered = (/** @type {any} */ answer) => typeof answer?.status === 'number' && answer.status < 500;

/**
 * Open a session for the form. Answers the service's answer, or `{ ok: false, error }` with `need-invite` when
 * this browser has no enrolled key and no invite was given, `no-keys` when the browser cannot make one.
 * `again` with an invite enrols this browser anew, for a key the service has stopped taking: the new key is made
 * beside the old one, which is replaced only once the service has taken the new.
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
  const taken = (/** @type {number} */ second) => (anew ? key.replaceOwn(second) : key.markEnrolled(second));
  const signIn = async () => {
    const proof = await key.proof('login');
    if (!proof) return { ok: false, error: 'no-keys' };
    const answer = await api.open({ handle, password: form.password }, proof);
    if (answer.ok) await taken(proof.ts);
    return answer;
  };
  if (enrolled) return signIn();
  // An enrolment whose answer never came may have been made all the same. The service then holds this key, and every
  // later enrolment with it is refused. So a refusal after such a try is followed by one plain sign-in with the key.
  const lost = await key.unanswered();
  const proof = await key.proof('enroll');
  if (!proof) return { ok: false, error: 'no-keys' };
  await key.noteSent(true);
  const answer = await api.open({ handle, password: form.password, invite, label: form.label || 'Web panel' }, proof);
  if (answer.ok) {
    await taken(proof.ts);
    return answer;
  }
  if (!answered(answer)) return answer;
  if (KEY_MAY_STAND.includes(answer.error) && (lost || answer.error === 'key-taken')) {
    const back = await signIn();
    if (back.ok) return back;
  } else if (!lost) await key.noteSent(false);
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
  // A key an owner has forgotten never signs in again. So a refusal that may mean the key offers the way out: enrol
  // this browser again, with a new invite. The old key stays until the service has taken the new one.
  const reenrol = make('button', {
    class: 'btn',
    type: 'button',
    hidden: true,
    onclick: () => {
      again = true;
      enrol.hidden = false;
      reenrol.hidden = true;
      say(said, 'Only where an owner has forgotten this browser\'s key: ask an owner for a new invite and enter it below. The old key is kept until the new one is accepted.');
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
      if (ENROL_AGAIN_AFTER.includes(answer.error) && enrol.hidden) reenrol.hidden = false;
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
