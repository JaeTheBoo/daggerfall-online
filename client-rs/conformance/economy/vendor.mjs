// House vendors (src/net/vendorLaw.js, src/systems/vendorWaypoint.js, vendorHouses.js and the vendor tab's and page's
// words) for crates/dfo-economy/src/vendor.rs. The waypoint and the town map's trader houses are driven step by step,
// regions past the Bay among them.
import * as V from '../../../src/net/vendorLaw.js';
import * as W from '../../../src/systems/vendorWaypoint.js';
import * as H from '../../../src/systems/vendorHouses.js';
import { standsText, VENDOR_TEXT } from '../../../src/ui/vendor/vendorTab.js';
import { VENDOR_PAGE_TEXT } from '../../../src/ui/vendor/vendorPage.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
const add = (name, args, fn) => c.add(name, args, fn(...args));

c.add('constants', [], {
  VENDOR_STATION: V.VENDOR_STATION, VENDOR_LISTING_S: V.VENDOR_LISTING_S, VENDOR_STOCK_SHOWN: V.VENDOR_STOCK_SHOWN,
  VENDOR_STOCK_MAX: V.VENDOR_STOCK_MAX, VENDOR_BOARD_SHOWN: V.VENDOR_BOARD_SHOWN, VENDOR_QUERY_MAX: V.VENDOR_QUERY_MAX,
  VENDOR_COLD_LINE: V.VENDOR_COLD_LINE, VENDOR_REFUSAL_WORDS: V.VENDOR_REFUSAL_WORDS,
  VENDOR_HOUSES_READ_S: H.VENDOR_HOUSES_READ_S, VENDOR_HOUSES_RETRY_S: H.VENDOR_HOUSES_RETRY_S, VENDOR_HOUSES_HUNG_S: H.VENDOR_HOUSES_HUNG_S,
  VENDOR_TEXT, VENDOR_PAGE_TEXT: { ...VENDOR_PAGE_TEXT, takings: undefined },
});
for (const g of [0, -1, 1, 1500, 1234567.5]) add('takings', [g], VENDOR_PAGE_TEXT.takings);

for (const raw of [{ map: 5, id: 'abc' }, { map: 0, id: 'abc' }, { map: 4294967295, id: 'x' }, { map: 4294967296, id: 'x' }, { map: 1.5, id: 'x' },
  { map: '5', id: 'x' }, { map: 5, id: '' }, { map: 5, id: 'a'.repeat(24) }, { map: 5, id: 'a'.repeat(25) }, { map: 5, id: 'a b' }, { map: 5 }, null, [], 'x'])
  add('vendorOf', [raw], V.vendorOf);
for (const [a, b] of [[{ map: 1, id: 'a' }, { map: 1, id: 'a' }], [{ map: 1, id: 'a' }, { map: 2, id: 'a' }], [{ map: 1, id: 'a' }, { map: 1, id: 'b' }], [null, { map: 1, id: 'a' }], [null, null]])
  add('sameVendor', [a, b], V.sameVendor);
for (const q of ['', '  Iron   SWORD ', 'a'.repeat(70), '\tEve\n', 'Ébony', null, 5, ' x ']) add('vendorQuery', [q], V.vendorQuery);
const rows = [
  { item: { name: 'Iron Sword' }, owner: 'Eve', map: 100 },
  { item: { name: 'Ebony Dagger' }, owner: 'Bob', map: 200 },
  { item: { name: 'Silver Ring' }, owner: null, map: 1.5 },
  { item: null, owner: 'Zed', map: 300 },
  { item: { name: 'Leather Boots' } },
  { item: { name: 'Elven Bow' }, owner: 7, map: 400 },
];
const names = { nameOf: (it) => it?.name ?? '', townOf: (m) => `Town${m}` };
for (const q of ['', 'iron', 'IRON eve', 'town200', 'bob dagger', 'zed', '7', 'boots', 'nothing', '  ']) add('vendorSearch', [rows, q], (r, x) => V.vendorSearch(r, x, names));

// the waypoint
const wsteps = [];
const wsnap = (op, result) => wsteps.push({ op, result, wp: W.vendorWaypoint(), version: W.vendorWaypointVersion(), key: W.vendorWaypointKey(),
  is: [[100, 7], [-4294967196, 7], [100, 8], ['100', 7], [200, 7]].map(([m, k]) => W.isVendorWaypoint(m, k)), label: [W.vendorWaypointLabel(''), W.vendorWaypointLabel('Ann')] });
