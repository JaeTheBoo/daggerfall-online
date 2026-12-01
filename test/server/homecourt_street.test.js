// The watch on a town's street where the server holds the law (`ownMode` `law:server`). The world seats a town's
// street in the road's cell, never in a town room, so a crime there is kept with that cell, the court sits in the
// region under the page's pixel in it, and a crime follows the character between a building and its street. Played
// through the real home, vault, account service and judge on the game's files (test/courtHome.mjs); the law book's
// own seat rules run without them.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { REPUTATION_LOSS_PER_CRIME } from '../../src/systems/court.js';
import { lawSeatOk, lawSeatLeaves, lawFollowedOut, lawTrialOf, lawTrialLeaves, seatPlaceOf } from '../../src/net/realm/lawBook.js';
import { SEAT_OF, ACT_KINDS, cellSeated } from '../../src/net/realm/actKinds.js';
import { SEAT_TRAILS, actStreetPlaceOf } from '../../src/systems/actPlace.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { courtHome, courtRegion, sheetOf, skip, TOWN, HALL } from '../courtHome.mjs';

/** Gothway Garrison's map pixel, and the road's cell its street stands in. */
const GOTHWAY_PIXEL = [182, 160];
const GOTHWAY_STREET = 'world:11,10';
/** A pixel past the Bay on the composed maps, and its cell. */
const PAST_BAY_PIXEL = [1200, 300];
const PAST_BAY_CELL = 'world:75,18';
/** A dungeon outside Gothway. */
const DUNGEON = 'dungeon:m187853213';
const ACT_ID = 'c0de0000c0de0001';
const GOTHWAY_REGION = skip ? 0 : await courtRegion();

const free = () => {
  holdGroups([]);
  setActHome(null);
};
/** A court home whose character stands on Gothway's street: the town's room let go, the street's cell seated. */
async function onTheStreet(sheet = sheetOf(40)) {
  const court = await courtHome('law:server', sheet);
  await court.home._seat(TOWN, false);
  await court.home._seat(GOTHWAY_STREET, true);
  return court;
}

test('the law book keeps a crime with the road\'s cell a town\'s street stands in, past the Bay too, and a building and its street do not part it (mutants: a cell refused as a seat; a building and a cell parting a crime; a crime done indoors left in the building)', () => {
  assert.ok(lawSeatOk(GOTHWAY_STREET) && lawSeatOk(PAST_BAY_CELL) && lawSeatOk('world:-3,18'));
  assert.ok(!lawSeatOk(DUNGEON) && !lawSeatOk('world:11') && !lawSeatOk('world:1111,1'));
  assert.equal(seatPlaceOf(GOTHWAY_STREET), GOTHWAY_STREET);
  assert.equal(seatPlaceOf(HALL), 'm233992630');
  const streetCrime = { c: CRIMES.Pickpocketing, s: GOTHWAY_STREET };
  assert.equal(lawSeatLeaves(streetCrime, HALL), false, 'into a building: it may stand in the street\'s town');
  assert.equal(lawSeatLeaves(streetCrime, GOTHWAY_STREET), false);
  assert.equal(lawSeatLeaves(streetCrime, 'world:12,10'), true, 'the next cell');
  assert.equal(lawSeatLeaves(streetCrime, DUNGEON), true);
  const indoorCrime = { c: CRIMES.Theft, s: HALL };
  assert.equal(lawSeatLeaves(indoorCrime, GOTHWAY_STREET), false, 'out into a street');
  assert.equal(lawSeatLeaves(indoorCrime, 'interior:m1.2'), true, 'another town');
  assert.deepEqual(lawFollowedOut(indoorCrime, GOTHWAY_STREET), { c: CRIMES.Theft, s: GOTHWAY_STREET }, 'the watch follows it out');
  assert.equal(lawFollowedOut(streetCrime, HALL), streetCrime, 'a street\'s crime stays with its cell indoors');
  assert.equal(lawFollowedOut(indoorCrime, `${HALL}5`), indoorCrime);
  assert.equal(lawFollowedOut(null, GOTHWAY_STREET), null);
});

