// @ts-check
// The bank's and the ship's realm acts (net/realm/actKinds.js): each one's rule over banking.js, which the judge runs on
// the server's copy of the character and the page runs as its half of an answer. Online gold moves in the Empire's
// account, and a loan stands in its own region's row. A loan falls due on the held clock: the home hands the borrow
// its held minutes (`m`) and the sky's (`c`), never the page. Each rule answers { ok, text }, in the bank's own words.
import {
  TRANSACTION_RESULT,
  SHIP_TYPES,
  SHIP_COORDS,
  SHIP_INTERIOR_MAP_IDS,
  LOAN_REPAY_MINUTES,
  createBankAccounts,
  blankAccount,
  padRegionTable,
  depositGold,
  withdrawGold,
  depositAllLetters,
  withdrawLetter,
  repayLoan,
  borrowLoan,
  purchaseShip,
  sellShip,
  buyShipDecision,
  ownedShipType,
  hasLoan,
  shipSellPrice,
  goldRegion,
} from './banking.js';
import { goldAmount, totalGoldAmount, deductGold, addGold } from './court.js';
import { carriedWeight, LETTER_OF_CREDIT_TEMPLATE } from './inventory.js';
import { entityMaxEncumbrance } from '../combat/formulas.js';
import { addPermanentScene, removePermanentScene, createSceneCache, interiorSceneName, worldSceneName } from './sceneCache.js';
import { BUILDING_KEY_0 } from './talk/talkTopics.js';
import { t } from './textManager.js';
import { actPlaceOf } from './actPlace.js';

/** The account table, a row for every region, made where the character has none. @param {any} entity */
export function accountsOf(entity) {
  const rows = Array.isArray(entity.bankAccounts) && entity.bankAccounts.length ? entity.bankAccounts : createBankAccounts();
  entity.bankAccounts = padRegionTable(rows, blankAccount);
  return entity.bankAccounts;
}

/** The purse banking.js's transactions take, over the character itself: the coins, the wagon's coin, the pack's
 *  letters, and the weight the coin adds. @param {any} entity */
export function bankPurseOf(entity) {
  const wagonStack = () => (entity.wagonItems ?? []).find((/** @type {any} */ i) => i.group === 'Currency') ?? null;
  return {
    gold: () => goldAmount(entity),
    totalGold: () => totalGoldAmount(entity),
    deductGold: (/** @type {number} */ n) => deductGold(entity, n),
    addGold: (/** @type {number} */ n) => addGold(entity, n, 'told'),
    wagonGold: () => wagonStack()?.stackCount ?? 0,
    takeWagonGold: (/** @type {number} */ n) => {
      const st = wagonStack();
      if (!st) return;
      st.stackCount -= n;
      if (st.stackCount < 1) entity.wagonItems.splice(entity.wagonItems.indexOf(st), 1);
    },
    takeLetter: () => {
      const i = (entity.items ?? []).findIndex((/** @type {any} */ it) => it.templateIndex === LETTER_OF_CREDIT_TEMPLATE);
      return i < 0 ? null : entity.items.splice(i, 1)[0];
    },
    addLetter: (/** @type {any} */ loc) => {
      (entity.items ??= []).unshift(loc);
    },
    carriedWeightKg: () => carriedWeight(entity),
    maxEncumbranceKg: () => entityMaxEncumbrance(entity),
  };
}

/** The ship's two scenes, its deck in the world and its cabin. @param {number} ship */
const shipScenes = (ship) => [
  worldSceneName(SHIP_COORDS[ship].x, SHIP_COORDS[ship].y),
  interiorSceneName(SHIP_INTERIOR_MAP_IDS[ship], BUILDING_KEY_0),
];
/** The cabin's row in `sceneDecorPaid`. @param {number} ship */
export const cabinRow = (ship) => interiorSceneName(SHIP_INTERIOR_MAP_IDS[ship], BUILDING_KEY_0);

const yes = (/** @type {string} */ text) => ({ ok: true, text });
const no = (/** @type {string} */ text) => ({ ok: false, text });

/** The bank's words for a result that refuses. @param {number} result */
function refusalText(result) {
  const R = TRANSACTION_RESULT;
  switch (result) {
    case R.NOT_ENOUGH_GOLD:
      return t('bank.act.noGold', 'You do not have that much gold.');
    case R.NOT_ENOUGH_ACCOUNT:
      return t('bank.act.noAccount', 'Your account does not hold that much.');
    case R.TOO_HEAVY:
      return t('bank.act.heavy', 'You cannot carry that much gold.');
    case R.NOT_ENOUGH_ACCOUNT_LOC:
      return t('bank.act.noLetter', 'Your account cannot pay for the letter and its fee.');
    case R.LOC_REQUEST_TOO_SMALL:
      return t('bank.act.letterSmall', 'A letter of credit is worth at least 100 gold.');
    case R.LOAN_REQUEST_TOO_HIGH:
      return t('bank.act.loanHigh', 'The bank will not lend you that much.');
    case R.LOAN_REQUEST_TOO_LOW:
      return t('bank.act.loanLow', 'The bank lends at least 100 gold.');
    case R.ALREADY_HAVE_LOAN:
      return t('bank.act.loanOpen', 'Repay your loan before you borrow again.');
    case R.ALREADY_DEFAULTED:
      return t('bank.act.defaulted', 'The bank lends nothing to one who did not repay a loan.');
    case R.ALREADY_OWN_SHIP:
      return t('bank.act.shipOwned', 'You already own a ship.');
    case R.NOT_PORT_TOWN:
      return t('bank.act.notPort', 'You can buy a ship only in a port town.');
    default:
      return t('realm.act.refused', 'The realm refused this change. Try again later.');
  }
}
/** A transaction's result as a rule's answer. @param {number} result @param {string} done */
const answerOf = (result, done) => (result === TRANSACTION_RESULT.NONE ? yes(done) : no(refusalText(result)));

