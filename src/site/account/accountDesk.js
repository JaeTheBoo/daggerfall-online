// @ts-check
// The account's desk, drawn from the service's answers: who you are, your online characters, your devices, your
// cloud saves and what is linked. Every word a player wrote (a name, a save's title, a device's label) is set as
// text, never as markup.
import { t } from '../../systems/textManager.js';

/** A day in the reader's own calendar. @param {number} atS @param {string} locale */
export function deskDay(atS, locale) {
  if (!Number.isFinite(atS)) return '';
  try {
    return new Intl.DateTimeFormat(locale, { year: 'numeric', month: 'short', day: 'numeric' }).format(new Date(atS * 1000));
  } catch {
    return new Date(atS * 1000).toISOString().slice(0, 10);
  }
}

/** A size in the unit a person reads. @param {number} bytes */
export function deskSize(bytes) {
  const size = Math.max(0, Number(bytes) || 0);
  return size >= 1024 * 1024 ? `${(size / (1024 * 1024)).toFixed(1)} MB` : `${Math.max(1, Math.round(size / 1024))} KB`;
}

const line = (/** @type {any} */ doc, /** @type {string} */ tag, /** @type {string} */ text, cls = '') => {
  const node = doc.createElement(tag);
  if (cls) node.className = cls;
  node.textContent = text;
  return node;
};

/** A press on a row's button runs once at a time: the button is held while its act runs, and given back after. */
const heldPress = (/** @type {any} */ button, /** @type {() => any} */ act) => async () => {
  if (button.hasAttribute('disabled')) return undefined;
  button.setAttribute('disabled', '');
  try {
    return await act();
  } finally {
    button.removeAttribute('disabled');
  }
};

/** A term and its value, as one row of a list. */
const pair = (/** @type {any} */ doc, /** @type {string} */ term, /** @type {string} */ value) => {
  const row = doc.createElement('div');
  row.append(line(doc, 'dt', term), line(doc, 'dd', value));
  return row;
};

/**
 * The profile: the name, whether it is a guest's or a registered account, when it registered, the time played, the
 * recovery codes left and the Aurum held.
 * @param {any} doc @param {any} into @param {any} data the service's account read @param {string} locale
 */
export function drawProfile(doc, into, data, locale) {
  const account = data?.account ?? {};
  const rows = [pair(doc, t('site.desk.name', 'Name'), String(account.name ?? ''))];
  rows.push(pair(doc, t('site.desk.kind', 'Account'), account.kind === 'linked' ? t('site.desk.kindLinked', 'Registered') : t('site.desk.kindGuest', 'Guest')));
  if (Number.isSafeInteger(account.registeredAt)) rows.push(pair(doc, t('site.desk.since', 'Registered'), deskDay(account.registeredAt, locale)));
  rows.push(pair(doc, t('site.desk.played', 'Time played'), t('site.desk.hours', '{n, plural, one {# hour} other {# hours}}', { n: Math.floor((Number(account.playedS) || 0) / 3600) })));
  if (Number.isSafeInteger(account.recoveryLeft)) rows.push(pair(doc, t('site.desk.codes', 'Recovery codes'), t('site.desk.codesLeft', '{n, plural, one {# left} other {# left}}', { n: account.recoveryLeft })));
  if (Number.isSafeInteger(data?.aurum?.balance)) rows.push(pair(doc, t('site.desk.aurum', 'Aurum'), String(data.aurum.balance)));
  into.replaceChildren(...rows);
  return rows.length;
}

/**
 * The online characters, most recently played first.
 * @param {any} doc @param {any} into @param {any[]} characters
 */
