// A journey's minutes and fare as the client shows them (crates/dfo-travel src/journey.rs): journeyAct.js journeyTrip and
// journeyRule, travelPopUp.js scaleTripCost and the window's gold check, shopStock.js's haggle and online half, and
// Immersive Travel's driver and captain. Travellers are built from a plain view both sides read. No ARENA2 data: the
// climate and the regions are made-up patterns both sides compute.
import { travelCases } from './travelCases.mjs';

import * as ja from '../../src/systems/travel/journeyAct.js';
import { setSeaTide } from '../../src/systems/travel/travel.js';
import { scaleTripCost, TravelPopUpWindow } from '../../src/ui/travel/travelPopUp.js';
import { calculateTradePrice, essentialPrice, TRANSPORT_HORSE, TRANSPORT_SMALL_CART } from '../../src/systems/shopStock.js';
import { guildFastTravel } from '../../src/systems/guild/guildVariants.js';
import { carriageTripCost, seafarerTravelTime, seafarerTripCost, readImmersiveTravelSettings, IMMERSIVE_TRAVEL_VENDOR } from '../../src/systems/immersiveTravel.js';
import { DRAGON_MOUNT_TEMPLATE } from '../../src/systems/dragon/dragonMount.js';
import { LETTER_OF_CREDIT_TEMPLATE } from '../../src/systems/inventory.js';
import { GUILD_GROUPS } from '../../src/formats/factionFile.js';
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import { setModSetting, modSetting } from '../../src/systems/modSettings.js';
import { setActPlaces } from '../../src/systems/actPlace.js';

const { add, write } = travelCases();
// what this file moves, put back at its end for the fixtures run-all imports after it
const hadLocation = Object.hasOwn(globalThis, 'location');
const keptLocation = globalThis.location;
const keptScale = ['FastTravelCostScaling.FastTravelCostScaleFactor', 'FastTravelCostScaling.ShipTravelCostScaleFactor'].map((k) => [k, modSetting('travel-options', k)]);
const keptIt = ['General.DailyCarriageFee', 'ShipTravel.DailyShipCost', 'ShipTravel.DailyCaptainFee'].map((k) => [k, modSetting(IMMERSIVE_TRAVEL_VENDOR, k)]);
const page = (online) => {
  globalThis.location = { search: online ? '?online=1' : '' };
};
page(false);

// ---- the haggle, the half and the scale ----
const haggles = [0, 1, 40, 50, 77, 100, 101, 233, 346, -20, 63.5, NaN, Infinity];
const costs = [0, 1, 5, 7, 30, 125, 999, 123457, -10, 2.5, NaN];
for (const online of [false, true])
  for (const m of haggles)
    for (const p of [0, 50, 100, 150, -5, NaN])
      for (const c of [5, 125, 999])
        add('tradeBuyPrice', [c, 10, m, p, online], calculateTradePrice(c, 10, { mercantile: m, personality: p }, false, { online }));
for (const q of [1, 5, 20]) for (const c of costs) add('tradeBuyPrice', [c, q, 40, 60, false], calculateTradePrice(c, q, { mercantile: 40, personality: 60 }, false, { online: false }));
for (const online of [false, true]) for (const c of [...costs, -0, 0.4, 1.0000001, Infinity]) add('essentialPrice', [c, online], essentialPrice(c, { online }));

const fares = [
  { piecesCost: 0, totalCost: 0 },
  { piecesCost: 5, totalCost: 5 },
  { piecesCost: 15, totalCost: 65 },
  { piecesCost: 0, totalCost: 50 },
  { piecesCost: 125, totalCost: 425 },
  { piecesCost: 3, totalCost: 2 },
  { piecesCost: NaN, totalCost: 10 },
];
const scales = [null, [1, 1], [4, 1], [1, 6], [10, 10], [2.7, 3.9], [-3, 0], [NaN, 5], [0, 1]];
const hagglers = [null, [0, 50], [77, 63.5], [346, 100], [-20, 150]];
for (const pageOnline of [false, true]) {
  page(pageOnline);
  for (const c of fares)
    for (const s of scales)
      for (const h of hagglers)
        for (const online of [false, true]) {
          const settings = s && { fastTravelCostScaleFactor: s[0], shipTravelCostScaleFactor: s[1] };
          const entity = h && { skillOverrides: { [SKILLS.Mercantile]: h[0] }, stats: { personality: h[1] } };
          // the haggle as the traveller's live values read it (a stat is held to its range)
          const live = entity && [skillValue(entity, SKILLS.Mercantile), liveStat(entity, 'personality')];
          add('scaleTripCost', [c, s, live, online, pageOnline], scaleTripCost(c, settings, entity, { online }));
        }
}
page(false);

