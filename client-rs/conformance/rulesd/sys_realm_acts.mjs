// The realm acts the rules worker did not reach, against crates/dfo-rulesd: stationFeeActs.js, portalActs.js,
// courtActs.js (the client's own run, no place reader), serviceActs.js SERVICE_RULES, and travel/seaLegsMend.js.
import { STATION_RULES, stationFeeRefusal } from '../../../src/systems/stationFeeActs.js';
import { PORTAL_RULES } from '../../../src/systems/portalActs.js';
import { COURT_RULES } from '../../../src/systems/courtActs.js';
import { SERVICE_RULES, setServiceClock, setServiceWeather } from '../../../src/systems/serviceActs.js';
import { setActPlaces } from '../../../src/systems/actPlace.js';
import { totalGoldAmount, deductGold } from '../../../src/systems/court.js';
import { portalStones, welkyndShards } from '../../../src/systems/gate/gateSpoils.js';
import { ORDERS } from '../../../src/systems/guild/guildFactions.js';
import { mendSeaLegs } from '../../../src/systems/travel/seaLegsMend.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const L = (value) => ({ group: 'MiscItems', templateIndex: 275, value, stackCount: 1 });
const coin = (n) => ({ group: 'Currency', templateIndex: 0, stackCount: n });

// court.js's purse
for (const [gold, items, amt] of [[100, [], 30], [10, [L(50)], 30], [10, [L(5), L(50)], 30], [0, [L(5)], 30], [5, [], 30], [null, [L(40)], 40], [7, [L(3)], 'x'], [20, [], -4], [20, [L(9), L(9)], 25]]) {
  const e = { goldPieces: gold ?? undefined, items: clone(items) };
  const total = totalGoldAmount(e);
  const owed = deductGold(e, amt);
  add('purse', [gold, items, amt], [total, owed, e]);
}

// stationFeeActs.js
for (const f of ['forge', 'alchemy', 'cook', 7, undefined]) for (const [gold, items] of [[100, []], [10, [L(60)]], [10, [L(10)]], [0, [coin(30), L(30)]], [0, []], [50, [L(-5), L(2.5)]]]) {
  const e = { goldPieces: gold, items: clone(items) };
  const why = stationFeeRefusal(e, { f });
  const r = STATION_RULES.stationFee(e, { f });
  add('stationFee', [f ?? null, gold, items], [why, r, e]);
}
add('stationRefund', [], STATION_RULES.stationRefund({}, {}));

// portalActs.js
const PLACES = {
  hall: { kind: 'interior', building: { type: 14, quality: 10, factionId: null }, regionIndex: 17, room: 'interior:m12.34', name: 'The Hall' },
  inn: { kind: 'interior', building: { type: 15, quality: 12, factionId: null, beds: 3 }, regionIndex: 17, room: 'interior:m12.34', name: 'Inn' },
  inn2: { kind: 'interior', building: null, regionIndex: 61, room: 'interior:m77.16777216', name: null },
  town: { kind: 'town', regionIndex: 17 },
  cave: { kind: 'dungeon', regionIndex: 17, locationType: 13 },
};
setActPlaces((room) => PLACES[room] ?? null);
const stone = portalStones(1);
const sh = (n, x = {}) => ({ ...welkyndShards(n), ...x });
for (const at of [undefined, 'hall', 'town', 'nowhere']) for (const [n, items] of [[1, [sh(5)]], [2, [sh(7), sh(4)]], [1, [sh(3)]], [1.5, [sh(9)]], [1, [sh(5, { locked: true }), sh(2)]], [3, [sh(20), { ...stone, stackCount: 99 }]], [2, [sh(10), { ...stone, stackCount: 4 }]], ['2', [sh(10)]]]) {
  const e = { items: clone(items) };
  const r = PORTAL_RULES.portalBuy(e, { n, ...(at ? { at } : {}) });
  add('portalBuy', [at ?? null, PLACES[at] ?? null, n, items, stone], [r, e.items]);
}

