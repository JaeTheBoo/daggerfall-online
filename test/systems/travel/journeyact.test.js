// The journey act's rule (src/systems/travel/journeyAct.js), as the judge runs it: the fare and the minutes worked
// out from the seated place, the same as the travel window's for each way a journey goes, and the page's module that
// asks it (src/scenes/journeyFares.js).
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { journeyRule, journeyTrip, journeyFrom, setJourneyGround, JOURNEY_WAY, SEAT_TRAILS } from '../../../src/systems/travel/journeyAct.js';
import { setActPlaces } from '../../../src/systems/actPlace.js';
import { asOnlinePage } from '../../../game-server/src/lootRolls.js';
import { TravelPopUpWindow } from '../../../src/ui/travel/travelPopUp.js';
import { guildFastTravel } from '../../../src/systems/guild/guildVariants.js';
import { CLIMATES } from '../../../src/formats/mapsTables.js';
import { carriageFare, carriageTrip } from '../../../src/systems/travel/carriages.js';
import { calculateTravelTime, setSeaTide } from '../../../src/systems/travel/travel.js';
import { ACT_KINDS, ACT_ASK_AGAIN, JOURNEY_RIDE_MS, JOURNEY_WAYS, actValid, SEAT_OF } from '../../../src/net/realm/actKinds.js';
import { GO_HOLD_MS } from '../../../src/scenes/wagon/wagonRiders.js';
import { journeyArgs, journeyWayOf, createJourneyFares } from '../../../src/scenes/journeyFares.js';
import { totalGoldAmount } from '../../../src/systems/court.js';
import { LETTER_OF_CREDIT_TEMPLATE } from '../../../src/systems/inventory.js';
import { ONLINE_ROOM_MOD_KEYS } from '../../../src/systems/online/onlineLane.js';
import { setActHome } from '../../../src/systems/realmActs.js';

/** Land west of x 300, sea from it to x 340, land past it: a crossing with ocean in it. */
const climateAt = (x) => (x >= 300 && x < 340 ? CLIMATES.Ocean : x < 300 ? CLIMATES.Woodlands : CLIMATES.Mountain);
const GROUND = { climateAt: (x) => climateAt(x) };
const ID = '0123456789abcdef';
const CELL = (x, y) => `world:${Math.floor(x / 16)},${Math.floor(y / 16)}`;
const placed = (room) => (room.startsWith('world:') ? { room, kind: 'world', regionIndex: 17, mapPixel: null, mapId: null } : null);
const purse = (gold = 2000, extra = {}) => ({ goldPieces: gold, items: [], ...extra });
const ask = (o, to, extra = {}) => ({ i: ID, to, o, sp: 1, inn: 1, ship: 1, w: JOURNEY_WAY.fast, at: CELL(o[0], o[1]), ...extra });

afterEach(() => {
  setJourneyGround(null);
  setActPlaces(null);
  setSeaTide(null);
});

/** The travel window's fast arm over the same ground, online: its fare and its blessed minutes. */
function windowTrip(entity, from, to, { sp, inn, ship }) {
  return asOnlinePage(() => {
    const pop = new TravelPopUpWindow(to, {
      getPlayerPixel: () => from,
      getClimateIndex: (x) => climateAt(x),
      playerEntity: () => entity,
      travelOptions: () => ({ settings: { fastTravelCostScaleFactor: 1, shipTravelCostScaleFactor: 1, cautiousTravel: true, stopAtInnsTravel: true } }),
    });
    pop.speedCautious = !!sp;
    pop.sleepModeInn = !!inn;
    pop.travelShip = !!ship;
    pop.refresh();
    return { minutes: guildFastTravel(entity, pop.trip.minutes), piecesCost: pop.trip.piecesCost, totalCost: pop.trip.totalCost };
  });
}

