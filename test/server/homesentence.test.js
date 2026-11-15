// A trial the home opened is the server's (`ownMode` `law:server`; server/src/homeSentence.js): a page that leaves the
// trial's town before its plea is sentenced by the home as the court sentences a plea of guilty, once, on the home's
// purse, clock and standing. An honest plea is as it was. A page that leaves for a dungeon and comes back, leaves and
// never comes back, or is arrested again elsewhere pays the sentence once; a relay stop or a reload in the town keeps
// the trial for its plea. Played through the real home, vault, account service and judge on the game's files.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { COURT_RELEASE_MINUTES } from '../../src/systems/courtActs.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { courtHome, sheetOf, skip, TOWN, HALL } from '../courtHome.mjs';

/** A dungeon outside Gothway, and Charing, a town of another place. */
const DUNGEON = 'dungeon:m187853213';
const CHARING = 'town:m4326545';
const free = () => {
  holdGroups([]);
  setActHome(null);
};
/** The seat told at `room`, and the work it set the home waited for. @param {any} home @param {string} room */
async function seated(home, room) {
  await home._seat(room, true);
  await home.work;
}
/** What a guilty plea answers on trial `cr`: half the fine, half the days, the days and the release held. @param {any} cr */
const guilty = (cr) => ({ fine: cr.f >> 1, minutes: (cr.d >> 1) * 1440 + COURT_RELEASE_MINUTES });

test('honest: arrest, a plea of guilty, the sentence paid once, as before; no sentence follows the release out of town (mutants: none passed at all)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.crime(CRIMES.Pickpocketing);
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  const gold = X.home._goldHeld(X.home.held);
  const was = X.minutes();
  const pled = await X.ask('plea', { p: 0 });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  const want = guilty(opened.cr);
  assert.deepEqual([X.home._goldHeld(X.home.held), X.minutes() - was], [gold - want.fine, want.minutes]);
  await seated(X.home, DUNGEON);
  assert.deepEqual([X.home._goldHeld(X.home.held), X.minutes() - was, X.rep()], [gold - want.fine, want.minutes, 0], 'the plea was the whole of it');
  assert.equal(X.ws.all('sentenced').length, 0, 'the home passed no sentence of its own');
  assert.equal(X.gifts.length, 1, 'one release, one refill');
});

test('cheating: arrested, then off to a dungeon and back before the plea: the home sentenced the trial as a plea of guilty, once, and a plea after is refused (mutants: the trial cleared on leaving; the sentence not kept; the page not told)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.crime(CRIMES.Pickpocketing);
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  const gold = X.home._goldHeld(X.home.held);
  const was = X.minutes();
  await seated(X.home, DUNGEON);
  const want = guilty(opened.cr);
  assert.equal(X.home._goldHeld(X.home.held), gold - want.fine, 'the fine is taken from the held purse');
  assert.equal(X.minutes() - was, want.minutes, 'the days and the release are held minutes');
  assert.equal(X.rep(), 0, 'the standing as a guilty plea leaves a petty crime: the charge given back');
  assert.equal(lawOf(X.home.held)?.t, undefined, 'the trial is answered');
  assert.deepEqual(X.gifts.map((g) => g.fill), [1], 'the release refills the live seat');
  const told = X.ws.all('sentenced');
  assert.equal(told.length, 1, 'the page is told once');
  assert.deepEqual([told[0].cr.f, told[0].cr.c, told[0].cr.rg, told[0].cr.fr, told[0].set.legalRep[X.region]], [want.fine, CRIMES.Pickpocketing, X.region, opened.cr.fr, 0]);
  assert.ok(['prison', 'released'].includes(told[0].cr.o), told[0].cr.o);
  if (want.fine) assert.ok(X.ws.all('own').some((f) => f.c === -want.fine), 'the fine is a numbered change the page places');
  await seated(X.home, TOWN);
  assert.equal((await X.ask('plea', { p: 0 }))?.ok, false, 'no trial is left to plead');
  assert.equal((await X.ask('arrest'))?.ok, false, 'nor a crime to arrest');
  assert.equal(X.home._goldHeld(X.home.held), gold - want.fine, 'no second sentence');
  assert.equal(X.ws.all('sentenced').length, 1);
});

