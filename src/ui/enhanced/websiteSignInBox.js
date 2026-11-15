// @ts-check
// The box the account window shows while this device is being signed in from the website: the code to approve, the
// button that opens the website on it, and Cancel. It is the window's own, built of the window's own parts.
import { t } from '../../systems/textManager.js';
import { websiteSignIn } from '../../net/websiteSignIn.js';
import { accountRefusalText } from '../../net/accountClient.js';

/** What the box says when the code ran out, and when the service has no code to give. */
const goneText = () => t('account.website.gone', 'The code ran out. Try again.');
const offText = () => t('account.website.off', 'Signing in with the website is not available right now.');

/**
 * Open the box. `onDone(session)` is called once: with the session when the website approved the code, with null
 * when the player cancelled or it failed (after `onSay` said why).
 * @param {any} doc
 * @param {{ io: any, label?: string|null, open: (url: string) => void, onDone: (session: any) => void, onSay: (sentence: string, bad?: boolean) => void, sign?: typeof websiteSignIn }} how
 */
export function websiteSignInBox(doc, { io: via, label = null, open, onDone, onSay, sign = websiteSignIn }) {
  const make = (/** @type {string} */ tag, /** @type {string} */ cls, /** @type {string} */ text = '') => {
    const node = doc.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  };
  // the window's own classes (enhancedAccount.js): a section, a field's label, a line of meta, the account's name
  const root = make('section', 'acctsec');
  const code = make('span', 'acctname');
  const openIt = make('button', 'act primary', t('account.website.open', 'Open the website'));
  const cancel = make('button', 'act', t('account.website.cancel', 'Cancel'));
  openIt.type = 'button';
  cancel.type = 'button';
  openIt.disabled = true;
  root.append(
    make('span', 'fieldlabel', t('account.card.act.website', 'Sign in with the website')),
    make('p', 'meta', t('account.website.text', 'Open the website and approve this code. This window then signs in by itself.')),
    code,
    openIt,
    cancel,
  );
  const flow = sign({ io: via, label });
  let done = false;
  const finish = (/** @type {any} */ session) => {
    if (done) return;
    done = true;
    flow.cancel();
    onDone(session);
  };
  cancel.onclick = () => finish(null);
  flow.start().then(async (/** @type {any} */ started) => {
    if (done) return;
    if (!started.ok) {
      onSay(started.error === 'device-off' ? offText() : accountRefusalText(started.error), true);
      return finish(null);
    }
    code.textContent = started.code;
    openIt.disabled = false;
    openIt.onclick = () => open(started.url);
    const answer = /** @type {any} */ (await flow.until());
    if (done) return undefined;
    if (answer.ok) return finish(answer.data);
    if (answer.error !== 'cancelled') onSay(answer.error === 'device-gone' ? goneText() : accountRefusalText(answer.error), true);
    return finish(null);
  });
  return { root, cancel: () => finish(null) };
}
