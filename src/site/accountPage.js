// The website's account page (daggerfalljs.dev/account/): sign in, make an account, use a recovery code, keep the
// codes, change the password, link Discord and sign out. The game signs no one in; this page and the launcher do.
// The page shares the game's origin, so the session it keeps is the one the game at /play/ reads.
//
// It runs the game's own account flow (src/ui/accountFlow.js) and the card's own words (src/ui/accountStages.js), so
// every refusal, field and agreement is the game's, and only the drawing is this page's.
import {
  AccountFlow,
  AGREEMENT_SPEC,
  AGREEMENTS,
  FIELD_SPEC,
  FIELDS,
  recoveryCodesFileName,
  recoveryCodesText,
} from '../ui/accountFlow.js';
import { accountTag, STAGE_ACTS, STAGE_COPY } from '../ui/accountStages.js';
import { DISCORD_WATCH_MS, discordRow } from '../ui/enhanced/discordRow.js';
import { serviceBase } from '../net/accountClient.js';
import { appStorage } from '../systems/appStorage.js';
import { t } from '../systems/textManager.js';

/** The stage a signed-out visit opens on, by the address's hash: the launcher's and the game's links name one. */
const STAGE_OF_HASH = Object.freeze({ '#register': 'register', '#recover': 'recover', '#login': 'login' });
export const landingStage = (/** @type {string} */ hash) =>
  STAGE_OF_HASH[/** @type {keyof typeof STAGE_OF_HASH} */ (hash)] ?? 'login';

/**
 * Where Back goes from a form. Signed out, every form goes back to signing in; signed in, to the profile.
 * @param {string} stage @param {boolean} signedIn
 */
export function backOf(stage, signedIn) {
  if (!signedIn) return stage === 'login' ? null : 'login';
  return STAGE_ACTS[/** @type {keyof typeof STAGE_ACTS} */ (stage)]?.back ?? 'in';
}

/**
 * The page over one flow: `{ root, paint }`. The flow's `out` is drawn as signing in, so a signed-out visitor always
 * has the form in front of them.
 * @param {Document} doc @param {any} flow @param {{ playUrl?: string }} [opts]
 */
