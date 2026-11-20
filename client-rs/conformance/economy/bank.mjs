// The bank's rules (src/systems/banking.js) and the bank's realm acts (src/systems/bankActs.js): writes
// fixtures/economy/bank.json and bank-houses.json for crates/dfo-economy/tests/bank.rs. Every transaction runs on a
// character's purse (bankActs.js bankPurseOf over court.js), with the carried weight and its most fixed by the case.
//
// To keep the file small an account table is written compactly - a blank row (its region's own, empty) as 0, any
// other as [accountGold, loanTotal, loanDueDate, hasDefaulted 0/1] - and a house table with a blank slot as 0; what a
// call changed is written as a diff: the table's length and the [index, row] pairs that differ from the input.
import * as B from '../../../src/systems/banking.js';
import { BANK_RULES, bankPurseOf, cabinRow } from '../../../src/systems/bankActs.js';
import { setActPlaces } from '../../../src/systems/actPlace.js';
import { letterOfCredit, LETTER_OF_CREDIT_TEMPLATE } from '../../../src/systems/inventory.js';
import { CRIMES } from '../../../src/systems/court.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
let seed = 0x5eedba4c;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const rint = (a, b) => a + Math.floor(rnd() * (b - a + 1));
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
const clone = (v) => JSON.parse(JSON.stringify(v));
const setOnline = (on) => {
  globalThis.location = { search: on ? '?online=1' : '' };
};
setOnline(false);
setActPlaces((room) => (room === 'unknown' ? null : JSON.parse(room)));

// ── the compact tables ──
const zero = (x) => Object.is(x, 0);
function encA(a, i) {
  if (a.regionIndex !== i) throw new Error(`account ${i} keeps region ${a.regionIndex}`);
  if (zero(a.accountGold) && zero(a.loanTotal) && zero(a.loanDueDate) && a.hasDefaulted === false) return 0;
  return [a.accountGold, a.loanTotal, a.loanDueDate, a.hasDefaulted ? 1 : 0];
}
const encAccs = (acc) => acc.map(encA);
const blankHouseLike = (h, i) =>
  h && h.regionIndex === i && h.location === '' && zero(h.mapId) && zero(h.buildingKey) && Object.keys(h).length === 4;
const encH = (h, i) => (blankHouseLike(h, i) ? 0 : h);
const encHouses = (hs) => hs.map(encH);
function diff(before, after) {
  const rows = [];
  after.forEach((row, i) => {
    if (i >= before.length || JSON.stringify(row) !== JSON.stringify(before[i])) rows.push([i, row]);
  });
  return [after.length, rows];
}

// ── generators ──
const goldOf = () => pick([0, 0, 0, rint(1, 99), rint(100, 5000), rint(0, 1_000_000), 12.5, -40]);
function genAccounts(n = pick([0, 1, 5, 17, 18, 18, 20, 24, 71])) {
  return Array.from({ length: n }, (_, i) => {
    if (n > 30 && rnd() < 0.85) return B.blankAccount(i);
    const loan = rnd() < 0.3 ? pick([rint(1, 5000), rint(100, 600_000), 110]) : 0;
    return {
      regionIndex: i,
      accountGold: goldOf(),
      loanTotal: loan,
      loanDueDate: loan > 0 || rnd() < 0.05 ? rint(1, 20_000_000) : 0,
      hasDefaulted: rnd() < 0.08,
    };
  });
}
const regions = (n) => [...new Set([-1, 0, 17, 62, 70, 71, n - 1, n, rint(0, 70)])];
function genPurse() {
  return {
    coins: pick([0, 10, rint(0, 5000), rint(0, 300_000)]),
    letters: rnd() < 0.4 ? Array.from({ length: rint(1, 3) }, () => pick([rint(100, 50_000), 0, 250])) : [],
    wagon: rnd() < 0.3 ? rint(1, 2000) : null,
    weight: pick([0, 20, rint(0, 300), 1000]),
    max: pick([0, 100, rint(50, 500), 10_000]),
  };
}
function entityOf(p) {
  return {
    goldPieces: p.coins,
    items: p.letters.map((value) => ({ templateIndex: LETTER_OF_CREDIT_TEMPLATE, value })),
    wagonItems: p.wagon == null ? [] : [{ group: 'Currency', stackCount: p.wagon }],
  };
}
const purseState = (e) => [
  e.goldPieces,
  e.items.filter((i) => i.templateIndex === LETTER_OF_CREDIT_TEMPLATE).map((i) => i.value),
  e.wagonItems.find((i) => i.group === 'Currency')?.stackCount ?? null,
];
const purseOf = (e, p) => ({ ...bankPurseOf(e), carriedWeightKg: () => p.weight, maxEncumbranceKg: () => p.max });
/** Runs `fn(accounts, purse)` on copies: the answer (or the throw), the accounts' diff and the purse after. */
function run(accounts, p, fn) {
  const acc = clone(accounts);
  const e = entityOf(p);
  let out;
  try {
    out = { ret: fn(acc, purseOf(e, p)) ?? null };
  } catch {
    out = { threw: true };
  }
  return { ...out, acc: diff(encAccs(accounts), encAccs(acc)), purse: purseState(e) };
}

