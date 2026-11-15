// @ts-check
// The desk's privacy rows: what stands against the account, its record, and its appeal. Reasons and answers are
// words a person wrote, and are set as text, never as markup.
import { t } from '../../systems/textManager.js';
import { deskDay } from './accountDesk.js';

/** A ban with this end has none (net/safety/safetyLaw.js BAN_FOREVER). */
export const FOREVER = 253402300799;

const line = (/** @type {any} */ doc, /** @type {string} */ tag, /** @type {string} */ text, cls = '') => {
  const node = doc.createElement(tag);
  if (cls) node.className = cls;
  node.textContent = text;
  return node;
};

/** What stands against an account, as one sentence; an account in good standing is said so. @param {any} sanction @param {string} locale */
export function sanctionText(sanction, locale) {
  if (!sanction) return t('site.desk.standingGood', 'Your account is in good standing.');
  if (sanction.kind === 'mute') return t('site.desk.muted', 'Muted in chat until {day}.', { day: deskDay(sanction.until, locale) });
  if (sanction.until >= FOREVER) return t('site.desk.bannedForGood', 'Banned, with no end date.');
  return t('site.desk.banned', 'Banned until {day}.', { day: deskDay(sanction.until, locale) });
}

const KINDS = /** @type {Record<string, () => string>} */ ({
  mute: () => t('site.desk.actMute', 'Muted'),
  unmute: () => t('site.desk.actUnmute', 'Mute lifted'),
  ban: () => t('site.desk.actBan', 'Banned'),
  unban: () => t('site.desk.actUnban', 'Ban lifted'),
});

const STATES = /** @type {Record<string, () => string>} */ ({
  open: () => t('site.desk.appealOpen', 'Waiting for an answer'),
  granted: () => t('site.desk.appealGranted', 'Granted'),
  upheld: () => t('site.desk.appealUpheld', 'Not granted'),
});

/**
 * The standing: the sentence, the reason where one was given, and the record, newest first.
 * @param {any} doc @param {any} into @param {any} standing the service's answer @param {string} locale
 */
export function drawStanding(doc, into, standing, locale) {
  const sanction = standing?.sanction ?? null;
  const rows = [line(doc, 'p', sanctionText(sanction, locale), sanction ? 'lede warn' : 'lede')];
  if (sanction?.reason) rows.push(line(doc, 'p', t('site.desk.reason', 'Reason: {reason}', { reason: sanction.reason }), 'lede'));
  const history = (standing?.history ?? []).filter((/** @type {any} */ each) => each && KINDS[each.kind]);
  if (history.length) {
    const list = doc.createElement('ul');
    list.className = 'live';
    list.append(
      ...history.map((/** @type {any} */ each) => {
        const row = doc.createElement('li');
        row.className = 'panel';
        row.append(line(doc, 'span', KINDS[each.kind](), 'name'));
        if (each.reason) row.append(line(doc, 'span', String(each.reason), 'place'));
        row.append(line(doc, 'span', deskDay(each.at, locale), 'place'));
        return row;
      }),
    );
    rows.push(list);
  }
  into.replaceChildren(...rows);
  return history.length;
}

/**
 * The newest appeal: its state, its words, and the answer once there is one. Empty when there is none.
 * @param {any} doc @param {any} into @param {any} appeal @param {string} locale
 */
export function drawAppeal(doc, into, appeal, locale) {
  if (!appeal || !STATES[appeal.status]) {
    into.replaceChildren();
    return false;
  }
  const card = doc.createElement('div');
  card.className = 'panel';
  card.append(line(doc, 'h3', STATES[appeal.status]()));
  card.append(line(doc, 'p', t('site.desk.appealSent', 'Sent {day}', { day: deskDay(appeal.createdAt, locale) }), 'note'));
  card.append(line(doc, 'p', String(appeal.text ?? ''), 'quote'));
  if (appeal.answer) card.append(line(doc, 'p', t('site.desk.appealAnswer', 'Answer: {answer}', { answer: appeal.answer })));
  into.replaceChildren(card);
  return true;
}

/** The sentence over an account that asked to be deleted. @param {{ dueAt: number }} deletion @param {string} locale */
export function deletionText(deletion, locale) {
  return t('site.desk.deleteDue', 'This account will be deleted on {day}.', { day: deskDay(deletion.dueAt, locale) });
}

/** The name of the file a copy of the data is saved as. @param {number} atS */
export const exportFileName = (atS) => `dfo-online-account-${new Date((Number.isFinite(atS) ? atS : 0) * 1000).toISOString().slice(0, 10)}.json`;
