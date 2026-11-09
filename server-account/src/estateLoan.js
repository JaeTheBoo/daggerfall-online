// @ts-check
// A realm character's open loan, read off its save: what it still owes the bank, and what is left of its gold once that
// loan is paid. A character with an open loan is not deleted, since the delete would take the debt away with it. A
// fallen's estate pays its loan before its heir takes a share, so a loan cannot be spent and then inherited clean.
import { REALM_EMPIRE_ACCOUNT, REALM_LETTER_TEMPLATE } from '../../src/net/realm/realmGoldLaw.js';
import { ESTATE_SHARE, ESTATE_MAX } from '../../src/systems/legacy/legacyLaw.js';

const gold = (/** @type {unknown} */ v) => Math.max(0, Math.floor(Number(v) || 0));
const accountsOf = (/** @type {any} */ save) =>
  (Array.isArray(save?.bankAccounts) ? save.bankAccounts : []).filter(
    (/** @type {any} */ a) => !!a && typeof a === 'object',
  );

/** What a save owes the bank: every account's `loanTotal`, summed. None is no open loan. @param {any} save */
export const loanOwedOf = (save) => accountsOf(save).reduce((s, a) => s + gold(a.loanTotal), 0);

/**
 * A fallen's loans paid from what it left, measured on the save without changing it: the Empire's account first, then
 * every other account, then the coin, then the letters of credit in the pack. Answers `{ owed, paid, writtenOff, coin,
 * letters }`: `coin` and `letters` are what is left of each, and `writtenOff` the part of the loan nothing could pay.
 * @param {any} save
 */
export function estateLoanOf(save) {
  const owed = loanOwedOf(save);
  const accounts = accountsOf(save);
  const empire = Array.isArray(save?.bankAccounts) ? save.bankAccounts[REALM_EMPIRE_ACCOUNT] : null;
  const order = accounts.includes(empire) ? [empire, ...accounts.filter((a) => a !== empire)] : accounts;
  let due = owed;
  for (const a of order) due -= Math.min(due, gold(a.accountGold));
  const coinHad = gold(save?.goldPieces);
  const coin = coinHad - Math.min(due, coinHad);
  due -= coinHad - coin;
  const lettersHad = (Array.isArray(save?.items) ? save.items : [])
    .filter((/** @type {any} */ it) => it?.templateIndex === REALM_LETTER_TEMPLATE)
    .reduce((/** @type {number} */ s, /** @type {any} */ it) => s + gold(it.value), 0);
  const letters = lettersHad - Math.min(due, lettersHad);
  due -= lettersHad - letters;
  return { owed, paid: owed - due, writtenOff: due, coin, letters };
}

/** The estate a fallen's save hands on once its loans are paid: the family law's share of the coin left, at most its
 *  ceiling. With no loan it is the share of the whole purse, as the family law reckons it. @param {any} save */
export const estateAfterLoansOf = (save) => Math.min(ESTATE_MAX, Math.floor(estateLoanOf(save).coin * ESTATE_SHARE));