// ── constants and prices ──
c.add('const', [], {
  TRANSACTION_RESULT: B.TRANSACTION_RESULT,
  TRANSACTION_TYPE: Object.values(B.TRANSACTION_TYPE),
  SHIP_TYPES: B.SHIP_TYPES,
  SHIP_PRICES: B.SHIP_PRICES,
  SHIP_MODEL_IDS: B.SHIP_MODEL_IDS,
  SHIP_CAMERA_DIST: B.SHIP_CAMERA_DIST,
  SHIP_COORDS: B.SHIP_COORDS,
  SHIP_INTERIOR_MAP_IDS: B.SHIP_INTERIOR_MAP_IDS,
  DEED_SELL_MULT: B.DEED_SELL_MULT,
  HOUSE_PRICE_MULT: B.HOUSE_PRICE_MULT,
  LOAN_REPAY_MINUTES: B.LOAN_REPAY_MINUTES,
  LOAN_MAX_PER_LEVEL: B.LOAN_MAX_PER_LEVEL,
  LOC_COMMISSION: B.LOC_COMMISSION,
  LOC_MINIMUM: B.LOC_MINIMUM,
  LOAN_MINIMUM: B.LOAN_MINIMUM,
  MINUTES_PER_MONTH: B.MINUTES_PER_MONTH,
  LOAN_REMINDER_MONTHS: B.LOAN_REMINDER_MONTHS,
  BANK_REGION_COUNT: B.BANK_REGION_COUNT,
  HOUSES_PER_REGION: B.HOUSES_PER_REGION,
  MAX_HOUSES_FOR_SALE: B.MAX_HOUSES_FOR_SALE,
  EMPIRE_ACCOUNT_REGION: B.EMPIRE_ACCOUNT_REGION,
  EMPIRE_LOAN_DIVISOR: B.EMPIRE_LOAN_DIVISOR,
  LOAN_AMNESTY: B.LOAN_AMNESTY,
  LOAN_DEFAULT_CRIME: CRIMES.LoanDefault,
  CROSSED_DEED_LINES: B.CROSSED_DEED_LINES,
  BANKING_STATUS_COLUMNS: B.BANKING_STATUS_COLUMNS,
  BANKING_STATUS_HEADERS: B.BANKING_STATUS_HEADERS,
  NO_ACCOUNT_TEXT: B.NO_ACCOUNT_TEXT,
  housesFullText: B.housesFullText(),
});
for (const s of [-1, 0, 1, 2, -0, 0.5, NaN]) {
  c.add('ship', [s], [B.shipPrice(s), B.shipSellPrice(s), B.shipModelId(s), B.shipCameraDist(s), cabinRow(s)]);
}
const radii = [0, 1, 2.5, 7.123, 50, 663.999, 1e6, -3, NaN, Infinity, 0.0001, 1 / 1280];
for (let i = 0; i < 60; i++) radii.push(rnd() * 900);
for (const r of radii) c.add('house', [r], [B.housePrice(r), B.houseSellPrice(r)]);
const halfOverride = (l) => (l > 50 ? null : l * 1000);
for (const l of [0, 1, 2, 10, 30, 51, 100, 1.5, -1, NaN, 1e12]) {
  for (const online of [false, true]) {
    c.add('calculateMaxBankLoan', [l, online, false], B.calculateMaxBankLoan(l, online));
    B.registerMaxBankLoan(halfOverride);
    c.add('calculateMaxBankLoan', [l, online, true], B.calculateMaxBankLoan(l, online));
    B.registerMaxBankLoan(null);
  }
}
for (const a of [0, 1, 9, 10, 99, 100, 101, 999, 12345, 1e9, 0.5, -100, -0.1, NaN, 2 ** 53, 123.456]) {
  c.add('calculateBankLoanRepayment', [a], B.calculateBankLoanRepayment(a));
}

