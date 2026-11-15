// @ts-check
// The Account page's entry: one page with five views (sign in, create, get back in, the codes, the desk), chosen by
// whether this device is signed in and by the address's hash.
import { startSite } from '../siteShell.js';
import { accountWords } from '../words/accountPageWords.js';
import { serviceBase } from '../siteApi.js';
import { readSession } from '../account/siteSession.js';
import { signIn, createAccount, recoverAccount, signOut, loadAccount, signInWithPasskey, addPasskey, deviceCode } from '../account/accountFlows.js';
import {
  readCharacters, readSaves, deleteSave, changePassword, newRecoveryCodes, unlinkPatreon, readSiteConfig, readPasskeys, removePasskey, closeDevice,
} from '../account/accountApi.js';
import { passkeysHere } from '../account/passkeyBrowser.js';
import { drawPasskeys, deviceForText, deviceCodeOfHash } from '../account/deskSecurity.js';
import { refusalText } from '../account/refusalWords.js';
import { deviceLabel, passwordProblem } from '../account/accountLaw.js';
import { drawProfile, drawCharacters, drawDevices, drawSaves, drawLinks, drawCodes, codesFileText } from '../account/accountDesk.js';

/** The page's views, by the hash that asks for each. */
export const ACCOUNT_VIEWS = Object.freeze(['sign-in', 'create', 'recover', 'codes', 'desk']);

/**
 * The view to show. A signed-in device is at its desk, except a guest asking to create (it is naming itself); a
 * signed-out one is at the door its hash names, the sign-in by default. The codes are shown only by the flow that
 * made them.
 * @param {string} hash @param {{ kind?: string }|null} session
 */
