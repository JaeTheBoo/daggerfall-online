// travel/travelMapState.js, travelPathMode.js, seaMark.js and travelLairs.js against crates/dfo-rulesc/src/systems/
// travel/{map_state,path_mode,sea_mark,lairs}.rs: fixtures/rulesc/a_travel_small.json.
import * as M from '../../../src/systems/travel/travelMapState.js';
import * as PM from '../../../src/systems/travel/travelPathMode.js';
import * as SM from '../../../src/systems/travel/seaMark.js';
import { createTravelLairs, TV_LAIR_READS } from '../../../src/systems/travel/travelLairs.js';
import { lairCellOf, lairSite } from '../../../src/world/tamrielDungeons.js';
import { rulescCases } from './cases.mjs';

const store = new Map();
globalThis.localStorage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
const { add, write } = rulescCases();

// The travel map's state: a script of steps, each answered with the state after it.
M.resetTravelMapState();
const snap = (live = null) => [{ ...M.travelMapFilters() }, M.travelMapPopUpState(), M.travelMapMarkedMapId(), M.travelMapSaveData(live)];
const mapSteps = [
  ['restore', { filterDungeons: 1, filterRoads: 'y', speedCautious: false, travelShip: null }], ['mark', 77], ['mark', NaN], ['mark', null],
  ['popup', { speedCautious: 0, sleepModeInn: 'x', travelShip: true }], ['live', { speedCautious: false, sleepModeInn: false, travelShip: false }],
  ['restore', null], ['restore', { filterWitnessed: true, sleepInn: false }], ['reset'],
];
const mapOut = [];
for (const [op, a] of mapSteps) {
  if (op === 'restore') M.restoreTravelMapSaveData(a);
  if (op === 'mark') M.setTravelMapMarkedMapId(a);
  if (op === 'popup') M.setTravelMapPopUpState(a);
  if (op === 'reset') M.resetTravelMapState();
  mapOut.push(snap(op === 'live' ? a : null));
}
add('mapState', [mapSteps], mapOut);
add('freshMap', [], [M.freshTravelMapFilters(), M.freshTravelMapPopUpState()]);

// The path mode.
for (const stored of [null, 'free', 'roads', 'bogus']) {
  store.clear();
  if (stored !== null) store.set(PM.TRAVEL_PATH_STORE_KEY, stored);
  PM._resetTravelPathMode();
  const out = [PM.travelPathMode()];
  for (const s of ['free', 'x', 'free', 'roads']) out.push([PM.setTravelPathMode(s), store.get(PM.TRAVEL_PATH_STORE_KEY) ?? null]);
  out.push([PM.toggleTravelPathMode(), store.get(PM.TRAVEL_PATH_STORE_KEY) ?? null]);
  out.push(PM.travelPathUsesRoads());
  add('pathMode', [stored], out);
}
for (const hit of [true, false]) for (const nearby of [true, false]) for (const fine of [true, false]) for (const mode of ['roads', 'free', 'x'])
  add('pickTakesPlace', [hit, nearby, fine, mode], PM.pickTakesPlace({ hit, nearby, fine, mode }));
add('fineMoveHeld', [], [PM.fineMoveHeld(null), PM.fineMoveHeld({ shiftKey: true }), PM.fineMoveHeld({ altKey: 1 }), PM.fineMoveHeld({})]);
add('pathText', [], [PM.TRAVEL_PATH_DEFAULT, PM.TRAVEL_PATH_STORE_KEY, ...['roads', 'free', 'label', 'tipRoads', 'tipFree', 'fellBack'].map((k) => PM.TRAVEL_PATH_TEXT[k])]);

// The sea marks: water in blocks of sixteen tiles, shifted by `s`; nothing built past `edge` (native x).
const waterOf = (s, edge) => (x, z) => {
  if (x > edge) return null;
  const tx = Math.floor(x / 256) + s, tz = Math.floor(z / 256) + 2 * s;
  return ((tx >> 4) + (tz >> 3)) % 2 === 0;
};
add('seaConsts', [], [SM.PIXEL_TILES, SM.MARK_BLOCK_HALF]);
for (const [x, y] of [[3, 4], [999, 499], [1000, 499], [1400, 700], [-1, 0]]) add('seaLegWindow', [x, y], SM.seaLegWindow(x, y));
const show = (m) => (m === SM.SEA_LEG_UNBUILT ? 'unbuilt' : m === SM.SEA_LEG_DRY ? 'dry' : m);
for (const s of [0, 3, 8, 11, 21]) for (const [x, y] of [[3, 4], [10, 10], [1400, 700], [40, 2]]) for (const edge of [Infinity, 12 * 32768]) {
  const o = SM.seaLegWindow(x, y);
  add('seaLegMark', [s, edge, x, y], [SM.seaLegBuiltAt(o, waterOf(s, edge)), show(SM.seaLegMark(o, waterOf(s, edge)))]);
}
add('seaLegMark', [0, Infinity, 3, 4, 'none'], [null, show(SM.seaLegMark({ x: 0, z: 0 }, null))]);
const allSea = () => true, allDry = () => false;
add('seaLegMarkAll', [], [show(SM.seaLegMark({ x: 0, z: 0 }, allSea)), show(SM.seaLegMark({ x: 0, z: 0 }, allDry))]);

// The lairs: the lattice, and a host answering from the pixel.
for (const [px, py] of [[0, 0], [-1024, -1024], [1400, 700], [7167, 3071], [7168, 0], [-1025, 5], [1.5, 2], [5000, 3000]]) add('lairCellOf', [px, py], lairCellOf(px, py));
for (const c of [0, 1, 1023, 1024, 300000, 524287]) add('lairSite', [c], lairSite(c));
let ver = 'v1';
const calls = [];
const host = {
  lairAt: (px, py) => { calls.push(['lairAt', px, py]); return (px + py) % 3 === 0 ? null : { mapId: px * 10000 + py, name: `L${px}`, px, py, type: (px & 3) + 4 }; },
  cloneAt: (px, py) => { calls.push(['cloneAt', px, py]); return py % 2 ? { laid: `${px},${py}` } : null; },
  regionAt: (px, py) => (px + py) % 61,
  version: () => ver,
};
const lairs = createTravelLairs(host);
const lairOut = [];
for (const [op, a, b, c] of [['rows', { x: 1400, y: 700 }, 24], ['rows', { x: 1400, y: 700 }, 24], ['rows', { x: 1400, y: 700 }, 24, 50], ['place', 1405, 703], ['place', 1405, 703], ['place', 1406, 701], ['ver'], ['rows', { x: 1400, y: 700 }, 10, 100], ['rows', { x: 500, y: 250 }, 30, 100], ['rows', { x: -1000, y: -1000 }, 20, 100], ['place', 1407, 700]]) {
  calls.length = 0;
  let got = null;
  if (op === 'rows') got = c === undefined ? lairs.rowsNear(a, b) : lairs.rowsNear(a, b, c);
  if (op === 'place') got = lairs.lairPlaceAt(a, b);
  if (op === 'ver') ver = 'v2';
  lairOut.push([[op, a ?? null, b ?? null, c ?? null], got, lairs.gen(), [...calls]]);
}
add('lairs', [TV_LAIR_READS], lairOut);
console.log(`a_travel_small: ${write('a_travel_small.json')} cases`);