// courtActs.js: the client's run (no place reader)
setActPlaces(null);
const R = 'ab'.repeat(32);
// the home's book is laid on the sheet before the refusal (lawActs.js bookOnSheet): the pardons, penances and warnings,
// and each banishment the home keeps past the world's minute
const TRIAL = { n: 0, c: 1, s: 'x', y: 2, f: 100, d: 3, fr: -5 };
const BOOK = { pd: { 2: 1, 17: 3 }, pn: { 5: 2 }, wr: { 0: 4 }, bn: { 0: 9000, 2: 50, 3: 9000, 1: 9000 }, wn: 100 };
const SHEETS = [
  () => ({ regionConditions: [] }),
  () => ({ regionConditions: [{ severePunishmentFlags: 2 }, null, { severePunishmentFlags: 0 }, {}], standing: { pardons: { 9: 1 }, challengeAt: 4 } }),
];
for (const a of [{}, { lh: 1, at: 'x', r: R }, { lh: 1, at: '', r: R }, { lh: 1, at: 'x', r: R, t: { n: 0 } }, { lh: 1, at: 'x', r: R, c: 1, cs: 'y' }, { lh: 1, at: 'x', r: R, w: 1 }, { lh: 0, at: 'x', r: R },
  { lh: 1, at: 'x', r: R, ...BOOK }, { lh: 1, at: 'x', r: R, t: TRIAL, ...BOOK }, { lh: 1, at: 'x', r: R, t: TRIAL, ...BOOK, p: 7 }, { lh: 1, at: 'x', r: R, t: TRIAL, ...BOOK, wn: undefined }])
  for (const sheet of SHEETS) for (const k of ['arrest', 'plea']) {
    const e = sheet();
    const act = { p: 0, ...a };
    add(`court_${k}`, [clone(e), act], [COURT_RULES[k](e, act), e]);
  }

