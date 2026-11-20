// Part c's layout pins (crates/dfo-sysa layout_pins): a seeded world (mods on, map ids, pixels past the Bay too, grids,
// town types, the files each mod carries) and a save's records, run through the real layoutPins.js for
// tests/c_layout.rs. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as lp from '../../../src/systems/layoutPins.js';
import {
  registerWorldDataAsset,
  _resetWorldDataReplacement,
} from '../../../src/formats/worldData/worldDataReplacement.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261121);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const some = (l, p = 0.5) => l.filter(() => R() < p);

const VENDORS = ['beautiful-villages', 'beautiful-cities', 'other-mod'];
// Curated keys, Bay keys and keys of regions past the Bay (61..70).
const KEYS = [4401, 6442, 89701, 1205, 30017, 777, 0, 6165, 12370, 4468];
const BLOCKS = ['TVRNAS00.RMB', 'TVRNAS06.RMB', 'TEMPASA2.RMB', 'RESIAM10.RMB', 'CUSTAA06.RMB'];
const STAMPS = [
  undefined,
  null,
  '',
  'classic',
  'beautiful-villages@1.4.2',
  'beautiful-cities@0.5.0',
  'beautiful-cities@?+beautiful-villages@1.4.2',
  'other-mod@1',
  'beautiful-villages',
  7,
];
const PIXELS = [
  [10, 20],
  [500, 300],
  [1500, 800],
  [2900, 1400],
];
const sets = (m) => [...m].map(([k, p]) => [k, { out: [...p.out], in: [...p.in], stamp: p.stamp, why: p.why }]);
const pinJson = (p) => (p ? { out: [...p.out], in: [...p.in], stamp: p.stamp, why: p.why } : null);
const opt = (v) => (v === undefined ? null : v);

function world() {
  const on = some(VENDORS);
  const versions = {};
  for (const v of VENDORS) versions[v] = pick(['1.4.2', '0.5.0', '', '2']);
  const keys = some(KEYS, 0.7);
  const mapKeys = {};
  for (let id = 1; id <= 8; id++) if (R() < 0.75) mapKeys[id] = pick(keys.length ? keys : KEYS);
  const pixelKeys = {};
  for (const [x, y] of PIXELS) if (R() < 0.7) pixelKeys[`${x},${y}`] = pick(KEYS);
  const grids = {};
  for (const k of KEYS) if (R() < 0.6) grids[k] = R() < 0.1 ? 'not a grid' : some([...BLOCKS, 5], 0.35);
  const types = {};
  for (const k of KEYS) if (R() < 0.6) types[k] = pick([6, 2, 0, 6]);
  const towns = {};
  for (const k of KEYS) if (R() < 0.4) towns[`${k % 100}:Town${k}`] = k;
  const displaced = some([1, 2, 3, 4, 5, 6, 7, 8], 0.15);
  const carries = [];
  for (const k of KEYS)
    if (R() < 0.35) carries.push([pick(VENDORS), `location-${k % 100}-${Math.floor(k / 100)}.json`]);
  for (const b of BLOCKS) if (R() < 0.4) carries.push([pick(VENDORS), `${b}.json`]);
  return { on, versions, mapKeys, pixelKeys, grids, types, towns, displaced, carries };
}

function install(w) {
  lp._resetLayoutPins();
  _resetWorldDataReplacement();
  for (const [vendor, file] of w.carries) registerWorldDataAsset(file, {}, null, { vendor });
  lp.configureLayoutPins({
    vendorOn: (v) => w.on.includes(v),
    vendorVersion: (v) => w.versions[v],
    locationKeyOfMapId: (id) => w.mapKeys[id],
    locationKeyOfPixel: (x, y) => w.pixelKeys[`${x},${y}`],
    gridOf: (k) => w.grids[k] ?? null,
    locationKeyOfTown: (r, name) => w.towns[`${r}:${name}`],
    locationTypeOf: (k) => w.types[k] ?? null,
    recordDisplaced: (rec) => w.displaced.includes(rec?.mapId),
  });
}

