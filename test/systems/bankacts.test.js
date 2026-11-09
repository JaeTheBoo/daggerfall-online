// The bank's and the ship's realm acts as the game server's judge runs them (game-server/src/actVerdict.js judgeBody,
// src/systems/bankActs.js): online numbers on a save that names no place, the gold answered as coin and paper, the
// online cap, the loan's due date on the held clock, an overpayment, a defaulter's garnish, and the boot's loan pass.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import {
  createBankAccounts,
  createHouses,
  borrowLoan,
  purchaseHouse,
  housePrice,
  calculateMaxBankLoan,
  calculateBankLoanRepayment,
  shipPrice,
  shipSellPrice,
  SHIP_TYPES,
  LOAN_REPAY_MINUTES,
  LOC_COMMISSION,
  EMPIRE_ACCOUNT_REGION,
  TRANSACTION_RESULT,
} from '../../src/systems/banking.js';
import { letterOfCredit } from '../../src/systems/inventory.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { actValid, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { cabinRow } from '../../src/systems/bankActs.js';

const ID = 'r0123456789abcdef0123';
const E = EMPIRE_ACCOUNT_REGION;
const I = '0123456789abcdef';
const ctx = await judgeSetup();
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), ctx);
/** An act as a home asks it, with its id. */
const act = (k, a, save) => judged({ id: ID, k, a: { ...a, i: I }, save });

/**
 * A realm character's save as its page writes it, with no place in it: `rows` are bank rows by region, `letters` the
 * letters of credit in the pack. @param {{ gold?: number, level?: number, rows?: Record<number, any>, letters?: number[], extra?: any }} [o]
 */
function saveOf({ gold = 0, level = 1, rows = {}, letters = [], extra = {} } = {}) {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(entity, { goldPieces: gold, level, characterId: ID, items: letters.map((v) => letterOfCredit(v)) }, extra);
  entity.bankAccounts = createBankAccounts();
  for (const [r, row] of Object.entries(rows)) Object.assign(entity.bankAccounts[r], row);
  const save = JSON.parse(JSON.stringify(snapshotPlayer(entity, { classicMinutes: extra.classicMinutes ?? 0 })));
  for (const k of ['location', 'position', 'regionIndex', 'currentRegion']) delete save[k];
  return save;
}
const row = (out, r) => out.body.set.bankAccounts[r];

test('bank acts: each kind is judged online on a save that names no place, its gold answered as coin and paper (mutants: drop asOnlinePage)', () => {
  const save = saveOf({ gold: 5000, rows: { [E]: { accountGold: 3000 } }, letters: [400] });
  assert.equal(save.location, undefined);
  let out = act('deposit', { r: 40, g: 1200 }, save);
  assert.deepEqual([out.body.ok, out.body.own], [true, { c: -1200 }]);
  assert.deepEqual([row(out, E).accountGold, row(out, 40).accountGold], [4200, 0], "online, every bank's gold is the Empire's");
  out = act('withdraw', { r: 40, g: 700 }, save);
  assert.deepEqual([out.body.own, row(out, E).accountGold], [{ c: 700 }, 2300]);
  out = act('depositLetters', { r: 40 }, save);
  assert.deepEqual([out.body.own, row(out, E).accountGold], [{ p: -400 }, 3400]);
  out = act('letter', { r: 40, g: 1000 }, save);
  assert.deepEqual([out.body.own, row(out, E).accountGold], [{ p: 1000 }, 3000 - Math.trunc(1000 * LOC_COMMISSION)]);
  out = act('borrow', { r: 40, g: 1000, m: 0, c: 0 }, save);
  assert.equal(out.body.own, undefined, 'a loan is paid into the account, not the purse');
  assert.deepEqual([row(out, E).accountGold, row(out, 40).loanTotal], [4000, calculateBankLoanRepayment(1000)]);
  const owing = saveOf({ gold: 5000, rows: { 40: { loanTotal: 550, loanDueDate: 9 } } });
  out = act('repay', { r: 40, g: 300 }, owing);
  assert.deepEqual([out.body.own, row(out, 40).loanTotal], [{ c: -300 }, 250]);
  const rich = saveOf({ rows: { [E]: { accountGold: shipPrice(SHIP_TYPES.Small) } } });
  out = act('shipBuy', { r: 40, s: SHIP_TYPES.Small, p: 1 }, rich);
  assert.deepEqual([out.body.ok, out.body.set.ownedShip, row(out, E).accountGold], [true, SHIP_TYPES.Small, 0]);
  assert.equal(act('shipBuy', { r: 40, s: SHIP_TYPES.Small, p: 0 }, rich).body.why, 'You can buy a ship only in a port town.');
  const owner = saveOf({ extra: { ownedShip: SHIP_TYPES.Large } });
  out = act('shipSell', { r: 40, p: 1 }, owner);
  assert.deepEqual([out.body.ok, out.body.set.ownedShip, row(out, E).accountGold], [true, SHIP_TYPES.None, shipSellPrice(SHIP_TYPES.Large)]);
});