// ── the tables made and padded ──
for (const n of [0, 1, 17, 18, 62, 71]) {
  c.add('createBankAccounts', [n], encAccs(B.createBankAccounts(n)));
  const short = B.createBankAccounts(n).map((a) => ({ ...a, accountGold: 7 }));
  c.add('padAccounts', [encAccs(short)], diff(encAccs(short), encAccs(B.padRegionTable(clone(short), B.blankAccount))));
  c.add('createHouses', [n], encHouses(B.createHouses(n)));
  const hs = B.createHouses(n).map((h) => ({ ...h, buildingKey: 3 }));
  c.add('padHouses', [encHouses(hs)], diff(encHouses(hs), encHouses(B.padRegionTable(clone(hs), B.blankHouse))));
  for (const r of regions(n)) {
    c.add('goldRegion', [n, r], [B.validateRegion(short, r), B.goldRegion(short, r, false), B.goldRegion(short, r, true)]);
  }
}

// ── the accounts' reads, per table ──
const tryOf = (f) => {
  try {
    return f();
  } catch {
    return '#throw';
  }
};
for (let k = 0; k < 50; k++) {
  const acc = genAccounts();
  const rows = regions(acc.length).map((r) => {
    const g = pick([0, 50, 1000, 12.5, -5, NaN, 2 ** 60]);
    const d = clone(acc);
    B.setDefaulted(d, r, k % 2 === 0);
    return [r, g, k % 2 === 0, {
      totals: [tryOf(() => B.accountTotal(acc, r)), tryOf(() => B.loanedTotal(acc, r)), tryOf(() => B.loanDueDate(acc, r))],
      loan: [B.hasLoan(acc, r), B.hasDefaulted(acc, r)],
      setDefaulted: diff(encAccs(acc), encAccs(d)),
      marks: [false, true].map((online) => {
        const a2 = clone(acc);
        const ret = tryOf(() => B.creditMarksSale(a2, r, g, { online }));
        return [ret, diff(encAccs(acc), encAccs(a2))];
      }),
      borrowDecision: [false, true].map((online) => B.borrowDecision(acc, r, { online })),
    }];
  });
  c.add('accountReads', [encAccs(acc), rows.map(([r, g, flag]) => [r, g, flag])], {
    rows: rows.map((x) => x[3]),
    bankedGold: B.bankedGold(acc),
    empireLoanRegion: B.empireLoanRegion(acc),
    empireRefusal: B.empireRefusal(acc),
    empireDefaultOwed: B.empireDefaultOwed(acc),
  });
}

// ── the Empire's words ──
for (const g of [0, 1, 999, 1000, 1234567, -5, 12.5, NaN]) {
  c.add('empireLines', [g], {
    account: B.empireAccountLines({ gold: g }),
    draw: B.empireDrawLines(g),
    drawIn: B.empireDrawLines(g, 'Wayrest'),
    garnish: B.empireGarnishLines(g),
    amnesty: B.loanAmnestyLines({ forgiven: g, defaulted: 1 }),
    callIn: [0, 5, 1234567].map((o) => B.empireCallInLines({ called: g, owed: o })),
  });
}
c.add('loanAmnestyLines', [null], B.loanAmnestyLines(null));
for (const result of [288, 289]) {
  for (const name of ['', 'Daggerfall', 'Black Marsh']) {
    c.add('empireRefusalLines', [result, name], B.empireRefusalLines({ result, empireRegion: 3 }, () => name));
  }
}

// ── the loose saves: the fold and the amnesty ──
const looseRow = () =>
  pick([
    null,
    7,
    'x',
    {},
    { accountGold: rint(-100, 9000) },
    { accountGold: 0 },
    { accountGold: '50' },
    { accountGold: 1.5, loanTotal: 3 },
    { loanTotal: pick([0, 500, '20', null, true, -1]), loanDueDate: pick([0, 0, 1000, '', 'x', null]) },
    { loanTotal: 100, hasDefaulted: pick([true, false, 1, 'true']) },
    { hasDefaulted: true },
    { loanTotal: 12.7, loanDueDate: 9, hasDefaulted: false, accountGold: 4 },
  ]);