export function viewFor(hash, session) {
  const asked = String(hash ?? '').replace(/^#/, '');
  if (session) return session.kind === 'guest' && asked === 'create' ? 'create' : 'desk';
  return asked === 'create' || asked === 'recover' ? asked : 'sign-in';
}

/** The desk's tabs, by the hash that asks for each. */
export const DESK_TABS = Object.freeze(['overview', 'security']);

/** The desk's tab for a hash: the one it names, the security tab for a device's code, else the overview. @param {string} hash */
export function tabFor(hash) {
  const asked = String(hash ?? '').replace(/^#/, '');
  if (deviceCodeOfHash(asked)) return 'security';
  return DESK_TABS.includes(asked) ? asked : 'overview';
}

/** Show one of the desk's tabs, and mark its link. @param {any} doc @param {string} tab */
export function showTab(doc, tab) {
  for (const part of doc.querySelectorAll('[data-tab]')) part.hidden = part.getAttribute('data-tab') !== tab;
  for (const link of doc.querySelectorAll('[data-tab-link]')) {
    if (link.getAttribute('data-tab-link') === tab) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  }
  return tab;
}

/** Show one view and hide the rest. @param {any} doc @param {string} view */
export function showView(doc, view) {
  for (const section of doc.querySelectorAll('[data-view]')) section.hidden = section.getAttribute('data-view') !== view;
  return view;
}

/** A form's fields by name. @param {any} form */
const fields = (form) => Object.fromEntries(form.querySelectorAll('[name]').map((/** @type {any} */ input) => [input.getAttribute('name'), input.type === 'checkbox' ? !!input.checked : String(input.value ?? '')]));

/**
 * Wire the page. `via` is how the service is asked; `go` moves the address's hash; `saveFile` hands the player a
 * text file. Answers `refresh`, which draws the view the page should be on now.
 * `credentials` is the browser's own passkey door, or null where it has none.
 * @param {any} doc @param {{ via: import('../account/accountApi.js').AccountIo, storage: any, locale?: string, label?: string, hash?: () => string, go?: (hash: string) => void, copy?: (text: string) => any, saveFile?: (name: string, text: string) => void, credentials?: any }} env
 */
export function mountAccount(doc, { via, storage, locale = 'en', label = 'Website', hash = () => '', go = () => {}, copy = () => {}, saveFile = () => {}, credentials = null }) {
  const words = accountWords();
  let codesFor = '';
  let shownCodes = /** @type {string[]} */ ([]);
  /** What the service has on. Until it answers, nothing optional is offered. */
  let features = { passkeys: false, device: false };
  const mine = () => ({ ...via, secret: readSession(storage)?.secret ?? null });

  /** Show the parts of the page that belong to a feature the service has on, and this browser can use. */
  const showFeatures = () => {
    const on = /** @type {Record<string, boolean>} */ ({ passkeys: features.passkeys && !!credentials, device: features.device });
    for (const part of doc.querySelectorAll('[data-feature]')) part.hidden = !on[part.getAttribute('data-feature')];
  };

  const say = (/** @type {string} */ id, /** @type {string} */ text, cls = '') => {
    const node = doc.getElementById(id);
    if (!node) return;
    node.textContent = text;
    node.className = `said ${cls}`.trim();
  };

  /** Run a form's flow once at a time: its button held, its line saying what happened. */
  const submit = (/** @type {string} */ name, /** @type {(form: Record<string, any>) => Promise<any>} */ flow, /** @type {(answer: any) => any} */ then) => {
    const form = doc.getElementById(`form-${name}`);
    if (!form) return;
    form.addEventListener('submit', async (/** @type {any} */ event) => {
      event.preventDefault?.();
      const button = form.querySelector('button');
      if (button?.hasAttribute('disabled')) return;
      button?.setAttribute('disabled', '');
      say(`said-${name}`, words.busy);
      const answer = await flow(fields(form));
      button?.removeAttribute('disabled');
      if (!answer.ok) return say(`said-${name}`, refusalText(answer, locale), 'bad');
      say(`said-${name}`, '');
      for (const input of form.querySelectorAll('input')) if (input.getAttribute('type') === 'password') input.value = '';
      return then(answer);
    });
  };

  const showCodes = (/** @type {string[]} */ codes, /** @type {string} */ name) => {
    if (!codes?.length) return refresh();
    shownCodes = codes;
    codesFor = name ?? '';
    drawCodes(doc, doc.getElementById('codes'), codes);
    showView(doc, 'codes');
  };

  const drawDesk = async () => {
    const loaded = await loadAccount(via, storage);
    if (!loaded.ok) {
      if (loaded.error === 'auth') return refresh();
      return say('said-desk', refusalText(loaded, locale), 'bad');
    }
    say('said-desk', '');
    const session = readSession(storage);
    const withSecret = { ...via, secret: loaded.secret };
    const registered = loaded.data.account?.kind === 'linked';
    drawProfile(doc, doc.getElementById('desk-profile'), loaded.data, locale);
    drawDevices(doc, doc.getElementById('desk-devices'), loaded.data.devices, session?.sessionId ?? null, locale, async (device, button) => {
      button.setAttribute('disabled', '');
      const gone = await closeDevice(withSecret, device.sessionId);
      if (!gone.ok) return say('said-desk', refusalText(gone, locale), 'bad');
      return drawDesk();
    });
    drawLinks(doc, doc.getElementById('desk-links'), loaded.data.patreon, async () => {
      const gone = await unlinkPatreon(withSecret);
      if (!gone.ok) return say('said-desk', refusalText(gone, locale), 'bad');
      return drawDesk();
    });
    for (const section of doc.querySelectorAll('[data-for]')) section.hidden = section.getAttribute('data-for') !== (registered ? 'linked' : 'guest');
    if (features.passkeys && credentials) {
      const held = await readPasskeys(withSecret);
      drawPasskeys(doc, doc.getElementById('desk-passkeys'), held.ok ? held.data.passkeys : [], locale, async (passkey, button) => {
        button.setAttribute('disabled', '');
        const gone = await removePasskey(withSecret, passkey.id);
        if (!gone.ok) return say('said-passkey', refusalText(gone, locale), 'bad');
        return drawDesk();
      });
    }
    const characters = await readCharacters(withSecret);
    drawCharacters(doc, doc.getElementById('desk-chars'), characters.ok ? characters.data.characters : []);
    if (!registered) return undefined;
    const saves = await readSaves(withSecret);
    return drawSaves(doc, doc.getElementById('desk-saves'), saves.ok ? saves.data.saves : [], locale, async (save, button) => {
      button.setAttribute('disabled', '');
      const gone = await deleteSave(withSecret, save.characterId, save.saveName);
      if (!gone.ok) return say('said-desk', refusalText(gone, locale), 'bad');
      return drawDesk();
    });
  };

  /** A code carried by the address fills the device form, so its owner only reads and approves. */
  const fillDeviceCode = () => {
    const code = deviceCodeOfHash(hash());
    const input = doc.getElementById('form-device')?.querySelector('[name]');
    if (code && input && !input.value) input.value = code;
  };

  const refresh = () => {
    const view = showView(doc, viewFor(hash(), readSession(storage)));
    const guest = doc.getElementById('create-guest');
    if (guest) guest.hidden = readSession(storage)?.kind !== 'guest';
    showFeatures();
    if (view !== 'desk') return undefined;
    showTab(doc, tabFor(hash()));
    fillDeviceCode();
    return drawDesk();
  };

  submit('sign-in', (form) => signIn(via, storage, { handle: form.handle, password: form.password, label }), () => { go(''); return refresh(); });
  submit('create', (form) => createAccount(via, storage, { handle: form.handle, password: form.password, again: form.again, terms: form.terms, privacy: form.privacy, label }), (answer) => { go(''); return showCodes(answer.codes, answer.name); });
  submit('recover', (form) => recoverAccount(via, storage, { handle: form.handle, code: form.code, password: form.password, again: form.again }), (answer) => { go(''); return showCodes(answer.codes, answer.name); });
  submit(
    'password',
    async (form) => {
      const problem = passwordProblem(form.password, form.again);
      if (problem) return { ok: false, error: problem };
      return changePassword({ ...via, secret: readSession(storage)?.secret ?? null }, form.oldPassword, form.password);
    },
    () => say('said-password', words.changed, 'good'),
  );
  submit(
    'codes',
    (form) => newRecoveryCodes({ ...via, secret: readSession(storage)?.secret ?? null }, form.password, form.code.trim()),
    (answer) => showCodes(answer.data.recoveryCodes ?? [], readSession(storage)?.name ?? ''),
  );

  submit(
    'passkey',
    (form) => addPasskey(via, storage, credentials, { password: form.password, label: form.label.trim() || label }),
    () => {
      say('said-passkey', words.passkeyAdded, 'good');
      return drawDesk();
    },
  );
  let checked = '';
  submit(
    'device',
    (form) => deviceCode(via, storage, form.code, false).then((answer) => ({ ...answer, code: form.code })),
    (answer) => {
      checked = answer.code;
      const found = doc.getElementById('device-found');
      const what = doc.getElementById('device-for');
      if (what) what.textContent = deviceForText(answer.label);
      if (found) found.hidden = false;
    },
  );
  doc.getElementById('device-approve')?.addEventListener('click', async () => {
    const answer = await deviceCode(via, storage, checked, true);
    const found = doc.getElementById('device-found');
    if (found) found.hidden = true;
    checked = '';
    if (!answer.ok) return say('said-device', refusalText(answer, locale), 'bad');
    const input = doc.getElementById('form-device')?.querySelector('[name]');
    if (input) input.value = '';
    say('said-device', words.deviceApproved, 'good');
    return drawDesk();
  });
  doc.getElementById('sign-in-passkey')?.addEventListener('click', async () => {
    say('said-sign-in', words.busy);
    const answer = await signInWithPasskey(via, storage, credentials, label);
    if (!answer.ok) return say('said-sign-in', refusalText(answer, locale), 'bad');
    say('said-sign-in', '');
    go('');
    return refresh();
  });

  doc.getElementById('codes-copy')?.addEventListener('click', () => copy(shownCodes.join('\n')));
  doc.getElementById('codes-file')?.addEventListener('click', () => saveFile('dfo-online-recovery-codes.txt', codesFileText(shownCodes, codesFor)));
  doc.getElementById('codes-done')?.addEventListener('click', () => {
    shownCodes = [];
    drawCodes(doc, doc.getElementById('codes'), []);
    refresh();
  });
  for (const [id, all] of /** @type {Array<[string, boolean]>} */ ([['sign-out', false], ['sign-out-all', true]]))
    doc.getElementById(id)?.addEventListener('click', async () => {
      await signOut(via, storage, all);
      go('');
      refresh();
    });
  /** Ask the service what it has on, once, and show what that adds. A service that does not answer adds nothing. */
  const learn = async () => {
    const said = await readSiteConfig(via);
    if (said.ok) features = { passkeys: said.data.passkeys === true, device: said.data.device === true };
    showFeatures();
    return features;
  };
  return { refresh, learn };
}

if (typeof document !== 'undefined') {
  startSite({ words: { account: accountWords } }).then(({ locale, storage }) => {
    const doc = document;
    doc.getElementById('account-off')?.remove();
    const page = mountAccount(doc, {
      via: { base: serviceBase(storage) },
      storage,
      locale,
      label: deviceLabel(navigator),
      credentials: passkeysHere(window) ? navigator.credentials : null,
      hash: () => location.hash,
      go: (next) => window.history.replaceState(null, '', next ? `#${next}` : location.pathname + location.search),
      copy: (text) => navigator.clipboard?.writeText(text),
      saveFile: (name, text) => {
        const link = doc.createElement('a');
        link.href = URL.createObjectURL(new Blob([text], { type: 'text/plain' }));
        link.download = name;
        link.click();
        URL.revokeObjectURL(link.href);
      },
    });
    window.addEventListener('hashchange', () => page.refresh());
    // a sign-in or sign-out in the game or another tab moves this page too
    window.addEventListener('storage', () => page.refresh());
    page.refresh();
    page.learn().then(() => page.refresh());
  });
}
