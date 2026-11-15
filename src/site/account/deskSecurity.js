// @ts-check
// The desk's security rows: the account's passkeys, and what a device's code is for. Every word a player wrote is
// set as text, never as markup.
import { t } from '../../systems/textManager.js';
import { deskDay } from './accountDesk.js';

const line = (/** @type {any} */ doc, /** @type {string} */ tag, /** @type {string} */ text, cls = '') => {
  const node = doc.createElement(tag);
  if (cls) node.className = cls;
  node.textContent = text;
  return node;
};

/**
 * A button that asks once more before it acts: the first press changes its words, the second calls `act`.
 * @param {any} doc @param {string} text @param {string} sure @param {(button: any) => void} act
 */
export function sureButton(doc, text, sure, act) {
  const button = line(doc, 'button', text, 'btn small');
  button.setAttribute('type', 'button');
  button.addEventListener('click', () => {
    if (button.hasAttribute('data-sure')) return act(button);
    button.setAttribute('data-sure', '');
    button.textContent = sure;
    return undefined;
  });
  return button;
}

/**
 * The account's passkeys, each with its Remove.
 * @param {any} doc @param {any} into @param {any[]} passkeys @param {string} locale @param {(passkey: any, button: any) => void} onRemove
 */
export function drawPasskeys(doc, into, passkeys, locale, onRemove) {
  const good = (passkeys ?? []).filter((each) => each && typeof each.id === 'string');
  if (!good.length) {
    into.replaceChildren(line(doc, 'p', t('site.desk.passkeyNone', 'No passkeys yet.'), 'note'));
    return 0;
  }
  into.replaceChildren(
    ...good.map((each) => {
      const row = doc.createElement('li');
      row.className = 'panel';
      row.append(line(doc, 'span', each.label || t('site.desk.passkeyUnnamed', 'Passkey'), 'name'));
      const used = Number.isSafeInteger(each.lastUsed)
        ? t('site.desk.passkeyUsed', 'Last used {day}', { day: deskDay(each.lastUsed, locale) })
        : t('site.desk.passkeyNever', 'Not used yet');
      row.append(line(doc, 'span', used, 'place'));
      row.append(sureButton(doc, t('site.desk.passkeyRemove', 'Remove'), t('site.desk.removeSure', 'Press again to remove'), (button) => onRemove(each, button)));
      return row;
    }),
  );
  return good.length;
}

/** What a device's code is for, as the sentence read before it is approved. @param {string|null|undefined} label */
export function deviceForText(label) {
  return label ? t('site.desk.deviceFor', 'This code is for: {label}', { label }) : t('site.desk.deviceForUnnamed', 'This code is for a device with no name.');
}

/** The code a link to the page carries (`#device=ABCD-EFGH`), or an empty string. @param {string} hash */
export function deviceCodeOfHash(hash) {
  const found = /^#?device=([A-Za-z0-9-]{8,9})$/.exec(String(hash ?? ''));
  return found ? found[1].toUpperCase() : '';
}