test('a trial on the street keeps its court\'s region and is left by another cell; one from before keeps none (mutants: the region dropped; a region off the map kept)', () => {
  const trial = { n: 0, c: CRIMES.Pickpocketing, s: GOTHWAY_STREET, rg: 17, y: 2, f: 10, d: 1, fr: 0 };
  assert.deepEqual(lawTrialOf(trial), trial);
  assert.equal(lawTrialOf({ ...trial, rg: 71 }), null);
  assert.equal(lawTrialOf({ ...trial, rg: -1 }), null);
  const older = { ...trial, rg: undefined };
  assert.deepEqual(lawTrialOf(older), { n: 0, c: CRIMES.Pickpocketing, s: GOTHWAY_STREET, y: 2, f: 10, d: 1, fr: 0 });
  assert.equal(lawTrialLeaves({ t: trial }, 'world:12,10'), true);
  assert.equal(lawTrialLeaves({ t: trial }, GOTHWAY_STREET), false);
});

test('the watch\'s acts take a street seat, the road\'s cell among them, and the page names its pixel there (mutants: the court seated only in a town room; the pixel unread by the frame)', () => {
  for (const kind of ['arrest', 'plea', 'lawFine']) {
    assert.equal(SEAT_OF[kind], 'street', kind);
    assert.ok(cellSeated(kind), kind);
  }
  assert.equal(SEAT_OF.penance, 'building', 'a temple stands indoors');
  assert.ok(cellSeated('journey') && !cellSeated('train'));
  assert.ok(ACT_KINDS.arrest.ok({ i: ACT_ID, v: 1, o: GOTHWAY_PIXEL }));
  assert.ok(ACT_KINDS.plea.ok({ i: ACT_ID, p: 0, o: PAST_BAY_PIXEL }));
  for (const o of [[182], [182.5, 160], ['182', 160], 'world:11,10']) assert.equal(ACT_KINDS.arrest.ok({ i: ACT_ID, o }), false, JSON.stringify(o));
});

test('a criminal who yields on a town\'s street goes to court: the crime is kept with the street\'s cell, the arrest is tried at the page\'s pixel in the town\'s region, and the plea sentences (mutants: the street\'s crime not kept; the court seated only in a town room; the region read off the cell)', { skip }, async (t) => {
  t.after(free);
  const court = await onTheStreet();
  await court.crime(CRIMES.Pickpocketing);
  assert.deepEqual([lawOf(court.home.held)?.c, lawOf(court.home.held)?.s], [CRIMES.Pickpocketing, GOTHWAY_STREET], 'the street\'s crime is kept with its cell');
  const opened = await court.ask('arrest', { v: 1, o: GOTHWAY_PIXEL });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.equal(opened.cr.c, CRIMES.Pickpocketing);
  assert.equal(court.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing], 'charged in Gothway\'s region');
  assert.equal(lawOf(court.home.held)?.t?.rg, GOTHWAY_REGION, 'the trial keeps the court\'s region');
  const pled = await court.ask('plea', { p: 0, o: GOTHWAY_PIXEL });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.ok(['prison', 'released'].includes(pled.cr.o), pled.cr.o);
  assert.equal(lawOf(court.home.held)?.c, undefined, 'the crime is answered');
  assert.deepEqual(court.gifts.map((gift) => gift.fill), [1], 'the release refills the live seat');
});

test('a street act whose pixel is not in the seated cell is asked again, never tried elsewhere (mutants: a pixel outside the cell tried; no pixel tried at the cell\'s middle)', { skip }, async (t) => {
  t.after(free);
  const court = await onTheStreet();
  await court.crime(CRIMES.Pickpocketing);
  for (const o of [undefined, [GOTHWAY_PIXEL[0] + 16, GOTHWAY_PIXEL[1]]]) {
    const refused = await court.ask('arrest', o ? { v: 1, o } : { v: 1 });
    assert.deepEqual([refused?.ok, refused?.why], [false, SEAT_TRAILS], JSON.stringify(o));
  }
  assert.equal(court.rep(), 0, 'nothing charged');
  assert.equal(lawOf(court.home.held)?.c, CRIMES.Pickpocketing, 'the crime still stands for the court');
});

