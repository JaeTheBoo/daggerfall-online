// @ts-check
// The book's four acts as the page asks them (realmActs.js doAct): a sale, a made spell, an entry's edit and the
// curse's spells. The realm's yes writes the server's whole book, read before the act, so a delete, a swap or a sort
// made while an act waits would come back. An online character's books hold any change while a book act waits, or a
// timed-out act's late answer, which may write the book too (bookActWaits). Offline the act runs at once and no book
// comes back. A paid act's yes, on time or late, asks for a checkpoint at once, so the realm's save holds the gold it
// cost beside the spell.
import { doAct, actWaiting } from '../realmActs.js';
import { askCheckpoint } from '../online/onlineCheckpointClock.js';
import { t } from '../textManager.js';
import { onlineOf } from './spellPrices.js';

/** The acts that cost gold. */
const PAID = Object.freeze(['spellBuy', 'spellMake']);
/** @type {WeakMap<object, number>} each character's book acts not yet answered */
const waiting = new WeakMap();

/** Whether a book act of `entity`'s waits for the realm's answer, or online any act does, a late one too.
 *  @param {any} entity */
export const bookActWaits = (entity) =>
  !!entity && typeof entity === 'object' && ((waiting.get(entity) ?? 0) > 0 || (onlineOf(entity) && actWaiting()));

/** The words for a change the book holds while an act waits. */
export const bookWaitText = () =>
  t('account.refusal.busy', 'Your last dealing with the realm is still being settled. Try again in a moment.');

/**
 * Book act `k` with arguments `a` on `entity`, as doAct asks it, counted while it waits online. A paid act's yes
 * asks for a checkpoint. @param {any} entity @param {string} k @param {any} [a] @returns {Promise<{ ok: boolean, text: string }>}
 */
export function bookAct(entity, k, a = {}) {
  const who = entity && typeof entity === 'object' && onlineOf(entity) ? entity : null;
  if (who) waiting.set(who, (waiting.get(who) ?? 0) + 1);
  const settled = () => {
    if (!who) return;
    const n = (waiting.get(who) ?? 1) - 1;
    if (n > 0) waiting.set(who, n);
    else waiting.delete(who);
  };
  const late = (/** @type {{ ok: boolean }} */ out) => {
    if (out.ok && PAID.includes(k)) askCheckpoint();
    return false;   // the HUD's line says it: the window that asked may be gone
  };
  /** @type {Promise<{ ok: boolean, text: string }>} */
  const asked = new Promise((resolve) => resolve(doAct(entity, k, a, { onLate: late })));
  return asked.then(
    (r) => {
      settled();
      if (r.ok && PAID.includes(k)) askCheckpoint();
      return r;
    },
    (e) => {
      settled();
      throw e;
    },
  );
}