test('JOURNEY the rule charges what the travel window quotes online, for each toggle, and answers its blessed minutes (mutants: the follower\'s fare)', () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  const temple = { mortal: { 17: { guild: 'Temple:Akatosh', rank: 7 } }, vampire: {} };
  for (const sp of [0, 1]) for (const inn of [0, 1]) for (const ship of [0, 1]) for (const guild of [null, temple]) {
    const e = purse(5000, guild ? { guildMemberships: structuredClone(guild) } : {});
    const want = windowTrip(e, { x: 200, y: 150 }, { x: 420, y: 160 }, { sp, inn, ship });
    const r = asOnlinePage(() => journeyRule(e, ask([200, 150], [420, 160], { sp, inn, ship })));
    assert.equal(r.ok, true, r.text);
    assert.equal(5000 - totalGoldAmount(e), want.totalCost, `the fare, sp ${sp} inn ${inn} ship ${ship}`);
    assert.equal(r.minutes, want.minutes, 'the minutes, blessed as the window blesses them');
  }
});

test("JOURNEY a driver's ride is the carriage's: the time by road and the fare by distance, never the room's scale nor the online half - in the Bay and past it", () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  for (const speedCautious of [true, false]) {
    const traveller = purse(5000);
    const want = carriageTrip({
      start: { x: 200, y: 150 }, end: { x: 420, y: 160 }, speedCautious,
      getClimateIndex: (x) => climateAt(x), playerEntity: traveller, calc: { calculateTravelTime, guildFastTravel },
    });
    const answer = asOnlinePage(() => journeyRule(traveller, ask([200, 150], [420, 160], { w: JOURNEY_WAY.carriage, sp: speedCautious ? 1 : 0 })));
    assert.equal(answer.ok, true, answer.text);
    assert.deepEqual([5000 - totalGoldAmount(traveller), answer.minutes], [want.totalCost, want.minutes]);
    assert.equal(want.totalCost, carriageFare({ x: 200, y: 150 }, { x: 420, y: 160 }), 'the same fare at either speed');
  }
  // a ride into the continent: the toggles the act carries change nothing of a driver's fare
  const continental = purse(5000);
  const far = asOnlinePage(() => journeyRule(continental, ask([200, 150], [1800, 1200], { w: JOURNEY_WAY.carriage, ship: 1, inn: 0 })));
  assert.equal(far.ok, true, far.text);
  assert.equal(5000 - totalGoldAmount(continental), carriageFare({ x: 200, y: 150 }, { x: 1800, y: 1200 }));
});

test("JOURNEY a wagon rider rides free only on the home's word; without it the rider pays the map's fare (mutants: the wagon rider's party check)", () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  const free = purse(5000);
  const r = asOnlinePage(() => journeyRule(free, ask([200, 150], [420, 160], { w: JOURNEY_WAY.rider, rp: 1 })));
  assert.deepEqual([r.ok, totalGoldAmount(free), r.text], [true, 5000, 'The journey cost you nothing.']);
  const paying = purse(5000);
  const fast = windowTrip(purse(5000), { x: 200, y: 150 }, { x: 420, y: 160 }, { sp: 1, inn: 1, ship: 1 });
  assert.equal(asOnlinePage(() => journeyRule(paying, ask([200, 150], [420, 160], { w: JOURNEY_WAY.rider }))).ok, true);
  assert.equal(5000 - totalGoldAmount(paying), fast.totalCost, 'no word from the hub: the fast fare');
  assert.ok(fast.totalCost > 0);
});