test('bank acts: refused past the account, past the cap, for a second loan and for a crossed ship, in the bank\'s words', () => {
  const save = saveOf({ gold: 100, rows: { [E]: { accountGold: 50 } } });
  assert.equal(act('withdraw', { r: 3, g: 51 }, save).body.why, 'Your account does not hold that much.');
  assert.equal(act('deposit', { r: 3, g: 101 }, save).body.why, 'You do not have that much gold.');
  assert.equal(act('borrow', { r: 3, g: 99, m: 0, c: 0 }, save).body.why, 'The bank lends at least 100 gold.');
  const owing = saveOf({ rows: { 9: { loanTotal: 550, loanDueDate: 9 } } });
  assert.equal(act('borrow', { r: 3, g: 100, m: 0, c: 0 }, owing).body.why, 'Repay your loan before you borrow again.');
  const crossed = saveOf({ extra: { ownedShip: SHIP_TYPES.Small, shipCrossed: true } });
  assert.equal(act('shipSell', { r: 3, p: 1 }, crossed).body.why, 'The bank does not buy back this ship.');
  assert.equal(act('repay', { r: 3, g: 100 }, save).body.why, 'You have no loan to repay.');
});

test('bank acts: the online cap is a tenth of the level\'s, from the server\'s level, and the caller\'s word online (mutants: drop online at borrowLoan\'s cap)', () => {
  const cap = calculateMaxBankLoan(1, true);
  assert.equal(cap, calculateMaxBankLoan(1, false) / 10);
  const save = saveOf();
  assert.equal(act('borrow', { r: 3, g: cap, m: 0, c: 0 }, save).body.ok, true);
  assert.equal(act('borrow', { r: 3, g: cap + 1, m: 0, c: 0 }, save).body.why, 'The bank will not lend you that much.');
  assert.equal(act('borrow', { r: 3, g: cap + 1, m: 0, c: 0 }, saveOf({ level: 3 })).body.ok, true);
  // asked online by a caller that is no online page, the cap is still the online one
  const accounts = createBankAccounts();
  assert.equal(borrowLoan(accounts, 3, cap + 1, { level: 1, online: true }), TRANSACTION_RESULT.LOAN_REQUEST_TOO_HIGH);
  assert.equal(borrowLoan(accounts, 3, cap + 1, { level: 1, online: false }), TRANSACTION_RESULT.NONE);
});

test('bank acts: a loan falls due 518,400 held minutes on, and the boot settles it there and not before (mutants: due at 525,600)', () => {
  assert.equal(LOAN_REPAY_MINUTES, 518_400);
  const out = act('borrow', { r: 3, g: 1000, m: 2000, c: 77 }, saveOf());
  assert.equal(out.body.set.loanHeldDue, 2000 + 518_400);
  assert.equal(row(out, 3).loanDueDate, 77 + 518_400);
  const owed = calculateBankLoanRepayment(1000);
  const lent = (minutes) =>
    saveOf({ rows: { [E]: { accountGold: 300 }, 3: { loanTotal: owed, loanDueDate: 77 + 518_400 } }, extra: { loanHeldDue: 2000 + 518_400, classicMinutes: 9000 } });
  const boot = (minutes) => judged({ id: ID, k: BOOT_KIND, save: { ...lent(minutes), held: { minutes, seconds: 0, raise: null, train: null, night: null } } }).body;
  let b = boot(2000 + 518_399);
  assert.deepEqual([b.set.bankAccounts[3].loanTotal, b.set.bankAccounts[3].loanDueDate, b.set.loanHeldDue], [owed, 9001, 2000 + 518_400], 'one held minute left: the row shows it on the sky');
  b = boot(2000 + 518_400);
  assert.equal(b.set.bankAccounts[E].accountGold, 0, 'due: the accounts pay first');
  assert.deepEqual([b.set.bankAccounts[3].loanTotal, b.set.bankAccounts[3].hasDefaulted, b.report.defaulted], [owed - 300, true, 1]);
});

test('bank acts: an overpayment pays the loan off and is a yes (mutants: refuse OVERPAID_LOAN)', () => {
  const owed = calculateBankLoanRepayment(1000);
  const save = saveOf({ gold: 5000, rows: { 8: { loanTotal: owed, loanDueDate: 9 } }, extra: { loanHeldDue: 600 } });
  const out = act('repay', { r: 8, g: 5000 }, save);
  assert.deepEqual([out.body.ok, out.body.own, row(out, 8).loanTotal, row(out, 8).loanDueDate], [true, { c: -owed }, 0, 0]);
  assert.equal(out.body.set.loanHeldDue, 0, 'no loan, no due date: said, so the home keeps none from before');
});

