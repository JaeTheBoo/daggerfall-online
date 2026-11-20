// Time, travel and survival rules (crates/dfo-travel): the real JS run over many inputs, each answer written down as
// [name, args, answer] for the Rust tests to match bit for bit. No ARENA2 data: the climate under a journey is a made-up
// pattern both sides compute, so the fixture is safe to keep in git.
import { travelCases } from './travelCases.mjs';

import * as gd from '../../src/systems/gameDate.js';
import * as dt from '../../src/net/dayTurn.js';
import * as ts from '../../src/systems/timeScale.js';
import * as sky from '../../src/net/skyLaw.js';
import * as wire from '../../src/net/wire.js';
import * as held from '../../src/net/realm/heldClock.js';
import * as grid from '../../src/world/worldWide/worldGrid.js';
import { createWorldPlaces } from '../../src/world/worldWide/worldPlaces.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import * as tr from '../../src/systems/travel/travel.js';
import * as pace from '../../src/systems/travel/travelPace.js';
import { journeyArgs } from '../../src/scenes/journeyFares.js';
import { journeyPaidText, journeyBackText } from '../../src/systems/travel/journeyAct.js';
import { ACT_KINDS } from '../../src/net/realm/actKinds.js';
import * as needs from '../../src/systems/survival/needs.js';
import { SURVIVAL_RULES } from '../../src/systems/survival/difficulty.js';
import * as food from '../../src/systems/survival/food.js';
import { DISH_FOOD_ROWS } from '../../src/systems/professions/profTemplates.js'; // registers the dishes as food
import * as temp from '../../src/systems/survival/temperature.js';
import * as rest from '../../src/systems/rest/rest.js';
import * as restAct from '../../src/systems/rest/restAct.js';
import * as restCost from '../../src/systems/survival/rest.js';
import { skillValue, SKILLS } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import * as forage from '../../src/systems/foraging/foragingCore.js';
import * as wt from '../../src/systems/weather/weatherTable.js';
import * as ws from '../../src/systems/weather/weatherSim.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import * as wk from '../../src/systems/wagon/wagonKinds.js';
import * as wu from '../../src/systems/wagon/wagonUpkeep.js';
import { WAGON_UPKEEP_RULES } from '../../src/systems/upkeep/upkeepTiers.js';
import * as horse from '../../src/systems/horse/horseCartLaw.js';
import { IT_POPUP } from '../../src/systems/immersiveTravel.js';


const { add, write } = travelCases();
const clone = (o) => JSON.parse(JSON.stringify(o));

// ---- the clock: the calendar, the day turn, the time scale, the shared and sky clocks ----
const minutesList = [0, 1, 59.5, 523530, 523530.5, 523530 + 1439, 523530 + 1440 * 37 + 777, 1e6 + 0.25, 2.5e6, 3e7 + 13.75, -1, -1441.5];
for (const m of minutesList) {
  const d = gd.dateFromClassicMinutes(m);
  add('dateFromClassicMinutes', [m], d);
  add('dateToClassicMinutes', [d], gd.dateToClassicMinutes(d));
  add('dayOfYearFromMinutes', [m], gd.dayOfYearFromMinutes(m));
  add('lunarPhasesFromMinutes', [m], gd.lunarPhasesFromMinutes(m));
  add('lunarPhaseFractionsFromMinutes', [m], gd.lunarPhaseFractionsFromMinutes(m));
  add('isDayFromMinutes', [m], gd.isDayFromMinutes(m));
  add('isFullMoonFromMinutes', [m], gd.isFullMoonFromMinutes(m));
  add('nightDateMinutes', [m], gd.nightDateMinutes(m));
  add('isFullMoonNightFromMinutes', [m], gd.isFullMoonNightFromMinutes(m));
}
for (let day = 0; day < 400; day += 7) {
  const m = 523530 + day * 1440 + (day % 24) * 60;
  const d = gd.dateFromClassicMinutes(m);
  add('dateString', [d], gd.dateString(d));
  add('dateTimeString', [d], gd.dateTimeString(d));
  add('midDateTimeString', [d], gd.midDateTimeString(d));
  add('seasonValue', [d], gd.seasonValue(d));
  add('seasonName', [d], gd.seasonName(d));
  add('birthSignName', [d], gd.birthSignName(d));
  add('minuteOfDay', [d], gd.minuteOfDay(d));
  add('isFullMoonNightFromMinutes', [m], gd.isFullMoonNightFromMinutes(m));
}
add('classicGameStartDate', [], gd.classicGameStartDate());
for (const s of [0, 1.5, 12566016000, 12597429830.25]) add('dateFromSeconds', [s], gd.dateFromSeconds(s));
for (const [ms, turn] of [[0, 0], [86_399_999, 0], [1789344000000, 0], [1789344000000 + 300_000, 600_000], [1789344000000 + 700_000, 600_000], [-5, 0]])
  add('turnedDayOf', [ms, turn], dt.turnedDayOf(ms, turn));
