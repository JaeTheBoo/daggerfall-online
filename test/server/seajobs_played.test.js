// A harbour's delivery where the server holds the fleet (systems/naval/seaActs.js): taken off the board by its act at
// the port that posted it, kept in the record, and paid by its act once where the seat stands by the port it is for. One
// handed over before the seat is there is kept, and the home pays it the moment the character sits down by that port
// (server/src/homeSeaJobs.js). The honest captain takes a cargo through the harbour office and is paid at its port with
// no coin of the page's; the cheats take an offer that is no delivery, at a forged pay, to a port too near, off a
// board long past, from far away or twice, and hand over a cargo never taken, twice, past its term, or from afar.
// Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { holdAllSkills, YARD_JOBS_MOST } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';
import { createCaptainLedger } from '../../src/systems/naval/captainLedger.js';
import { boardStream, payOf, HARBOUR_CONTRACT_KINDS, DELIVERY_DAYS_BASE, DELIVERY_PX_DAY } from '../../src/systems/naval/harbourBoard.js';
import { SEA_RULES, yardJobsOf, deliveryOffer } from '../../src/systems/naval/seaActs.js';
import { sharedClassicMinutes, ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { holdSeaDay } from './seaDay.mjs';

// an hour into the realm's day the suite runs on, so no test's board day turns under it
holdSeaDay();
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
const until = async (/** @type {() => boolean} */ done) => {
  for (let n = 0; n < 5000 && !done(); n++) await new Promise((r) => setImmediate(r));
};
const BASE = structuredClone({ ...playerEntity });
const sheetOf = (gold = 1_000) => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(BASE), { goldPieces: gold, items: [] });
const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};

/** A port in world cell 6,6 whose board today posts a delivery among its first three offers, and the place of it: of
 *  256 keys, whatever the date. */
const FROM = (() => {
  for (let x = 96; x < 112; x++)
    for (let y = 96; y < 112; y++) {
      const n = boardStream({ key: `${x},${y}` }, today()).kinds.indexOf('delivery');
      if (n >= 0 && n < 3) return { key: `${x},${y}`, name: 'Fromport', px: x, py: y, region: 17, crown: 'Daggerfall', n };
    }
  throw new Error(`no port of cell 6,6 posts a delivery among its first three offers on realm day ${today()}`);
})();
const FROM_SEAT = 'world:6,6';
/** The port the cargo goes to, two cells on, and the cell it lies in. */
const TO = { key: '140,100', name: 'Toport', px: 140, py: 100, region: 17, crown: 'Daggerfall' };
const TO_SEAT = 'world:8,6';
const PX = Math.max(Math.abs(TO.px - FROM.px), Math.abs(TO.py - FROM.py));
const offerId = (n = FROM.n, day = today(), key = FROM.key) => `${key}:${day}:${n}`;
/** A day long past whose board posted a delivery in the same place, so only its day refuses it. */
const PAST = (() => {
  for (let d = today() - 3; d > today() - 400; d--) if (boardStream({ key: FROM.key }, d).kinds[FROM.n % HARBOUR_CONTRACT_KINDS.length] === 'delivery') return d;
  throw new Error('no past board posts it');
})();