test("bank acts: a defaulter's deposit is the Empire's first (mutants: skip the garnish)", () => {
  const save = saveOf({ gold: 500, rows: { 30: { loanTotal: 300, hasDefaulted: true } } });
  const out = act('deposit', { r: 30, g: 500 }, save);
  assert.deepEqual([out.body.own, row(out, E).accountGold, row(out, 30).loanTotal], [{ c: -500 }, 200, 0]);
  const letters = act('depositLetters', { r: 30 }, saveOf({ letters: [250], rows: { 30: { loanTotal: 300, hasDefaulted: true } } }));
  assert.deepEqual([letters.body.own, row(letters, E).accountGold, row(letters, 30).loanTotal], [{ p: -250 }, 0, 50]);
});

test('bank boot: the Empire calls in past its cap from the accounts, then the purse and its letters (mutants: skip letters in the call-in; drop the online cap)', () => {
  const kept = calculateBankLoanRepayment(calculateMaxBankLoan(1, true));
  const save = saveOf({ letters: [20_000], rows: { 30: { loanTotal: 20_000, loanDueDate: 1100 } }, extra: { classicMinutes: 100 } });
  const b = judged({ id: ID, k: BOOT_KIND, save: { ...save, held: { minutes: 10, seconds: 0, raise: null, train: null, night: null } } }).body;
  assert.equal(b.ok, true);
  assert.deepEqual(b.own, { p: -(20_000 - kept) }, 'the letter pays what the Empire would not have lent');
  assert.deepEqual([b.set.bankAccounts[30].loanTotal, b.set.bankAccounts[30].hasDefaulted], [kept, false]);
  assert.deepEqual([b.report.called, b.report.paid, b.report.owed], [20_000 - kept, 20_000 - kept, 0]);
  assert.equal(b.set.loanHeldDue, 10 + 1000, 'a loan from before the held clock falls due as many held minutes on as it had left');
});

test('bank acts: a bank past the Bay, in region 64, has its own row; region 71 is no bank (TAMRIEL-WIDE)', () => {
  const save = saveOf({ gold: 900 });
  save.bankAccounts = save.bankAccounts.slice(0, 62);   // a save from before the provinces' rows
  let out = act('deposit', { r: 64, g: 900 }, save);
  assert.deepEqual([out.body.ok, out.body.set.bankAccounts.length, row(out, E).accountGold, row(out, 64).accountGold], [true, 71, 900, 0]);
  out = act('borrow', { r: 64, g: 500, m: 0, c: 0 }, save);
  assert.deepEqual([row(out, 64).loanTotal, row(out, 64).regionIndex], [calculateBankLoanRepayment(500), 64]);
  assert.equal(actValid({ k: 'deposit', a: { r: 70, g: 1, i: I } }), true);
  assert.equal(actValid({ k: 'deposit', a: { r: 71, g: 1, i: I } }), false);
  assert.equal(actValid({ k: 'deposit', a: { r: 64, g: 1 } }), false, 'a money act carries its id');
});

test('bank acts: online the bank sells no house, so no deed is bought where the server cannot see it', () => {
  const accounts = createBankAccounts();
  accounts[E].accountGold = housePrice(10);
  const houses = createHouses(accounts.length);
  const purse = { gold: () => 0, totalGold: () => 0, deductGold: (n) => n };
  assert.equal(purchaseHouse(accounts, houses, 64, { buildingKey: 9 }, purse, { meshRadius: 10, online: true }).result, TRANSACTION_RESULT.NO_HOUSES_FOR_SALE);
  assert.deepEqual([accounts[E].accountGold, houses[64].buildingKey], [housePrice(10), 0]);
  const off = createBankAccounts();
  off[64].accountGold = housePrice(10);
  assert.equal(purchaseHouse(off, houses, 64, { buildingKey: 9 }, purse, { meshRadius: 10, online: false }).result, TRANSACTION_RESULT.PURCHASED_HOUSE);
});

test("bank acts: a ship's cabin decor pays back what the server recorded, and a judged answer counts gold as the home does", () => {
  const save = saveOf({ extra: { ownedShip: SHIP_TYPES.Small, sceneDecorPaid: { [cabinRow(SHIP_TYPES.Small)]: 120 } } });
  const out = act('shipSell', { r: 5, p: 1 }, save);
  assert.equal(row(out, E).accountGold, shipSellPrice(SHIP_TYPES.Small) + 120);
  assert.deepEqual(out.body.set.sceneDecorPaid, {});
  assert.deepEqual(countGold(saveOf({ gold: 7, letters: [100, 50] })), { c: 7, p: 150 });
});