for (const r of [0, 0.5, 0.999999, 1, -3, 7]) {
  dt._resetDayTurnForTests();
  add('dayTurnMs', [r], dt.dayTurnMs(() => r));
}
dt._resetDayTurnForTests();
add('dayTurnMs', [NaN], dt.dayTurnMs(() => NaN));
dt._resetDayTurnForTests();
for (const n of [0, 0.001, 0.5, 1, 60, 100, 250, -4]) add('setTimeScale', [n], ts.setTimeScale(n));
add('setTimeScale', [NaN], ts.setTimeScale(NaN));
ts.resetTimeScale();
const T0 = wire.ONLINE_EPOCH_MS;
for (const ms of [T0, T0 + 1, T0 + 3_600_000.5, Date.UTC(2026, 9, 3, 17, 7, 29), Date.UTC(2026, 9, 3, 17, 7, 30), Date.UTC(2026, 10, 20, 8, 15, 3), T0 - 86_400_000]) {
  add('sharedClassicMinutes', [ms], wire.sharedClassicMinutes(ms));
  add('skyClassicMinutes', [ms], sky.skyClassicMinutes(ms));
  add('skyMinutesPerMsAt', [ms], sky.skyMinutesPerMsAt(ms));
}
for (const m of [523530, 530000.5, 540000, 560000, 600000.75]) {
  add('wallMsForClassicMinutes', [m], wire.wallMsForClassicMinutes(m));
  add('wallMsForSkyMinutes', [m], sky.wallMsForSkyMinutes(m));
}

for (const m of [523530, 560000.5, 590000, 640000.25]) {
  add('skyOfEventLaw', [m], sky.skyClassicMinutes(wire.wallMsForClassicMinutes(m)));
  add('eventOfSkyLaw', [m], wire.sharedClassicMinutes(sky.wallMsForSkyMinutes(m)));
}

// ---- the held clock: the home's minutes, the night, the loiter, the training wait ----
const helds = [
  held.newHeld(),
  { minutes: 1000, seconds: 4000, raise: 700, train: 500, night: 3600 },
  { minutes: 50, seconds: 13, raise: null, train: 10, night: null, lo: 7, ts: 3 },
  { minutes: 900, seconds: 999, raise: 900, train: null, night: 998, jv: { i: '0123456789abcdef', c: 40, m: 300, s: 'world:1,2', t: 77 } },
];
const heldBad = [null, [], { minutes: -1, seconds: 0 }, { minutes: 5, seconds: 1, raise: 6 }, { minutes: 5, seconds: 1, night: 2 }, { minutes: 1.5, seconds: 0 }, { minutes: 5, seconds: 9, lo: 10 }];
for (const h of [...helds, ...heldBad]) add('heldOf', [h], held.heldOf(h));
for (const h of helds) {
  for (const s of [0, 1, 4, 5, 13, 600, -2, 2.5]) add('heldTicked', [h, s], held.heldTicked(clone(h), s));
  add('nightHeldOpen', [h], held.nightHeldOpen(h));
  add('heldNight', [h], held.heldNight(clone(h)));
  add('heldTrained', [h], held.heldTrained(clone(h)));
  for (const hours of [1, 4, 12, 0.5]) {
    add('loiterHeldOpen', [h, hours], held.loiterHeldOpen(h, hours));
    add('heldLoitered', [h, hours], held.heldLoitered(clone(h), hours));
  }
  for (const m of [0, 61.7, 1440, -3]) add('heldJourneyed', [h, m], held.heldJourneyed(clone(h), m));
  add('heldJourneyKept', [h, 'fedcba9876543210', { c: -25, p: -5 }, 333.4, 'world:4,5', 1234], held.heldJourneyKept(clone(h), 'fedcba9876543210', { c: -25, p: -5 }, 333.4, 'world:4,5', 1234));
  add('heldJourneyKept', [h, 'nothex', null, 1, 'x', 1], held.heldJourneyKept(clone(h), 'nothex', null, 1, 'x', 1));
  add('heldJourneyBack', [h], held.heldJourneyBack(clone(h)));
  for (const k of ['raise', 'train', 'lesson', 'other']) {
    add('heldGateOpen', [h, k], held.heldGateOpen(h, k));
    add('heldActed', [h, k], held.heldActed(clone(h), k));
  }
  add('heldWaits', [h], held.heldWaits(h));
}
for (const h of helds) add('loiterHeldOpen', [h, NaN], held.loiterHeldOpen(h, NaN));
for (const m of [{ h: 1 }, { h: 12, q: 3 }, { h: 0 }, { h: 13 }, { h: 2.5 }, { h: 3, q: 1.5 }, null]) add('loiterFrameOk', [m], held.loiterFrameOk(m));

// ---- the world's pixels and places, past the Bay too ----
const pixels = [[0, 0], [999, 499], [1000, 499], [-1, 0], [8191, -8191], [-8192, 0], [2500, -1200], [-3000, 4000], [12.5, 3]];
for (const [x, y] of pixels) {
  add('inWorldGrid', [x, y], grid.inWorldGrid(x, y));
  add('worldPixelOk', [x], wire.worldPixelOk(x));
  add('inBay', [x, y], inBay(x, y));
  if (Number.isInteger(x) && Number.isInteger(y)) {
    const key = grid.worldPixelKey(x, y);
    add('worldPixelKey', [x, y], key);
    add('worldPixelOfKey', [key], grid.worldPixelOfKey(key));
    add('districtOf', [x, y], grid.districtOf(x, y));
    add('worldRoom', [x, y], wire.worldRoom(x, y));
  }
}
for (const [t, cx, cy] of [[0, 1, 1], [1, 0, 0], [9, 170, 170], [10, 1, 1], [3, 85, 40], [2, 171, 0], [4, -1, 3]])
  add('areaOfDistrict', [t, cx, cy], grid.areaOfDistrict(t, cx, cy));