// the travel window's gold check (enoughGoldCheck)
for (const trip of fares.slice(0, 6))
  for (const [gold, pieces] of [[0, null], [5, null], [100, 3], [100, 15], [425, 125], [500, 124], [NaN, 5]]) {
    const w = Object.create(TravelPopUpWindow.prototype);
    w.trip = trip;
    w.deps = { gold: () => gold, goldPieces: pieces == null ? undefined : () => pieces };
    add('enoughGold', [gold, pieces, trip], w.enoughGoldCheck());
  }

// ---- the guilds ----
const ranks = [null, 'none', 0, 1, 4, 5, 6, 9, 10, -3, 2.5, NaN];
for (const r of ranks)
  for (const m of [0, 1, 59, 60, 1439, 12345, 777777, NaN])
    add('guildFastTravel', [m, r], guildFastTravel(null, m, { memberships: r === null ? {} : { 17: { guild: 'Temple:Akatosh', ...(r === 'none' ? {} : { rank: r }) } } }));
add('guildFastTravel', [600, 9, 'Arkay'], guildFastTravel(null, 600, { memberships: { 17: { guild: 'Temple:Arkay', rank: 9 } } }));

// ---- Immersive Travel ----
const itFees = [{ dailyCarriageFee: 0, dailyShipCost: 0, dailyCaptainFee: 0 }, { dailyCarriageFee: 1, dailyShipCost: 15, dailyCaptainFee: 10 }, { dailyCarriageFee: 7.9, dailyShipCost: -40, dailyCaptainFee: 3 }, null];
for (const fees of itFees)
  for (const m of [0, 1, 59, 60, 1439, 1440, 5000, 99999, NaN, -100])
    for (const ocean of [0, 1, 23, 24, 70, NaN])
      for (const [inn, ship, free, hasShip] of [[false, false, false, false], [true, false, false, false], [true, true, false, false], [true, true, true, true], [false, true, false, true]])
        add('carriageTripCost', [m, ocean, { sleepModeInn: inn, travelShip: ship, freeTavernRooms: free, hasShip }, fees], carriageTripCost(m, ocean, { sleepModeInn: inn, travelShip: ship, freeTavernRooms: free, hasShip }, fees));
for (const fees of itFees)
  for (const m of [0, 1, 59, 60, 1439, 1440, 5000, 99999, NaN])
    for (const hasShip of [false, true]) add('seafarerTripCost', [m, hasShip, fees], seafarerTripCost(m, { hasShip }, fees));
const legs = [
  [{ x: 100, y: 100 }, { x: 140, y: 120 }],
  [{ x: 500, y: 300 }, { x: 480, y: 330 }],
  [{ x: 1200, y: -400 }, { x: 1250, y: -300 }],
  [{ x: -3000, y: 2500 }, { x: -2950, y: 2600 }],
  [{ x: 8000, y: -8000 }, { x: -8000, y: 8000 }],
  [{ x: 7, y: 7 }, { x: 7, y: 7 }],
];
for (const [a, b] of legs) for (const sp of [false, true]) add('seafarerTravelTime', [a, b, sp], seafarerTravelTime(a, b, { speedCautious: sp }));