test('JOURNEY the origin is the seat: inside the told world cell, in the Bay and past it; one outside it is refused (mutants: journey from the page\'s position; the cell bound)', () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  for (const o of [[200, 150], [-40, 70], [-1, -1]]) {
    const e = purse(5000);
    const r = asOnlinePage(() => journeyRule(e, ask(o, [420, 160])));
    assert.equal(r.ok, true, `${o}: ${r.text}`);
  }
  // the page says it stands a cell away from the seat the relay told: a forged origin
  const e = purse(5000);
  const forged = asOnlinePage(() => journeyRule(e, ask([410, 160], [420, 160], { at: CELL(200, 150) })));
  assert.deepEqual([forged.ok, forged.text, totalGoldAmount(e)], [false, SEAT_TRAILS, 5000], 'a code the page asks again on, never a fare');
  assert.ok(ACT_ASK_AGAIN.includes(SEAT_TRAILS));
  // a place that is no road cell, and an origin that is no pixel, are refused in words
  const unplaced = asOnlinePage(() => journeyRule(purse(5000), ask([410, 160], [420, 160], { at: 'dungeon:m999999999' })));
  assert.deepEqual([unplaced.ok, unplaced.text], [false, 'You must be there to do that.']);
  // a town keyed by its region and name has no pixel to set out from: a place is never the trailing cell's case
  setActPlaces((room) => (room === 'town:17.keep' ? { room, kind: 'town', regionIndex: 17, mapPixel: null, mapId: null } : placed(room)));
  const keyed = asOnlinePage(() => journeyRule(purse(5000), ask([410, 160], [420, 160], { at: 'town:17.keep' })));
  assert.deepEqual([keyed.ok, keyed.text], [false, 'You must be there to do that.']);
  setActPlaces(placed);
  const nowhere = asOnlinePage(() => journeyRule(purse(5000), { ...ask([410, 160], [420, 160], { at: CELL(200, 150) }), o: 'x' }));
  assert.deepEqual([nowhere.ok, nowhere.text], [false, 'You must be there to do that.']);
  // a pixel on the cell's edge is the cell's, one past it is not
  assert.deepEqual(journeyFrom({}, { o: [207, 159] }, placed('world:12,9')), { x: 207, y: 159 });
  assert.equal(journeyFrom({}, { o: [208, 160] }, placed('world:12,9')), null);
  assert.equal(journeyFrom({}, { o: [191, 144] }, placed('world:12,9')), null);
  assert.deepEqual(journeyFrom({}, { o: [192, 144] }, placed('world:12,9')), { x: 192, y: 144 });
});

test('JOURNEY a place seat sets out from its own pixel, past the Bay too; an unplaced seat and no ground are refused', () => {
  setJourneyGround(GROUND);
  const town = { room: 'town:m2148532608', kind: 'town', regionIndex: 64, mapPixel: { x: -300, y: 40 }, mapId: 2148532608 };
  setActPlaces((room) => (room === town.room ? town : null));
  const e = purse(5000);
  const r = asOnlinePage(() => journeyRule(e, ask([999, 999], [-200, 40], { at: town.room })));
  assert.equal(r.ok, true, r.text);
  const want = asOnlinePage(() => journeyTrip(purse(5000), ask([0, 0], [-200, 40]), { x: -300, y: 40 }, GROUND));
  assert.equal(5000 - totalGoldAmount(e), want.totalCost, "the page's origin is not read");
  assert.equal(asOnlinePage(() => journeyRule(purse(), ask([0, 0], [10, 10], { at: 'town:m1' }))).ok, false, 'unplaced');
  setJourneyGround(null);
  setActPlaces(placed);
  assert.equal(asOnlinePage(() => journeyRule(purse(), ask([200, 150], [420, 160]))).ok, false, 'no ground');
});

test("JOURNEY on an owned ship's deck the journey starts where the ship was boarded, as the window reckons it", () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  const sailor = purse(5000, { ownedShip: 1, boardShipPosition: { mapPixel: { x: 200, y: 150 } } });
  const deck = asOnlinePage(() => journeyRule(sailor, ask([200, 150], [420, 160], { at: 'world:0,0' })));
  assert.equal(deck.ok, true, deck.text);
  const other = asOnlinePage(() => journeyRule(purse(5000, { ownedShip: 1, boardShipPosition: { mapPixel: { x: 200, y: 150 } } }), ask([210, 150], [420, 160], { at: 'world:0,0' })));
  assert.equal(other.ok, false, 'not the boarding pixel');
});