for (const a of [-1, 0, 61, 62, 63, 70, 1000, grid.AREA_COUNT - 1, grid.AREA_COUNT, 1.5]) {
  add('theatreOfArea', [a], grid.theatreOfArea(a));
  add('districtOfArea', [a], grid.districtOfArea(a));
  add('isBayArea', [a], grid.isBayArea(a));
}
for (const t of [-1, 0, 1, 9, 10]) add('regionOfTheatre', [t], regionOfTheatre(t));
// A registry of places as the travel map fills it: Bay rows carry their region, past-Bay rows their area.
const placeRows = {
  bay: [
    { px: 10, py: 20, mapId: 101, name: 'Daggerfall', type: 0, region: 17, w: 8, h: 8, port: 1 },
    { px: 11, py: 20, mapId: 102, name: 'Wayrest', type: 0, region: 1 },
    { px: 10, py: 20, mapId: 103, name: 'Shadowed', type: 1, region: 2 },
    { px: 500, py: 300, mapId: 104, name: 'Dungeon', type: 7, region: 9, hasDungeon: true, dungeonType: 4 },
  ],
  far: [
    { px: 2500, py: -1200, mapId: 4000000001, name: 'Far Town', type: 2, area: grid.areaOfDistrict(3, 111, 72), location: 55 },
    { px: 2501, py: -1200, mapId: 102, name: 'Clash', area: 70 },
    { px: -9000, py: 0, mapId: 5, name: 'Off the grid', area: 70 },
    { px: 3, py: 4, mapId: Infinity, name: 'No id', area: 0 },
  ],
};
const places = createWorldPlaces();
places.register('bay', placeRows.bay);
places.register('far', placeRows.far);
add('places', [placeRows], {
  all: places.all(),
  at: [[10, 20], [11, 20], [2500, -1200], [2501, -1200], [0, 0]].map(([x, y]) => places.at(x, y)),
  byMapId: [101, 102, 103, 4000000001, 9].map((id) => places.byMapId(id)),
  areas: places.areas(),
  theatres: places.theatres(),
  inTheatre0: places.inTheatre(0).map((p) => p.mapId),
  inTheatre3: places.inTheatre(3).map((p) => p.mapId),
  near: places.near(10, 20, 1).map((p) => p.mapId),
  shadowed: places.shadowed(),
});

// A source that answers pixel by pixel (the made-up hamlets past the Bay), beside a listed one. Rust's test makes the
// same hamlets (tests/conformance.rs "pixelPlaces").
{
  const pp = createWorldPlaces();
  const listed = [{ px: 2500, py: -1200, mapId: 42, name: 'Listed', area: grid.areaOfDistrict(3, ...grid.districtOf(2500, -1200)) }];
  pp.register('listed', listed);
  const hamlet = (x, y) =>
    (((x + y) % 40) + 40) % 40 === 0
      ? { px: x, py: y, mapId: 7_000_000 + (x + 8192) * 16384 + (y + 8192), name: `Hamlet ${x},${y}`, type: 4, ...(inBay(x, y) ? {} : { area: grid.areaOfDistrict(3, ...grid.districtOf(x, y)) }) }
      : null;
  const idPixel = (id) => {
    const n = id - 7_000_000;
    return n >= 0 ? { x: Math.floor(n / 16384) - 8192, y: (n % 16384) - 8192 } : null;
  };
  pp.registerPixels('made', hamlet, idPixel);
  const area = grid.areaOfDistrict(3, ...grid.districtOf(2500, -1200));
  const ats = [[2500, -1200], [2540, -1200], [2541, -1200], [10, 30], [-40, 0]];
  const ids = [42, 7_000_000 + (2540 + 8192) * 16384 + (-1200 + 8192), 7_000_000 + (10 + 8192) * 16384 + (30 + 8192), 5];
  add('pixelPlaces', [{ listed }, area, ats, ids], {
    at: ats.map(([x, y]) => pp.at(x, y)),
    byMapId: ids.map((id) => pp.byMapId(id)),
    inArea: pp.inArea(area).map((q) => q.mapId),
  });
}

// ---- travel: the route walk, the time, the fare, the arrival, the pace, the journey's ask ----
add('walkTravelPath', [{ x: 0, y: 0 }, { x: 7, y: 3 }], tr.walkTravelPath({ x: 0, y: 0 }, { x: 7, y: 3 }));
add('walkTravelPath', [{ x: 5, y: 5 }, { x: 1, y: 12 }], tr.walkTravelPath({ x: 5, y: 5 }, { x: 1, y: 12 }));
add('walkTravelPath', [{ x: -3, y: 2 }, { x: -3, y: 2 }], tr.walkTravelPath({ x: -3, y: 2 }, { x: -3, y: 2 }));
for (let c = 223; c <= 233; c++)
  for (const tm of [64, 128, 192, 256])
    for (const o of [{}, { travelShip: true }, { sleepModeInn: true }, { flying: true }])
      add('travelPixelMinutes', [c, tm, o], tr.travelPixelMinutes(c, tm, o));
