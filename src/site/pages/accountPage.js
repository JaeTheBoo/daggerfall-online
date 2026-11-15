// @ts-check
// The Account page's entry: one page with six views (sign in, create, get back in, the codes, a ban and its appeal,
// the desk), chosen by whether this device is signed in and by the address's hash.
import { tabStorage } from '../../systems/appStorage.js';
import { startSite, nameAccount } from '../siteShell.js';
import { accountPageWords } from '../words/accountPageWords.js';
import { guideWords } from '../words/guidePageWords.js';
import { siteServiceBase } from '../siteApi.js';
import { readSession, SITE_SESSION_KEY } from '../account/siteSession.js';
import {
  signIn, createAccount, recoverAccount, signOut, loadAccount, signInWithPasskey, addPasskey, deviceCode, beginDiscordSignIn, finishDiscordSignIn, discordAddressOk,
  endDiscordLink,
} from '../account/accountFlows.js';
import { takeDiscordReturn, fileSaver, guardCodes } from '../account/accountWindow.js';
import {
  readCharacters, readSaves, askSaveDelete, askPassword, askRecoveryCodes, askPatreonUnlink, readSiteConfig, readPasskeys, removePasskey, closeDevice,
  askStanding, sendAppeal, bannedStanding, exportData, askDelete, cancelDelete, readDiscord, startDiscordLink, unlinkDiscord, readPublicChars,
  setPublicChar, redeemGift, readPush, keepPush, forgetPush,
} from '../account/accountApi.js';
import { drawStore, drawPublicChars, pushWords } from '../account/deskStore.js';
import { pushHere, pushSubscription, subscribePush, unsubscribePush } from '../account/pushBrowser.js';
import { ACCOUNT_SERVICE } from '../siteApi.js';
import { t } from '../../systems/textManager.js';
import { drawStanding, drawAppeal, deletionText, exportFileName } from '../account/deskPrivacy.js';
import { passkeysHere } from '../account/passkeyBrowser.js';
import { drawPasskeys, deviceForText, deviceCodeOfHash } from '../account/deskSecurity.js';
import { siteRefusalText } from '../account/refusalWords.js';
import { deviceLabel, passwordProblem } from '../account/accountLaw.js';
import { drawProfile, drawCharacters, drawDevices, drawSaves, drawLinks, drawCodes, codesFileText, drawDiscordLink } from '../account/accountDesk.js';

/** The page's views, by the hash that asks for each. */
export const ACCOUNT_VIEWS = Object.freeze(['sign-in', 'create', 'recover', 'codes', 'banned', 'desk']);

/**
 * The view to show. A signed-in device is at its desk, except a guest asking to create (it is naming itself); a
 * signed-out one is at the door its hash names, the sign-in by default. The codes are shown only by the flow that
 * made them.
 * @param {string} hash @param {{ kind?: string }|null} session
 */