wsnap(['start'], null);
for (const op of [['set', 100, 7, 'Eve', 'Daggerfall'], ['set', 0, 7], ['set', 100, 0], ['set', 1.5, 7], ['set', 200, 3, '', ''], ['clear'], ['clear'],
  ['set', 100, 7, 'Eve', 'Wayrest'], ['set', 9007199254740991, 9007199254740991, 'Max', 'Far']]) {
  const r = op[0] === 'set' ? W.setVendorWaypoint({ map: op[1], buildingKey: op[2], owner: op[3], town: op[4] }) : W.clearVendorWaypoint();
  wsnap(op, r ?? null);
}
W.clearVendorWaypoint();
const st = economyCases();
st.add('waypoint', [], wsteps);

// the trader houses
H._resetVendorHousesForTests();
const pending = [];
const tick = () => new Promise((r) => setTimeout(r, 0));
const hsteps = [];
const probes = [[100, 7], [200, 3], [4294967396, 7], [100, 8], [5000, 1]];
let open = true;
const hsnap = async (op) => {
  await tick();
  hsteps.push(JSON.parse(JSON.stringify({ op, version: H.vendorHousesVersion(), asks: pending.map((p) => [p.region, p.id]), is: probes.map(([m, k]) => H.isVendorHouse(m, k)) })));
};
let nextId = 0;
H.registerVendorHouseReader((region) => {
  if (region === 66) throw new Error('boom');
  return new Promise((resolve, reject) => pending.push({ region, id: nextId++, resolve, reject }));
}, { open: () => open });
const answer = (id, how, value) => {
  const i = pending.findIndex((p) => p.id === id);
  const p = pending.splice(i, 1)[0];
  if (how === 'reject') p.reject(new Error('x'));
  else p.resolve(value);
};
const ok = (rows) => ({ ok: true, data: { rows } });
const script = [
  ['ensure', 3, 1000, 1],
  ['answer', 0, 'resolve', ok([{ map: 100, buildingKey: 7 }, { map: '200', buildingKey: '3' }, { map: 1.5, buildingKey: 2 }, { map: 9, buildingKey: 0 }])],
  ['ensure', 3, 1100, 1],
  ['ensure', 3, 1120, 1],
  ['answer', 1, 'resolve', ok([{ map: 100, buildingKey: 7 }, { map: 200, buildingKey: 3 }])],
  ['ensure', 65, 1121, 1],
  ['ensure', 65, 1140, 1],
  ['ensure', 65, 1152, 1],
  ['answer', 3, 'resolve', ok([{ map: 4294967396, buildingKey: 9 }])],
  ['answer', 2, 'resolve', ok([{ map: 5000, buildingKey: 1 }])],
  ['ensure', 3, 1300, 1],
  ['answer', 4, 'resolve', { ok: false, error: 'server' }],
  ['ensure', 3, 1310, 1],
  ['ensure', 3, 1316, 1],
  ['answer', 5, 'resolve', null],
  ['ensure', 3, 1400, 1],
  ['answer', 6, 'reject'],
  ['ensure', 66, 1500, 1],
  ['ensure', 66, 1516, 1],
  ['ensure', -1, 1600, 1],
  ['ensure', 2.5, 1600, 1],
  ['open', false],
  ['open', true],
  ['ensure', 4, 1700, 2],
  ['answer', 7, 'resolve', ok([{ map: 100, buildingKey: 7 }])],
  ['ensure', 4, 1800, 2],
];
await hsnap(['start']);
for (const op of script) {
  if (op[0] === 'ensure') H.ensureVendorHouses(op[1], op[2], op[3]);
  if (op[0] === 'answer') answer(op[1], op[2], op[3]);
  if (op[0] === 'open') open = op[1];
  await hsnap(op);
}
st.add('houses', [], hsteps);
st.write('vendor_steps.json');

for (const [e, n] of [[0, 0], [1000, 0], [86_400, 0], [86_399, 0], [172_800, 0], [3600, 0], [3601, 0], [1, 0], [-5, 0], [86_400 * 30, 10]]) {
  add('standsText', [e, n], standsText);
  c.add('pageLeftText', [e, n], (() => { const left = Math.max(0, Number(e) - n); return left >= 86_400 ? `${Math.floor(left / 86_400)}d left` : `${Math.max(1, Math.ceil(left / 3600))}h left`; })());
}
// vendorPage.js agoText is module-private and reads Date.now: its rule, copied verbatim here, on fixed clocks
const agoText = (at, now) => { const s = Math.max(0, now - Number(at)); return s < 3600 ? `${Math.max(1, Math.round(s / 60))}m ago` : s < 86_400 ? `${Math.round(s / 3600)}h ago` : `${Math.round(s / 86_400)}d ago`; };
for (const s of [0, 29, 31, 90, 3599, 3600, 5400, 86_399, 86_400, 129_600, -10]) c.add('pageAgoText', [0, s], agoText(0, s));

process.stdout.write(`economy/vendor: ${c.write('vendor.json')} cases\n`);