// The made-up ground: Rust's tests compute the same (crates/dfo-travel/tests/conformance.rs climate_at).
const climateAt = (x, y) => 223 + (Math.abs(x * 7 + y * 13) % 10);
const trips = [
  [{ x: 100, y: 100 }, { x: 300, y: 250 }],
  [{ x: 900, y: 50 }, { x: 20, y: 480 }],
  [{ x: -500, y: 1200 }, { x: 2000, y: -300 }],
  [{ x: 10, y: 10 }, { x: 10, y: 11 }],
];
const tripOpts = [
  { seaMult: 1 },
  { speedCautious: true, seaMult: 1 },
  { sleepModeInn: true, travelShip: true, seaMult: 1.5 },
  { hasHorse: true, seaMult: 1 },
  { hasCart: true, speedCautious: true, sleepModeInn: true, seaMult: 1 },
  { hasDragon: true, travelShip: true, seaMult: 2 },
  { travelShip: true, seaMult: 0.75 },
];
for (const [a, b] of trips) for (const o of tripOpts) add('calculateTravelTime', [a, b, o], tr.calculateTravelTime(a, b, o, climateAt));
for (const m of [0, 1, 59, 60, 61, 1439, 1440, 5000, 30000])
  for (const ocean of [0, 1, 23, 24, 200])
    for (const o of [{}, { sleepModeInn: true }, { sleepModeInn: true, freeTavernRooms: true }, { travelShip: true }, { travelShip: true, hasShip: true }, { travelShip: true, hasDragon: true, sleepModeInn: true }])
      add('calculateTripCost', [m, ocean, o], tr.calculateTripCost(m, ocean, o));
for (let m = 0; m < 1440 * 2; m += 37)
  for (const o of [{}, { speedCautious: true }, { sunAverse: true }]) add('arrivalClampMinutes', [m, o], tr.arrivalClampMinutes(m, o));
for (const m of [0, 1, 1440, 1441, 99999]) add('travelDays', [m], tr.travelDays(m));
for (const n of [0, 5, 7, 20, 59, 60, 61, 99, 100, 101, 1e9, -1, 'x'])
  for (const road of [false, true]) add('clampPace', [n, road], pace.clampPace(n, road));
// The dials walked as a player would: a script of steps, each answer and the dials after it.
{
  pace._resetTravelPace();
  const script = [['ground', true], ['set', 'speed', 100], ['ground', false], ['now', 'speed'], ['rate', true], ['rate', false],
    ['step', 'speed', -1], ['step', 'speed', 1], ['step', 'foe', 1], ['zone', { road: 40, open: 20 }], ['now', 'speed'], ['rate', true],
    ['rise', 'speed'], ['zone', null], ['rise', 'speed'], ['set', 'nope', 3], ['set', 'foe', 33], ['ground', true], ['step', 'speed', 1],
    ['step', 'speed', 1], ['now', 'speed'], ['zone', { road: 0, open: 'x' }], ['now', 'speed'], ['rate', false]];
  const steps = [];
  for (const s of script) {
    let r = null;
    if (s[0] === 'ground') pace.setPaceGround(s[1]);
    else if (s[0] === 'set') r = pace.setTravelPace(s[1], s[2]);
    else if (s[0] === 'step') r = pace.stepTravelPace(s[1], s[2]);
    else if (s[0] === 'now') r = pace.paceNow(s[1]);
    else if (s[0] === 'rate') r = pace.paceRateOn(s[1]);
    else if (s[0] === 'rise') r = pace.paceCanRise(s[1]);
    else if (s[0] === 'zone') pace.setPaceZoneCap(s[1]);
    steps.push([r ?? null, { ...pace.travelPace() }]);
  }
  add('paceScript', [script], steps);
  pace._resetTravelPace();
}
const picks = [{ pixel: { x: 300, y: 250 } }, { pixel: { x: 2000, y: -300 } }, { pixel: { x: 1, y: 2 }, besideAt: () => 0 }];
const fareOpts = [{}, { speedCautious: true, sleepModeInn: true }, { travelShip: true, immersive: IT_POPUP.seafarer }, { immersive: IT_POPUP.carriage }];
const ridersOf = (seated, passengers) => ({ seated: () => seated, passengers: () => Array(passengers).fill(0) });
for (const [pi, pick] of picks.entries())
  for (const o of fareOpts)
    for (const [seated, n] of [[false, 0], [true, 0], [false, 2]]) {
      const args = journeyArgs(pick, o, { x: 100, y: 100 }, ridersOf(seated, n));
      add('journeyArgs', [pi, pick.pixel, !!pick.besideAt, o, seated, n], args);
      const asked = { ...args, i: '0123456789abcdef' }; // the act's id, which the acts layer adds as it sends
      add('journeyAskOk', [asked], ACT_KINDS.journey.ok(asked));
    }
for (const a of [{ to: [1, 2], o: [3, 4], sp: 0, inn: 0, ship: 0, w: 0 }, { to: [1, 2], o: [3, 4], sp: 2, inn: 0, ship: 0, w: 0 }, { to: [1, 9000], o: [3, 4], sp: 0, inn: 0, ship: 0, w: 0 },
  { to: [1, 2], o: [3, 4], sp: 1, inn: 1, ship: 1, w: 4 }, { to: [1, 2], o: [3, 4], sp: 1, inn: 1, ship: 1, w: 3, rd: 1, rp: 1 }, { to: [1, 2, 3], o: [3, 4], sp: 0, inn: 0, ship: 0, w: 0 }])
  for (const i of ['fedcba9876543210', undefined, 'ABCDEF0123456789']) {
    const asked = i === undefined ? a : { ...a, i };
    add('journeyAskOk', [asked], ACT_KINDS.journey.ok(asked));
  }
for (const g of [0, 1, 999, 1000, 1234567, -5, 1.9999, 1234.5, 0.0005, 1.2345]) add('journeyPaidText', [g], journeyPaidText(g));
add('journeyBackText', [], journeyBackText());

