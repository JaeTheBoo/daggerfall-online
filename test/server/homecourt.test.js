// The court where the server holds the legal standing (`ownMode` `law:server`; src/systems/courtActs.js): a crime the
// game server saw goes into the home's law book (server/src/homeLaw.js), the arrest charges it on the standing the
// home holds and rolls the court on the home's seed, and the plea is rolled on the held skills, its fine taken from
// the home's purse and its days put on the held clock. A page's word for any of it is refused. Played through the
// real home, vault, account service and judge on the game's files; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { heldPageField } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { REPUTATION_LOSS_PER_CRIME } from '../../src/systems/court.js';
import { COURT_RELEASE_MINUTES } from '../../src/systems/courtActs.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { courtHome, sheetOf, skip, TOWN, HALL } from '../courtHome.mjs';

const free = () => {
  holdGroups([]);
  setActHome(null);
};

test('a crime the server saw is tried: the arrest charges the home\'s standing, the plea is rolled and fined from the home\'s purse, the days go on the held clock and the exits refill (mutants: the crime not kept; the charge not laid; the fine not taken; the days not held; no refill)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  assert.equal(heldPageField('legalRep'), true);
  await X.crime(CRIMES.Pickpocketing);
  assert.equal(lawOf(X.home.held)?.c, CRIMES.Pickpocketing, 'the crime is in the law book');
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.equal(opened.cr.c, CRIMES.Pickpocketing);
  assert.equal(X.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing], 'the charge is the home\'s');
  assert.equal(opened.set.legalRep[X.region], X.rep(), 'and the page is told it');
  assert.equal(opened.cr.y, 2, 'a petty crime is fined or jailed');
  const gold = X.home._goldHeld(X.home.held);
  const was = X.minutes();
  const pled = await X.ask('plea', { p: 0 });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  const fine = opened.cr.f >> 1;
  const days = opened.cr.d >> 1;
  assert.deepEqual([pled.cr.f, pled.cr.d], [fine, days], 'a guilty plea halves both');
  assert.equal(X.home._goldHeld(X.home.held), gold - fine, 'the fine is the home\'s purse');
  assert.equal(X.minutes() - was, days * 1440 + COURT_RELEASE_MINUTES, 'the days and the release are held minutes');
  assert.equal(X.rep(), 0, 'a petty crime answered gives the charge back');
  assert.equal(lawOf(X.home.held)?.c, undefined, 'the crime is cleared');
  assert.deepEqual(X.gifts.map((g) => g.fill), [1], 'the release refills the live seat');
});

test('a page\'s court is refused: an arrest with no crime the server saw, its own crime, trial or lower fine, a plea with no trial or twice, a clean name or a kept purse at a checkpoint (mutants: the page\'s words kept; the trial not cleared; the standing not held)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  const no = await X.ask('arrest', { lh: 1, c: CRIMES.Murder, cs: TOWN });
  assert.equal(no?.ok, false, 'no crime the server saw, and a clean name: no arrest');
  assert.equal(X.rep(), 0);
  assert.equal((await X.ask('plea', { p: 0, lh: 1, t: { n: 0, c: CRIMES.Pickpocketing, s: TOWN, y: 2, f: 0, d: 0, fr: 0 } }))?.ok, false, 'no plea on a trial the home never opened');
  await X.crime(CRIMES.Pickpocketing);
  const opened = await X.ask('arrest', { c: CRIMES.Pickpocketing, t: { n: 0, c: CRIMES.Pickpocketing, s: TOWN, y: 2, f: 0, d: 0, fr: 0 } });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.ok(opened.cr.f > 0 || opened.cr.d > 0, 'the court\'s sentence, a fine or days as its dice fall, not the page\'s nothing');
  const again = await X.ask('arrest', { t: { n: 0, c: CRIMES.Pickpocketing, s: TOWN, y: 2, f: 1, d: 0, fr: 0 } });
  assert.deepEqual([again.cr.f, again.cr.d], [opened.cr.f, opened.cr.d], 'an arrest asked again answers the trial as it stands');
  const charged = X.rep();
  const save = await X.checkpoint({ ...X.kept(), legalRep: {} });
  assert.equal(save.legalRep[X.region], charged, 'a checkpoint\'s clean name is the page\'s view only');
  const gold = X.home._goldHeld(X.home.held);
  const pled = await X.ask('plea', { p: 0, t: { n: 0, c: CRIMES.Pickpocketing, s: TOWN, y: 2, f: 0, d: 0, fr: 0 } });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.equal(pled.cr.f, opened.cr.f >> 1, 'the page\'s lower fine is dropped');
  const after = await X.checkpoint({ ...X.kept(), goldPieces: gold });
  assert.equal(after.goldPieces, gold - pled.cr.f, 'a checkpoint keeping the fine is the page\'s view only');
  assert.equal((await X.ask('plea', { p: 0 }))?.ok, false, 'a plea once more has no trial');
  assert.equal((await X.ask('arrest'))?.ok, false, 'and the crime is answered');
  assert.equal(X.gifts.length, 1, 'one release, one refill');
});