test('a crime follows the character between a building and its street: done in the street it is tried in a building of that town, done in a building it is tried on the street outside (mutants: the crime cleared at the door; the building\'s cell unread)', { skip }, async (t) => {
  t.after(free);
  const fled = await onTheStreet();
  await fled.crime(CRIMES.Pickpocketing);
  await fled.home._seat(HALL, true);
  await fled.home._seat(GOTHWAY_STREET, false);
  assert.equal(lawOf(fled.home.held)?.s, GOTHWAY_STREET, 'indoors, the street\'s crime stays with its cell');
  const inside = await fled.ask('arrest', { v: 1 });
  assert.equal(inside?.ok, true, JSON.stringify(inside));
  assert.equal(inside.cr.c, CRIMES.Pickpocketing);
  assert.equal(fled.rep(), -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing]);

  const thief = await courtHome('law:server');
  await thief.home._seat(HALL, true);
  await thief.crime(CRIMES.Theft);
  assert.equal(lawOf(thief.home.held)?.s, HALL);
  await thief.home._seat(HALL, false);
  await thief.home._seat(TOWN, false);
  await thief.home._seat(GOTHWAY_STREET, true);
  assert.equal(lawOf(thief.home.held)?.s, GOTHWAY_STREET, 'out of the door, the watch follows it into the street');
  const outside = await thief.ask('arrest', { v: 1, o: GOTHWAY_PIXEL });
  assert.equal(outside?.ok, true, JSON.stringify(outside));
  assert.equal(outside.cr.c, CRIMES.Theft);
});

test('a crime on the street clears in the next cell, as its page\'s does past the town, and one in a dungeon is none (mutants: the crime kept across the road; a dungeon\'s crime kept with the street left)', { skip }, async (t) => {
  t.after(free);
  const court = await onTheStreet();
  await court.crime(CRIMES.Pickpocketing);
  await court.home._seat('world:12,10', true, GOTHWAY_STREET);
  assert.equal(lawOf(court.home.held)?.c, undefined);
  assert.equal((await court.ask('arrest', { v: 1, o: [192, 160] }))?.ok, false, 'no crime left to try');
  await court.home._seat(DUNGEON, true);
  await court.crime(CRIMES.Pickpocketing);
  assert.equal(lawOf(court.home.held)?.c, undefined, 'the newest seat is no street');
});

test('a trial opened on the street and left before its plea is sentenced by the home in the trial\'s region, with no pixel of the page\'s (mutants: the sentence read off the cell; the trial\'s region dropped)', { skip }, async (t) => {
  t.after(free);
  const court = await onTheStreet();
  await court.crime(CRIMES.Pickpocketing);
  const opened = await court.ask('arrest', { v: 1, o: GOTHWAY_PIXEL });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  await court.home._seat(DUNGEON, true);
  await court.home.work;
  assert.equal(lawOf(court.home.held)?.t, undefined, 'the trial is answered');
  const told = court.ws.all('sentenced');
  assert.equal(told.length, 1, 'once');
  assert.equal(told[0].cr.rg, GOTHWAY_REGION);
});

test('the street\'s court past the Bay: a crime in a cell past the Bay is tried in the region under the page\'s pixel (mutants: the Bay\'s regions alone)', { skip }, async (t) => {
  t.after(free);
  const court = await courtHome('law:server');
  await court.home._seat(TOWN, false);
  await court.home._seat(PAST_BAY_CELL, true);
  await court.crime(CRIMES.Pickpocketing);
  const region = /** @type {any} */ (actStreetPlaceOf({ at: PAST_BAY_CELL, o: PAST_BAY_PIXEL })).regionIndex;
  assert.ok(region >= 62, `a region past the Bay, not ${region}`);
  const opened = await court.ask('arrest', { v: 1, o: PAST_BAY_PIXEL });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.equal(court.kept().legalRep?.[region], -REPUTATION_LOSS_PER_CRIME[CRIMES.Pickpocketing]);
  assert.equal(lawOf(court.home.held)?.t?.rg, region);
});

test('the watch\'s fine and its first warning on the street are the home\'s, in the region under the page\'s pixel (mutants: the watch refused off a town room)', { skip }, async (t) => {
  t.after(free);
  const known = await onTheStreet(Object.assign(sheetOf(40, 20_000), { legalRep: { [GOTHWAY_REGION]: -30 } }));
  const unplaced = await known.ask('lawFine');
  assert.deepEqual([unplaced?.ok, unplaced?.why], [false, SEAT_TRAILS], 'no pixel: asked again');
  const paid = await known.ask('lawFine', { o: GOTHWAY_PIXEL });
  assert.equal(paid?.ok, true, JSON.stringify(paid));
  assert.deepEqual([paid.cr.o, paid.cr.rg], ['fined', GOTHWAY_REGION]);
  const first = await onTheStreet();
  await first.crime(CRIMES.Pickpocketing);
  const warned = await first.ask('arrest', { wa: 1, o: GOTHWAY_PIXEL });
  assert.equal(warned?.cr?.o, 'warned', JSON.stringify(warned));
  assert.equal(lawOf(first.home.held)?.wr?.[GOTHWAY_REGION], 1);
});