// ---- survival: the needs, the food, the waterskin, the weather's warmth ----
for (const m of [0, 239, 240, 719, 720, 1439, 1440, 2880, 4400, 50000]) {
  add('hungerStage', [m], needs.hungerStage(m));
  add('starvingDays', [m], needs.starvingDays(m));
}
for (const v of [0, 49.9, 50, 80, 100, 150]) add('thirstStage', [v], needs.thirstStage(v));
for (const v of [0, 3.99, 4, 8, 12, 24]) add('sleepStage', [v], needs.sleepStage(v));
for (const v of [0, 4, 5, 30, 100, 200, 300]) add('wetStage', [v], needs.wetStage(v));
for (const f of [-100, -51, -50, -31, -30, -11, -10, 0, 10, 11, 30, 31, 50, 51, 90]) {
  add('temperatureWord', [f], temp.temperatureWord(f));
  add('tempStage', [f], needs.tempStage(f));
  add('rotWeight', [f], food.rotWeight(f));
}
const recs = [
  needs.newSurvival(1000),
  { ...needs.newSurvival(0), lastAte: -3000, thirst: 110, sleepDebt: 9, awakeSince: -600, exposure: 40, drunk: 50, stiffUntil: 100, wellRested: 30, boons: ['fed', 'rested'], mealUntil: 400, wakingUntil: 50 },
  { ...needs.newSurvival(500), thirst: 20, sleepDebt: 2, wellRested: 100, boons: ['fed', 'quenched', 'rested', 'thriving', 'hearth'], drunk: 10 },
  { ...needs.newSurvival(0), lastAte: -1500, thirst: 101, sleepDebt: 13, awakeSince: 0, exposure: 5, drunk: 0, wakingUntil: 20, wet: 40, felt: -45, lastMinute: 10 },
];
const nows = [0, 10, 60, 1000, 3000];
const rulesList = [['hard', SURVIVAL_RULES.hard], ['casual', SURVIVAL_RULES.casual], ['boons', SURVIVAL_RULES.boons]];
for (const [ri, s] of recs.entries())
  for (const now of nows) {
    add('hungerMinutes', [ri, now], needs.hungerMinutes(s, now));
    add('awakeHours', [ri, now], needs.awakeHours(s, now));
    add('heartyMealLeft', [ri, now], needs.heartyMealLeft(s, now));
    add('wakingHeld', [ri, now], needs.wakingHeld(s, now));
    add('heartyMeal', [ri, now], needs.heartyMeal(clone(s), now));
    { const c = clone(s); const r = needs.landWakingDebt(c, now); add('landWakingDebt', [ri, now], [r, c]); }
    for (const flags of [{}, { vampire: true }, { hearth: true }]) add('survivalBoons', [ri, now, flags], needs.survivalBoons(s, now, flags));
    for (const [rn, rules] of rulesList)
      for (const t of [null, { abs: 20 }, { abs: 45 }])
        for (const flags of [{}, { vampire: true }, { beast: true, endurance: 30 }])
          add('survivalStatMods', [ri, t, now, rn, flags], needs.survivalStatMods(s, t, now, { ...flags, rules }));
    for (const [rn, rules] of rulesList)
      for (const sl of ['bed', 'rough'])
        for (const mins of [0, 60, 480]) {
          const c = clone(s);
          needs.paySleep(c, sl, mins, now, rules);
          add('paySleep', [ri, sl, mins, now, rn], c);
        }
    for (const [from, to] of [[now, now + 30], [now, now + 2000], [now + 5, now + 5], [now + 0.5, now + 61.7]]) {
      const e = { survival: clone(s) };
      const r = needs.pauseSurvival(e, from, to);
      add('pauseSurvival', [ri, from, to], [r, e.survival]);
    }
    for (const last of [null, now - 10, now - 2000]) {
      const e = { survival: clone(s) };
      const r = needs.alignSurvival(e, now, last);
      add('alignSurvival', [ri, now, last], [r, e.survival]);
    }
  }
for (const [ri, s] of recs.entries()) add('savedNotes', [ri], needs.savedNotes(s));
// A record as an older or damaged save holds it: survivalOf repairs it on load, and keeps what other laws wrote.
for (const raw of [null, 7, { thirst: 3 }, { ...needs.newSurvival(5), lastAte: null, borrowed: { strength: 2 } }, { ...needs.newSurvival(5), notes: undefined, warmed: 4 }, { ...needs.newSurvival(5), stiffUntil: undefined }]) {
  const e = { survival: clone(raw) };
  add('survivalOf', [raw ?? null, 100], clone(needs.survivalOf(e, 100)));
}
add('survivalRecords', [], recs);

const foods = [];
for (const t of [530, 531, 532, 533, 534, 535, 536, 537, 538, 539, 999])
  for (const st of [undefined, 0, 1, 2, 3, 4, 7, -1]) foods.push({ templateIndex: t, ...(st === undefined ? {} : { foodStage: st }), name: 'Thing', value: 9 });
foods.push({ templateIndex: 532, group: 'Weapons', name: 'Not food' });
add('dishFoodRows', [DISH_FOOD_ROWS], DISH_FOOD_ROWS);
for (const t of Object.keys(DISH_FOOD_ROWS).slice(0, 6).map(Number))
  for (const st of [0, 1, 3]) foods.push({ templateIndex: t, foodStage: st, name: 'Dish', value: 9 });