test('a crime clears as its page\'s does: out of the place it was done in, or into the next of the road\'s cells; it stands over a restart; a known name is stopped for a Conspiracy (mutants: the crime kept elsewhere; the book not carried)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.home._seat('world:100,200', true);
  await X.crime(CRIMES.Theft);
  assert.equal(lawOf(X.home.held)?.s, 'world:100,200', 'a crime in the road\'s cell is kept with it, as a town\'s street is one');
  await X.home._seat('world:101,200', true, 'world:100,200');
  assert.equal(lawOf(X.home.held)?.c, undefined, 'the next cell clears it');
  await X.home._seat(HALL, true);
  await X.crime(CRIMES.Theft);
  assert.equal(lawOf(X.home.held)?.s, HALL);
  await X.crime(CRIMES.Pickpocketing);
  assert.equal(lawOf(X.home.held)?.c, CRIMES.Theft, 'a lighter crime does not take a graver one\'s place');
  const back = await X.restart();
  assert.equal(lawOf(back.home.held)?.c, CRIMES.Theft, 'the book rides the held clock');
  await back.home._seat('dungeon:m1.0', true);
  assert.equal(lawOf(back.home.held)?.c, undefined, 'out of the place, the crime clears');
  const K = await courtHome('law:server', Object.assign(sheetOf(40), { legalRep: { [X.region]: -30 } }));
  const stop = await K.ask('arrest');
  assert.equal(stop?.ok, true, JSON.stringify(stop));
  assert.equal(stop.cr.c, CRIMES.Criminal_Conspiracy);
});

test('where the page holds the legal standing the court is its own: the home\'s court acts are refused and a checkpoint\'s name is kept (the setting\'s default)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome(undefined);
  assert.equal(heldPageField('legalRep'), false);
  await X.crime(CRIMES.Pickpocketing);
  assert.equal(lawOf(X.home.held), null, 'no book kept');
  assert.equal((await X.ask('arrest'))?.ok, false);
  const save = await X.checkpoint({ ...X.kept(), legalRep: { [X.region]: -12 } });
  assert.equal(save.legalRep[X.region], -12);
});

test('a watchman fallen in the chase: the watch takes only a criminal who yields (mutants: the yield not read)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.crime(CRIMES.Murder, true);
  assert.deepEqual([lawOf(X.home.held)?.c, lawOf(X.home.held)?.s, lawOf(X.home.held)?.w], [CRIMES.Murder, TOWN, 1]);
  assert.equal((await X.ask('arrest'))?.ok, false, 'a blow that fells it is no surrender');
  assert.equal(X.rep(), 0);
  const took = await X.ask('arrest', { v: 1 });
  assert.equal(took?.ok, true, JSON.stringify(took));
  assert.equal(took.cr.c, CRIMES.Murder);
});