export function accountPage(doc, flow, { playUrl = '../play/' } = {}) {
  /** @param {string} tag @param {string | null} [cls] @param {string | null} [text] */
  const element = (tag, cls = null, text = null) => {
    const node = doc.createElement(tag);
    if (cls) node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  };
  /** @param {any} node @param {string} key */
  const keyedAs = (node, key) => {
    node.dataset.key = key;
    return node;
  };
  /** @param {string} label @param {() => any} onclick @param {{ primary?: boolean, disabled?: boolean, key?: string }} [o] */
  const act = (label, onclick, { primary = false, disabled = false, key = label } = {}) => {
    const button = keyedAs(element('button', `plaque${primary ? ' primary' : ''}`, label), `act:${key}`);
    button.type = 'button';
    button.disabled = disabled;
    button.onclick = onclick;
    return button;
  };
  const root = element('section', 'card');
  root.setAttribute('aria-labelledby', 'account-heading');
  let drawnStage = '';
  /** The control last focused on the page: a press's button is held while its answer comes, which drops the focus. */
  let keptKey = /** @type {string | null} */ (null);

  /** A field as the card draws it: the label, the box told the truth about its autocomplete, Enter to submit. */
  function field(/** @type {string} */ key, /** @type {string} */ stage) {
    const spec = /** @type {any} */ (FIELD_SPEC)[key];
    const wrap = element('label', 'field');
    wrap.append(element('span', 'fieldlabel', spec.label));
    const input = keyedAs(element('input'), `field:${key}`);
    input.type = spec.secret ? 'password' : 'text';
    input.maxLength = spec.max;
    input.value = flow.values[key] ?? '';
    const auto = {
      password: stage === 'login' ? 'current-password' : 'new-password',
      confirm: 'new-password',
      oldPassword: 'current-password',
      handle: 'username',
    };
    input.autocomplete = /** @type {any} */ (auto)[key] ?? 'off';
    if (key === 'handle') {
      input.autocapitalize = 'off';
      input.spellcheck = false;
    }
    input.oninput = () => flow.set(key, input.value);
    input.onkeydown = (/** @type {KeyboardEvent} */ e) => {
      if (e.key !== 'Enter') return;
      e.preventDefault();
      flow.submit();
    };
    wrap.append(input);
    if (spec.hint) wrap.append(element('span', 'fieldhint', spec.hint));
    return wrap;
  }

  /** A box and the document it agrees to: the link opens the document beside this page, and never ticks the box. */
  function agreement(/** @type {string} */ key) {
    const spec = /** @type {any} */ (AGREEMENT_SPEC)[key];
    const wrap = element('label', 'acctagree');
    const box = keyedAs(element('input'), `agree:${key}`);
    box.type = 'checkbox';
    box.checked = flow.agreed?.[key] === true;
    box.onchange = () => flow.agree(key, box.checked);
    const link = element('a', null, spec.label);
    link.href = spec.url;
    link.target = '_blank';
    link.rel = 'noopener';
    const [before, after = ''] = t('account.card.agree', 'I have read and agree to the {doc}', { doc: '\u0001' }).split(
      '\u0001',
    );
    const words = element('span');
    words.append(element('span', null, before), link);
    if (after) words.append(element('span', null, after));
    wrap.append(box, words);
    return wrap;
  }

  async function copyCodes() {
    try {
      await globalThis.navigator.clipboard.writeText(recoveryCodesText(flow.codesFor, flow.recoveryCodes ?? []));
      flow.say(t('account.codes.copied', 'Copied. Paste them somewhere only you can read.'));
    } catch {
      flow.say(
        t('account.codes.copyRefused', 'The browser blocked copying to the clipboard. Save them as a file instead.'),
        true,
      );
    }
  }
  function saveCodes() {
    try {
      const name = recoveryCodesFileName(flow.codesFor);
      const url = URL.createObjectURL(
        new Blob([recoveryCodesText(flow.codesFor, flow.recoveryCodes ?? [])], { type: 'text/plain' }),
      );
      const link = element('a');
      link.href = url;
      link.download = name;
      doc.body.append(link);
      link.click();
      link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      flow.say(t('account.codes.saved', 'Saving as {name}.', { name }));
    } catch {
      flow.say(t('account.codes.saveRefused', 'The file could not be saved. Copy them instead.'), true);
    }
  }

  /** The stage as drawn: the flow's `out` is the sign-in form. */
  const stageNow = () => (flow.stage === 'out' ? 'login' : flow.stage);

  function build() {
    const stage = stageNow();
    const signedIn = !!flow.account && ['in', 'password', 'codes', 'register'].includes(stage);
    const copy = /** @type {any} */ (STAGE_COPY)[stage] ?? STAGE_COPY.out;
    if (copy.tag !== accountTag()) root.append(element('span', 'tag', copy.tag));
    const heading = element(
      'h2',
      null,
      stage === 'in' && flow.account ? (flow.account.name ?? copy.title) : copy.title,
    );
    heading.id = 'account-heading';
    heading.tabIndex = -1;
    root.append(heading);
    if (copy.blurb) root.append(element('p', 'meta', copy.blurb));

    if (stage === 'in' && flow.account) {
      const discord = discordRow({ flow, el: element, act, keyedAs });
      if (discord) root.append(discord);
    }
    if (stage === 'code' && flow.recoveryCodes?.length) {
      const list = element('ol', 'acctcode');
      for (const code of flow.recoveryCodes) list.append(element('li', null, code));
      root.append(list);
    }
    for (const key of /** @type {any} */ (FIELDS)[stage] ?? []) root.append(field(key, stage));
    for (const key of /** @type {any} */ (AGREEMENTS)[stage] ?? []) root.append(agreement(key));

    const say = element('p', ['meta', 'acctwhy', flow.error ? 'bad' : 'good'].join(' '), flow.error || flow.note || '');
    say.setAttribute('role', flow.error ? 'alert' : 'status');
    root.append(say);

    const acts = element('div', 'acts');
    const busy = !!flow.busy;
    if (stage === 'in') {
      const play = keyedAs(element('a', 'plaque primary', t('account.page.play', 'Play')), 'act:play');
      play.href = playUrl;
      acts.append(play);
      if (flow.account?.handle) {
        acts.append(
          act(t('account.card.act.changePassword', 'Change password'), () => flow.go('password'), {
            disabled: busy,
            key: 'password',
          }),
        );
        acts.append(
          act(t('account.card.act.makeCodes', 'Make new codes'), () => flow.go('codes'), {
            disabled: busy,
            key: 'codes',
          }),
        );
      } else {
        acts.append(
          act(t('account.card.act.giveUsername', 'Give it a username'), () => flow.go('register'), {
            disabled: busy,
            key: 'username',
          }),
        );
      }
      acts.append(
        act(
          busy ? t('account.card.act.signingOut', 'Signing out…') : t('account.card.act.signOut', 'Sign out'),
          () => flow.signOut(false),
          { disabled: busy, key: 'signout' },
        ),
      );
      acts.append(
        act(t('account.card.act.signOutAll', 'Sign out everywhere'), () => flow.signOut(true), {
          disabled: busy,
          key: 'signout-all',
        }),
      );
    } else if (stage === 'code') {
      acts.append(act(t('account.card.act.copyCodes', 'Copy'), () => copyCodes(), { key: 'copy' }));
      acts.append(act(t('account.card.act.saveCodes', 'Save as a file'), () => saveCodes(), { key: 'save' }));
      acts.append(
        act(t('account.card.act.wroteIt', 'I have written them down'), () => flow.acknowledgeCode(), {
          primary: true,
          key: 'acknowledge',
        }),
      );
    } else if (stage !== 'loading') {
      const spec = /** @type {any} */ (STAGE_ACTS)[stage];
      acts.append(
        act(busy ? t('account.card.act.working', 'Working…') : spec.submit, () => flow.submit(), {
          primary: true,
          disabled: busy,
          key: 'submit',
        }),
      );
      if (stage === 'login') {
        acts.append(
          act(t('account.card.act.createAccount', 'Create account'), () => flow.go('register'), {
            disabled: busy,
            key: 'register',
          }),
        );
        acts.append(
          act(t('account.card.act.lostPassword', 'Lost your password?'), () => flow.go('recover'), {
            disabled: busy,
            key: 'recover',
          }),
        );
      }
      const back = backOf(stage, signedIn);
      if (back)
        acts.append(act(t('account.card.act.back', 'Back'), () => flow.go(back), { disabled: busy, key: 'back' }));
    }
    if (acts.children.length) root.append(acts);
  }

  /** Redraw, keeping the player's place: the focused control and its caret come back, and a new stage starts at its
   *  first field, or its heading where it has none. */
  function paint() {
    const at = /** @type {any} */ (doc.activeElement);
    const inside = !!at && root.contains(at);
    const key = inside ? (at.dataset?.key ?? null) : !at || at === doc.body ? keptKey : null;
    const caret = inside && key && typeof at.selectionStart === 'number' ? [at.selectionStart, at.selectionEnd] : null;
    root.textContent = '';
    build();
    const stage = stageNow();
    const fresh = stage !== drawnStage;
    drawnStage = stage;
    const again = key ? root.querySelector(`[data-key="${key}"]`) : null;
    keptKey = fresh ? null : key;
    if (again && !fresh) {
      again.focus({ preventScroll: true });
      if (caret) again.setSelectionRange?.(caret[0], caret[1]);
    } else if (fresh && stage !== 'loading') {
      (root.querySelector('input') ?? root.querySelector('h2'))?.focus({ preventScroll: true });
    }
  }

  return { root, paint };
}