for (let k = 0; k < 100; k++) {
  const n = pick([0, 3, 17, 18, 20, 25]);
  const rows = Array.from({ length: n }, looseRow);
  if (n > 17 && rnd() < 0.8) rows[17] = pick([{ accountGold: rint(0, 100) }, {}, { accountGold: 'x' }, { accountGold: 5 }]);
  const snap = pick([{ bankAccounts: rows }, { bankAccounts: rows, loanAmnesty: pick([0, 1, 2, 0.5, '1', null]) }, {}, { bankAccounts: 'x' }]);
  const s1 = clone(snap);
  const s2 = clone(snap);
  c.add('looseSave', [snap], {
    fold: { ret: B.foldEmpireAccounts(s1), snap: s1 },
    forgive: { ret: B.forgiveLoans(s2), snap: s2 },
  });
}
c.add('looseSave', [null], { fold: { ret: B.foldEmpireAccounts(null), snap: null }, forgive: { ret: B.forgiveLoans(null), snap: null } });

// ── the transactions ──
for (let k = 0; k < 220; k++) {
  const acc = genAccounts();
  const p = genPurse();
  const online = rnd() < 0.4;
  const r = rnd() < 0.75 && acc.length ? rint(0, acc.length - 1) : pick(regions(acc.length));
  const amount = pick([0, 1, 50, 99, 100, 101, rint(1, 5000), rint(1, 400_000), 1e9, 12.5, -10, NaN]);
  const level = pick([1, 2, 10, 40]);
  const now = pick([0, 1000, rint(0, 1e7)]);
  const owed = pick([null, 0, 100, rint(1, 50_000)]);
  const cap = pick([0, 5000, 50_000, rint(0, 300_000)]);
  const last = pick([0, now - 43200 * rint(0, 8), now - 1]);
  c.add('txn', [encAccs(acc), p, r, amount, online, level, now, owed, cap, last], {
    depositGold: run(acc, p, (a, pu) => B.depositGold(a, r, amount, pu, { online })),
    withdrawGold: run(acc, p, (a, pu) => B.withdrawGold(a, r, amount, pu, { online })),
    depositAllLetters: run(acc, p, (a, pu) => B.depositAllLetters(a, r, pu, { online })),
    withdrawLetter: run(acc, p, (a, pu) => B.withdrawLetter(a, r, amount, pu, { online })),
    repayLoan: [false, true].map((accountOnly) => run(acc, p, (a, pu) => B.repayLoan(a, r, amount, pu, { accountOnly, online }))),
    borrowLoan: run(acc, p, (a) => B.borrowLoan(a, r, amount, { level, nowMinutes: now, online })),
    settleOverdueLoan: run(acc, p, (a, pu) => B.settleOverdueLoan(a, r, pu, { online })),
    drawEmpireAccounts: run(acc, p, (a) => B.drawEmpireAccounts(a, r, owed ?? undefined, { online })),
    garnishDeposit: run(acc, p, (a) => B.garnishDeposit(a, r, amount)),
    callInEmpireDebt: run(acc, p, (a, pu) => B.callInEmpireDebt(a, pu, { cap, nowMinutes: now, online })),
    checkOverdueLoans: B.checkOverdueLoans(acc, last, now),
  });
}
// a loan's reminders, month by month across a year
{
  const acc = B.createBankAccounts(71);
  acc[5].loanTotal = 5500;
  acc[5].loanDueDate = 518400 + 1000;
  acc[66].loanTotal = 110;
  acc[66].loanDueDate = 300000;
  const ts = [];
  for (let t = 0; t <= 600000; t += 21600) ts.push(t);
  c.add('reminders', [encAccs(acc), ts], ts.map((t) => B.checkOverdueLoans(acc, t - 21600, t)));
}
for (const v of [0, 100, 12345, 1e9]) c.add('letterOfCredit', [v], letterOfCredit(v));