// ---- the traveller and the ground ----
const ORDER_NAMES = ['Horn', 'Dragon', 'Rose', 'Scarab', 'Nowhere'];
/** A traveller from its view: Akatosh's rank, a knight's order and rank, the ship, transport, haggle and purse. */
function entityOf(v) {
  const book = {};
  if (v.akatosh != null) book[GUILD_GROUPS.HolyOrder] = { guild: 'Temple:Akatosh', ...(v.akatosh === 'none' ? {} : { rank: v.akatosh }) };
  if (v.knight) book[GUILD_GROUPS.KnightlyOrder] = { guild: `Order:${v.knight.order}`, ...(v.knight.rank == null ? {} : { rank: v.knight.rank }) };
  const items = [];
  if (v.horse) items.push({ templateIndex: TRANSPORT_HORSE });
  if (v.cart) items.push({ templateIndex: TRANSPORT_SMALL_CART });
  if (v.dragon) items.push({ templateIndex: DRAGON_MOUNT_TEMPLATE });
  for (const c of v.credit ?? []) items.push({ templateIndex: LETTER_OF_CREDIT_TEMPLATE, value: c });
  const e = { guildMemberships: { mortal: book, vampire: {} }, items, skillOverrides: { [SKILLS.Mercantile]: v.merc ?? 0 }, stats: { personality: v.pers ?? 50 }, goldPieces: v.gold ?? 0 };
  if (v.owned != null) e.ownedShip = v.owned;
  if (v.lent != null) e.lentShip = v.lent;
  if (v.board) e.boardShipPosition = { mapPixel: v.board };
  return e;
}
const travellers = [
  {},
  { horse: true, merc: 40, pers: 60 },
  { cart: true, akatosh: 5 },
  { akatosh: 'none', horse: true, cart: true },
  { dragon: true, merc: 90 },
  { knight: { order: 'Horn', rank: 3 } },
  { knight: { order: 'Dragon', rank: 4 }, merc: 77, pers: 63.5 },
  { knight: { order: 'Rose', rank: 6 }, akatosh: 9 },
  { knight: { order: 'Scarab' } },
  { knight: { order: 'Nowhere', rank: 9 } },
  { owned: 0, board: { x: 120, y: 90 } },
  { owned: 1, merc: 346, pers: 100 },
  { lent: 0 },
  { lent: 5 },
  { akatosh: NaN },
];
const climateAt = (x, y) => 223 + (Math.abs(x * 7 + y * 13) % 10);
// the region of the place on a pixel (none on odd x), and each order's home region
const regionAt = (x, y) => (Math.abs(x) % 2 ? null : Math.abs(x + y) % 5);
const homeOf = (f) => (f === 368 ? 3 : f === 411 ? null : f % 5);
const grounds = {
  wild: { climateAt },
  home: { climateAt, placeRegionAt: regionAt, orderRegion: homeOf },
};
const tides = { calm: null, storm: (end) => (end.x % 3 === 0 ? 1.5 : 0.75) };
const trips = [
  [[100, 100], [140, 120]],
  [[500, 300], [480, 330]],
  [[300, 200], [303, 201]],
  [[1200, -400], [1250, -300]],
  [[-3000, 2500], [-2950, 2600]],
  [[2000, 1500], [1900, 1700]],
];
const acts = [
  { sp: 0, inn: 0, ship: 0, w: 0 },
  { sp: 1, inn: 1, ship: 1, w: 0 },
  { sp: 0, inn: 1, ship: 1, w: 0 },
  { sp: 0, inn: 0, ship: 1, w: 3, rp: 1 },
  { sp: 1, inn: 1, ship: 0, w: 3 },
  { sp: 1, inn: 1, ship: 1, w: 1 },
  { sp: 0, inn: 0, ship: 0, w: 1 },
  { sp: 1, inn: 0, ship: 1, w: 2 },
  { sp: 0, inn: 0, ship: 1, w: 2 },
  { sp: true, inn: '1', ship: 1, w: 7 },
];
const roomScales = [[1, 1], [4, 6]];
const itSets = [
  { 'General.DailyCarriageFee': 1, 'ShipTravel.DailyShipCost': 15, 'ShipTravel.DailyCaptainFee': 10 },
  { 'General.DailyCarriageFee': 25, 'ShipTravel.DailyShipCost': 0, 'ShipTravel.DailyCaptainFee': 99 },
];
function settle(scale, it) {
  setModSetting('travel-options', 'FastTravelCostScaling.FastTravelCostScaleFactor', scale[0]);
  setModSetting('travel-options', 'FastTravelCostScaling.ShipTravelCostScaleFactor', scale[1]);
  for (const [k, v] of Object.entries(it)) setModSetting(IMMERSIVE_TRAVEL_VENDOR, k, v);
  const s = readImmersiveTravelSettings();
  return {
    scale: [modSetting('travel-options', 'FastTravelCostScaling.FastTravelCostScaleFactor'), modSetting('travel-options', 'FastTravelCostScaling.ShipTravelCostScaleFactor')],
    it: [s.dailyCarriageFee, s.dailyShipCost, s.dailyCaptainFee],
  };
}

