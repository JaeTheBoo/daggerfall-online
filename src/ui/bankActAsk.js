// @ts-check
// The bank's windows ask their acts of the realm (systems/realmActs.js) when a realm character plays through its home:
// the server judges each one, and on its yes the window's own transaction runs as the page's half (the scenes a ship
// adds, the words a deposit says), its gold put right by the home's change. Offline, and with no home, the windows
// run as they always did.
import { actEntity, doAct, actAskingText } from '../systems/realmActs.js';
import { TRANSACTION_TYPE } from '../systems/banking.js';

/** Each amount the bank window takes, as the act that moves it. */
export const BANK_ACT_OF_TYPE = Object.freeze({
  [TRANSACTION_TYPE.Depositing_gold]: 'deposit',
  [TRANSACTION_TYPE.Withdrawing_gold]: 'withdraw',
  [TRANSACTION_TYPE.Withdrawing_Letter]: 'letter',
  [TRANSACTION_TYPE.Repaying_loan]: 'repay',
  [TRANSACTION_TYPE.Borrowing_loan]: 'borrow',
});

/** @type {any} the bank window open now, which says what the ship list's ask answered */
let bankOpen = null;
/** Where the ship list was opened: the bank's region, and whether its town is a port. */
let shipAt = { r: 0, p: 0 };

/** Whether the bank's acts go through the realm's home now. */
export const bankThroughHome = () => !!actEntity();
/** The bank window that opened last: it shows the ship list's answer. @param {any} win */
export const bankWindowOpened = (win) => {
  bankOpen = win;
};
/** The ship list opens at bank region `r`, in a port town or not. @param {number} r @param {boolean} port */
export const shipListAt = (r, port) => {
  shipAt = { r, p: port ? 1 : 0 };
};

/**
 * Act `k` with arguments `a`, asked of the home; `half` is the window's own transaction, run on the yes. Answers the
 * act's `{ ok, text, half }`, `half` what the window's transaction answered.
 * @param {string} k @param {any} a @param {() => any} half
 */
export const bankAsk = (k, a, half) => doAct(actEntity(), k, a, { half });

/** The words a window shows while the realm judges. */
export const bankAskingText = () => actAskingText();

/**
 * Ship `s` bought from the ship list, asked of the home: the list's own buy is the page's half. The answer is said in
 * the bank window, as the list's own result is. @param {number} s @param {() => any} buy
 */
export function shipBuyAsk(s, buy) {
  bankOpen?._lines?.([actAskingText()]);
  return bankAsk('shipBuy', { r: shipAt.r, s, p: shipAt.p }, buy).then((out) => {
    if (!out.ok) bankOpen?._lines?.([out.text]);
    else if (bankOpen) {
      bankOpen.box = null;
      if (out.half && typeof out.half === 'object' && Number.isFinite(out.half.result)) bankOpen._popup?.(out.half.result, 0);
    }
    return out;
  });
}