/** A home with claims on and the fleet held, seated at `room`, the real judge behind it. */
async function homeIn(room = FROM_SEAT, gold = 1_000) {
  const A = await standHome('on', snapshotPlayer(sheetOf(gold)));
  A.env.OWN_MODE = 'fleet:server';
  A.env.STOCK_LAW = 'all';
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(room, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: U(1000 + n), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  const gold_ = () => JSON.parse(A.home.held.save).goldPieces;
  const level = () => JSON.parse(A.home.held.save).level ?? 1;
  const jobs = () => JSON.parse(A.home.held.save).yardJobs ?? [];
  /** Seated at `to`, the seat at `from` let go. @param {string} from @param {string} to */
  const move = async (from, to) => {
    await A.home._seat(from, false);
    await A.home._seat(to, true);
    await settle();
  };
  return { ...A, ask, gold: gold_, level, jobs, move };
}
const payAt = (/** @type {number} */ level, rank = 0) => payOf('delivery', { level, px: PX, pay: [0, 0.1, 0.2, 0.3, 0.4][rank] });

test("a delivery's rules: an offer the board posts as a delivery is taken once at its port, at the board's pay at some rank; handed over by its port it is paid once, from afar it is kept; a forged pay, a port too near, an offer that is no delivery, a board long past and an offer never taken are refused (mutants: the board's kind unread; the pay unread; the seat unread at the hand-over)", { skip }, () => {
  const e = sheetOf();
  const lv = e.level ?? 1;
  const pay = payAt(lv);
  const other = (FROM.n + 1) % HARBOUR_CONTRACT_KINDS.length;
  assert.equal(deliveryOffer(offerId(), TO.key, pay, lv), true);
  assert.equal(deliveryOffer(offerId(), TO.key, payAt(lv, 4), lv), true, 'at the highest rank');
  assert.equal(deliveryOffer(offerId(), TO.key, pay + 5, lv), false, 'a forged pay');
  assert.equal(deliveryOffer(offerId(other), TO.key, pay, lv), false, 'an offer that is no delivery');
  assert.equal(deliveryOffer(offerId(FROM.n, PAST), TO.key, pay, lv), false, 'a board long past');
  assert.equal(deliveryOffer(offerId(), `${FROM.px + 2},${FROM.py}`, payOf('delivery', { level: lv, px: 2 }), lv), false, 'a port too near');
  assert.equal(deliveryOffer(offerId(), FROM.key, pay, lv), false, 'its own port');
  assert.equal(SEA_RULES.jobDone(e, { o: offerId() }).ok, false, 'never taken');
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, true);
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, false, 'twice');
  assert.deepEqual(yardJobsOf(e), [[offerId(), TO.key, pay, 0]]);
  const gold = e.goldPieces;
  assert.equal(SEA_RULES.jobDone(e, { o: offerId() }).ok, true, "the page's own run pays as it stands");
  assert.equal(e.goldPieces, gold + pay);
  assert.equal(SEA_RULES.jobDone(e, { o: offerId() }).ok, false, 'paid twice');
  assert.equal(SEA_RULES.jobDrop(e, { o: offerId() }).ok, false, 'a paid one is no open one');
});

test("a delivery's term kept by the server: asked within the board's term it is paid; first asked after the last day it could be in term it is refused and pays nothing; one kept within it is paid when the seat is by its port (mutants: the term unread; the kept row held to the term)", { skip }, (t) => {
  const realNow = Date.now;
  t.after(() => {
    Date.now = realNow;
  });
  const day0 = today();
  /** The judge's clock set to the start of realm day `d`. @param {number} d */
  const dayAt = (d) => {
    const t0 = realNow();
    const ms = (d * 1440 + 10 - sharedClassicMinutes(t0)) / ONLINE_MINUTES_PER_MS;
    Date.now = () => t0 + ms;
    assert.equal(today(), d);
  };
  const id = offerId();
  const [e, f, g] = [sheetOf(), sheetOf(), sheetOf()];
  const pay = payAt(e.level ?? 1);
  for (const x of [e, f, g]) assert.equal(SEA_RULES.jobTake(x, { o: id, t: TO.key, p: pay }).ok, true);
  g.yardJobs[0][3] = 1;
  const term = DELIVERY_DAYS_BASE + Math.ceil(PX / DELIVERY_PX_DAY);
  dayAt(day0 + term);
  const gold = e.goldPieces;
  assert.equal(SEA_RULES.jobDone(e, { o: id }).ok, true, 'on the last day of its term');
  assert.equal(e.goldPieces, gold + pay);
  dayAt(day0 + 2 + term);
  assert.equal(SEA_RULES.jobDone(f, { o: id }).ok, false, 'past any term it could have');
  assert.equal(f.goldPieces, gold);
  assert.equal(SEA_RULES.jobDrop(f, { o: id }).ok, true, 'and given up');
  assert.equal(SEA_RULES.jobDone(g, { o: id }).ok, true, 'kept within its term');
  assert.equal(g.goldPieces, gold + pay);
});