foods.push({ templateIndex: 532, foodStage: 1.5, name: 'Odd' });
for (const it of foods) {
  add('isFood', [it], food.isFood(it));
  add('foodStage', [it], food.foodStage(it));
  add('foodName', [it], food.foodName(it));
  add('foodSatiety', [it], food.foodSatiety(it));
  add('dressFood', [it], food.dressFood(clone(it)));
  { const c = clone(it); const r = food.rotOnce(c); add('rotOnce', [it], [r, c]); }
  for (const [roll, kept] of [[0, 0], [0.89, 0], [0.99, 30], [0.5, 100]]) {
    const c = clone(it);
    const r = food.rotRoll(c, kept, () => roll);
    add('rotRoll', [it, kept, roll], [r, c]);
  }
  for (const [lastAte, now] of [[0, 10], [0, 400], [-2000, 0], [undefined, 50]])
    for (const roll of [0.1, 0.9])
      for (const [rn, rules] of rulesList.slice(0, 2))
        add('eatLaw', [it, lastAte ?? null, now, 50, roll, rn], food.eatLaw(it, { lastAte, now, luck: 50, rolls: () => roll, rules }));
}
const skins = [{ templateIndex: 539, water: 2 }, { templateIndex: 539, water: 0.15 }, { templateIndex: 539, water: 0.05 }, { templateIndex: 539 }, { templateIndex: 539, water: 7 }, { templateIndex: 539, water: 0.37 }, { templateIndex: 538, water: 2 }];
for (const s of skins) {
  add('waterIn', [s], food.waterIn(s));
  add('waterskinName', [s], food.waterskinName(s));
  const c = clone(s);
  add('drinkFrom', [s], [food.drinkFrom(c), c]);
}
for (const kg of [null, 0.5, 2.2, 10]) {
  const c = clone(skins);
  const r = kg == null ? food.refillSkins(c) : food.refillSkins(c, kg);
  add('refillSkins', [skins, kg], [r, c]);
}
add('findDrink', [skins.slice(2)], food.findDrink(skins.slice(2)));
for (let c = 222; c <= 233; c++)
  for (const month of [0, 6, 13, -1])
    for (const hour of [2, 5, 9, 17, 12.7])
      for (const weather of ['sunny', 'rain', 'snow', 'sandstorm', 'nope'])
        for (const [b, d] of [[false, false], [true, false], [false, true]]) {
          const env = { climateIndex: c, month, hour, weather, insideBuilding: b, insideDungeon: d };
          add('naturalTemperature', [env], temp.naturalTemperature(env));
          if (!b && !d) add('naturalParts', [env], temp.naturalParts(env));
        }

// ---- rest, foraging, weather ----
// healthRecoveryRate reads the sheet (the Medical skill, the live Endurance): the args carry what the sheet answered.
for (const ent of [
  { medical: 30, endurance: 50, maxHealth: 100, rapid: 0 },
  { medical: 80, endurance: 75, maxHealth: 340, rapid: 1 },
  { medical: 5, endurance: 12, maxHealth: 10, rapid: 2 },
  { medical: 100, endurance: 100, maxHealth: 1000, rapid: 4 },
  { medical: 0, endurance: 0, maxHealth: 0, rapid: 0 },
]) {
  const e = { stats: { endurance: ent.endurance }, skills: { [SKILLS.Medical]: ent.medical }, career: { rapidHealing: ent.rapid }, maxHealth: ent.maxHealth };
  for (const o of [{}, { day: true, inside: false }, { day: true, inside: true }, { day: false, inside: false }])
    add('healthRecoveryRate', [skillValue(e, SKILLS.Medical), liveStat(e, 'endurance'), ent.maxHealth, ent.rapid, o], rest.healthRecoveryRate(e, o));
}
for (const f of [0, 7, 8, 100, 513]) add('fatigueRecoveryRate', [f], rest.fatigueRecoveryRate(f));
for (const [flags, mm] of [[0, 80], [8, 80], [8 | 1, 7], [0, 0], [255, 40]]) add('spellPointRecoveryRate', [flags, mm, false], rest.spellPointRecoveryRate({ career: { abilityFlagsAndSpellPointsBitfield: flags }, maxMagicka: mm }));
for (const k of [{}, { bed: true }, { houseOwned: true }, { ship: true }, { byFire: true }, { byFire: true, bed: true }]) add('restKind', [k], restCost.restKind(k));
for (const kind of ['bed', 'camp', 'rough'])
  for (const [rn, rules] of [...rulesList, ['none', null]]) {
    add('restCost', [kind, rn], restCost.restCost(kind, rules));
    add('restPricedWhole', [kind, rn], restAct.restPricedWhole(kind, rules));
    for (const night of [true, false])
      for (const v of [{ health: 10, fatigue: 0, magicka: 5, maxHealth: 100, maxFatigue: 81, maxMagicka: 33 }, { health: 99, maxHealth: 100, maxFatigue: 7 }, { health: 120, fatigue: 50, maxHealth: 100, maxFatigue: 40, maxMagicka: 0 }]) {
        const e = clone(v);
        restAct.topUpRest(e, kind, rules, { night });
        add('topUpRest', [v, kind, rn, night], e);
        if (night) {
          const plan = restAct.openChannelHeal(v, kind, rules);
          add('openChannelHeal', [v, kind, rn], plan);
          for (const fr of [0, 0.25, 0.5, 1, 7, NaN]) {
            const e2 = clone(v);
            restAct.stepChannelHeal(e2, plan, fr);
            add('stepChannelHeal', [v, kind, rn, fr], e2);
          }
        }
      }
    if (rules) for (const [ri, s] of recs.entries()) for (const now of [0, 500]) {
      const c = clone(s);
      const r = restCost.stiffen({ survival: c }, now, kind, rules);
      add('stiffen', [ri, now, kind, rn], [r, c]);
      add('isStiff', [ri, now], restCost.isStiff(s, now));
    }
  }