// ── the window ──
const types = Object.values(B.TRANSACTION_TYPE);
c.add('toggleTransactionInput', [types], types.map((cur) => types.map((next) => B.toggleTransactionInput(cur, next))));
for (let k = 0; k < 20; k++) {
  const acc = genAccounts();
  const r = pick(regions(acc.length));
  const out = [];
  for (const button of ['loanRepay', 'deposit']) {
    for (const tt of ['None', 'Borrowing_loan']) out.push(B.bankButtonEnabled(button, { transactionType: tt, accounts: acc, regionIndex: r }));
    out.push(B.bankButtonEnabled(button, { accounts: null, regionIndex: r }));
  }
  c.add('bankButtonEnabled', [encAccs(acc), r], out);
}
for (const t of [null, '', '0', '1', '99', ' 42', ' 42', '﻿7', '\u008512', '​5', '12abc', 'abc', '-5', '+8', '-0', '0x10', '1e5', '3.9', '  ', '00012', '123456789012345678901234567890', '\n\t9']) {
  c.add('parseTransactionAmount', [t], B.parseTransactionAmount(t));
}
for (const housesFull of [false, true]) {
  for (const housesForSale of [0, 1, 5, 0.5, -1, NaN]) {
    c.add('buyHouseDecision', [housesFull, housesForSale], B.buyHouseDecision({ housesFull, housesForSale }));
  }
}
for (const ownsShip of [false, true]) for (const isPortTown of [false, true]) c.add('buyShipDecision', [ownsShip, isPortTown], B.buyShipDecision({ ownsShip, isPortTown }));
for (const kind of ['ship', 'house']) for (const owns of [false, true]) c.add('sellDecision', [kind, owns, 85000], B.sellDecision(kind, { owns, price: 85000 }));

// ── the status box ──
const names = ["Alik'r Desert", 'Dragontail Mountains', 'Daggerfall', 'Wayrest', 'Orsinium Area', 'Black Marsh', 'Isle of Balfiera', '', 'Abcdefghijkl', 'Abcdefghijklm', 'Ébène Région'];
for (const n of [null, '', 'abc', 'Abcdefghijkl', 'Abcdefghijklm', 'Dragontail Mountains', 'Ébène Région Longue']) {
  c.add('shortenName', [n], [12, 0, 1, 3, -2, 100, NaN, Infinity, -Infinity, 2.7].map((m) => [m, B.shortenName(n, m)]));
}
for (let k = 0; k < 40; k++) {
  const acc = genAccounts();
  const withDue = k % 3 === 0;
  c.add('bankingStatusRows', [encAccs(acc), names, withDue], B.bankingStatusRows(acc, {
    regionName: (i) => names[i % names.length],
    ...(withDue ? { dueText: (due) => `${due} min` } : {}),
  }));
}
{
  const acc = B.createBankAccounts(3);
  for (const due of [1, 523530, 600000, 1_000_000, 2_000_000, 518400 * 3 + 7, 10 ** 9, 12345678]) {
    acc[1] = { ...acc[1], loanTotal: 5, loanDueDate: due };
    c.add('bankingStatusRows', [encAccs(acc), names, false], B.bankingStatusRows(acc, { regionName: (i) => names[i % names.length] }));
  }
}

