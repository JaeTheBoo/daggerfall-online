// @ts-check
// Decor's realm acts (net/realm/actKinds.js decorPay, decorBack) in a room no online home holds: a deed's house, the
// ship's or a boat's cabin, the caravan. The judge runs each rule on the server's copy of the character, and the page
// runs it as its half of the answer. The decor law prices each piece (decorLaw.js decorGoldMove), and half of what it
// cost is kept as the room's refund units (`sceneDecorPaid`). A refund pays only from those units, so a room never
// gives back more than was paid for it.
import { decorGoldMove, decorRefund, DECOR_STATIONS } from '../../net/decorLaw.js';
import { DECOR_PAID_MOST, DECOR_PAID_ROWS_MOST } from '../../net/realm/saveOwners.js';
import { accountOfSave, REALM_EMPIRE_ACCOUNT } from '../../net/realm/realmGoldLaw.js';
import { totalGoldAmount, payUndoable, addGold } from '../court.js';
import { t } from '../textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });
const no = (/** @type {string} */ text) => ({ ok: false, text });
const refused = () => no(t('realm.act.refused', 'The realm refused this change. Try again later.'));
/** The rooms' refund units, as the save holds them. @param {any} entity @returns {Record<string, number>} */
const unitsOf = (entity) =>
  entity.sceneDecorPaid && typeof entity.sceneDecorPaid === 'object' && !Array.isArray(entity.sceneDecorPaid)
    ? entity.sceneDecorPaid
    : {};

/**
 * What decor rows cost and the refund units they add, by the decor law: each `[now, was, station?]` pays its growth
 * and a new station's licence, and adds the half of its price that removing it would give back.
 * @param {readonly any[]} rows @returns {{ gold: number, units: number }}
 */
export function decorPayOf(rows) {
  let gold = 0;
  let units = 0;
  for (const [now, was, station = null] of rows) {
    gold -= decorGoldMove(was > 0 ? { paid: was } : null, { paid: now, station }, was).delta;
    units += decorRefund(now) - decorRefund(was);
  }
  return { gold, units };
}

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const DECOR_RULES = Object.freeze({
  // paid from the purse and its letters, then the Empire's account, as a growth payment is (court.js payUndoable)
  decorPay: (entity, a) => {
    if (a.p.some((/** @type {any[]} */ r) => r.length === 3 && !DECOR_STATIONS.includes(r[2]))) return refused();
    const { gold, units } = decorPayOf(a.p);
    const paid = unitsOf(entity);
    const held = (Object.hasOwn(paid, a.w) ? paid[a.w] : 0) + units;
    const rows = Object.keys(paid).length + (Object.hasOwn(paid, a.w) ? 0 : 1);
    if (gold <= 0 || held > DECOR_PAID_MOST || (units > 0 && rows > DECOR_PAID_ROWS_MOST)) return refused();
    const account = accountOfSave(entity, REALM_EMPIRE_ACCOUNT);
    if (totalGoldAmount(entity) + Math.max(0, Number(account?.accountGold) || 0) < gold)
      return no(t('decor.tool.short', 'Not enough gold.'));
    payUndoable(entity, gold, account);
    if (units > 0) entity.sceneDecorPaid = { ...paid, [a.w]: held };
    return DONE;
  },
  // never more than the room's units: a room nothing was recorded for gives nothing back. A sale's goes into the account
  decorBack: (entity, a) => {
    const paid = unitsOf(entity);
    const held = Object.hasOwn(paid, a.w) ? paid[a.w] : 0;
    if (!(held > 0)) return no(t('decor.act.none', "This room's decor holds no gold to give back."));
    const gold = Math.min(a.g, held);
    const account = a.s === 1 ? accountOfSave(entity, REALM_EMPIRE_ACCOUNT) : null;
    if (a.s === 1 && !account) return refused();
    if (account) account.accountGold += gold;
    else addGold(entity, gold, { kind: 'told' });
    const rest = { ...paid };
    if (held > gold) rest[a.w] = held - gold;
    else delete rest[a.w];
    entity.sceneDecorPaid = rest;
    return DONE;
  },
});