for (const w of ['comfortable', 'freezing', 'deadly cold', 'scorching', 'cold'])
  for (const [f1, i1] of [[false, false], [true, false], [false, true]]) add('restBlock', [w, f1, i1], restCost.restBlock({ tempWord: w, byFire: f1, insideBuilding: i1 }));
for (const at of [undefined, 100, 1000.5])
  for (const now of [50, 100, 219, 220, 1100, NaN]) {
    const ent = at === undefined ? {} : { restNightAt: at };
    add('nightDue', [at ?? null, now], restAct.nightDue(ent, now));
    if (Number.isFinite(now)) add('nightRealMinutesLeft', [at ?? null, now], restAct.nightRealMinutesLeft(ent, now));
    const st = {};
    restAct.stampNight(st, now);
    add('stampNight', [now], st.restNightAt ?? null);
  }
for (const m of [1, 2, 10]) add('nextNightText', [m], restAct.REST_ACT_TEXT.nextNight(m));
for (const h of [0, 6, 7, 12, 17, 18, 23]) add('isForagingDaylight', [h], forage.isForagingDaylight(h));
for (const [a, b] of [[39, 40], [60, 59], [100, 99], [1, 2]]) add('attributeAverage', [a, b], forage.attributeAverage(a, b));
for (const v of [0, 39, 40, 59, 60, 79, 80, 100]) add('attributeBand', [v], forage.attributeBand(v));
for (let c = 222; c <= 233; c++) for (let m = 0; m < 12; m++) add('basketBlock', [c, m], forage.basketBlock(c, m));
add('basketBlocks', [], forage.BASKET_BLOCKS);
for (const [n, r] of [[3, 0], [3, 0.999], [5, 0.5], [1, 0.2]]) add('pickOneOf', [n, r], forage.pickOneOf([...Array(n).keys()], () => r));
const warn = console.warn;
console.warn = () => {}; // the table's own warning for an unknown climate or season
for (let c = 222; c <= 233; c++)
  for (const s of [0, 1, 2, 3, 4])
    for (const roll of [0, 0.15, 0.5, 0.75, 0.8999, 0.9999]) add('rollWeather', [c, s, roll], wt.rollWeather(c, s, () => roll));
console.warn = warn;
for (const seed of [0, 1, 0x5eed, 0x57454154, 4294967295]) {
  const r = seededRng(seed);
  add('seededRng', [seed], Array.from({ length: 6 }, () => r()));
}
// The zones' shared sky: the day's roll, then the hours' turns replayed to the minute asked.
ws.resetWeatherSim();
ws.setSharedWeather(true);
ws.setWeatherEvolution(true);
ws.setWeatherMapLaw(false);
ws.setWeatherFieldLaw(false);
for (const m of [523530, 600000 + 1440 * 3 + 13 * 60 + 5, 640000.5, 700000 + 23 * 60, 812345]) {
  ws.rollClimateWeathersForDay(m);
  const day = ws.ZONE_CLIMATES.map(ws.weatherForClimate);
  const changed = ws.evolveClimateWeathers(m);
  add('sharedZoneWeathers', [m, gd.seasonValue(gd.dateFromClassicMinutes(m))], { day, changed, evolved: ws.ZONE_CLIMATES.map(ws.weatherForClimate) });
}
ws.resetWeatherSim();

// ---- wagons and horses ----
for (const k of ['cart', 'openWagon', 'caravan', 'nope', null, 'toString']) {
  add('validWagonKind', [k], wk.validWagonKind(k));
  add('wagonKindCode', [k], wk.wagonKindCode(k));
  add('wagonKgLimitOf', [k], wk.wagonKgLimitOf(k));
  add('wagonHitchOf', [k], wk.wagonHitchOf(k));
  add('wagonHorsesOf', [k], wk.wagonHorsesOf(k));
  add('newWagonItem', [k], wk.newWagonItem(k));
  add('stableWagonName', [k], wk.stableWagonName(k));
}
for (const c of [0, 1, 2, 3, -1, 1.5]) add('wagonKindOfCode', [c], wk.wagonKindOfCode(c));
const W = 93, H = 94;
const bags = [
  [], [{ templateIndex: W }], [{ templateIndex: W, wagonKind: 'caravan' }, { templateIndex: H }], [{ templateIndex: W }, { templateIndex: W, wagonKind: 'openWagon' }, { templateIndex: H }, { templateIndex: H }],
  [{ templateIndex: W, wagonKind: 'openWagon' }, { templateIndex: H }], [{ templateIndex: H }], [{ templateIndex: W, wagonKind: 'bogus' }],
];
for (const items of bags) {
  add('activeWagonKind', [items], wk.activeWagonKind(items));
  add('wagonTeamShort', [items], wk.wagonTeamShort(items));
  add('horseCountOf', [items], wk.horseCountOf(items));
  add('wagonItemName', [items[0] ?? null], wk.wagonItemName(items[0] ?? null));
}
const wagons = [
  { templateIndex: W }, { templateIndex: W, currentCondition: 1400 }, { templateIndex: W, currentCondition: 700, wagonKind: 'openWagon' },
  { templateIndex: W, currentCondition: 300, wagonKind: 'caravan' }, { templateIndex: W, currentCondition: 100, maxCondition: 1000 },
  { templateIndex: W, currentCondition: 0 }, { templateIndex: W, currentCondition: 5000 }, { templateIndex: W, currentCondition: 1 }, { templateIndex: 1 },
];
for (const it of wagons) {
  add('wagonCondition', [it], wu.wagonCondition(it));
  add('wagonSoundness', [it], wu.wagonSoundness(it));
  add('wagonState', [it], wu.wagonState(it).key);
  for (const away of [false, true]) add('mendPrice', [it, away], wu.mendPrice(it, { away }));
  for (const share of [0, 0.001, 0.05, 0.5, 2]) {
    const c = clone(it);
    const r = wu.wearWagon(c, share);
    add('wearWagon', [it, share], [r ? { before: r.before.key, after: r.after.key } : null, c]);
  }
  { const c = clone(it); const r = wu.mendWagon(c); add('mendWagon', [it], [r ?? null, c]); }
  { const c = clone(it); const r = wu.kitMendWagon(c); add('kitMendWagon', [it], [r, c]); }
  for (const [rn, rules] of Object.entries(WAGON_UPKEEP_RULES)) {
    add('wagonPace', [it, rn], wu.wagonPace(it, rules));
    add('wagonSoldWhole', [it, rn], wu.wagonSoldWhole(it, rules));
  }
}
{
  const acct = wu.createWearAccount();
  const it = { templateIndex: W, currentCondition: 1000 };
  const steps = [];
  for (const share of [0.0003, 0.0004, 0.0005, 0.002, 0, 0.01, 0.3]) {
    const r = acct.add(it, share);
    steps.push([r ? { before: r.before.key, after: r.after.key } : null, it.currentCondition ?? null, acct.owed(it)]);
  }
  add('wearAccount', [], steps);
}
for (const m of [0, -5, 1000, 2500.5])
  for (const o of [{}, { road: false }, { kind: 'caravan', load: 0.5 }, { kind: 'openWagon', road: false, load: 3 }, { kind: 'zzz', load: 'x' }])
    add('rollWear', [m, o], wu.rollWear(m, o));
