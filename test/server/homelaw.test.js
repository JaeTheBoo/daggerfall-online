// The law outside the court where the server holds the legal standing (`law:server`; src/systems/lawActs.js,
// server/src/homeLaw.js): the watch's fine on the spot, a temple's penance and pardon, the banishment the court passed,
// the watch's warning of a first offence and the drift, each on the home's book, purse and calendar. A page's word for
// a price's step, a banishment or a warning is dropped. Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { REPUTATION_LOSS_PER_CRIME, RECOVERY_INTERVAL_MINUTES } from '../../src/systems/court.js';
import { PENANCE_BASE_PRICE, PARDON_BASE_PRICE, PENANCE_POINTS, challengeFine, banish } from '../../src/systems/standing.js';
import { lawOf, lawKept, lawNow, lawDrifted } from '../../server/src/homeLaw.js';
import { LAW_DRIFT_MINUTES, lawDrift } from '../../src/net/realm/lawBook.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { createRegionConditions } from '../../src/systems/region/regionConditions.js';
import { courtHome, courtRegion, sheetOf, skip, HALL } from '../courtHome.mjs';

const REGION = skip ? 0 : await courtRegion();
const free = () => {
  holdGroups([]);
  setActHome(null);
};
/** A character of standing `rep` in Gothway's region, with `gold`. */
const named = (/** @type {number} */ rep, gold = 20_000) => Object.assign(sheetOf(40, gold), { legalRep: { [REGION]: rep } });
/** The home's book with `more` laid in, as a court or a temple kept it. @param {any} X @param {any} more */
const booked = (X, more) => {
  const held = heldOf(X.home.held.heldClock);
  X.home.held.heldClock = { ...held, lb: { ...(lawOf(X.home.held) ?? {}), ...more } };
};

test('the watch\'s fine on the spot is the home\'s: its price at the held standing, from the held purse, the name mended a step; a clean name pays none (mutants: the fine not the home\'s; a clean name fined)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', named(-30));
  const fine = challengeFine(named(-30), REGION);
  const gold = X.home._goldHeld(X.home.held);
  const paid = await X.ask('lawFine');
  assert.equal(paid?.ok, true, JSON.stringify(paid));
  assert.deepEqual([paid.cr.o, paid.cr.f], ['fined', fine]);
  assert.equal(X.home._goldHeld(X.home.held), gold - fine);
  assert.equal(X.rep(), -30 + PENANCE_POINTS);
  const save = await X.checkpoint({ ...X.kept(), goldPieces: gold, legalRep: { [REGION]: 0 } });
  assert.deepEqual([save.goldPieces, save.legalRep[REGION]], [gold - fine, -30 + PENANCE_POINTS], 'the page keeps neither its purse nor a clean name');
  const C = await courtHome('law:server', named(0));
  assert.equal((await C.ask('lawFine'))?.ok, false, 'no known criminal, no fine');
});

test('a temple\'s penance is priced on the home\'s count, which the page cannot reset, and mends five points; none for a clean name (mutants: the count not kept; the page\'s count read)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', named(-30));
  await X.home._seat(HALL, true);
  const first = await X.ask('penance');
  assert.equal(first?.ok, true, JSON.stringify(first));
  assert.deepEqual([first.cr.f, X.rep()], [PENANCE_BASE_PRICE, -30 + PENANCE_POINTS]);
  assert.equal(lawOf(X.home.held)?.pn?.[REGION], 1);
  const second = await X.ask('penance', { pn: {} });
  assert.equal(second.cr.f, 2 * PENANCE_BASE_PRICE, 'the page\'s count is dropped');
  const C = await courtHome('law:server', named(0));
  await C.home._seat(HALL, true);
  assert.equal((await C.ask('penance'))?.ok, false);
});