/** A bank's building type in the game's files (DFLocation.BuildingTypes). */
const BANK_BUILDING = 3;
/**
 * Whether an account's act stands where the home seated it: a building of the account's region the files read as a
 * bank, or one whose layout they do not read. A page's own run names no seat. @param {any} a
 */
function atBank(a) {
  const place = actPlaceOf(a);
  if (place === null) return true;
  // a block that names no type (the files' -1) is unread, not another trade's building
  const type = place !== false ? place.building?.type ?? -1 : -1;
  return place !== false && place.kind === 'interior' && place.regionIndex === a.r && (type < 0 || type === BANK_BUILDING);
}
/** An account's rule, worked only at its region's bank. @param {(entity: any, a: any) => { ok: boolean, text: string }} rule */
const banked = (rule) => (/** @type {any} */ entity, /** @type {any} */ a) => (atBank(a) ? rule(entity, a) : no(refusalText(-1)));

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const BANK_RULES = Object.freeze({
  deposit: banked((entity, a) =>
    answerOf(
      depositGold(accountsOf(entity), a.r, a.g, bankPurseOf(entity)),
      t('bank.act.deposited', 'You deposited {g, number} gold.', { g: a.g }),
    )),
  withdraw: banked((entity, a) =>
    answerOf(
      withdrawGold(accountsOf(entity), a.r, a.g, bankPurseOf(entity)),
      t('bank.act.withdrew', 'You withdrew {g, number} gold.', { g: a.g }),
    )),
  depositLetters: banked((entity, a) => {
    const purse = bankPurseOf(entity);
    if (!(entity.items ?? []).some((/** @type {any} */ it) => it?.templateIndex === LETTER_OF_CREDIT_TEMPLATE))
      return no(t('bank.act.noLetters', 'You carry no letters of credit.'));
    return answerOf(
      depositAllLetters(accountsOf(entity), a.r, purse),
      t('bank.act.lettersIn', 'You deposited your letters of credit.'),
    );
  }),
  letter: banked((entity, a) =>
    answerOf(
      withdrawLetter(accountsOf(entity), a.r, a.g, bankPurseOf(entity)),
      t('bank.act.letterOut', 'The bank wrote you a letter of credit for {g, number} gold.', { g: a.g }),
    )),
  // an overpayment pays the loan off, and is a yes (banking.js repayLoan clamps it)
  repay: banked((entity, a) => {
    const accounts = accountsOf(entity);
    if (!hasLoan(accounts, a.r)) return no(t('bank.act.noLoan', 'You have no loan to repay.'));
    const r = /** @type {{ result: number, amount: number }} */ (repayLoan(accounts, a.r, a.g, bankPurseOf(entity)));
    if (r.result === TRANSACTION_RESULT.OVERPAID_LOAN) r.result = TRANSACTION_RESULT.NONE;
    if (!hasLoan(accounts, a.r)) delete entity.loanHeldDue;
    return answerOf(r.result, t('bank.act.repaid', 'You repaid {g, number} gold of your loan.', { g: r.amount }));
  }),
  borrow: banked((entity, a) => {
    const accounts = accountsOf(entity);
    const now = Number.isSafeInteger(a.c) ? a.c : 0;
    const result = borrowLoan(accounts, a.r, a.g, { level: entity.level ?? 1, nowMinutes: now });
    if (result === TRANSACTION_RESULT.NONE && Number.isSafeInteger(a.m)) entity.loanHeldDue = a.m + LOAN_REPAY_MINUTES;
    return answerOf(result, t('bank.act.lent', 'The bank lent you {g, number} gold. Repay it within a year.', { g: a.g }));
  }),
  shipBuy: (entity, a) => {
    const d = buyShipDecision({ ownsShip: ownedShipType(entity) !== SHIP_TYPES.None, isPortTown: a.p === 1 });
    if (d.kind === 'refuse') return no(refusalText(d.result));
    const cache = (entity.sceneCache ??= createSceneCache());
    const r = purchaseShip(accountsOf(entity), a.r, a.s, entity, bankPurseOf(entity), {
      addPermanentScene: (/** @type {number} */ s) => {
        for (const name of shipScenes(s)) addPermanentScene(cache, name);
      },
    });
    if (r.kind === 'refuse') return no(t('bank.act.shipGold', 'You cannot afford this ship.'));
    return yes(t('bank.act.shipBought', 'You bought a ship.'));
  },
  // the cabin's decor pays back only what the server recorded for it (sceneDecorPaid), never what the page says
  shipSell: (entity, a) => {
    const ship = ownedShipType(entity);
    const accounts = accountsOf(entity);
    const cache = (entity.sceneCache ??= createSceneCache());
    const r = sellShip(accounts, a.r, entity, {
      removePermanentScene: (/** @type {number} */ s) => {
        for (const name of shipScenes(s)) removePermanentScene(cache, name);
      },
    });
    if (r.kind === 'none') return no(t('bank.act.noShip', 'You do not own a ship.'));
    if (r.kind === 'crossed') return no(t('bank.act.shipCrossed', 'The bank does not buy back this ship.'));
    const paid = entity.sceneDecorPaid?.[cabinRow(ship)] ?? 0;
    if (paid > 0) {
      accounts[goldRegion(accounts, a.r)].accountGold += paid;
      delete entity.sceneDecorPaid[cabinRow(ship)];
    }
    return yes(t('bank.act.shipSold', 'You sold your ship for {g, number} gold.', { g: shipSellPrice(ship) + paid }));
  },
});
