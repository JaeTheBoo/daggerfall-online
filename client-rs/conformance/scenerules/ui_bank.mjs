// The bank window's rules (crates/dfo-scenerules ui/top/bank_window): the real BankWindow pressed with stub hooks,
// each press's outcome read back as the field it opened, the box it raised or the window it asked for.
import { BankWindow } from '../../../src/ui/bankWindow.js';
import { createBankAccounts } from '../../../src/systems/banking.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const BUTTONS = ['depositGold', 'withdrawGold', 'depositLetters', 'withdrawLetter', 'loanRepay', 'loanBorrow', 'buyHouse', 'sellHouse', 'buyShip', 'sellShip', 'sellMarks', 'nope'];
const acc = (f) => { const a = createBankAccounts(); f(a); return a; };
const accountSets = {
  blank: acc(() => {}),
  loan: acc((a) => { a[17].loanTotal = 500; a[17].loanDueDate = 9000; }),
  defaulted: acc((a) => { a[17].hasDefaulted = true; }),
  past: acc((a) => { a[60].loanTotal = 50; a[60].accountGold = 900; }),
};
const ctxs = [
  { accounts: 'blank', region: 17 },
  { accounts: 'loan', region: 17, owns: true, ownsShip: true, ship: 0, port: true, forSale: 2 },
  { accounts: 'defaulted', region: 17, full: true, ship: 1 },
  { accounts: 'past', region: 60, port: true, forSale: 0, marks: { open: true, balance: 5, pending: false } },
  { accounts: 'blank', region: 60, onlineHome: ['Buy a home at its door.'], crossedShip: ['It came through customs.'], marks: { open: true, balance: 0, pending: false } },
  { accounts: 'blank', region: 3, field: 'Depositing_gold', marks: { open: true, balance: 5, pending: false } },
  { accounts: 'blank', region: 3, boxed: true, marks: { open: true, balance: 5, pending: true } },
  { accounts: 'blank', region: 3, field: 'marks', crossedShip: [] },
  // a loan refused with a field open: DFU closes the field on both refusals
  { accounts: 'loan', region: 17, field: 'Depositing_gold' },
  { accounts: 'defaulted', region: 17, field: 'Withdrawing_gold' },
  { accounts: 'past', region: 60, field: 'Repaying_loan' },
];
for (const x of ctxs) {
  for (const b of BUTTONS) {
    const calls = [];
    const m = x.marks;
    const w = new BankWindow({
      accounts: () => accountSets[x.accounts],
      regionIndex: () => x.region,
      rows: (r) => [{ text: `R${r}` }],
      marks: m ? { open: () => m.open, balance: () => m.balance, pending: () => m.pending } : undefined,
      onlineHomeLines: () => x.onlineHome ?? null,
      housesFull: () => !!x.full,
      housesForSale: () => x.forSale ?? 0,
      ownsShip: () => !!x.ownsShip,
      isPortTown: () => !!x.port,
      ownedShip: () => x.ship ?? -1,
      crossedDeed: (k) => (k === 'ship' ? x.crossedShip ?? null : null),
      openPurchase: () => { calls.push('house'); return true; },
      openShipPurchase: () => calls.push('ship'),
      houseOffers: () => [],
    });
    if (x.field) w.transactionType = x.field;
    if (x.boxed) w.box = { rows: [{ text: 'old' }] };
    const before = w.transactionType;
    const enabled = w.enabled(b);
    w._button(b);
    let out;
    if (calls.length) out = { open: calls[0] };
    else if (w.transactionType !== before) out = { field: w.transactionType };
    else if (w.box && w.box.rows[0]?.text !== 'old') {
      const t = w.box.rows.map((r) => r.text);
      out = /^R\d+$/.test(t[0] ?? '') && t.length === 1 ? { popup: Number(t[0].slice(1)), amount: w.box.amount, yes: !!w.box.onYes } : { lines: t };
    } else out = null;
    c.add('press', [b, { ...x, accounts: accountSets[x.accounts] }], [enabled, out]);
  }
}
// the field's Enter
for (const [field, typed] of [['Depositing_gold', '250'], ['Withdrawing_gold', ' 12abc'], ['Withdrawing_Letter', '0'], ['Repaying_loan', '-5'], ['Borrowing_loan', '999999999'], ['marks', '7'], ['None', '5'], ['Depositing_gold', ''], ['Buy_ship', '3']]) {
  const asked = [];
  const w = new BankWindow({ accounts: () => createBankAccounts(), regionIndex: () => 0, rows: () => [], sellMarks: (n) => { asked.push(['marks', n]); return { text: 'ok' }; }, player: { gold: () => 0, deductGold: (n) => n, addGold() {}, takeWagonGold() {}, wagonGold: () => 0, totalGold: () => 0, canCarryGold: () => true, items: [], level: 5 }, level: () => 5, now: () => 0 });
  w.transactionType = field;
  w.value = typed;
  const box0 = w.box;
  w._commit();
  const out = asked.length ? { marks: asked[0][1] } : w.box !== box0 ? { acted: true } : null;
  c.add('commit', [field, typed], [w.transactionType, out]);
}
// the town's houses offered in turn
const offerSets = [[], [{ price: 100, crossed: null }], [{ crossed: ['Customs.'] }], [{ crossed: ['Customs.'] }, { price: 40, crossed: null }, { price: 70 }], [{ price: 10, crossed: null }, { crossed: ['C2'] }]];
for (const offers of offerSets)
  for (let from = 0; from <= offers.length; from++) {
    const w = new BankWindow({ accounts: () => createBankAccounts(), regionIndex: () => 0, rows: (r) => [{ text: `R${r}` }] });
    w._offerHouse(offers, from);
    const b = w.box;
    let out = null;
    if (b) {
      const t = b.rows.map((r) => r.text);
      out = t[0] === 'R298' ? { offer: b.amount, of: t.length > 1, yes: !!b.onYes } : { lines: t };
    }
    c.add('offerHouse', [offers, from], out);
  }
for (const [crossed, owns, resolved, price] of [[null, true, true, 300], [['x'], true, true, 300], [null, true, false, 300], [null, false, true, 1]]) {
  const w = new BankWindow({ accounts: () => [], regionIndex: () => 0, crossedDeed: () => crossed, ownsHouse: () => owns, ownedHouseResolved: () => resolved, houseSellPrice: () => price });
  c.add('oneHouse', [crossed, owns, resolved, price], w._oneHouseOffer());
}
console.log(`scenerules ui_bank: ${c.write('ui_bank.json')} cases`);
