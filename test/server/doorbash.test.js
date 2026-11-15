// A front door bashed in the street where the server holds the law (`law:server`; src/net/gsBashLaw.js,
// scenes/doorBash.js, game-server/src/seatBash.js): the game server rolls DFU's two bash arms on the room's dice, the
// lock read off MAPS.BSA where the classic file draws the town as the page does, and tells the crime its notice finds;
// the home keeps it and its court tries it. The page shows the answer, and no answer is a swing that did nothing.
// Elsewhere the page rolls as before. A door the street does not hold rolls nothing; a page's lock or shop's box is
// read past where the server reads its own.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { frontDoorLock } from '../../game-server/src/frontDoors.js';
import { seatDeed } from '../../game-server/src/seatDeeds.js';
import { readGsDeed, deedMarkOf } from '../../src/net/gsDeedLaw.js';
import { readGsBash, readGsBashAnswer, bashRolled, DEED_LOCK_MOST } from '../../src/net/gsBashLaw.js';
import { doorBash, bashServed } from '../../src/scenes/doorBash.js';
import { setDeedDoor, deedHeard } from '../../src/systems/deedDoor.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { townBookId } from '../../src/systems/discovery.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { lawCrimeOk, lawCrimeSeen } from '../../src/net/realm/lawBook.js';
import { courtHome, sheetOf } from '../courtHome.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(/** @type {string} */ (ARENA2));
/** Vellen's Hold, region 0, pixel 452,478 (world:28,29): one classic block the file draws whole; record 0 a shop of
 *  lock 7, record 1 a house of lock 5. */
const HOLD = townBookId(0, "Vellen's Hold");
const STREET = 'world:28,29';
const door = (/** @type {number} */ rec, book = HOLD) => /** @type {string} */ (deedMarkOf(`${book}:${makeBuildingKey(0, 0, rec)}`));
/** Rolls in turn, the last one kept. @param {number[]} rs */
const rolled = (...rs) => () => (rs.length > 1 ? /** @type {number} */ (rs.shift()) : rs[0]);
const free = () => {
  holdGroups([]);
  setActHome(null);
  setDeedDoor(null);
};

/** A street room and a seat in it, the crimes told to its home kept, the answers sent kept. @param {() => number} rolls */
function street(rolls) {
  /** @type {any[]} */
  const told = [];
  /** @type {any[]} */
  const sent = [];
  const room = { foes: { rolls, rest: new Map(), foes: [] }, level: fieldLevel(files, STREET), picks: new Map() };
  const seat = { account: 'a', ci: 'c', shadow: { motor: { pos: [0, 0, 0] } }, sheet: { skills: Array(35).fill(40), level: 5, items: [] }, sheetFrom: 'stock', events: { declined: new Set(), held: new Map(), onEvent: (/** @type {any} */ e) => told.push(e) }, send: (/** @type {any} */ f) => sent.push(f) };
  const bash = (/** @type {any} */ f) => seatDeed(room, seat, /** @type {any} */ (readGsDeed({ t: 'deed', k: 'bs', q: sent.length + 1, ...f })));
  return { told, sent, bash, seat };
}