for (const d of [0, 1, 5, 25, -1, 'x']) add('journeyWear', [d], wu.journeyWear(d));
for (const [w, l] of [[0, 100], [24.9, 100], [25, 100], [60, 100], [80, 100], [95, 100], [500, 100], [10, 0], [-3, 100]]) add('cargoTier', [w, l], horse.cargoTier(w, l));
for (const v of [0, 1, 2, 3.5, 8, 99, 'x', -2]) add('clampHorseFollowDistance', [v], horse.clampHorseFollowDistance(v));
for (const s of ['  Shadowmere  ', '', 'x'.repeat(40), 7, null, ' é名前 ']) add('normalizeHorseName', [s], horse.normalizeHorseName(s));
for (let wm = 0; wm < 4; wm++)
  for (let hm = 0; hm < 5; hm++)
    for (const tv of [false, true]) {
      add('horseTravelsWithFastTravel', [wm, hm, tv], horse.horseTravelsWithFastTravel(wm, hm, tv));
      add('resolveFastTravelDepartureModes', [wm, hm, tv], horse.resolveFastTravelDepartureModes(wm, hm, tv));
    }
for (const p of [false, true]) for (const a of [false, true]) for (const b of [false, true]) {
  add('isHorseTransportAvailable', [p, a, b], horse.isHorseTransportAvailable(p, a, b));
  for (const c of [false, true]) add('isCartTransportAvailable', [p, a, b, c], horse.isCartTransportAvailable(p, a, b, c));
}

// NaN where the JS keeps it (Math.max and Math.min answer NaN; Rust's f64 max and min drop it).
for (const [ri, s] of recs.entries()) {
  { const c = clone(s); needs.paySleep(c, 'bed', NaN, 10, SURVIVAL_RULES.boons); add('paySleep', [ri, 'bed', NaN, 10, 'boons'], c); }
  { const c = clone(s); needs.paySleep(c, 'rough', 60, NaN, SURVIVAL_RULES.hard); add('paySleep', [ri, 'rough', 60, NaN, 'hard'], c); }
  add('heartyMeal', [ri, NaN], needs.heartyMeal(clone(s), NaN));
  { const c = clone(s); const r = restCost.stiffen({ survival: c }, NaN, 'rough', SURVIVAL_RULES.hard); add('stiffen', [ri, NaN, 'rough', 'hard'], [r, c]); }
}
for (const v of [{ health: NaN, fatigue: NaN, maxHealth: 100, maxFatigue: 50, maxMagicka: NaN }, { health: 5, maxHealth: NaN, maxFatigue: 50 }]) {
  const e = clone(v); restAct.topUpRest(e, 'bed', null, { night: true });
  add('topUpRest', [v, 'bed', 'none', true], e);
}
for (const o of [{}, { sleepModeInn: true }, { travelShip: true }]) add('calculateTripCost', [NaN, 3, o], tr.calculateTripCost(NaN, 3, o));
add('calculateTripCost', [100, NaN, { sleepModeInn: true, travelShip: true }], tr.calculateTripCost(100, NaN, { sleepModeInn: true, travelShip: true }));
for (const kg of [NaN]) { const c = clone(skins); add('refillSkins', [skins, kg], [food.refillSkins(c, kg), c]); }
add('healthRecoveryRate', [NaN, 50, 100, 0, {}], rest.healthRecoveryRate({ stats: { endurance: 50 }, skills: { [SKILLS.Medical]: NaN }, career: {}, maxHealth: 100 }, {}));
for (const r of [NaN, -0.5, 1, 1.5]) add('pickOneOf', [3, r], forage.pickOneOf([0, 1, 2], () => r) ?? null);
add('arrivalClampMinutes', [NaN, { speedCautious: true }], tr.arrivalClampMinutes(NaN, { speedCautious: true }));
for (const x of [NaN, -1, 0.3]) add('rollWear', [x, { load: NaN }], wu.rollWear(x, { load: NaN }));
write('cases.json');
