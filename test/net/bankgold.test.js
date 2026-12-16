// @ts-check
// A bank balance pays only a whole number of gold (src/net/realm/realmGoldLaw.js bankGoldOf). A balance of text, or a
// number past safe integers, never shrinks when a payment takes from it, so it would pay for anything. These hold every
// place a balance pays to the one rule: the record's wallet, the respec and skill swap gate, decor, and the letter
// deposit that writes a balance.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  bankGoldOf,
  payableOf,
  payFromSave,
  liquidWorthOf,
  liquidWealthOf,
  REALM_EMPIRE_ACCOUNT,
} from '../../src/net/realm/realmGoldLaw.js';
import { resetGold } from '../../src/systems/specReset.js';
import { DECOR_RULES } from '../../src/systems/decor/decorActs.js';
import { depositAllLetters, createBankAccounts, TRANSACTION_RESULT } from '../../src/systems/banking.js';
import { letterOfCredit, LETTER_OF_CREDIT_TEMPLATE } from '../../src/systems/inventory.js';

/** Balances no honest save holds, each of which a raw read once counted as gold. */
const FORGED_BALANCES = ['1000000', 'x', {}, null, 2.5, 1e300];
/** A region whose branch still holds gold the Empire's account has not taken in. */
const BRANCH = 5;

/** A save with no coins and no letters, the Empire's account at `empireBalance` and the branch at `branchBalance`. */
function saveWithBalances(empireBalance, branchBalance = 0) {
  const bankAccounts = createBankAccounts();
  bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold = empireBalance;
  bankAccounts[BRANCH].accountGold = branchBalance;
  return { goldPieces: 0, items: [], bankAccounts, _online: true };
}

/** The purse a bank transaction takes, over a plain entity. */
function purseOf(entity) {
  return {
    takeLetter: () => {
      const index = entity.items.findIndex((item) => item.templateIndex === LETTER_OF_CREDIT_TEMPLATE);
      return index < 0 ? null : entity.items.splice(index, 1)[0];
    },
  };
}

test('a whole balance above nothing is its gold, and any other balance is none', () => {
  assert.equal(bankGoldOf({ accountGold: 250_000 }), 250_000);
  assert.equal(bankGoldOf({ accountGold: -40_000 }), 0, 'a loan is no gold to pay with');
  assert.equal(bankGoldOf(null), 0);
  for (const balance of FORGED_BALANCES) assert.equal(bankGoldOf({ accountGold: balance }), 0, JSON.stringify(balance));
});

test('the record pays nothing from a forged balance, and leaves it as it was', () => {
  for (const balance of FORGED_BALANCES) {
    const named = JSON.stringify(balance);
    const save = saveWithBalances(balance);
    const before = JSON.stringify(save);
    assert.equal(payableOf(save, BRANCH), 0, `a balance of ${named} adds nothing to what the record can pay`);
    assert.equal(payFromSave(save, 250_000, BRANCH), false, `a balance of ${named} pays for nothing`);
    assert.equal(JSON.stringify(save), before, `a refused payment leaves a balance of ${named} as it was`);
  }
});

test('beside a forged balance, an honest branch pays, and the forged one is never drawn on', () => {
  for (const balance of FORGED_BALANCES) {
    const named = JSON.stringify(balance);
    const save = saveWithBalances(balance, 1_000);
    assert.equal(payableOf(save, BRANCH), 1_000, `only the branch counts beside ${named}`);
    assert.equal(payFromSave(save, 1_000, BRANCH), true);
    assert.equal(save.bankAccounts[BRANCH].accountGold, 0, 'the branch pays it all');
    assert.deepEqual(save.bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold, balance, `a balance of ${named} is not touched`);
  }
});

test('the respec and skill swap gate counts only a whole balance', () => {
  for (const balance of FORGED_BALANCES) {
    const entity = saveWithBalances(balance);
    entity.goldPieces = 5_000;
    assert.equal(resetGold(entity), 5_000, `a balance of ${JSON.stringify(balance)} counts nothing`);
  }
  assert.equal(resetGold({ ...saveWithBalances(1_000_000), goldPieces: 5_000 }), 1_005_000, 'an honest balance counts whole');
});

test('decor refuses a payment a forged balance would have to cover, and charges nothing', () => {
  const room = 'a house';
  const newPiece = [[1_000, 0]];
  for (const balance of FORGED_BALANCES) {
    const entity = saveWithBalances(balance);
    const before = JSON.stringify(entity);
    const answer = DECOR_RULES.decorPay(entity, { p: newPiece, w: room });
    assert.equal(answer.ok, false, `a balance of ${JSON.stringify(balance)} buys no decor`);
    assert.equal(JSON.stringify(entity), before, 'nothing moved');
  }
  const honest = saveWithBalances(1_000);
  assert.equal(DECOR_RULES.decorPay(honest, { p: newPiece, w: room }).ok, true, 'an honest balance pays');
  assert.equal(honest.bankAccounts[REALM_EMPIRE_ACCOUNT].accountGold, 0);
});

test('a letter deposits its whole gold alone, so the balance it lands in stays a whole number', () => {
  const forgedLetters = ['x', 2.5, 1e300].map((value) => ({ ...letterOfCredit(1), value }));
  const entity = { goldPieces: 0, items: [letterOfCredit(30_000), ...forgedLetters] };
  const accounts = createBankAccounts();
  assert.equal(depositAllLetters(accounts, BRANCH, purseOf(entity), { online: true }), TRANSACTION_RESULT.NONE);
  assert.equal(accounts[REALM_EMPIRE_ACCOUNT].accountGold, 30_000, 'only the honest letter is gold');
  assert.equal(entity.items.length, 0, 'every letter leaves the pack');
});

test('a forged letter is worth nothing to the wealth customs and the judge count', () => {
  for (const value of ['x', {}, 2.5, -1_000, 1e300]) {
    const forged = { ...letterOfCredit(1), value };
    assert.equal(liquidWorthOf(forged), 0, JSON.stringify(value));
    assert.equal(liquidWealthOf({ goldPieces: 10, items: [forged] }), 10, 'the wealth stays a number');
  }
  assert.equal(liquidWorthOf(letterOfCredit(30_000)), 30_000);
});