export function drawCharacters(doc, into, characters) {
  const good = (characters ?? []).filter((each) => each && typeof each.name === 'string');
  if (!good.length) {
    into.replaceChildren(line(doc, 'p', t('site.desk.charsNone', 'No online characters yet. Make one in the game.'), 'note'));
    return 0;
  }
  into.replaceChildren(
    ...good.map((each) => {
      const card = doc.createElement('div');
      card.className = 'panel';
      card.append(line(doc, 'h3', each.name));
      const facts = [];
      if (Number.isSafeInteger(each.summary?.level)) facts.push(t('site.desk.level', 'Level {level}', { level: each.summary.level }));
      for (const fact of [each.summary?.race, each.summary?.className, each.summary?.region]) if (typeof fact === 'string' && fact) facts.push(fact);
      if (facts.length) card.append(line(doc, 'p', facts.join(', ')));
      if (each.playing) card.append(line(doc, 'p', t('site.desk.playing', 'Playing now'), 'state good'));
      return card;
    }),
  );
  return good.length;
}

/**
 * The devices signed in, this one marked, every other with its Sign out.
 * @param {any} doc @param {any} into @param {any[]} devices @param {string|null} mine this device's session id @param {string} locale
 * @param {((device: any, button: any) => void)|null} [onClose]
 */
export function drawDevices(doc, into, devices, mine, locale, onClose = null) {
  const good = (devices ?? []).filter((each) => each && typeof each.sessionId === 'string');
  into.replaceChildren(
    ...good.map((each) => {
      const row = doc.createElement('li');
      row.className = 'panel';
      row.append(line(doc, 'span', each.label || t('site.desk.deviceUnnamed', 'Unnamed device'), 'name'));
      if (each.sessionId === mine) row.append(line(doc, 'span', t('site.desk.deviceThis', 'This device'), 'state good'));
      if (Number.isSafeInteger(each.lastSeen)) row.append(line(doc, 'span', t('site.desk.deviceSeen', 'Last seen {day}', { day: deskDay(each.lastSeen, locale) }), 'place'));
      if (onClose && each.sessionId !== mine) {
        const button = line(doc, 'button', t('site.desk.deviceSignOut', 'Sign out'), 'btn small');
        button.setAttribute('type', 'button');
        button.addEventListener('click', () => onClose(each, button));
        row.append(button);
      }
      return row;
    }),
  );
  return good.length;
}

/**
 * The saves in the cloud, each with its Delete. A press asks once more before it deletes: `onDelete` is called on
 * the second press, with the save.
 * @param {any} doc @param {any} into @param {any[]} saves @param {string} locale @param {(save: any, button: any) => void} onDelete
 */
export function drawSaves(doc, into, saves, locale, onDelete) {
  const good = (saves ?? []).filter((each) => each && typeof each.characterId === 'string' && typeof each.saveName === 'string');
  if (!good.length) {
    into.replaceChildren(line(doc, 'p', t('site.desk.savesNone', 'There are no saves in the cloud.'), 'note'));
    return 0;
  }
  into.replaceChildren(
    ...good.map((each) => {
      const row = doc.createElement('li');
      row.className = 'panel';
      row.append(line(doc, 'span', each.characterName ? `${each.characterName}: ${each.saveName}` : each.saveName, 'name'));
      const facts = [deskSize((Number(each.bytes) || 0) + (Number(each.shotBytes) || 0))];
      if (Number.isSafeInteger(each.updatedAt)) facts.unshift(deskDay(each.updatedAt, locale));
      row.append(line(doc, 'span', facts.join(', '), 'place'));
      const button = line(doc, 'button', t('site.desk.saveDelete', 'Delete'), 'btn small');
      button.setAttribute('type', 'button');
      button.addEventListener('click', () => {
        if (button.hasAttribute('data-sure')) return onDelete(each, button);
        button.setAttribute('data-sure', '');
        button.textContent = t('site.desk.saveSure', 'Press again to delete');
      });
      row.append(button);
      return row;
    }),
  );
  return good.length;
}

/** Whether an address is Patreon's own, the only place the link's button may send a player. @param {unknown} link */
export const patreonLinkOk = (link) => typeof link === 'string' && /^https:\/\/www\.patreon\.com\/oauth2\/authorize\?/.test(link);

/**
 * The linked services: Patreon today. `onUnlink` is called by its Unlink.
 * @param {any} doc @param {any} into @param {any} patreon the account read's card @param {() => void} onUnlink
 */