test('a banishment the court passed is the home\'s: the watch stops a clean name for it, a pardon lifts it at the home\'s price, and a page\'s banishment or pardon is none (mutants: the banishment not kept; the pardon not counted)', { skip }, async (t) => {
  t.after(free);
  // the court's banishment kept as a plea answers it
  const h = { heldClock: heldOf({ minutes: 0, seconds: 0 }) };
  holdGroups(['law']);
  lawKept(h, 'plea', { o: 'banished', rg: REGION, bu: lawNow() + 1000, m: 240 }, null);
  assert.equal(lawOf(h)?.bn?.[REGION], lawNow() + 1000);
  free();
  const X = await courtHome('law:server', named(0));
  assert.equal((await X.ask('pardon', { bn: { [REGION]: lawNow() + 1000 } }))?.ok, false, 'a page\'s banishment is none');
  booked(X, { bn: { [REGION]: lawNow() + 1000 } });
  const stop = await X.ask('arrest');
  assert.equal(stop?.cr?.c, CRIMES.Criminal_Conspiracy, 'a banished name is known to the watch');
  X.home.held.heldClock = { ...heldOf(X.home.held.heldClock), lb: { bn: { [REGION]: lawNow() + 1000 } } };
  await X.home._seat(HALL, true);
  const gold = X.home._goldHeld(X.home.held);
  const pardon = await X.ask('pardon');
  assert.equal(pardon?.ok, true, JSON.stringify(pardon));
  assert.equal(pardon.cr.f, PARDON_BASE_PRICE);
  assert.equal(X.home._goldHeld(X.home.held), gold - PARDON_BASE_PRICE);
  assert.deepEqual([lawOf(X.home.held)?.bn?.[REGION], lawOf(X.home.held)?.pd?.[REGION]], [undefined, 1]);
  assert.equal((await X.ask('pardon'))?.ok, false, 'nothing left to pardon');
  booked(X, { bn: { [REGION]: lawNow() + 1000 } });
  assert.equal((await X.ask('pardon', { pd: {} }))?.cr?.f, 2 * PARDON_BASE_PRICE, 'the next pardon one step dearer');
});

test('the watch warns a first minor offence once a region, on the home\'s book: charged and let go; the next is the court\'s, and a grave crime is never warned (mutants: the warning not kept; a warning for any crime)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.crime(CRIMES.Pickpocketing);
  const warned = await X.ask('arrest', { wa: 1 });
  assert.equal(warned?.cr?.o, 'warned', JSON.stringify(warned));
  assert.equal(X.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing]);
  assert.deepEqual([lawOf(X.home.held)?.c, lawOf(X.home.held)?.wr?.[REGION]], [undefined, 1]);
  await X.crime(CRIMES.Pickpocketing);
  assert.equal((await X.ask('arrest', { wa: 1, wr: {} }))?.ok, false, 'warned once: the page\'s clean record is dropped');
  assert.equal(X.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing], 'a warning refused charges nothing');
  const tried = await X.ask('arrest');
  assert.ok(tried?.ok && tried.cr.o === undefined && tried.cr.f > 0, 'the court tries the second');
  const M = await courtHome('law:server');
  await M.crime(CRIMES.Assault);
  assert.equal((await M.ask('arrest', { wa: 1 }))?.ok, false, 'an Assault is never warned');
  assert.equal(lawOf(M.home.held)?.c, CRIMES.Assault, 'and stays on the book for the court');
});

test('the drift: each week of the world\'s calendar gives a standing below zero a point back on the home\'s save, as an absence pays it (mutants: no drift)', { skip }, async (t) => {
  t.after(free);
  assert.equal(LAW_DRIFT_MINUTES, RECOVERY_INTERVAL_MINUTES);
  assert.deepEqual(lawDrift({ 1: -30, 2: 5, 3: -1 }, 1, 3 * LAW_DRIFT_MINUTES + 1), { 1: -27, 2: 5, 3: 0 });
  const X = await courtHome('law:server', named(-30));
  booked(X, { dm: lawNow() - 2 * LAW_DRIFT_MINUTES });
  assert.equal(X.home._fold(X.home.held, true), true);
  assert.equal(X.rep(), -28, 'two weeks, two points, on the save the home holds');
  assert.equal(lawOf(X.home.held)?.dm, lawNow());
  X.home._fold(X.home.held, true);
  assert.equal(X.rep(), -28, 'a week is paid once');
  free();
  const P = { save: { legalRep: { [REGION]: -30 } }, held: { ...heldOf(X.home.held.heldClock), lb: { dm: 0 } } };
  assert.equal(lawDrifted(P), false, 'where the page holds the standing the home pays none');
});

test('a banishment the save carried before the home held the standing stands: the watch knows it and the temple pardons it at the home\'s price (mutants: the saved banishment lifted)', { skip }, async (t) => {
  t.after(free);
  const sheet = Object.assign(named(0), { regionConditions: createRegionConditions() });
  assert.equal(banish(sheet, REGION, lawNow()), true);
  const X = await courtHome('law:server', sheet);
  assert.equal((await X.ask('arrest'))?.cr?.c, CRIMES.Criminal_Conspiracy, 'a banished name is known to the watch');
  const Y = await courtHome('law:server', sheet);
  await Y.home._seat(HALL, true);
  const pardon = await Y.ask('pardon');
  assert.deepEqual([pardon?.ok, pardon?.cr?.f, lawOf(Y.home.held)?.pd?.[REGION]], [true, PARDON_BASE_PRICE, 1]);
});