test('the bash frame and its answer are read to their law; the two arms roll as DFU rolls them (mutants: the lock not bounded; the notice not rolled; the box not read)', () => {
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'bs', q: 3, m: '12:345', lv: 7, g: 1 }), { k: 'bs', q: 3, m: '12:345', o: 0, lv: 7, g: 1 });
  assert.equal(readGsBash({ k: 'bs', q: 1, m: '12:345', lv: DEED_LOCK_MOST + 1 }), null, 'a lock past any building\'s');
  assert.equal(readGsBash({ k: 'bs', q: 1, m: '12:345', o: 2 }), null);
  assert.equal(readGsBash({ k: 'bs', q: 1, m: 'a b' }), null);
  assert.deepEqual(readGsBashAnswer({ t: 'deed', k: 'bs', q: 4, ok: 1, n: 0 }), { q: 4, open: true, noticed: false, no: false });
  assert.equal(readGsBashAnswer({ t: 'deed', k: 'bs', q: 4, ok: 1 }), null);
  // lock 7: FailedRoll(18) - 0.5 fails, 0.1 gives; the notice SuccessRoll(10) - 0.05 is seen, 0.5 is not
  assert.deepEqual(bashRolled(7, false, false, rolled(0.5, 0.05)), { open: false, crime: CRIMES.Attempted_Breaking_And_Entering });
  assert.deepEqual(bashRolled(7, false, false, rolled(0.5, 0.5)), { open: false, crime: 0 });
  assert.deepEqual(bashRolled(7, false, false, rolled(0.1, 0.05)), { open: true, crime: CRIMES.Breaking_And_Entering });
  assert.deepEqual(bashRolled(7, true, false, rolled(0.05)), { open: true, crime: CRIMES.Breaking_And_Entering }, 'a door standing open skips the first arm');
  assert.deepEqual(bashRolled(7, false, true, rolled(0.1, 0.05)), { open: true, crime: 0 }, "a shop's box defers the second roll");
  assert.deepEqual(bashRolled(25, false, false, rolled(0, 0.05)), { open: false, crime: CRIMES.Attempted_Breaking_And_Entering }, 'lock 25 never gives');
  // the breakings in are crimes the law book keeps, between a theft and an assault
  assert.ok(lawCrimeOk(CRIMES.Breaking_And_Entering) && lawCrimeOk(CRIMES.Attempted_Breaking_And_Entering));
  assert.equal(lawCrimeSeen({ c: CRIMES.Theft, s: 'town:m1' }, CRIMES.Attempted_Breaking_And_Entering, 'town:m1').c, CRIMES.Attempted_Breaking_And_Entering);
  assert.equal(lawCrimeSeen({ c: CRIMES.Assault, s: 'town:m1' }, CRIMES.Breaking_And_Entering, 'town:m1').c, CRIMES.Assault);
});

test("the server reads a door's lock off MAPS.BSA where the classic file draws the town, and nothing where a town pack lays it (mutants: the pack's grid not read; the quality not halved; the shop not read)", { skip }, () => {
  const level = fieldLevel(files, STREET);
  assert.deepEqual(frontDoorLock(level, door(0)), { lock: 7, shop: true });
  assert.deepEqual(frontDoorLock(level, door(1)), { lock: 5, shop: false });
  assert.equal(frontDoorLock(level, door(31)), null, 'past the block\'s records');
  assert.deepEqual(frontDoorLock(fieldLevel(files, 'world:12,27'), door(0, townBookId(44, "Stifylir's Guard"))), { lock: 0, shop: false }, 'a classic block of its own');
  assert.equal(frontDoorLock(fieldLevel(files, 'world:13,27'), door(0, townBookId(44, "Mes'kern Hall"))), null, 'a town pack lays it on a wider grid');
  assert.equal(frontDoorLock(fieldLevel(files, 'world:-40,10'), door(5, townBookId(3, 'Karthwasten', 2_000_000))), null, 'past the Bay');
});

test("the game server rolls an honest bash on its dice and tells the crime noticed; a made-up door rolls nothing; the page's lock and box count only where the server reads none of its own (mutants: the door not proved; the server's lock not read; the crime not told; the box read on a house)", { skip }, () => {
  // the honest page: its lock and box the files' own; the failed bash noticed is the attempt
  let S = street(rolled(0.5, 0.05));
  S.bash({ m: door(1), lv: 5 });
  assert.deepEqual(S.sent.at(-1), { t: 'deed', k: 'bs', q: 1, ok: 0, n: 1 });
  assert.deepEqual(S.told, [{ ci: 'c', k: 'crime', c: CRIMES.Attempted_Breaking_And_Entering }]);
  // a made-up door: no roll, no crime, said once
  S = street(rolled(0.5, 0.05));
  for (let i = 0; i < 3; i++) S.bash({ m: door(0, townBookId(0, `Fakeville${i}`)) });
  assert.deepEqual(S.told, []);
  assert.ok(S.sent.every((f) => f.no === 1));
  // a page that names the dearest lock to dodge the breaking in: the server's lock 5 (FailedRoll(20)) gives on 0.15
  S = street(rolled(0.15, 0.05));
  S.bash({ m: door(1), lv: DEED_LOCK_MOST });
  assert.equal(S.told[0]?.c, CRIMES.Breaking_And_Entering, "the files' lock, not the page's");
  // a page that claims a shop's box on a house to skip the second roll: rolled anyway
  S = street(rolled(0.15, 0.05));
  S.bash({ m: door(1), lv: 5, g: 1 });
  assert.equal(S.told[0]?.c, CRIMES.Breaking_And_Entering);
  // an honest shop behind its box: the second roll is not made
  S = street(rolled(0.1, 0.05));
  S.bash({ m: door(0), lv: 7, g: 1 });
  assert.deepEqual([S.sent.at(-1).ok, S.told.length], [1, 0]);
  // a page that says its door stood open skips the first arm, and is seen breaking in as DFU sees it
  S = street(rolled(0.05));
  S.bash({ m: door(1), lv: 5, o: 1 });
  assert.equal(S.told[0]?.c, CRIMES.Breaking_And_Entering, 'graver, never lighter');
});