let n = 0;
for (const v of travellers)
  for (const [from, to] of trips)
    for (const act of acts) {
      // each trip under one ground, tide and setting, turned through the lot so every pairing is met
      const gname = Object.keys(grounds)[n % 2];
      const tname = Object.keys(tides)[(n >> 1) % 2];
      const set = settle(roomScales[(n >> 2) % 2], itSets[(n >> 3) % 2]);
      n++;
      setSeaTide(tides[tname]);
      const a = { to, o: from, ...act };
      const f = { x: from[0], y: from[1] };
      add('journeyTrip', [v, a, f, gname, tname, set], ja.journeyTrip(entityOf(v), a, f, grounds[gname]));
    }
setSeaTide(null);

// ---- the rule ----
let seat = null;
setActPlaces(() => seat);
const places = [
  null,
  'unread',
  { kind: 'town', mapPixel: { x: 500, y: 300 } },
  { kind: 'interior', mapPixel: null },
  { kind: 'world', room: 'world:31,18' },
  { kind: 'world', room: 'world:7,5' },
  { kind: 'world', room: 'world:0,0' },
  { kind: 'dungeon', mapPixel: { x: -3000, y: 2500 } },
];
const ruleActs = [
  { to: [480, 330], o: [500, 300], sp: 1, inn: 1, ship: 1, w: 0 },
  { to: [140, 120], o: [120, 90], sp: 0, inn: 1, ship: 1, w: 0 },
  { to: [1900, 1700], o: [2000, 1500], sp: 1, inn: 0, ship: 1, w: 1 },
  { to: [-2950, 2600], o: [-3000, 2500], sp: 0, inn: 0, ship: 1, w: 2 },
  { to: [140, 120], o: [100.5, 90], sp: 0, inn: 0, ship: 0, w: 3, rp: 1 },
  { to: [140, 120], sp: 0, inn: 0, ship: 0, w: 0 },
];
const purses = [{ gold: 0 }, { gold: 10 }, { gold: 3, credit: [500] }, { gold: 100000 }, { gold: 20, credit: [30, 40] }];
const ruleTravellers = [{}, { knight: { order: 'Dragon', rank: 4 } }, { owned: 0, board: { x: 500, y: 300 } }, { owned: 0, board: { x: 120, y: 90 } }, { lent: 1 }];
settle([4, 6], itSets[0]);
const ruleSet = settle([4, 6], itSets[0]);
for (const p of places)
  for (const a0 of ruleActs)
    for (const v0 of ruleTravellers)
      for (const purse of purses)
        for (const withGround of [true, false]) {
          seat = p === 'unread' ? null : p;
          const a = p === null ? { ...a0 } : { ...a0, at: 'seat' };
          ja.setJourneyGround(withGround ? grounds.home : null);
          const v = { ...v0, gold: purse.gold, credit: purse.credit };
          const r = ja.journeyRule(entityOf(v), a);
          add('journeyRule', [v, a, p, withGround, ruleSet], r);
        }
ja.setJourneyGround(null);
setActPlaces(null);
for (const [k, v] of keptScale) setModSetting('travel-options', k, v);
for (const [k, v] of keptIt) setModSetting(IMMERSIVE_TRAVEL_VENDOR, k, v);
if (hadLocation) globalThis.location = keptLocation;
else delete globalThis.location;

console.log(`travel/journey.json: ${write('journey.json')} cases`);
