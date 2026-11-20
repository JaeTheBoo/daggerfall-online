// immersiveTravel.js against the Rust (crates/dfo-rulesf systems::immersive_travel). The region reader is a stub
// both sides share; whether a capital stands on a pixel past the Bay is the real capitalOnPixel, recorded per case.
import * as IT from '../../../src/systems/immersiveTravel.js';
import { capitalOnPixel } from '../../../src/world/tamrielCapitals.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(2718);
const pick = (a) => a[Math.floor(rng() * a.length)];
// the stub region: 128 + (7x + 13y) mod 40, a 31 and a 0 among them
const politicAt = (x, y) => 128 + ((((7 * x + 13 * y) % 40) + 40) % 40);
const KEYS = ['Enabled', 'General.DisableNormalTravel', 'General.DailyCarriageFee', 'General.ClearerMapDots', 'General.DrawRoads',
  'General.DrawTracks', 'General.RegionLockedCarriages', 'ShipTravel.DisableShipTravelOutsideDocks', 'ShipTravel.DailyShipCost',
  'ShipTravel.DailyCaptainFee', 'ShipTravel.LimitedRangeInSmallDocks', 'ShipTravel.ShowLargerDocks', 'ShipTravel.ShowOnlyDocks',
  'AllowedDestinations.Cities', 'AllowedDestinations.Covens', 'AllowedDestinations.Dungeons', 'AllowedDestinations.Graveyards',
  'AllowedDestinations.Farms', 'AllowedDestinations.Hamlets', 'AllowedDestinations.Homes', 'AllowedDestinations.Temples',
  'AllowedDestinations.Taverns', 'AllowedDestinations.Villages'];
const store = () => {
  const s = {};
  for (const k of KEYS) s[k] = k.includes('Daily') ? pick([0, 25, 100, '40', 7.9, null, -10]) : pick([true, false, 1, 'true']);
  s.roads = pick([true, false]);
  return s;
};
const getOf = (s) => (vendor, k) => (vendor === 'roads-hazelnut' ? s.roads : s[k] ?? null);
add('consts', [], [IT.IT_FACTIONS, IT.IT_SERVICE_LABEL, IT.IT_TEXT, IT.CARRIAGE_DRIVERS_FACTION_ID, IT.SAILORS_FACTION_ID]);

const caps = IT.CAPITAL_MAP_IDS, docks = IT.DOCK_PIXEL_IDS, large = IT.LARGE_DOCK_MAP_IDS;
const mapIds = () => pick([caps[0], caps[5], caps[39], docks[0], docks[100], docks[381] + 1, docks[50] + 1000, large[3], 12345, 0,
  0xf0000000 | 5, -1, 3.7, 1048576 + docks[7]]);
for (let i = 0; i < 400; i++) {
  const s = store();
  const st = IT.readImmersiveTravelSettings(getOf(s));
  const pastBay = rng() < 0.3;
  const x = pastBay ? pick([-300, 1200, 2400, -50]) : Math.floor(rng() * 1000);
  const y = pastBay ? pick([-200, 700, 900]) : Math.floor(rng() * 500);
  const here = { x: rng() < 0.05 ? 1.5 : x, y, mapId: rng() < 0.2 ? undefined : mapIds(), locationType: pick([0, 1, 2, 6, undefined]),
    regionIndex: pick([31, 17, 0, undefined]) };
  const summary = { locationType: pick([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 99, undefined]), mapID: mapIds(),
    regionIndex: Math.floor(rng() * 40), capital: pick([undefined, true, false]) };
  const capHere = Number.isInteger(here.x) && Number.isInteger(here.y) ? !!capitalOnPixel(here.x, here.y) : false;
  const kind = pick(['carriage', 'seafarer', 'player']);
  const popup = IT.itPopUpDefaults(kind, st);
  const presses = [['transportClick', { ship: true }], ['transportClick', { ship: false }], ['transportToggle', {}],
    ['sleepClick', { inn: true }], ['sleepClick', { inn: false }], ['sleepToggle', { campOutButton: true }],
    ['sleepToggle', { campOutButton: false }], ['speed', {}]];
  const toggles = [];
  const ps = { ...popup };
  for (let k = 0; k < 4; k++) { const [p, o] = pick(presses); toggles.push([p, o, IT.itTogglePress(kind, ps, st, p, o), { ...ps }]); }
  const minutes = Math.floor(rng() * 20000), ocean = pick([0, 3, 30, 100, 2.5]);
  const fare = { sleepModeInn: rng() < 0.5, hasShip: rng() < 0.3, travelShip: rng() < 0.5, freeTavernRooms: rng() < 0.2 };
  const start = { x, y }, end = { x: x + Math.floor(rng() * 200 - 100), y: y + Math.floor(rng() * 200 - 100) };
  add('case', [s, here, summary, capHere, kind, toggles, minutes, ocean, fare, start, end], {
    settings: st,
    valid: IT.isDestinationValid(summary.locationType, st.allowed),
    border: IT.borderingRegionIndex(here.x, here.y, politicAt),
    isCapital: [IT.isCapital(summary.mapID), IT.isCapital(here.mapId ?? 0)],
    refusal: IT.itMapRefusal(kind, st, { here, summary, politicAt: (px, py) => politicAt(px, py) }),
    // the past-Bay capital as the stub world reads it
    large: [IT.carriageLocationLarge(summary.locationType, st), IT.seafarerLocationLarge(summary, st)],
    docks: [IT.hasDock(summary.mapID), IT.nearDock(summary.mapID), IT.isPlayerInTownForShips(here)],
    discovered: [IT.seafarerDiscovered(summary, true, st), IT.seafarerDiscovered(summary, false, st)],
    paths: IT.itMapPaths(st),
    popup,
    player: IT.playerPopUpRefusal(st, summary.locationType),
    carriageCost: IT.carriageTripCost(minutes, ocean, fare, st),
    seaTime: [IT.seafarerTravelTime(start, end), IT.seafarerTravelTime(start, end, { speedCautious: true })],
    seaCost: IT.seafarerTripCost(minutes, fare, st),
    trip: IT.itTrip(kind, st, { start, end, opts: popup, hasShip: fare.hasShip, freeTavernRooms: fare.freeTavernRooms,
      calc: { calculateTravelTime: () => ({ minutes, oceanPixels: ocean }), guildFastTravel: (e, m) => Math.round(m * 0.9) } }),
  });
}
add('nulls', [], [IT.carriageLocationLarge(1, null), IT.carriageLocationLarge(4, null), IT.itMapPaths(null), IT.playerPopUpRefusal(null, 1),
  IT.carriageTripCost(100, 0, {}, undefined), IT.seafarerTripCost(100, {}, undefined)]);
console.log(`rulesf s_immersive_travel: ${write('s_immersive_travel.json')} cases`);