// serviceActs.js SERVICE_RULES
setActPlaces((room) => PLACES[room] ?? null);
const order = Object.keys(ORDERS)[0];
const base = (x = {}) => ({ characterId: 'c1', goldPieces: 5000, items: [], lastGameMinutes: 1000.7, guildMemberships: { mortal: {}, vampire: {} }, ...x });
const rng = mulberry32(7);
for (const minute of [600000, 151 * 1440 + 33]) {
  setServiceClock(() => minute + 0.5);
  for (const wx of [null, 'rain', 'thunder']) {
    setServiceWeather(() => wx);
    for (const at of [undefined, 'hall', 'cave', 'town', 'nowhere']) for (const [t, d, q, gold] of [[40, 3, 3, 2e6], [40, 3, 0, 2e6], [419, 0, 1, 2e6], [419, 5, 1, 5000], [100, 7, 1, 10], [40, 8, 2, 3e6], [40, 3, 1, 2e6], [40, 10, 1, 2e6],
      // the quest bits as ToInt32 reads them, a string prince, and a prince past the table (the rule throws)
      [40, 3, 1e20, 2e6], [40, 3, -1, 2e6], [40, 3, 2 ** 32 + 1, 2e6], [40, '3', 1, 2e6], [419, '3', 1, 2e6], [419, 3, 1, 2e6], [40, 99, 1, 2e6], [419, 99, 1, 2e6]]) {
      const e = base({ goldPieces: gold, savedFactionRep: { ids: [40, 419, DAEDRA_FID(d)], rep: [30, 10, 40], flags: [0, 0, rng() < 0.3 ? 64 : 0] } });
      const a = { t, d, q, r: (rng() * 1e9 | 0).toString(16), ...(at ? { at } : {}) };
      // a rule that throws is the realm's refusal (the act fails)
      let r;
      try { r = SERVICE_RULES.summon(e, a); } catch { r = { ok: false, text: 'The realm refused this change. Try again later.' }; }
      add('summon', [clone(base({ goldPieces: gold, savedFactionRep: e.savedFactionRep })), a, PLACES[at] ?? null, minute, wx], [r, e]);
    }
  }
}
function DAEDRA_FID(d) { return [1, 6, 5, 4, 3, 2, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16][d] ?? 1; }
for (const at of [undefined, 'hall', 'inn', 'town', 'nowhere']) for (const [g, gold, items] of [[100, 500, []], [100, 50, [L(80)]], [100, 50, []], [undefined, 50, []]]) {
  const e = base({ goldPieces: gold, items: clone(items), rewardBook: { n: { d: 2 } } });
  const a = { g, r: 'seed' + gold, ...(at ? { at } : {}) };
  const r = SERVICE_RULES.donate(e, a);
  add('donate', [base({ goldPieces: gold, items: clone(items), rewardBook: { n: { d: 2 } } }), a, PLACES[at] ?? null], [r, e]);
}
setServiceClock(() => 600000);
const rooms = [{ name: 'Inn', mapId: 12, buildingKey: 34, allocatedBedIndex: 0, expiryMinutes: 3000, nights: 2, heldEnd: 900 }, { mapId: 77, buildingKey: 16777216, expiryMinutes: 500 }];
const knights = [null, { guild: `Order:${order}`, rank: 5 }, { guild: `Order:${order}`, rank: 1 }, { guild: 'Order:nobody', rank: 9 }];
for (const at of [undefined, 'inn', 'inn2', 'hall', 'nowhere']) for (const [m, b, d, q, h, k] of [[12, 34, 2, 5, 100, 0], [12, 34, '3', undefined, 0, 1], [77, 16777216, 1, 20, 2000, 0], [12, 35, 1, 5, 0, 0], [12, 34, 400, 5, 0, 0], [12, 34, 0, 5, 0, 0], [4294967308, 34, 1, 5, 0, 0], [1e19, 34, 1, 5, 0, 0], [-4294967284, 34, 1, 5, 0, 0]]) for (const kn of knights) for (const gold of [5000, 3]) {
  const mem = kn ? { mortal: { 9: kn }, vampire: {} } : { mortal: {}, vampire: {} };
  const e = base({ goldPieces: gold, rentedRooms: clone(rooms), guildMemberships: mem, skills: Array(35).fill(40), stats: { personality: 55 } });
  const a = { m, b, d, q, h, k, r: `room${m}${d}`, ...(at ? { at } : {}) };
  const before = clone(e);
  const r = SERVICE_RULES.rentRoom(e, a);
  const knight = kn && kn.guild === `Order:${order}` ? { rank: kn.rank } : null;
  add('rentRoom', [before, a, PLACES[at] ?? null, knight, 40, 55], [r, e]);
}

// travel/seaLegsMend.js: an isle of land in open water, and ways round it or none
const NP = 32768;
const isle = (cx, cz, r) => (x, z) => Math.hypot(x - cx, z - cz) > r;
const kernels = { isle: isle(10.5 * NP, 20.5 * NP, 0.6 * NP), wall: (x, z) => !(Math.abs(x - 10.5 * NP) < 0.2 * NP), small: isle(10.5 * NP, 20.5 * NP, 0.15 * NP) };
const waters = { all: () => true, half: (px, py) => py !== 478 };
const legsSets = [
  [{ x: 9, y: 479, kind: 'sea' }, { x: 12, y: 479, kind: 'sea' }],
  [{ x: 8, y: 479, kind: 'land', at: { x: 8.5 * NP, z: 20.5 * NP } }, { x: 9, y: 479, kind: 'embark' }, { x: 12, y: 479, kind: 'sea' }, { x: 13, y: 479, kind: 'land' }],
  [{ x: 12, y: 479, kind: 'sea', at: { x: 12.4 * NP, z: 20.6 * NP } }, { x: 12, y: 480, kind: 'sea' }],
  [{ x: 9, y: 479, kind: 'land' }, { x: 12, y: 479, kind: 'sea' }],
];
for (const [kn, kernel] of [['none', null], ...Object.entries(kernels)]) for (const [wn, water] of Object.entries(waters)) for (const legs of legsSets) for (const start of [null, { x: 8.2 * NP, z: 20.4 * NP }]) {
  add('mendSeaLegs', [kn, wn, legs, start], mendSeaLegs(clone(legs), start, kernel, water));
}

console.log(`rulesd sys_realm_acts: ${write('sys_realm_acts.json')} cases`);
