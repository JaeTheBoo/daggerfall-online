// The play tour, the court: a thief on a real game server in this process (tools/lib/playStage.mjs) strikes a
// watchman the server holds and fails a townsperson's pocket the server rolls, and the server tells its home each crime
// (game-server/src/seatCrimes.js). Its home under `ownMode` `law:server` (test/courtHome.mjs), with the claims `on`,
// keeps them in its law book; the arrest and the plea are its court, on its seed, its standing and its purse, and the
// release's refill goes back to the thief's live seat as the judge's gift. A thief that claims a court it never had is
// refused, and keeps nothing it claimed.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip as noStage, story, heldFoe } from '../../tools/lib/playTour.mjs';
import { LED_NUMBERS } from '../../src/systems/ledDoor.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { REPUTATION_LOSS_PER_CRIME } from '../../src/systems/court.js';
import { COURT_RELEASE_MINUTES } from '../../src/systems/courtActs.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { courtHome, sheetOf, skip as noFiles } from '../courtHome.mjs';

const skip = noStage || noFiles;
/** Knight_CityWatch (enemyEntity.js), the watch's own class. */
const WATCHMAN = 146;
const free = () => {
  holdGroups([]);
  setActHome(null);
};
/** The crimes the server told of `bot`, as its feed hands them. @param {any} stage @param {any} bot */
const crimesOf = (stage, bot) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'crime').map(({ c, w }) => ({ c, ...(w ? { w } : {}) }));

/** A thief that strikes a watchman until the server tells its home the Assault, then fails a pocket. */
async function thiefPlays(t) {
  const stage = await staged(t, {});
  const thief = await stage.enter({ name: 'Quill', room: CELL, character: { level: 10, skill: 5, health: 2000 } });
  await stage.tick(20);
  const here = thief.at();
  // the page asks for a watchman in the watch's own numbers (systems/ledDoor.js ledWatchNumberOf)
  thief.heldSeq = LED_NUMBERS + 4;
  const watch = await heldFoe(stage, thief, { m: WATCHMAN, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay' });
  const his = stage.serverFoe(CELL, watch.key);
  his.entity.health = his.entity.maxHealth = 50_000;
  thief.brain = PLAYS.fighter(() => watch.key);
  const struck = () => crimesOf(stage, thief).some((ev) => ev.c === CRIMES.Assault);
  assert.ok(await stage.until(struck, 1200), `the server saw the blow on its watchman\n${story(stage, thief)}`);
  // the watch beats it down a while before it yields
  await stage.until(() => stage.seat(thief).vitals.hp < stage.seat(thief).vitals.max, 1200);
  thief.brain = null;
  // townsfolk's pockets, each tried once, until the server rolls one that fails
  for (let q = 1; q <= 30 && !crimesOf(stage, thief).some((ev) => ev.c === CRIMES.Pickpocketing); q++) {
    thief.send({ t: 'deed', k: 'pp', q, m: `p${q}` });
    await stage.tick(4);
  }
  return { stage, thief, watch };
}

test('play tour, court: an honest thief strikes a watchman, fails a pocket, is arrested, pleads guilty, pays the home\'s fine, serves the home\'s days and walks out whole (mutants: no crime told; the court not the home\'s; no refill)', { skip, timeout: 300_000 }, async (t) => {
  t.after(free);
  const { stage, thief } = await thiefPlays(t);
  const told = crimesOf(stage, thief);
  assert.deepEqual(told.filter((ev) => ev.c === CRIMES.Assault).length, 1, `one Assault a watchman\n${JSON.stringify(told)}`);
  assert.ok(told.some((ev) => ev.c === CRIMES.Pickpocketing), `a failed pocket is told\n${story(stage, thief)}`);
  const seat = stage.seat(thief);
  const X = await courtHome('law:server', sheetOf(40, 5000), 'on', (gift) => stage.gs.judged(thief.ci, gift));
  await X.told(told);
  assert.equal(lawOf(X.home.held)?.c, CRIMES.Assault, 'the graver crime is the one kept');
  const opened = await X.ask('arrest', { v: 1 });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.equal(opened.cr.c, CRIMES.Assault);
  assert.equal(X.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Assault]);
  const gold = X.home._goldHeld(X.home.held);
  const was = X.minutes();
  assert.ok(seat.vitals.hp < seat.vitals.max, 'the watch beat it');
  const pled = await X.ask('plea', { p: 0 });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.equal(pled.cr.f, opened.cr.f >> 1);
  assert.equal(X.home._goldHeld(X.home.held), gold - pled.cr.f, 'the fine is the home\'s purse');
  assert.equal(X.minutes() - was, pled.cr.d * 1440 + COURT_RELEASE_MINUTES);
  await stage.tick(4);
  assert.equal(seat.vitals.hp, seat.vitals.max, `the release refills the live seat\n${story(stage, thief)}`);
  // it keeps what the court decided: a checkpoint of the name it had before, or the purse, is the page's view only
  const save = await X.checkpoint({ ...X.kept(), legalRep: {}, goldPieces: gold });
  assert.deepEqual([save.legalRep[X.region] ?? 0, save.goldPieces], [X.rep(), gold - pled.cr.f]);
});

test('play tour, court: a cheating thief claims an arrest it never had, an acquittal, a lower fine, a clean name and a refill: each is refused (mutants: the page\'s court kept)', { skip, timeout: 300_000 }, async (t) => {
  t.after(free);
  const { stage, thief } = await thiefPlays(t);
  const seat = stage.seat(thief);
  const X = await courtHome('law:server', sheetOf(40, 5000), 'on', (gift) => stage.gs.judged(thief.ci, gift));
  // before its home hears the crimes: an arrest with the page's own crime, seat and trial is none, and so is a plea
  // of Not Guilty on that trial, and the refill an acquittal gives
  const forged = { n: 0, c: CRIMES.Pickpocketing, s: 'town:m233992630', y: 2, f: 0, d: 0, fr: 0 };
  assert.equal((await X.ask('arrest', { lh: 1, c: CRIMES.Pickpocketing, cs: forged.s, t: forged, v: 1 }))?.ok, false);
  assert.equal((await X.ask('plea', { p: 1, lh: 1, t: forged }))?.ok, false);
  await stage.tick(4);
  assert.equal(X.gifts.length, 0, 'no court, no refill');
  assert.ok(seat.vitals.hp < seat.vitals.max, 'the seat is not filled');
  assert.equal(X.rep(), 0);
  // the crimes heard: the court's fine is the home's, whatever trial the page names, and the name it charged sticks
  await X.told(crimesOf(stage, thief));
  const opened = await X.ask('arrest', { t: forged, v: 1 });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.ok(opened.cr.f > 0, 'the court\'s fine, not the page\'s nothing');
  const save = await X.checkpoint({ ...X.kept(), legalRep: {} });
  assert.equal(save.legalRep[X.region], -REPUTATION_LOSS_PER_CRIME[CRIMES.Assault]);
  const gold = X.home._goldHeld(X.home.held);
  const pled = await X.ask('plea', { p: 0, t: forged });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.equal(pled.cr.f, opened.cr.f >> 1, 'the plea halves the home\'s fine, not the page\'s');
  assert.equal(X.home._goldHeld(X.home.held), gold - pled.cr.f);
  // a second plea on the trial the page keeps is none: the court has answered
  assert.equal((await X.ask('plea', { p: 1, t: forged }))?.ok, false);
  assert.equal(X.gifts.length, 1, 'one release, one refill');
});