/** The page's storage (the game's own, through its seam), or a map for this visit where the browser refuses it: the
 *  page still works, and says nothing. */
function pageStorage(/** @type {any} */ store) {
  try {
    store.getItem('dagger.account.session');
    return store;
  } catch {
    const kept = new Map();
    return {
      getItem: (/** @type {string} */ key) => kept.get(key) ?? null,
      setItem: (/** @type {string} */ key, /** @type {string} */ value) => kept.set(key, String(value)),
      removeItem: (/** @type {string} */ key) => kept.delete(key),
    };
  }
}

/** Mount the page into #app, sign in with the stored session if there is one, and open the stage the address names. */
export async function startAccountPage(doc = document, win = /** @type {any} */ (globalThis), store = appStorage()) {
  const host = doc.getElementById('app');
  if (!host) return null;
  const storage = pageStorage(store);
  /** @type {{ paint: () => void } | null} */
  let page = null;
  const flow = AccountFlow({
    io: {
      fetch: (/** @type {any[]} */ ...args) => win.fetch(.../** @type {[any, any]} */ (args)),
      base: serviceBase(storage),
    },
    storage,
    onChange: () => {
      if (flow.stage === 'out' && !flow.busy) {
        // signed out, the page is the sign-in form - with what the flow had to say kept
        flow.go(landingStage(''), { error: flow.error, note: flow.note });
        return;
      }
      page?.paint();
    },
  });
  page = accountPage(doc, flow);
  host.replaceChildren(page.root);
  page.paint();
  await flow.start();
  if (flow.stage === 'out' || flow.stage === 'login') flow.go(landingStage(win.location?.hash ?? ''));
  win.addEventListener?.('hashchange', () => {
    if (!flow.account && !flow.busy && flow.stage !== 'code') flow.go(landingStage(win.location.hash));
  });
  // back from Discord's sign-in in another tab, or with a code typed in Discord: the account is read again, so the
  // link shows - on the focus, and now and then while a code lives
  const reread = () => {
    if (flow.stage === 'in' && !flow.busy && (flow.discordSignIn || flow.discordCode)) flow.refresh();
  };
  win.addEventListener?.('focus', reread);
  win.setInterval?.(() => {
    if (Number(flow.discordCode?.expiresAt) * 1000 > Date.now()) reread();
  }, DISCORD_WATCH_MS);
  // the game in another tab signed out, or in: the page follows
  win.addEventListener?.('storage', (/** @type {StorageEvent} */ e) => {
    if (e.key === 'dagger.account.session' && !flow.busy && flow.stage !== 'code') flow.start();
  });
  return flow;
}

if (typeof document !== 'undefined' && document.getElementById?.('app')?.dataset?.page === 'account')
  startAccountPage();