test('JOURNEY a purse short of the fare, or of the coin the inns take, is refused and nothing moves', () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  const want = windowTrip(purse(), { x: 200, y: 150 }, { x: 420, y: 160 }, { sp: 1, inn: 1, ship: 1 });
  const poor = purse(want.totalCost - 1);
  const r = asOnlinePage(() => journeyRule(poor, ask([200, 150], [420, 160])));
  assert.deepEqual([r.ok, r.text, poor.goldPieces], [false, 'You cannot afford this journey.', want.totalCost - 1]);
  // letters cover the whole, and the inns want coin
  const paper = purse(0, { items: [{ templateIndex: LETTER_OF_CREDIT_TEMPLATE, value: 100000 }] });
  assert.equal(asOnlinePage(() => journeyRule(paper, ask([200, 150], [420, 160]))).ok, false);
  const exact = purse(want.totalCost);
  assert.equal(asOnlinePage(() => journeyRule(exact, ask([200, 150], [420, 160]))).ok, true);
  assert.equal(exact.goldPieces, 0);
});

test("JOURNEY a Storm Season's sea slows the voyage on the judge as on the page", () => {
  setJourneyGround(GROUND);
  setActPlaces(placed);
  const calm = asOnlinePage(() => journeyRule(purse(5000), ask([200, 150], [420, 160]))).minutes;
  setSeaTide(() => 1.5);
  const storm = asOnlinePage(() => journeyRule(purse(5000), ask([200, 150], [420, 160]))).minutes;
  assert.ok(storm > calm, `${storm} > ${calm}`);
});

test("JOURNEY the act's shape: a money act seated anywhere, its pixels the world's, its way one of three (2 is no way)", () => {
  assert.equal(SEAT_OF.journey, 'any');
  assert.deepEqual(ACT_KINDS.journey.keys, []);
  assert.equal(ACT_KINDS.journey.gold, true);
  const ok = { i: ID, to: [-4000, 7000], o: [10, 10], sp: 0, inn: 1, ship: 0, w: 3, rd: 1 };
  assert.equal(actValid({ k: 'journey', a: ok }), true);
  for (const bad of [{ to: [8192, 0] }, { o: [1.5, 2] }, { w: 4 }, { w: 2 }, { sp: 2 }, { rd: true }, { i: 'x' }, { to: [1, 2, 3] }])
    assert.equal(actValid({ k: 'journey', a: { ...ok, ...bad } }), false, JSON.stringify(bad));
  assert.equal(JOURNEY_RIDE_MS, GO_HOLD_MS, "a leader's journey vouches as long as its word stands");
  assert.equal(JOURNEY_WAY, JOURNEY_WAYS);
  const room = ONLINE_ROOM_MOD_KEYS['travel-options'];
  assert.deepEqual([room['FastTravelCostScaling.FastTravelCostScaleFactor'], room['FastTravelCostScaling.ShipTravelCostScaleFactor']], [1, 1]);
});

test("JOURNEY the page's ask: its way, its origin and its riders; offline the window's fare is paid at departure", async () => {
  const seated = { seated: () => true, passengers: () => [] };
  const leading = { seated: () => false, passengers: () => [['peer', 0]] };
  const besideAt = () => null;
  assert.equal(journeyWayOf({ besideAt }, {}, seated), JOURNEY_WAYS.rider);
  assert.equal(journeyWayOf({ besideAt }, {}, leading), JOURNEY_WAYS.fast, 'a follower');
  assert.equal(journeyWayOf({}, { carriage: true }, leading), JOURNEY_WAYS.carriage);
  assert.deepEqual(Object.values(JOURNEY_WAYS), [0, 1, 3], "the numbers are the wire's");
  const pick = { pixel: { x: 420, y: 160 } };
  assert.deepEqual(journeyArgs(pick, { speedCautious: true, sleepModeInn: false, travelShip: true }, { x: 200, y: 150 }, leading),
    { to: [420, 160], o: [200, 150], sp: 1, inn: 0, ship: 1, w: 0, rd: 1 });
  assert.equal(journeyArgs({ ...pick, besideAt }, {}, { x: 0, y: 0 }, leading).rd, undefined, 'a follower leads no riders');
  const said = [];
  const fares = createJourneyFares(() => ({ x: 200, y: 150 }), { say: (l) => said.push(l) }, () => null);
  const fare = await fares.ask(pick, {});
  assert.deepEqual([fare, said], [{ paid: false }, []], 'no home: nothing asked');
  const { playerEntity } = await import('../../../src/characters/playerEntity.js');
  const had = playerEntity.goldPieces;
  playerEntity.goldPieces = 100;
  fares.pay(fare, { piecesCost: 10, totalCost: 35 });
  assert.equal(playerEntity.goldPieces, 65);
  fares.pay({ paid: true }, { piecesCost: 10, totalCost: 35 });
  assert.equal(playerEntity.goldPieces, 65, 'a fare the realm took is not paid again');
  playerEntity.goldPieces = had;
});