// ── the houses, the ship and the realm acts: their own file ──
const h2 = economyCases();
const mapIds = [0, 123, 499_999, 500_000, 512_345, 1_048_576 + 7, -5, 2 ** 32 + 9, 4_000_000];
const genDeed = (r) => ({
  regionIndex: r,
  location: pick(['Daggerfall', 'Wayrest', 'Gnisis', '']),
  mapId: pick(mapIds),
  buildingKey: pick([rint(1, 3_000_000), 0, 7, 7, 1.5, -2]),
  ...(rnd() < 0.2 ? { crossed: true } : {}),
});
function genHouses(n = pick([0, 3, 18, 20, 71])) {
  return Array.from({ length: n }, (_, r) => {
    if (rnd() < (n > 30 ? 0.9 : 0.4)) return B.blankHouse(r);
    const slot = genDeed(r);
    if (rnd() < 0.5) slot.more = Array.from({ length: rint(1, 3) }, () => genDeed(r));
    return slot;
  });
}
const objOf = (houses, ref) => (ref == null ? undefined : ref[1] === 0 ? houses[ref[0]] : houses[ref[0]]?.more?.[ref[1] - 1]);
function refOf(houses, obj) {
  for (let r = 0; r < houses.length; r++) {
    if (houses[r] === obj) return [r, 0];
    const at = (houses[r]?.more ?? []).indexOf(obj);
    if (at >= 0) return [r, at + 1];
  }
  return null;
}
const refsIn = (houses) => houses.flatMap((s, r) => [[r, 0], ...(s.more ?? []).map((_, i) => [r, i + 1])]);
const fxHooks = (fx) => ({
  discoverBuilding: (key, name) => fx.push(['discover', key, name]),
  addPermanentScene: (m, key) => fx.push(['scene', m, key]),
  addNote: (t) => fx.push(['note', t]),
  playerName: 'Lysandra',
  regionName: 'Hammerfell',
});
for (let k = 0; k < 36; k++) {
  const houses = genHouses();
  const refs = refsIn(houses);
  const rows = regions(houses.length).map((r) => {
    const any = refs.length ? pick(refs) : null;
    const d = objOf(houses, any);
    const key = d ? pick([d.buildingKey, d.buildingKey + 4294967296, 7, 0]) : 7;
    const mapId = d ? pick([d.mapId, d.mapId + 4294967296, 123, null]) : 123;
    const dir = pick([
      { mapId: mapId ?? undefined, buildings: [] },
      { mapId: mapId ?? undefined, buildings: [{ buildingKey: 1 }, { buildingKey: key }, { buildingKey: d?.buildingKey ?? 2 }] },
      { buildings: [{ buildingKey: key }] },
    ]);
    const fx = [];
    const h = clone(houses);
    const buy = { buildingKey: pick([rint(1, 9999), 5]), mapId: pick(mapIds), location: pick(['Sentinel', 'Gnisis']) };
    const alloc = tryOf(() => refOf(h, B.allocateHouseToPlayer(h, r, buy, fxHooks(fx))));
    const q = [r, any, key, mapId, dir.mapId ?? null, dir.buildings.map((b) => b.buildingKey), buy];
    return [q, {
      regionDeeds: B.regionDeeds(houses, r).map((x) => refOf(houses, x)),
      reads: [B.ownsHouse(houses, r), B.ownedHouseKey(houses, r), B.regionHousesFull(houses, r)],
      regionDeedOf: refOf(houses, B.regionDeedOf(houses, r, mapId, key)),
      isHouseOwned: B.isHouseOwned(houses, r, key, mapId),
      townDeeds: B.townDeeds(houses, r, dir).map((o) => [refOf(houses, o.deed), dir.buildings.indexOf(o.summary)]),
      crossed: [false, true].map((online) => [
        B.crossedDeedLines('house', { houses, regionIndex: r, online }),
        d ? B.crossedDeedLines('house', { houses, regionIndex: r, online, deed: d }) : null,
      ]),
      allocate: { ret: alloc, houses: diff(encHouses(houses), encHouses(h)), effects: fx },
    }];
  });
  const drops = refs.slice(0, 5).map((ref) => {
    const h = clone(houses);
    B.dropDeed(h, ref[0], objOf(h, ref));
    return [ref, diff(encHouses(houses), encHouses(h)), [null, ...mapIds].map((m) => B.deedHeldIn(objOf(houses, ref), m))];
  });
  h2.add('houseReads', [encHouses(houses), rows.map((x) => x[0]), mapIds], {
    rows: rows.map((x) => x[1]),
    allDeeds: B.allDeeds(houses).map((x) => refOf(houses, x)),
    drops,
  });
}
// purchase and sale, against an account table and a purse
for (let k = 0; k < 70; k++) {
  const houses = genHouses(pick([18, 20, 71, 3]));
  const acc = genAccounts(pick([houses.length, 18, 3]));
  const p = genPurse();
  const n = Math.min(houses.length, acc.length);
  const r = rnd() < 0.75 && n ? rint(0, n - 1) : pick(regions(n));
  const online = rnd() < 0.25;
  const radius = pick([0, 3.5, 40, 200, rint(1, 900)]);
  const key = pick([0, -1, rint(1, 99999), rint(1, 99999), rint(1, 99999)]);
  const mapId = pick(mapIds);
  const hb = clone(houses);
  const fx = [];
  const buy = run(acc, p, (a, pu) => B.purchaseHouse(a, hb, r, { buildingKey: key }, pu, {
    meshRadius: radius, mapId, location: 'Sentinel', online, sideEffects: fxHooks(fx),
  }));
  const refs = refsIn(houses).filter((ref) => objOf(houses, ref)?.buildingKey > 0);
  const sells = [null, ...(refs.length ? [pick(refs)] : [])].map((ref) => {
    const found = rnd() < 0.85;
    const price = pick([undefined, undefined, 12345]);
    const h = clone(houses);
    const sfx = [];
    const out = run(acc, p, (a) => B.sellHouse(a, h, r, { meshRadius: radius, found, online, price, deed: objOf(h, ref) ?? null }, {
      removePermanentScene: (m, kk) => sfx.push(['scene', m, kk]),
      undiscoverBuilding: (kk) => sfx.push(['undiscover', kk]),
    }));
    return [[ref, found, price ?? null], { ...out, houses: diff(encHouses(houses), encHouses(h)), effects: sfx }];
  });
  h2.add('houseDeal', [encHouses(houses), encAccs(acc), p, r, online, radius, key, mapId, sells.map((x) => x[0])], {
    buy: { ...buy, houses: diff(encHouses(houses), encHouses(hb)), effects: fx },
    sells: sells.map((x) => x[1]),
  });
}
// the houses for sale
for (let k = 0; k < 150; k++) {
  const n = pick([0, 5, 9, 10, 25, 60, 120, 250, 400]);
  const bs = Array.from({ length: n }, () => ({
    t: pick([1, 1, 17, 18, 19, 20, 20, 21, 0, 3, 16, 2]),
    flags: (rnd() < 0.05 ? 1 : 0) | (rnd() < 0.05 ? 2 : 0) | (rnd() < 0.05 ? 4 : 0),
  }));
  const mapId = pick([0, 1, rint(0, 500_000), rint(0, 2 ** 31), -7, 1.5, 2 ** 40 + 3, NaN]);
  const month = pick([0, 5, 11, -1, 12.5]);
  const ask = rint(0, 7);
  const out = B.housesForSale(bs.map((b, i) => ({ ...b, i, buildingType: b.t })), {
    mapId, month,
    ...(ask & 1 ? { stands: (b) => !(b.flags & 1) } : {}),
    ...(ask & 2 ? { owned: (b) => !!(b.flags & 2) } : {}),
    ...(ask & 4 ? { isActiveQuestBuilding: (b) => !!(b.flags & 4) } : {}),
  });
  h2.add('housesForSale', [bs.map((b) => b.t), bs.map((b) => b.flags), mapId, month, ask], out.map((b) => b.i));
}
h2.add('houseOfferText', [], [[1, 5], [2, 5], [3, 3], [1.5, NaN]].map(([n, m]) => B.houseOfferText(n, m)));