test('the page shows the server\'s answer where it holds the law and runs the street, does nothing without one, and rolls its own elsewhere (mutants: the answer not shown; a page roll where the server gave none; the law not read)', async (t) => {
  t.after(free);
  /** @type {any[]} */
  const crimes = [];
  const noticed = (/** @type {number} */ c) => crimes.push(c);
  /** @type {any} */
  let answer = null;
  /** @type {any[]} */
  const up = [];
  setDeedDoor({ live: () => true, send: (f) => (up.push(f), queueMicrotask(() => answer && deedHeard({ ...answer, q: /** @type {any} */ (f).q })), true) });
  holdGroups(['law']);
  assert.equal(bashServed(), true);
  answer = { t: 'deed', k: 'bs', ok: 0, n: 1 };
  assert.equal(await doorBash({ lock: 5, opened: false, shop: false, mark: '7:1', noticed, rand: () => 0 }), false);
  assert.deepEqual(crimes, [CRIMES.Attempted_Breaking_And_Entering], "the server's notice, though the page's dice said the door gave");
  assert.deepEqual({ ...up[0], q: 0 }, { t: 'deed', k: 'bs', q: 0, m: '7:1', o: 0, lv: 5, g: 0 });
  answer = { t: 'deed', k: 'bs', ok: 1, n: 0 };
  assert.equal(await doorBash({ lock: 5, opened: false, shop: false, mark: '7:1', noticed, rand: () => 0.99 }), true);
  answer = { t: 'deed', k: 'bs', ok: 0, n: 0, no: 1 };
  assert.equal(await doorBash({ lock: 0, opened: true, shop: false, mark: '7:1', noticed, rand: () => 0 }), false, 'no roll is a swing that did nothing');
  assert.deepEqual(crimes, [CRIMES.Attempted_Breaking_And_Entering]);
  // the page holds the law: its own dice, as DFU's
  holdGroups([]);
  assert.equal(await doorBash({ lock: 5, opened: false, shop: false, mark: '7:1', noticed, rand: rolled(0.1, 0.05) }), true);
  assert.deepEqual(crimes, [CRIMES.Attempted_Breaking_And_Entering, CRIMES.Breaking_And_Entering]);
  assert.equal(up.length, 3, 'nothing went up');
});

test("under law:server and claims on, the bash the game server noticed is the home's crime and its court tries it; a page's bash the server did not see is no crime (mutants: the breaking in not kept)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', sheetOf(40, 5000));
  // the cheating page: it says it bashed and was seen, the server heard nothing - no crime stands for its court
  assert.notEqual((await X.ask('arrest'))?.ok, true, 'no crime the server saw');
  // the honest page: its bash on the game server, noticed
  const S = street(rolled(0.5, 0.05));
  S.bash({ m: door(1), lv: 5 });
  await X.told(S.told.map((e) => ({ c: e.c })));
  const opened = await X.ask('arrest');
  assert.equal(opened?.cr?.c, CRIMES.Attempted_Breaking_And_Entering, JSON.stringify(opened));
  const pled = await X.ask('plea', { p: 0 });
  assert.ok(pled?.ok && pled.cr.f > 0, JSON.stringify(pled));
});