test("JOURNEY through a home the page pays nothing itself: the line says the home's change, and a refusal its words", async () => {
  const e = { _online: true, goldPieces: 100, items: [] };
  /** @type {any[]} */
  const asked = [];
  let answer = /** @type {any} */ ({ ok: true, set: {}, own: { n: 1, c: -13 } });
  const home = {
    lost: null,
    ca: 0,
    act: (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settle) => {
      asked.push({ k, a });
      return Promise.resolve(settle(answer, false));
    },
  };
  setActHome(home, e);
  try {
    const said = [];
    const fares = createJourneyFares(() => ({ x: 200, y: 150 }), { say: (l) => said.push(l) }, () => null);
    const fare = await fares.ask({ pixel: { x: 260, y: 150 } }, { speedCautious: true, sleepModeInn: true, travelShip: false });
    assert.deepEqual([fare, said], [{ paid: true }, ['You paid 13 gold for the journey.']]);
    assert.deepEqual(asked[0].k, 'journey');
    assert.deepEqual({ ...asked[0].a, i: 'id' }, { to: [260, 150], o: [200, 150], sp: 1, inn: 1, ship: 0, w: 0, i: 'id' });
    assert.equal(e.goldPieces, 100, "the session places the home's change; the page's half moves none");
    answer = { ok: false, why: 'You cannot afford this journey.' };
    assert.equal(await fares.ask({ pixel: { x: 260, y: 150 } }, {}), null);
    assert.equal(said.at(-1), 'You cannot afford this journey.');
    answer = { ok: true, set: {} };
    assert.deepEqual(await fares.ask({ pixel: { x: 260, y: 150 } }, {}), { paid: true });
    assert.equal(said.at(-1), 'The journey cost you nothing.');
  } finally {
    setActHome(null);
  }
});

test("JOURNEY a journey that left and never arrived says its line and asks the realm's fare back, once it took one (mutants: the fare kept)", async () => {
  const e = { _online: true, goldPieces: 87, items: [] };
  /** @type {any[]} */
  const asked = [];
  let answer = /** @type {any} */ ({ ok: true, set: {}, own: { n: 2, c: 13 } });
  const home = {
    lost: null,
    ca: 0,
    act: (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settle) => {
      asked.push({ k, a });
      return Promise.resolve(settle(answer, false));
    },
  };
  setActHome(home, e);
  try {
    const said = [];
    const fares = createJourneyFares(() => ({ x: 200, y: 150 }), { say: (l) => said.push(l) }, () => null);
    const settled = () => new Promise((r) => setTimeout(r, 0));
    fares.back({ paid: true }, 'You return to where you set out.');
    await settled();
    assert.deepEqual(asked.map((x) => [x.k, Object.keys(x.a)]), [['journeyBack', ['i']]]);
    assert.deepEqual(said, ['You return to where you set out.', 'The journey did not arrive, so its fare was given back.']);
    assert.equal(e.goldPieces, 87, "the session places the home's change; the page's half moves none");
    // refused: the line alone; a fare the realm never took asks nothing
    answer = { ok: false, why: 'back' };
    fares.back({ paid: true }, 'x');
    await settled();
    assert.deepEqual([asked.length, said.at(-1)], [2, 'x']);
    fares.back({ paid: false }, 'y');
    fares.back(null, 'z');
    await settled();
    assert.deepEqual([asked.length, said.slice(-2)], [2, ['y', 'z']]);
  } finally {
    setActHome(null);
  }
});