// ── the ship ──
const genShip = () => {
  const p = {};
  if (rnd() < 0.8) p.ownedShip = pick([-1, 0, 1, 0, 1, 2]);
  if (rnd() < 0.3) p.lentShip = pick([0, 1]);
  if (rnd() < 0.3) p.shipCrossed = true;
  if (rnd() < 0.3) p.boatCabinLink = { cabin: 3 };
  return p;
};
for (let k = 0; k < 50; k++) {
  const p = genShip();
  const per = [-1, 0, 1].map((s) => {
    const scenes = [];
    const q = clone(p);
    const ret = B.assignShipToPlayer(q, s, { addPermanentScene: (x) => scenes.push(x) });
    const served = [false, true].map((on) => {
      B.setLoansServed(on);
      const q2 = clone(p);
      const sc = [];
      const r2 = B.lendShip(q2, s, { addPermanentScene: (x) => sc.push(x) });
      const q3 = clone(p);
      B.returnLentShip(q3);
      B.setLoansServed(false);
      return { lend: { ret: r2, player: q2, scenes: sc }, back: q3 };
    });
    return { assign: { ret, player: q, scenes }, served };
  });
  const q4 = clone(p);
  B.resetShip(q4);
  const acc = genAccounts(pick([3, 18, 20]));
  const pu = genPurse();
  const r = pick(regions(acc.length));
  const s = pick([-1, 0, 1]);
  const deals = [false, true].map((online) => {
    const q = clone(p);
    const sc = [];
    const buy = run(acc, pu, (a, purse) => B.purchaseShip(a, r, s, q, purse, { online, addPermanentScene: (x) => sc.push(x) }));
    const q5 = clone(p);
    const sc5 = [];
    const sell = run(acc, pu, (a) => B.sellShip(a, r, q5, { online, removePermanentScene: (x) => sc5.push(x) }));
    return { buy: { ...buy, player: q, scenes: sc }, sell: { ...sell, player: q5, scenes: sc5 } };
  });
  h2.add('ship', [p, encAccs(acc), pu, r, s], {
    reads: [B.ownedShipType(p), B.ownsShip(p), B.shipCoords(p), B.sailingShip(p), B.sailsShip(p), B.sailingShipCoords(p)],
    crossed: [false, true].map((online) => B.crossedDeedLines('ship', { player: p, online })),
    per,
    reset: q4,
    deals,
  });
}