test('cheating: arrested, then gone for good: sentenced as it leaves, and a checkpoint that keeps the purse and a clean name is the page\'s view only (mutants: the sentence not kept)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', sheetOf(40, 5000));
  await X.crime(CRIMES.Theft);
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  const gold = X.home._goldHeld(X.home.held);
  await seated(X.home, 'world:100,200');
  const want = guilty(opened.cr);
  const after = await X.checkpoint({ ...X.kept(), goldPieces: gold, legalRep: {} }, X.home.held.owned.tn);
  assert.equal(after.goldPieces, gold - want.fine, 'the fine stands');
  assert.equal(after.legalRep[X.region], X.rep(), 'the standing is the home\'s');
  assert.equal(lawOf(X.home.held)?.t, undefined);
  await seated(X.home, DUNGEON);
  assert.equal(X.ws.all('sentenced').length, 1, 'once');
});

test('cheating: arrested in Gothway, then a crime and an arrest in another town: the first trial is sentenced as the seat leaves, the second tried on its own (mutants: the trial cleared on leaving)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', sheetOf(40, 5000));
  await X.crime(CRIMES.Pickpocketing);
  const first = await X.ask('arrest');
  assert.equal(first?.ok, true, JSON.stringify(first));
  const gold = X.home._goldHeld(X.home.held);
  await seated(X.home, CHARING);
  assert.equal(X.home._goldHeld(X.home.held), gold - guilty(first.cr).fine, 'Gothway\'s sentence is passed');
  await X.crime(CRIMES.Theft);
  const second = await X.ask('arrest');
  assert.equal(second?.ok, true, JSON.stringify(second));
  assert.equal(second.cr.c, CRIMES.Theft, 'Charing tries its own crime');
  assert.equal(lawOf(X.home.held)?.t?.s, CHARING);
  const pled = await X.ask('plea', { p: 0 });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.equal(X.home._goldHeld(X.home.held), gold - guilty(first.cr).fine - guilty(second.cr).fine, 'each fine once');
  assert.equal(X.ws.all('sentenced').length, 1);
});

test('the innocent leave: a relay stop or a reload mid-court keeps the trial for its plea in the town, a building of the town keeps it too, and only a seat out of the town sentences it as a plea of guilty would (mutants: the trial cleared on leaving)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await X.crime(CRIMES.Pickpocketing);
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  const back = await X.restart();
  await seated(back.home, TOWN);
  await seated(back.home, HALL);
  assert.deepEqual(lawOf(back.home.held)?.t?.f, opened.cr.f, 'the trial stands in its town');
  const ask = async (/** @type {string} */ k, /** @type {any} */ a, /** @type {number} */ n) => {
    await X.send({ t: 'do', n, k, a: { i: (0xbeef0000 + n).toString(16).padStart(16, '0'), ...a } }, back.ws, back.home);
    for (let i = 0; i < 40; i++) await new Promise((r) => setImmediate(r));
    return back.ws.all('did').find((f) => f.n === n);
  };
  const again = await ask('arrest', {}, 1);
  assert.deepEqual([again?.cr?.f, again?.cr?.d], [opened.cr.f, opened.cr.d], 'the watch takes it back to the same trial');
  const gold = back.home._goldHeld(back.home.held);
  const was = heldOf(back.home.held.heldClock)?.minutes ?? 0;
  const R = await X.restart();
  await seated(R.home, DUNGEON);
  const want = guilty(opened.cr);
  assert.equal(R.home._goldHeld(R.home.held), gold - want.fine, 'no more than a plea of guilty takes');
  assert.equal((heldOf(R.home.held.heldClock)?.minutes ?? 0) - was, want.minutes);
  assert.equal(R.ws.all('sentenced').length, 1, 'and its page is told');
});

test('a purse short of the fine: sentenced as the court judges a plea of guilty on it, never below nothing', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', sheetOf(40, 0));
  await X.crime(CRIMES.Theft);
  const opened = await X.ask('arrest');
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  await seated(X.home, DUNGEON);
  const told = X.ws.all('sentenced');
  assert.equal(told.length, 1, JSON.stringify(X.ws.all('did').at(-1)));
  assert.equal(X.home._goldHeld(X.home.held), 0);
  assert.equal(told[0].cr.f, opened.cr.f >> 1, 'the court\'s fine, as its plea answers it');
  assert.equal(lawOf(X.home.held)?.t, undefined);
});

test('where the page holds the legal standing nothing is sentenced (the setting\'s default)', { skip }, async (t) => {
  t.after(free);
  const X = await courtHome(undefined);
  await X.crime(CRIMES.Pickpocketing);
  await seated(X.home, DUNGEON);
  assert.equal(X.ws.all('sentenced').length, 0);
  assert.equal(lawOf(X.home.held), null);
});