const rec = (id) => ({ mapId: id, buildingKey: pick([0, 3, 70000, -1, '5']), layout: pick(STAMPS) });
function save() {
  const n = () => int(0, 3);
  const rows = (f) => Array.from({ length: n() }, f);
  return {
    houses: rows(() => rec(int(0, 9))),
    rooms: rows(() => rec(int(0, 9))),
    sites: rows(() => {
      const s = rec(int(0, 9));
      if (R() < 0.3) s.unseated = { mapId: int(1, 8), layout: opt(pick(STAMPS)), buildingKey: 9 }; // JSON drops an undefined field the spread would copy
      return s;
    }),
    questors: rows(() => {
      const r = rec(0);
      delete r.mapId;
      r.mapID = int(0, 9);
      return r;
    }),
    repairs: rows(() => rec(int(0, 9))),
    anchor: R() < 0.6 ? { pixel: R() < 0.8 ? { x: pick(PIXELS)[0], y: pick(PIXELS)[1] } : null, insideBuilding: R() < 0.7, layout: pick(STAMPS) } : null,
    inside: R() < 0.6 ? { pixel: { x: pick(PIXELS)[0], y: pick(PIXELS)[1] }, layout: pick(STAMPS) } : null,
  };
}

for (let c = 0; c < 160; c++) {
  const w = world();
  const sv = save();
  install(w);
  const records = lp.layoutRecordsOf(sv);
  const pins = lp.pinsFrom(records);
  const pinsJson = sets(pins);
  const ok = some(VENDORS, 0.6);
  const missing = some(VENDORS, 0.2);
  const { dropped, heldBack } = await lp.admitPinnedPacks(pins, async (v) => ok.includes(v));
  const changed = lp.setLayoutPins(pins, { heldBack: [...heldBack], missing });
  const perKey = KEYS.map((k) => ({
    pin: pinJson(lp.pinAt(k)),
    stamp: lp.layoutStampAt(k),
    curated: lp.curatedOut(k) ? [...lp.curatedOut(k)] : null,
    touches: VENDORS.map((v) => lp.layoutModTouches(v, k)),
  }));
  const perMap = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map((id) => {
    const r = { mapId: id, layout: pick(STAMPS) };
    return {
      layout: opt(r.layout),
      stamp: lp.layoutStampOfMapId(id),
      key: lp.layoutLocationKeyOfMapId(id),
      stands: lp.recordStands(r),
      held: lp.recordHeldBack(r),
      heldQ: lp.recordHeldBack({ mapID: id, layout: r.layout }),
    };
  });
  const perPixel = PIXELS.map(([x, y]) => lp.layoutStampOfPixel(x, y));
  const townIds = [...Object.keys(w.towns), '61:Nowhere', 'x:Town', '12:', null];
  const perTown = townIds.map((id) => opt(lp.layoutStampOfTown(id)));
  const pinnedIn = [...lp.vendorsPinnedIn()];
  // A second save: half the records, so some towns are released or pinned otherwise.
  const again = lp.pinsFrom(records.filter((_, i) => i % 2 === 0));
  const changed2 = [...lp.setLayoutPins(again)];
  add('script', [{ w, save: sv, ok, missing, perMapLayouts: perMap.map((m) => m.layout) }], {
    records: records.map((r) => ({ locationKey: opt(r.locationKey), stamp: opt(r.stamp), kind: r.kind })),
    pins: pinsJson,
    dropped,
    heldBack: [...heldBack],
    changed: [...changed],
    perKey,
    perMap,
    perPixel,
    townIds,
    perTown,
    pinnedIn,
    changed2,
    after: sets(lp.layoutPins()),
  });
}

// The pure stamps.
for (let c = 0; c < 120; c++) {
  lp._resetLayoutPins();
  const versions = {};
  for (const v of VENDORS) versions[v] = pick(['1.4.2', '', '0.5.0']);
  lp.configureLayoutPins({ vendorVersion: (v) => versions[v] });
  const vendors = some([...VENDORS, 'beautiful-villages'], 0.5);
  const a = pick(STAMPS),
    b = pick(STAMPS);
  const r = R() < 0.8 ? { mapId: 3, layout: pick(STAMPS) } : pick([null, 5, 'x']);
  const stamp = pick(STAMPS);
  const before = r && typeof r === 'object' ? { ...r } : r;
  const out = lp.stampLayout(r, stamp);
  add('stamps', [{ versions, vendors, a: opt(a), b: opt(b), rec: opt(before), stamp: opt(stamp) }], {
    of: lp.layoutStampOf(vendors),
    vendorsA: [...lp.stampVendors(a)],
    match: lp.layoutsMatch(a, b),
    stamped: opt(out),
  });
}

console.log(`sysa c_layout: ${write('c_layout.json')} cases`);
