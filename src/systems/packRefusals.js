// @ts-check
// The line a player reads when the home takes pieces back out of the pack (packWatch.js): the first piece by its
// name, how many more went with it, and why, in plain words. One line an answer, so a busy read never floods the
// screen. A piece the home refuses is never gone with no word.
import { hudText } from './notify.js';
import { itemLongName } from './item/itemInfo.js';
import { t } from './textManager.js';

/** Why the home refused a piece, as the player reads it, in their language when it is read. A reason not named here
 *  reads as `source`. */
export const REFUSED_WHY = Object.freeze({
  get law() { return t('realm.pack.why.law', 'The game does not make a piece like it.'); },
  get gold() { return t('realm.pack.why.gold', 'You did not have the gold it costs.'); },
  get gone() { return t('realm.pack.why.gone', 'It had already left your pack.'); },
  get changed() { return t('realm.pack.why.changed', 'It changed after you put it down.'); },
  get source() { return t('realm.pack.why.source', 'The server does not know where it came from.'); },
  get wait() { return t('realm.pack.why.wait', 'Its owner never let it go.'); },
  get kept() { return t('realm.pack.why.kept', 'It comes back when the quest step that gives it is done.'); },
  get save() { return t('realm.pack.why.save', 'The server has no record of it in your pack.'); },
  get broker() { return t('realm.pack.why.broker', 'The Broker does not sell it today.'); },
  get embers() { return t('realm.pack.why.embers', 'The server holds no record of the embers it cost.'); },
  get spent() { return t('realm.pack.why.spent', 'The server gave it once already.'); },
  get panoply() { return t('realm.pack.why.panoply', 'The server holds no record that this character bought it this week.'); },
});

/** A piece's name as the inventory shows it, or its own field's. @param {any} it */
function nameOf(it) {
  try {
    const name = itemLongName(it);
    if (typeof name === 'string' && name.trim()) return name.trim();
  } catch {
    // a record the names cannot read is named by its own field
  }
  return typeof it?.name === 'string' && it.name.trim() ? it.name : t('realm.pack.aPiece', 'a piece');
}

/**
 * The one line for an answer's refusals, or '' for none. Each refusal is a piece, how many of it left the pack, and
 * the home's reason. @param {{ it: any, n: number, no: string }[]} refused
 */
export function refusedLine(refused) {
  const gone = refused.filter((r) => r && Number.isSafeInteger(r.n) && r.n > 0);
  if (!gone.length) return '';
  const first = gone[0];
  const why = Object.hasOwn(REFUSED_WHY, first.no) ? REFUSED_WHY[/** @type {keyof typeof REFUSED_WHY} */ (first.no)] : REFUSED_WHY.source;
  const what = first.n > 1 ? `${nameOf(first.it)} (${first.n})` : nameOf(first.it);
  const more = gone.length - 1;
  return more === 0
    ? t('realm.pack.tookBack', 'The server took back {what}. {why}', { what, why })
    : t('realm.pack.tookBackMore', 'The server took back {what} {more, plural, one {and one more piece} other {and # more pieces}}. {why}', { what, more, why });
}

/**
 * The one line for sold pieces no counter took, which are back in the pack, or '' for none.
 * @param {{ it: any, n: number }[]} back
 */
export function unsoldLine(back) {
  const kept = back.filter((r) => r && Number.isSafeInteger(r.n) && r.n > 0);
  if (!kept.length) return '';
  const one = kept[0];
  const what = one.n > 1 ? `${nameOf(one.it)} (${one.n})` : nameOf(one.it);
  const more = kept.length - 1;
  return more === 0
    ? t('realm.pack.unsold', 'The counter could not buy {what}. {single, select, yes {It is} other {They are}} back in your pack.', { what, single: one.n === 1 ? 'yes' : 'no' })
    : t('realm.pack.unsoldMore', 'The counter could not buy {what} {more, plural, one {and one more piece} other {and # more pieces}}. They are back in your pack.', { what, more });
}

/** Tells the player the line for sold pieces put back, if there is one. @param {{ it: any, n: number }[]} back */
export function tellUnsold(back) {
  const line = unsoldLine(back);
  try {
    if (line) hudText(line);
  } catch (e) {
    console.warn('[realm] the unsold line was not shown', e);
  }
  return line;
}

/** Tells the player the line for `refused`, if there is one. @param {{ it: any, n: number, no: string }[]} refused */
export function tellRefused(refused) {
  const line = refusedLine(refused);
  try {
    if (line) hudText(line);
  } catch (e) {
    // a host that cannot speak loses the line, never the watch's answer
    console.warn('[realm] the refused line was not shown', e);
  }
  return line;
}