export function drawLinks(doc, into, patreon, onUnlink) {
  const row = doc.createElement('li');
  row.className = 'panel';
  row.append(line(doc, 'span', t('site.desk.patreon', 'Patreon'), 'name'));
  if (!patreon?.on) row.append(line(doc, 'span', t('site.desk.linkOff', 'Not available now'), 'place'));
  else if (patreon.linked) {
    row.append(line(doc, 'span', t('site.desk.linked', 'Linked'), 'state good'));
    const button = line(doc, 'button', t('site.desk.unlink', 'Unlink'), 'btn small');
    button.setAttribute('type', 'button');
    button.addEventListener('click', heldPress(button, onUnlink));
    row.append(button);
  } else if (patreonLinkOk(patreon.link)) {
    const link = line(doc, 'a', t('site.desk.link', 'Link Patreon'), 'btn small');
    link.setAttribute('href', patreon.link);
    link.setAttribute('rel', 'noopener');
    row.append(link);
  } else row.append(line(doc, 'span', t('site.desk.linkNeeds', 'Register to link Patreon'), 'place'));
  into.replaceChildren(row);
  return 1;
}

/**
 * Recovery codes as a list to write down.
 * @param {any} doc @param {any} into @param {string[]} codes
 */
export function drawCodes(doc, into, codes) {
  const good = (codes ?? []).filter((code) => typeof code === 'string' && code);
  into.replaceChildren(...good.map((code) => line(doc, 'li', code)));
  return good.length;
}

/** The codes as the text of a file to keep: a line of what they are, the account's name, then one code a line. @param {string[]} codes @param {string} name */
export function codesFileText(codes, name) {
  return [t('site.desk.codesFile', 'DFO Online recovery codes for {name}. Each code works once.', { name }), '', ...codes, ''].join('\n');
}

/**
 * Discord's row under the linked services: linked and to whom, with its Unlink, or the button that begins linking.
 * It is added below what `drawLinks` drew. A link is a way in, so an account with a password types it first: the
 * first press shows the field, the second sends it. @param {any} doc @param {any} into @param {any} link the service's answer
 * @param {{ onLink: (password: string) => void, onUnlink: () => void, password?: boolean }} act
 */
export function drawDiscordLink(doc, into, link, { onLink, onUnlink, password = false }) {
  if (!link?.on) return 0;
  const row = doc.createElement('li');
  row.className = 'panel';
  row.setAttribute('data-link', 'discord');
  row.append(line(doc, 'span', t('site.desk.discord', 'Discord'), 'name'));
  const button = line(doc, 'button', link.linked ? t('site.desk.unlink', 'Unlink') : t('site.desk.discordLink', 'Link Discord'), 'btn small');
  button.setAttribute('type', 'button');
  if (link.linked) {
    button.addEventListener('click', heldPress(button, onUnlink));
    row.append(line(doc, 'span', link.linked.name ? t('site.desk.discordLinked', 'Linked as {name}', { name: link.linked.name }) : t('site.desk.linked', 'Linked'), 'state good'));
  } else if (password) {
    const field = doc.createElement('input');
    field.className = 'input';
    for (const [name, value] of [['type', 'password'], ['autocomplete', 'current-password'], ['maxlength', '200'], ['aria-label', t('site.account.password', 'Password')], ['placeholder', t('site.account.password', 'Password')]]) field.setAttribute(name, value);
    field.hidden = true;
    const send = heldPress(button, () => {
      if (!field.hidden) return onLink(String(field.value ?? ''));
      field.hidden = false;
      return field.focus?.();
    });
    button.addEventListener('click', send);
    field.addEventListener('keydown', (/** @type {any} */ event) => (event.key === 'Enter' ? send() : undefined));
    row.append(field);
  } else button.addEventListener('click', heldPress(button, () => onLink('')));
  row.append(button);
  for (const old of into.querySelectorAll('[data-link]')) old.remove();
  into.append(row);
  return 1;
}