test("three contracts of any kind at once: with two of the board's other contracts open a delivery is the third and taken, with three it is the fourth and refused; one of them past its term is none (mutants: the other contracts uncounted)", { skip }, () => {
  const minute = Math.floor(sharedClassicMinutes(Date.now()));
  const task = (/** @type {number} */ n, taken = minute) => [`${FROM.key}:${today()}:${20 + n}`, 1, 100, 3, 0, 0, 0, taken, 0, 0, 0, -1, []];
  const e = sheetOf();
  const pay = payAt(e.level ?? 1);
  e.seaFights = { f: [], g: [], c: [task(0), task(1), task(2)] };
  const four = SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay });
  assert.equal(four.ok, false, 'the fourth');
  assert.match(four.text, /3 contracts/);
  e.seaFights = { f: [], g: [], c: [task(0), task(1), task(2, minute - 10 * 1440)] };
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, true, 'the third, one of them run out');
});

test('a record full of paid deliveries: while their boards can still be taken from, none leaves and no more is taken, so none is paid twice; once their day is past they go', () => {
  const e = sheetOf();
  const pay = payAt(e.level ?? 1);
  const paid = Array.from({ length: YARD_JOBS_MOST }, (_, i) => [`${900 + i},7:${today()}:0`, TO.key, 10, 2]);
  e.yardJobs = structuredClone(paid);
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, false, 'the record is full');
  assert.deepEqual(yardJobsOf(e), paid, 'and no paid row left it');
  // one short of full, the offer is taken, and the next is refused with every row still held
  e.yardJobs = structuredClone(paid.slice(1));
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, true);
  assert.deepEqual(yardJobsOf(e), [...paid.slice(1), [offerId(), TO.key, pay, 0]]);
  // paid rows of a board long past are let go, and the record takes again
  const old = paid.map((c) => [c[0].replace(`:${today()}:`, `:${today() - 2}:`), c[1], c[2], c[3]]);
  e.yardJobs = structuredClone(old);
  assert.equal(SEA_RULES.jobTake(e, { o: offerId(), t: TO.key, p: pay }).ok, true);
  assert.deepEqual(yardJobsOf(e), [[offerId(), TO.key, pay, 0]]);
});

test('the honest captain through the harbour office: the cargo booked by its act, handed over at its port in the boat that took it, and paid by the home with no coin of the page\'s; its regard and log as before (mutants: the cargo paid by the page; the berth unheard)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn(FROM_SEAT);
  const entity = sheetOf();
  let n = 500;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
  const L = createCaptainLedger();
  const said = /** @type {string[]} */ ([]);
  const credited = /** @type {any[]} */ ([]);
  let here = FROM;
  const office = createHarbourOffice({
    ledger: L,
    now: () => 0,
    day: () => today(),
    level: () => X.level(),
    gold: () => entity.goldPieces,
    credit: (/** @type {number} */ g, /** @type {any} */ kind) => credited.push([g, kind]),
    mid: (/** @type {string} */ text) => said.push(text),
    port: () => here,
    ports: () => [FROM, TO],
    seaAt: () => true,
  });
  const boat = { uid: 7 };
  const offer = office.model(boat).board.find((/** @type {any} */ o) => o.kind === 'delivery');
  assert.ok(offer, 'the board posts the delivery');
  assert.equal(offer.id, offerId());
  const took = await office.take(offer.id, boat);
  assert.equal(took.ok, true, took.text);
  assert.match(took.text, /The cargo is stowed in your hold/);
  assert.deepEqual(X.jobs().map((/** @type {any} */ c) => [c[0], c[1], c[3]]), [[offerId(), TO.key, 0]]);
  assert.equal(L.contracts().length, 1);
  // she sails to its port and lies to its quay: the home pays, the page none
  here = TO;
  await X.move(FROM_SEAT, TO_SEAT);
  const gold = X.gold();
  office.event({ type: 'berth', port: TO.key, boat: 7 });
  await until(() => said.some((s) => s.startsWith('Contract done')));
  assert.equal(X.gold(), gold + payAt(X.level()), 'the home paid the board\'s pay');
  assert.deepEqual(credited, [], 'the page paid nothing of its own');
  assert.deepEqual(L.contracts(), [], 'off the ledger');
  assert.equal(X.jobs()[0][3], 2);
  assert.equal(L.standing('Daggerfall') > 0, true, 'the crown\'s regard as before');
  // another boat's berth there hands nothing over, and a berth again asks nothing
  const asks = X.ws.all('did').length;
  office.event({ type: 'berth', port: TO.key, boat: 7 });
  await settle();
  assert.equal(X.ws.all('did').length, asks);
});