export function accountViewFor(hash, session) {
  const asked = String(hash ?? '').replace(/^#/, '');
  if (session) return session.kind === 'guest' && asked === 'create' ? 'create' : 'desk';
  return asked === 'create' || asked === 'recover' ? asked : 'sign-in';
}

/** The desk's tabs, by the hash that asks for each. */
export const DESK_TABS = Object.freeze(['overview', 'security', 'privacy']);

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
const fields = (form) => Object.fromEntries([...form.querySelectorAll('[name]')].map((/** @type {any} */ input) => [input.getAttribute('name'), input.type === 'checkbox' ? !!input.checked : String(input.value ?? '')]));

/**
 * Wire the page. `via` is how the service is asked; `go` moves the address's hash; `saveFile` hands the player a
 * text file. Answers `refresh`, which draws the view the page should be on now.
 * `credentials` is the browser's own passkey door, or null where it has none. `leaveTo` sends the browser to another
 * site; `tab` is the tab's own storage; `scope` is the page's window where it can be told by push, else null.
 * @param {any} doc @param {{ via: import('../account/accountApi.js').AccountIo, storage: any, locale?: string, label?: string, hash?: () => string, go?: (hash: string) => void, copy?: (text: string) => any, saveFile?: (name: string, text: string) => void, credentials?: any, leaveTo?: (url: string) => void, tab?: any, scope?: any }} env
 */
export function mountAccount(doc, { via, storage, locale = 'en', label = 'Website', hash = () => '', go = () => {}, copy = () => {}, saveFile = () => {}, credentials = null, leaveTo = () => {}, tab = null, scope = null }) {
  const words = accountPageWords();
  let codesFor = '';
  let shownCodes = /** @type {string[]} */ ([]);
  /** The device code last looked up, waiting for its approval. */
  let checked = '';
  /** The session the desk is drawn for, and the count of its draws: an older draw's late answers are dropped. */
  let deskOf = '';
  let drawing = 0;
  /** The view last shown, so the focus moves only when the view does. */
  let shownView = '';
  /** What the service has on. Until it answers, nothing optional is offered. */
  let features = { passkeys: false, device: false, appeals: false, deletion: false, discord: false, discordSignIn: false, gifts: false, push: false, pages: false, exportData: false };
  /** The username and password a banned account just proved, held in memory alone, for its appeal. */
  let banned = /** @type {{ handle: string, password: string }|null} */ (null);
  const mine = () => ({ ...via, secret: readSession(storage)?.secret ?? null });

  /** Show the parts of the page that belong to a feature the service has on, and this browser can use. */
  const showFeatures = () => {
    const on = /** @type {Record<string, boolean>} */ ({
      passkeys: features.passkeys && !!credentials, device: features.device, deletion: features.deletion, discordSignIn: features.discordSignIn, gifts: features.gifts,
      pages: features.pages, push: features.push && !!scope, exportData: features.exportData, standing: features.appeals || features.deletion,
    });
    for (const part of doc.querySelectorAll('[data-feature]')) part.hidden = !on[part.getAttribute('data-feature')];
    // a tab every part of which is off is not offered: it would open onto nothing
    const privacy = doc.querySelector('[data-tab-link="privacy"]');
    if (privacy) privacy.hidden = !(on.standing || on.push || on.exportData || on.deletion);
  };

  /** Show what is a registered account's or a guest's, by the kind the device's session is of. */
  const showFor = (/** @type {string|undefined} */ kind) => {
    for (const section of doc.querySelectorAll('[data-for]')) section.hidden = section.getAttribute('data-for') !== (kind === 'linked' ? 'linked' : 'guest');
  };

  const say = (/** @type {string} */ id, /** @type {string} */ text, cls = '') => {
    const node = doc.getElementById(id);
    if (!node) return;
    node.textContent = text;
    node.className = `said ${cls}`.trim();
  };

  /** Run a form's flow once at a time: its button held, its line saying what happened. */
  const submit = (/** @type {string} */ name, /** @type {(form: Record<string, any>) => Promise<any>} */ flow, /** @type {(answer: any) => any} */ then, /** @type {((answer: any, form: Record<string, any>) => any)|null} */ refused = null) => {
    const form = doc.getElementById(`form-${name}`);
    if (!form) return;
    form.addEventListener('submit', async (/** @type {any} */ event) => {
      event.preventDefault?.();
      const button = form.querySelector('button');
      if (button?.hasAttribute('disabled')) return;
      button?.setAttribute('disabled', '');
      say(`said-${name}`, words.busy);
      const sent = fields(form);
      const answer = await flow(sent);
      button?.removeAttribute('disabled');
      if (!answer.ok && refused && (await refused(answer, sent))) {
        for (const input of form.querySelectorAll('input')) if (input.getAttribute('type') === 'password') input.value = '';
        return say(`said-${name}`, '');
      }
      if (!answer.ok) return say(`said-${name}`, siteRefusalText(answer, locale), 'bad');
      say(`said-${name}`, '');
      for (const input of form.querySelectorAll('input')) if (input.getAttribute('type') === 'password') input.value = '';
      for (const area of form.querySelectorAll('textarea')) area.value = '';
      return then(answer);
    });
  };

  /** A press runs once at a time: its button is held while its act runs, and given back whatever comes of it. */
  const press = (/** @type {string} */ id, /** @type {(button: any) => any} */ act) => {
    const button = doc.getElementById(id);
    button?.addEventListener('click', async () => {
      if (button.hasAttribute('disabled')) return;
      button.setAttribute('disabled', '');
      try {
        await act(button);
      } finally {
        button.removeAttribute('disabled');
      }
    });
  };

  /** A row's button gives itself back when its act was refused, and says why on the desk's line. */
  const refusedRow = (/** @type {any} */ button, /** @type {any} */ answer, line = 'said-desk') => {
    button?.removeAttribute?.('disabled');
    return say(line, siteRefusalText(answer, locale), 'bad');
  };

  /** Empty the desk: what one account's desk showed is never left for the next to see or press. */
  const clearDesk = () => {
    drawing += 1;
    for (const id of DESK_PARTS) doc.getElementById(id)?.replaceChildren();
    for (const id of DESK_LINES) say(id, '');
    // what one account typed and did not send is not left in the fields for the next
    for (const input of doc.querySelector('[data-view="desk"]')?.querySelectorAll('input, textarea') ?? []) {
      if (input.getAttribute('type') === 'checkbox') input.checked = false;
      else input.value = '';
    }
    for (const section of doc.querySelectorAll('[data-for]')) section.hidden = true;
    checked = '';
    for (const id of ['device-found', 'leaving', 'form-appeal']) {
      const part = doc.getElementById(id);
      if (part) part.hidden = true;
    }
  };

  /** The language picker is held while the codes show: choosing a language reads the page again, and they would be gone. */
  const holdPicker = (/** @type {boolean} */ held) => doc.getElementById('site-lang')?.toggleAttribute?.('disabled', held);

  const showCodes = (/** @type {string[]} */ codes, /** @type {string} */ name) => {
    if (!codes?.length) return refresh();
    shownCodes = codes;
    codesFor = name ?? '';
    drawCodes(doc, doc.getElementById('codes'), codes);
    say('said-shown', '');
    holdPicker(true);
    showView(doc, 'codes');
  };

  /** The privacy tab, and the notice over a desk whose account asked to be deleted. */
  const drawPrivacy = (/** @type {any} */ standing) => {
    drawStanding(doc, doc.getElementById('desk-standing'), standing, locale);
    drawAppeal(doc, doc.getElementById('desk-appeal'), standing?.appeal, locale);
    const form = doc.getElementById('form-appeal');
    if (form) form.hidden = !standing?.canAppeal;
    const leaving = doc.getElementById('leaving');
    const when = doc.getElementById('leaving-when');
    if (leaving) leaving.hidden = !standing?.deletion;
    if (when) when.textContent = standing?.deletion ? deletionText(standing.deletion, locale) : '';
  };

  /** A banned account's own view: what stands, its appeal, and the form while it may still appeal. */
  const drawBanned = (/** @type {any} */ standing) => {
    drawStanding(doc, doc.getElementById('banned-standing'), standing, locale);
    drawAppeal(doc, doc.getElementById('banned-appeal'), standing?.appeal, locale);
    const form = doc.getElementById('form-banned-appeal');
    if (form) form.hidden = !standing?.canAppeal;
    return showView(doc, 'banned');
  };

  /** The notifications button: what it does now, by whether this browser is subscribed. */
  const drawPush = async () => {
    const button = doc.getElementById('push-toggle');
    if (!button) return;
    const held = await pushSubscription(scope);
    button.textContent = held ? words.pushOff : words.pushOn;
    button.setAttribute('data-on', held ? '1' : '0');
  };

  const drawDesk = async () => {
    const turn = ++drawing;
    const stale = () => turn !== drawing;
    /** A read that failed is said, and its part of the desk is left as it was: nothing is drawn as if it were so. */
    const read = async (/** @type {Promise<any>} */ asked) => {
      const answer = await asked;
      if (!answer.ok && !stale()) say('said-desk', siteRefusalText(answer, locale), 'bad');
      return answer;
    };
    const loaded = await loadAccount(via, storage);
    if (stale()) return undefined;
    if (!loaded.ok) {
      if (loaded.error === 'auth') return refresh();
      say('said-desk', siteRefusalText(loaded, locale), 'bad');
      if (loaded.error !== 'banned') return undefined;
      // a banned account still signed in reads its standing and appeals from its privacy tab; the account read was
      // refused, so what the tab shows of a registered account's goes by the session's own kind
      showFor(readSession(storage)?.kind);
      showTab(doc, 'privacy');
      const standing = await askStanding(mine());
      return stale() || !standing.ok ? undefined : drawPrivacy(standing.data);
    }
    say('said-desk', '');
    const session = readSession(storage);
    const withSecret = { ...via, secret: loaded.secret };
    const registered = loaded.data.account?.kind === 'linked';
    drawProfile(doc, doc.getElementById('desk-profile'), loaded.data, locale);
    drawDevices(doc, doc.getElementById('desk-devices'), loaded.data.devices, session?.sessionId ?? null, locale, async (device, button) => {
      button.setAttribute('disabled', '');
      const gone = await closeDevice(withSecret, device.sessionId);
      if (!gone.ok) return refusedRow(button, gone);
      return drawDesk();
    });
    drawLinks(doc, doc.getElementById('desk-links'), loaded.data.patreon, async () => {
      const gone = await askPatreonUnlink(withSecret);
      if (!gone.ok) return say('said-desk', siteRefusalText(gone, locale), 'bad');
      return drawDesk();
    });
    showFor(registered ? 'linked' : 'guest');
    drawStore(doc, doc.getElementById('desk-store'), loaded.data.shop, via.base ?? ACCOUNT_SERVICE, locale);
    if (features.pages) {
      const pages = await read(readPublicChars(withSecret));
      if (stale()) return undefined;
      const drawPages = (/** @type {any} */ list) =>
        drawPublicChars(doc, doc.getElementById('desk-pages'), list, async (character, button) => {
          button.setAttribute('disabled', '');
          const set = await setPublicChar(withSecret, character.id, !character.open);
          if (!set.ok) return refusedRow(button, set);
          return drawPages(set.data.characters);
        });
      if (pages.ok) drawPages(pages.data.characters);
    }
    if (features.push && scope) drawPush();
    // a guest has no password to prove itself with, so it links nothing: it registers first
    if (features.discord && registered) {
      const link = await readDiscord(withSecret);
      if (stale()) return undefined;
      drawDiscordLink(doc, doc.getElementById('desk-links'), link.ok ? link.data : null, {
        password: readSession(storage)?.kind !== 'guest',
        onLink: async (password) => {
          const trip = await startDiscordLink(withSecret, password);
          if (!trip.ok || !discordAddressOk(trip.data.url)) return say('said-desk', siteRefusalText(trip.ok ? 'server' : trip, locale), 'bad');
          return leaveTo(trip.data.url);
        },
        onUnlink: async () => {
          const gone = await unlinkDiscord(withSecret);
          if (!gone.ok) return say('said-desk', siteRefusalText(gone, locale), 'bad');
          return drawDesk();
        },
      });
    }
    // the standing is asked only where the service keeps one to answer: its appeals or its deletions are on
    if (features.appeals || features.deletion) {
      const standing = await read(askStanding(withSecret));
      if (stale()) return undefined;
      if (standing.ok) drawPrivacy(standing.data);
    }
    if (features.passkeys && credentials) {
      const held = await read(readPasskeys(withSecret));
      if (stale()) return undefined;
      if (held.ok)
        drawPasskeys(doc, doc.getElementById('desk-passkeys'), held.data.passkeys, locale, async (passkey, button) => {
          button.setAttribute('disabled', '');
          const gone = await removePasskey(withSecret, passkey.id);
          if (!gone.ok) return refusedRow(button, gone, 'said-passkey');
          return drawDesk();
        });
    }
    const characters = await read(readCharacters(withSecret));
    if (stale()) return undefined;
    if (characters.ok) drawCharacters(doc, doc.getElementById('desk-chars'), characters.data.characters);
    if (!registered) return undefined;
    const saves = await read(readSaves(withSecret));
    if (stale() || !saves.ok) return undefined;
    return drawSaves(doc, doc.getElementById('desk-saves'), saves.data.saves, locale, async (save, button) => {
      button.setAttribute('disabled', '');
      const gone = await askSaveDelete(withSecret, save.characterId, save.saveName);
      if (!gone.ok) return refusedRow(button, gone);
      return drawDesk();
    });
  };

  /** After a sign-in the page goes to its desk, and a device's code the address carried goes with it. */
  const toDesk = () => {
    const code = deviceCodeOfHash(hash());
    go(code ? `device=${code}` : '');
    return refresh();
  };

  /** A code carried by the address fills the device form, so its owner only reads and approves. */
  const fillDeviceCode = () => {
    const code = deviceCodeOfHash(hash());
    const input = doc.getElementById('form-device')?.querySelector('[name]');
    if (code && input && !input.value) input.value = code;
  };

  const refresh = () => {
    nameAccount(doc, storage);
    // A browser nobody is signed in on is told nothing: a notice for the account that was here would show to
    // whoever sits down next. The service forgets the subscription the first time its push finds it gone.
    if (scope && !readSession(storage)) unsubscribePush(scope).catch(() => {});
    // the recovery codes are shown once: nothing but their own Done takes the page off them
    if (shownCodes.length) return undefined;
    // a banned account stays on its own view until it goes back to the door, and its password is then forgotten
    if (banned && !readSession(storage) && hash() !== '#sign-in') return showView(doc, 'banned');
    if (banned) say('said-banned', '');
    banned = null;
    const view = showView(doc, accountViewFor(hash(), readSession(storage)));
    // a view that takes another's place takes the focus too: its heading, or the desk's first tab
    if (shownView && view !== shownView) doc.querySelector(`[data-view="${view}"]`)?.querySelector('[tabindex="-1"], [data-tab-link]')?.focus?.();
    shownView = view;
    const who = view === 'desk' ? (readSession(storage)?.secret ?? '') : '';
    if (who !== deskOf) clearDesk();
    deskOf = who;
    const guest = doc.getElementById('create-guest');
    if (guest) guest.hidden = readSession(storage)?.kind !== 'guest';
    showFeatures();
    if (view !== 'desk') return undefined;
    showTab(doc, tabFor(hash()));
    fillDeviceCode();
    return drawDesk();
  };

  /**
   * The address changed. A desk already drawn for this session only turns to the tab the address names: its
   * forms keep what was typed in them. Anything else is drawn afresh.
   */
  const turnTo = () => {
    const asked = hash().replace(/^#/, '');
    if (asked && !ACCOUNT_VIEWS.includes(asked) && !DESK_TABS.includes(asked) && !deviceCodeOfHash(asked)) return undefined;
    const session = readSession(storage);
    if (!deskOf || shownCodes.length || session?.secret !== deskOf || accountViewFor(hash(), session) !== 'desk') return refresh();
    showTab(doc, tabFor(hash()));
    fillDeviceCode();
    return undefined;
  };

  submit(
    'sign-in',
    (form) => signIn(via, storage, { handle: form.handle, password: form.password, label }),
    () => toDesk(),
    async (answer, form) => {
      if (answer.error !== 'banned' || !features.appeals) return false;
      const standing = await bannedStanding(via, form.handle.trim(), form.password);
      if (!standing.ok) return false;
      banned = { handle: form.handle.trim(), password: form.password };
      go('banned');
      drawBanned(standing.data);
      return true;
    },
  );
  submit(
    'banned-appeal',
    (form) => (banned ? bannedStanding(via, banned.handle, banned.password, form.text) : Promise.resolve({ ok: false, error: 'auth' })),
    (answer) => {
      drawBanned(answer.data);
      say('said-banned', words.appealSent, 'good');
    },
  );
  submit(
    'appeal',
    (form) => sendAppeal(mine(), form.text),
    async () => {
      await drawDesk();
      say('said-desk', words.appealSent, 'good');
    },
  );
  submit(
    'delete',
    (form) => askDelete(mine(), form.password),
    () => drawDesk(),
  );
  submit(
    'gift',
    (form) => redeemGift(mine(), form.code),
    async (answer) => {
      await drawDesk();
      say('said-gift', t('site.desk.giftDone', 'You received {n} Aurum.', { n: answer.data.aurum }), 'good');
    },
  );
  press('push-toggle', async (button) => {
    if (button.getAttribute('data-on') === '1') {
      const endpoint = await unsubscribePush(scope);
      if (endpoint) await forgetPush(mine(), endpoint);
      say('said-push', '');
      return drawPush();
    }
    const push = await readPush(mine());
    if (!push.ok || !push.data.on) return say('said-push', siteRefusalText(push.ok ? 'push-denied' : push, locale), 'bad');
    const made = await subscribePush(scope, push.data.key, pushWords());
    if (!made.ok) return say('said-push', siteRefusalText(made, locale), 'bad');
    const kept = await keepPush(mine(), made.sub);
    if (!kept.ok) {
      // the service kept nothing, so the browser holds nothing either: a subscription nobody sends to is let go
      await unsubscribePush(scope).catch(() => null);
      await drawPush();
      return say('said-push', siteRefusalText(kept, locale), 'bad');
    }
    say('said-push', '');
    return drawPush();
  });
  press('leaving-keep', async () => {
    const kept = await cancelDelete(mine());
    if (!kept.ok) return say('said-desk', siteRefusalText(kept, locale), 'bad');
    await drawDesk();
    return say('said-desk', words.deleteKept, 'good');
  });
  press('data-get', async () => {
    say('said-data', words.busy);
    const copy = await exportData(mine());
    if (!copy.ok) return say('said-data', siteRefusalText(copy, locale), 'bad');
    saveFile(exportFileName(copy.data.export.madeAt), JSON.stringify(copy.data.export, null, 2));
    return say('said-data', words.dataDone, 'good');
  });
  submit('create', (form) => createAccount(via, storage, { handle: form.handle, password: form.password, again: form.again, terms: form.terms, privacy: form.privacy, label }), (answer) => { go(''); return showCodes(answer.codes, answer.name); });
  submit('recover', (form) => recoverAccount(via, storage, { handle: form.handle, code: form.code, password: form.password, again: form.again }), (answer) => { go(''); return showCodes(answer.codes, answer.name); });
  submit(
    'password',
    async (form) => {
      const problem = passwordProblem(form.password, form.again);
      if (problem) return { ok: false, error: problem };
      return askPassword({ ...via, secret: readSession(storage)?.secret ?? null }, form.oldPassword, form.password);
    },
    () => say('said-password', words.changed, 'good'),
  );
  submit(
    'codes',
    (form) => askRecoveryCodes({ ...via, secret: readSession(storage)?.secret ?? null }, form.password, form.code.trim()),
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
  press('device-approve', async () => {
    const proof = doc.getElementById('device-password');
    const answer = await deviceCode(via, storage, checked, true, proof?.value ?? '');
    if (proof) proof.value = '';
    // a wrong password leaves the code waiting, so its owner types it again; anything else ends this look
    if (!answer.ok && answer.error === 'bad-login') return say('said-device', siteRefusalText(answer, locale), 'bad');
    const found = doc.getElementById('device-found');
    if (found) found.hidden = true;
    checked = '';
    if (!answer.ok) return say('said-device', siteRefusalText(answer, locale), 'bad');
    const input = doc.getElementById('form-device')?.querySelector('[name]');
    if (input) input.value = '';
    say('said-device', words.deviceApproved, 'good');
    return drawDesk();
  });
  press('sign-in-discord', async () => {
    say('said-sign-in', words.busy);
    const trip = await beginDiscordSignIn(via, tab, label);
    if (!trip.ok) return say('said-sign-in', siteRefusalText(trip, locale), 'bad');
    return leaveTo(String(trip.url));
  });
  press('sign-in-passkey', async () => {
    say('said-sign-in', words.busy);
    const answer = await signInWithPasskey(via, storage, credentials, label);
    if (!answer.ok) return say('said-sign-in', siteRefusalText(answer, locale), 'bad');
    say('said-sign-in', '');
    return toDesk();
  });

  press('codes-copy', async () => {
    const done = await Promise.resolve()
      .then(() => copy(shownCodes.join('\n')))
      .then(() => true, () => false);
    say('said-shown', done ? words.codesCopied : words.codesNotCopied, done ? 'good' : 'bad');
  });
  press('codes-file', () => {
    saveFile('dfo-online-recovery-codes.txt', codesFileText(shownCodes, codesFor));
    say('said-shown', words.codesSaved, 'good');
  });
  doc.getElementById('codes-done')?.addEventListener('click', () => {
    shownCodes = [];
    drawCodes(doc, doc.getElementById('codes'), []);
    say('said-shown', '');
    holdPicker(false);
    refresh();
  });
  for (const [id, all] of /** @type {Array<[string, boolean]>} */ ([['sign-out', false], ['sign-out-all', true]]))
    press(id, async () => {
      // while the session still stands, the service is told to forget this browser's subscription
      const endpoint = scope ? await unsubscribePush(scope).catch(() => null) : null;
      if (endpoint) await forgetPush(mine(), endpoint);
      const out = await signOut(via, storage, all);
      // signing out everywhere is the service's act: where it was not reached nobody is signed out, and that is said
      if (!out.ok) return say('said-desk', siteRefusalText(out, locale), 'bad');
      go('');
      await refresh();
      return out.unsaid ? say('said-sign-in', words.signedOutUnsaid, 'bad') : undefined;
    });
  /** Ask the service what it has on, once, and show what that adds. A service that does not answer adds nothing. */
  const learn = async () => {
    const said = await readSiteConfig(via);
    const on = said.ok ? said.data : {};
    if (said.ok) {
      features = {
        passkeys: on.passkeys === true, device: on.device === true, appeals: on.appeals === true, deletion: on.deletion === true, discord: on.discord === true,
        discordSignIn: on.discordSignIn === true, gifts: on.gifts === true, push: on.push === true, pages: on.pages === true,
        exportData: on.exportData === true,
      };
    }
    showFeatures();
    return features;
  };
  /**
   * Back from Discord: the address says what came of the trip and carries its ticket. A sign-in ends with the ticket
   * and this tab's secret; a link, with the ticket and this account's session; anything else is said as the refusal
   * it is. @param {string|null} word @param {string|null} [ticket]
   */
  const fromDiscord = async (word, ticket = null) => {
    if (!word) return undefined;
    if (word === 'signed') {
      const answer = await finishDiscordSignIn(via, storage, tab, ticket);
      if (!answer.ok) return say(readSession(storage) ? 'said-desk' : 'said-sign-in', siteRefusalText(answer, locale), 'bad');
      return toDesk();
    }
    if (word === 'linked') {
      const kept = await endDiscordLink(via, storage, ticket);
      if (!kept.ok) return say(readSession(storage) ? 'said-desk' : 'said-sign-in', siteRefusalText(kept, locale), 'bad');
      await refresh();
      return say('said-desk', words.discordLinked, 'good');
    }
    const refused = word === 'banned' ? 'banned' : 'discord-failed';
    return say(readSession(storage) ? 'said-desk' : 'said-sign-in', siteRefusalText(refused, locale), 'bad');
  };
  return { refresh, turnTo, learn, fromDiscord, codesShown: () => shownCodes.length > 0 };
}

/** The parts of the desk a draw fills, and the lines its acts speak on: what `clearDesk` empties. */
const DESK_PARTS = Object.freeze(['desk-profile', 'desk-chars', 'desk-devices', 'desk-links', 'desk-store', 'desk-pages', 'desk-saves', 'desk-passkeys', 'desk-standing', 'desk-appeal', 'banned-standing', 'banned-appeal']);
const DESK_LINES = Object.freeze(['said-desk', 'said-password', 'said-codes', 'said-passkey', 'said-device', 'said-appeal', 'said-push', 'said-data', 'said-delete', 'said-gift']);

// The page does not start inside another page's frame: there, that page could steer a press.
if (typeof document !== 'undefined' && window.top === window.self) {
  // a return from Discord is taken out of the address before anything else is waited for
  const back = takeDiscordReturn(window);
  startSite({ words: { account: accountPageWords, guide: guideWords } }).then(({ locale, storage }) => {
    const doc = document;
    doc.getElementById('account-off')?.remove();
    const page = mountAccount(doc, {
      via: { base: siteServiceBase(storage) },
      storage,
      locale,
      label: deviceLabel(navigator),
      credentials: passkeysHere(window) ? navigator.credentials : null,
      leaveTo: (url) => location.assign(url),
      tab: tabStorage(),
      scope: pushHere(window) ? window : null,
      hash: () => location.hash,
      go: (next) => window.history.replaceState(null, '', next ? `#${next}` : location.pathname + location.search),
      copy: (text) => (navigator.clipboard ? navigator.clipboard.writeText(text) : Promise.reject(new Error('no clipboard'))),
      saveFile: fileSaver(doc, window),
    });
    guardCodes(window, page.codesShown);
    window.addEventListener('hashchange', () => page.turnTo());
    // a sign-in or sign-out in the game or another tab moves this page too; nothing else kept there does
    window.addEventListener('storage', (event) => (event.key === null || event.key === SITE_SESSION_KEY ? page.refresh() : undefined));
    page.refresh();
    page.learn().then(async () => {
      await page.refresh();
      await page.fromDiscord(back.word, back.ticket);
    });
  });
}