// ── the bank's realm acts ──
const kinds = ['deposit', 'withdraw', 'depositLetters', 'letter', 'repay', 'borrow', 'shipBuy', 'shipSell'];
for (let k = 0; k < 320; k++) {
  const kind = pick(kinds);
  const p = genPurse();
  const r = rint(0, 70);
  const a = { r, g: pick([1, 50, 99, 100, 101, 150, rint(1, 300), rint(100, 600), rint(1, 5000), rint(1, 300_000), 1_000_000_000]) };
  if (kind === 'borrow') {
    if (rnd() < 0.7) a.m = pick([0, rint(0, 1e9), 2 ** 53 - 1]);
    if (rnd() < 0.7) a.c = pick([0, rint(0, 1e9)]);
  }
  if (kind === 'shipBuy') {
    a.s = pick([0, 1]);
    if (rnd() < 0.8) a.p = pick([0, 1]);
  }
  const place = pick([null, null, null, null, 'unknown', { kind: 'interior', regionIndex: r, building: { type: 3 } },
    { kind: 'interior', regionIndex: (r + 1) % 71, building: { type: 3 } }, { kind: 'interior', regionIndex: r, building: { type: 4 } },
    { kind: 'interior', regionIndex: r, building: null }, { kind: 'town', regionIndex: r, building: { type: 3 } }]);
  if (place !== null) a.at = typeof place === 'string' ? place : JSON.stringify(place);
  const online = rnd() < 0.3;
  const who = {};
  if (rnd() < 0.8) {
    const acc = genAccounts(pick([0, 18, 71, 71]));
    if (rnd() < 0.7 && acc.length > r) acc[r] = { ...acc[r], loanTotal: pick([0, 500, 300_000]), accountGold: pick([0, 99, 5000, 400_000]) };
    who.bankAccounts = acc;
  }
  if (rnd() < 0.7) who.level = pick([1, 3, 20]);
  const ship = genShip();
  if (ship.ownedShip != null && ship.ownedShip > 1) ship.ownedShip = 1;
  delete ship.lentShip;
  delete ship.boatCabinLink;
  Object.assign(who, ship);
  if (rnd() < 0.3) who.loanHeldDue = rint(1, 1e6);
  if (rnd() < 0.4) who.sceneDecorPaid = { [cabinRow(pick([0, 1]))]: pick([0, 500, 12000]) };
  const e = { ...clone(who), ...entityOf(p), stats: { strength: pick([0, 50, 100]) } };
  const real = bankPurseOf(e);
  const pp = { ...p, weight: real.carriedWeightKg(), max: real.maxEncumbranceKg() };
  setOnline(online);
  const ans = BANK_RULES[kind](e, a);
  setOnline(false);
  const before = who.bankAccounts ? encAccs(who.bankAccounts) : null;
  h2.add('bankAct', [kind, a, place, online, { ...who, bankAccounts: before }, pp], {
    ans,
    accounts: e.bankAccounts ? diff(before ?? [], encAccs(e.bankAccounts)) : null,
    ownedShip: e.ownedShip ?? null,
    shipCrossed: !!e.shipCrossed,
    loanHeldDue: e.loanHeldDue ?? null,
    sceneDecorPaid: e.sceneDecorPaid ?? {},
    purse: purseState(e),
  });
}

console.log(`bank.json: ${c.write('bank.json')} cases, bank-houses.json: ${h2.write('bank-houses.json')} cases`);