test('a delivery handed over before the seat is by its port is kept, and the home pays it the moment the character sits down there, once (mutants: the kept row paid at no seat; the seat not heard)', { skip }, async () => {
  const X = await homeIn(FROM_SEAT);
  const pay = payAt(X.level());
  assert.equal((await X.ask('jobTake', { o: offerId(), t: TO.key, p: pay }))?.ok, true);
  const gold = X.gold();
  const early = await X.ask('jobDone', { o: offerId() });
  assert.equal(early?.ok, true, JSON.stringify(early));
  assert.equal(X.gold(), gold, 'nothing paid away from its port');
  assert.equal(X.jobs()[0][3], 1, 'kept');
  await X.move(FROM_SEAT, TO_SEAT);
  await until(() => X.jobs()[0]?.[3] === 2);
  assert.equal(X.gold(), gold + pay, 'paid at the seat by its port');
  assert.ok(X.ws.all('own').some((/** @type {any} */ f) => f.c === pay || f.c + (f.p ?? 0) === pay), 'told as a numbered change');
  await X.move(TO_SEAT, FROM_SEAT);
  await X.move(FROM_SEAT, TO_SEAT);
  assert.equal(X.gold(), gold + pay, 'once');
});

test('the cheating bots through the home: an offer that is no delivery, a forged pay, a port too near, a board long past, a cargo taken far from its port or twice, a hand-over never taken or twice, and the old contract claim are all refused (mutants: the take\'s seat unread)', { skip }, async () => {
  const X = await homeIn(FROM_SEAT);
  const lv = X.level();
  const pay = payAt(lv);
  const other = (FROM.n + 1) % HARBOUR_CONTRACT_KINDS.length;
  const no = async (/** @type {string} */ k, /** @type {any} */ a, /** @type {string} */ why) => assert.equal((await X.ask(k, a))?.ok, false, why);
  await no('jobDone', { o: offerId() }, 'never taken');
  await no('jobTake', { o: offerId(other), t: TO.key, p: pay }, 'no delivery');
  await no('jobTake', { o: offerId(), t: TO.key, p: pay * 10 }, 'a forged pay');
  await no('jobTake', { o: offerId(), t: `${FROM.px + 2},${FROM.py}`, p: payOf('delivery', { level: lv, px: 2 }) }, 'a port too near');
  await no('jobTake', { o: offerId(FROM.n, PAST), t: TO.key, p: pay }, 'a board long past');
  // a cargo booked far from the port whose board posted it
  const Y = await homeIn(TO_SEAT);
  assert.equal((await Y.ask('jobTake', { o: offerId(), t: TO.key, p: pay }))?.ok, false, 'far from its port');
  assert.deepEqual(X.jobs(), []);
  assert.equal((await X.ask('jobTake', { o: offerId(), t: TO.key, p: pay }))?.ok, true);
  await no('jobTake', { o: offerId(), t: TO.key, p: pay }, 'twice');
  await X.move(FROM_SEAT, TO_SEAT);
  const gold = X.gold();
  assert.equal((await X.ask('jobDone', { o: offerId() }))?.ok, true);
  assert.equal(X.gold(), gold + pay);
  await no('jobDone', { o: offerId() }, 'twice');
  assert.equal(X.gold(), gold + pay);
  // the page's old way: a contract's pay claimed as its gain pays nothing
  await X.send({ t: 'gain', q: 1, cs: [{ i: U(60), k: 'contract', c: pay }] });
  await settle();
  assert.equal(X.gold(), gold + pay, 'no gold off a claim');
});
